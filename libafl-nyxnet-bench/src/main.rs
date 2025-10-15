mod corpus;
mod feedback;

use std::cell::RefCell;
use std::fmt::Debug;
use std::fs::{self, OpenOptions};
use std::io::{stderr, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use butterfly_fuzz::{supported_havoc_mutations, PacketCrossoverInsertMutator, PacketCrossoverReplaceMutator, PacketDeleteMutator, PacketDuplicateMutator, PacketHavocMutator, PacketReorderMutator, PacketSpliceMutator};
use clap::{
    builder::TypedValueParser,
    Parser,
};
use corpus::{set_corpus_filepath, set_solution_filepath};
use feedback::filepath::CustomFilepathToTestcaseFeedback;
use libafl::corpus::CachedOnDiskCorpus;
use libafl::mutators::StdScheduledMutator;
use libafl::schedulers::{StdWeightedScheduler, WeightedScheduler};
use libafl::state::HasStartTime;
use libafl::{feedback_and, feedback_or_fast, HasFeedback};
use libafl::feedbacks::{CaptureTimeoutFeedback, TimeFeedback};
use libafl::monitors::SimpleMonitor;
use libafl::observers::TimeObserver;
use libafl::schedulers::powersched::{BaseSchedule, PowerSchedule};
use libafl::stages::{AflStatsStage, CalibrationTime, FuzzTime, IfStage, StdPowerMutationalStage, TimeTrackingStageWrapper, TimeoutsToVerify, VerifyTimeoutsStage};
use libafl::{
    corpus::{Corpus, OnDiskCorpus},
    events::SimpleEventManager,
    feedback_or,
    feedbacks::{CrashFeedback, MaxMapFeedback},
    fuzzer::{Fuzzer, StdFuzzer},
    mutators::Tokens,
    observers::{CanTrack, HitcountsMapObserver, StdMapObserver},
    schedulers::IndexesLenTimeMinimizerScheduler,
    state::{HasCorpus, StdState},
    HasMetadata,
};
use libafl_bolts::current_time;
use libafl_bolts::tuples::Handled;
use libafl_bolts::{
    current_nanos,
    rands::StdRand,
    serdeany::RegistryBuilder,
    tuples::tuple_list,
};

use libafl_nyx::settings::NyxSettings;

use libafl_nyxnet::{NyxHelper, NyxnetExecutor};

use netfuzzbench_common::*;

use crate::feedback::seed::SeedFeedback;

pub const INPUT_SIZE: usize = 8388608;
//pub const MAP_SIZE: usize = 8388608;
#[allow(unused)]
const OUTPUT_GRACE: u64 = 25;

pub type LibaflFuzzState<P> =
    StdState<CachedOnDiskCorpus<Packets<P>>, Packets<P>, StdRand, OnDiskCorpus<Packets<P>>>;

/// The commandline args this fuzzer accepts
#[derive(Debug, Parser)]
#[command(
    name = "libAFL Nyx-Net Benchmark",
    about = "A fuzzer that uses the same input and state reset mechanisms as Nyx-Net, adapted to libAFL.",
    author = "Nathaniel Bennett <me[at]nathanielbennett[dotcom]>"
)]
struct Opt {
    #[arg(
        help = "The directory to read initial inputs from ('seeds')",
        short = 'i',
        required = true,
    )]
    in_dir: PathBuf,
    #[arg(
        help = "The directory to launch the Nyx-Net target from",
        short = 's',
        long = "sharedir",
        required = true,
    )]
    sharedir: String,
    #[arg(
        help = "The directory to save fuzzer stats to (must be writable by a qemu-kvm process, ideally in /tmp)",
        short = 'o',
        required = true,
    )]
    out_dir: PathBuf,
    #[arg(
        help = "The CPU ID the campaign should bind to",
        short = 'c',
        long = "cpuid",
        required = true,
    )]
    cpuid: usize,
    #[arg(
        help = "Starting seed for RNG",
        short = 'r',
        default_value = None
    )]
    rng: Option<u64>,
    #[arg(
        short = 'p'
    )]
    power_schedule: Option<BaseSchedule>,
    #[arg(
        help = "Timeout in milliseconds for each testcase",
        short = 't',
        long = "timeout",
        value_parser = str::parse::<u64>.map(Duration::from_millis),
        default_value = "5000"
    )]
    timeout: Duration,
    #[arg(
        help = "The application protocol the fuzzer will use",
        short = 'P',
        long = "protocol",
        required = true,
    )]
    protocol: String,
    #[clap(skip)]
    exit_on_seed_issues: bool,
    #[clap(skip)]
    ignore_seed_issues: bool,
}

pub fn main() {
    env_logger::builder().format(|buf, record| {
        writeln!(buf, "{}: {}", record.level(), record.args())?;
        buf.flush()?;
        Ok(())
    }).init();

    let mut opt = Opt::parse();

    if let Ok(_) = std::env::var("AFL_IGNORE_SEED_ISSUES") {
        opt.ignore_seed_issues = true;
    }

    if let Ok(_) = std::env::var("AFL_EXIT_ON_SEED_ISSUES") {
        opt.exit_on_seed_issues = true;
    }

    match opt.protocol.as_str() {
        "FTP" => run_fuzzer::<CrlfDelim>(opt),
        "DAAP" | "RTSP" | "SIP" => run_fuzzer::<HttpDelim>(opt),
        "DICOM" => run_fuzzer::<DicomDelim>(opt),
        "DTLS" => run_fuzzer::<Dtls12Delim>(opt),
        "SMTP" => run_fuzzer::<EximDelim>(opt),
        "SSH" => run_fuzzer::<SshDelim>(opt),
        "TLS" => run_fuzzer::<SslDelim>(opt),
        "DNS" => run_fuzzer::<DnsDelim>(opt),
        "REDIS" => run_fuzzer::<RedisDelim>(opt),
        "MYSQL" => run_fuzzer::<MysqlDelim>(opt),
        _ => panic!("unrecognized protocol {}", opt.protocol),
    }
}

fn run_fuzzer<D: Delimited>(opt: Opt) {
    // Necessary because we don't enable serdeany_autoreg
    unsafe { RegistryBuilder::register::<TimeoutsToVerify::<Packets<OpaquePacket<D>>>>() }

    let core_ids = core_affinity::get_core_ids().unwrap();
    log::info!("Binding to CPU ID {}", opt.cpuid);
    core_affinity::set_for_current(core_ids[opt.cpuid].clone());

    let fuzzer_dir = opt.out_dir.clone();
    let queue_dir = fuzzer_dir.join("queue");
    let crash_dir = fuzzer_dir.join("crashes");

    let settings = NyxSettings::builder()
        .cpu_id(0)
        .parent_cpu_id(None)
        .timeout_secs(opt.timeout.as_secs().try_into().expect("maximum timeout is 255 seconds"))
        .timeout_micro_secs(opt.timeout.subsec_micros())
        .input_buffer_size(INPUT_SIZE)
        .build();

    let helper = NyxHelper::new(&opt.sharedir, settings, Some(fuzzer_dir.to_str().expect("output directory must be valid UTF-8").to_owned())).unwrap();

    let corpus_dirs: Vec<PathBuf> = [opt.in_dir.clone()].to_vec();

    // Create an observation channel to keep track of the execution time.
    let time_observer = TimeObserver::new("time");

    // Create an observation channel using the signals map
    log::info!("preparing observer with bitmap size {}", helper.bitmap_size);
    let edges_observer =
        HitcountsMapObserver::new(unsafe { StdMapObserver::from_mut_ptr("trace", helper.bitmap_buffer, helper.bitmap_size) }).track_indices();

    // Create a AflStatsStage;
    let afl_stats_stage = AflStatsStage::builder()
        .stats_file(fuzzer_dir.join("fuzzer_stats"))
        .plot_file(fuzzer_dir.join("plot_data"))
        .report_interval(Duration::from_secs(10)) // TODO: change to whatever report interval we want
        .map_observer(&edges_observer)
        .uses_autotokens(false)
        .version("0.1.0".to_string())
        .exec_timeout(opt.timeout.as_millis().try_into().expect("timeout too large"))
        .target_mode("AFLNet".to_string())
        .build()
        .expect("invariant; should never occur");

    let map_feedback = MaxMapFeedback::new(&edges_observer);

    let calibration = IfStage::new(
        |_, _, _, _| Ok(true),
            tuple_list!(TimeTrackingStageWrapper::<CalibrationTime, _, _>::new(
            libafl_aflcalibration::AflplusplusCalibrationStage::new(&map_feedback)
        ))
    );

    /*
     * Feedback to decide if the Input is "corpus worthy"
     * We only check if it gives new coverage.
     * The `TimeFeedback` is used to annotate the testcase with it's exec time.
     * The `CustomFilepathToTestcaseFeedback is used to adhere to AFL++'s corpus format.
     * The `Seedfeedback` is used during seed loading to adhere to AFL++'s handling of seeds
     */
    let mut feedback = SeedFeedback::new(
        feedback_or!(
            map_feedback,
            TimeFeedback::new(&time_observer),
            CustomFilepathToTestcaseFeedback::new(set_corpus_filepath, edges_observer.handle(), fuzzer_dir.to_path_buf())
        ),
        &opt,
    );

    // We need to share this reference as [`VerifyTimeoutsStage`] will toggle this
    // value before re-running the alleged timeouts so we don't keep capturing timeouts infinitely.
    let enable_capture_timeouts = Rc::new(RefCell::new(false));
    let capture_timeout_feedback = CaptureTimeoutFeedback::new(Rc::clone(&enable_capture_timeouts));

    let timeout_verify_stage = VerifyTimeoutsStage::new(
        enable_capture_timeouts,
        opt.timeout,
    );

    let corpus = CachedOnDiskCorpus::<Packets<OpaquePacket<D>>>::new(queue_dir.clone(), 1000).unwrap();

    /*
     * Feedback to decide if the Input is "solution worthy".
     * We check if it's a crash or a timeout (if we are configured to consider timeouts)
     * The `CustomFilepathToTestcaseFeedback is used to adhere to AFL++'s corpus format.
     * The `MaxMapFeedback` saves objectives only if they hit new edges
     * Note: The order of the feedbacks matter!
     * */
     let mut objective = feedback_or!(
        feedback_and!(
            feedback_or_fast!(
                CrashFeedback::new(),
                capture_timeout_feedback,
            ),
            MaxMapFeedback::with_name("edges_objective", &edges_observer)
        ),
        CustomFilepathToTestcaseFeedback::new(set_solution_filepath, edges_observer.handle(), fuzzer_dir.to_path_buf()),
//        PersitentRecordFeedback::new(1), // TODO: if a persistent record of last N inputs is desired, set this
    );

    // create a State from scratch
    let mut state = StdState::new(
        // RNG
        StdRand::with_seed(opt.rng.unwrap_or(current_nanos())),
        corpus,
        OnDiskCorpus::<Packets<OpaquePacket<D>>>::new(fuzzer_dir.clone()).unwrap(),
        // The feedbacks can report the data that should persist in the State.
        &mut feedback,
        // Same for objective feedbacks
        &mut objective,
    ).unwrap();

    // The Monitor trait define how the fuzzer stats are reported to the user
    let monitor = SimpleMonitor::with_user_monitor(|s| println!("{s}"));

    // The event manager handle the various events generated during the fuzzing loop
    // such as the notification of the addition of a new item to the corpus
    let mut mgr = SimpleEventManager::new(monitor);

    let strategy = opt.power_schedule.unwrap_or(BaseSchedule::EXPLORE);

    // Create our Scheduler
    // Our scheduler can either be a Queue
    // Or a "Weighted Random" which prioritizes entries that ~take less time and~ hit more edges
    let ps = PowerSchedule::new(strategy);
    let weighted_scheduler: WeightedScheduler<_, _, _> =
        StdWeightedScheduler::with_schedule(&mut state, &edges_observer, Some(ps));

    // A minimization+queue policy to get testcasess from the corpus
    let scheduler = IndexesLenTimeMinimizerScheduler::new(&edges_observer, weighted_scheduler);

    // A fuzzer with feedbacks and a corpus scheduler
    let mut fuzzer = StdFuzzer::new(scheduler, feedback, objective);

    let tokens = Tokens::new();

    log::trace!("Creating NyxNetExecutor...");
    let mut executor = NyxnetExecutor::builder()
        .build(helper, tuple_list!(edges_observer, time_observer));

    log::info!("Constructing mutator...");

    let mutation = StdScheduledMutator::new(tuple_list!(
        PacketReorderMutator::new(),
        PacketDeleteMutator::new(4),
        PacketDuplicateMutator::new(16),
        PacketCrossoverInsertMutator::new(),
        PacketCrossoverReplaceMutator::new(),
        PacketSpliceMutator::new(4),
        PacketHavocMutator::new(supported_havoc_mutations()),
    ));

    let inner_mutational_stage = StdPowerMutationalStage::<_, _, Packets<_>, _, _, _>::new(mutation);
    let mutational_stage = TimeTrackingStageWrapper::<FuzzTime, _, _>::new(inner_mutational_stage);

    fs::create_dir_all(crash_dir).unwrap();
    fs::create_dir_all(fuzzer_dir.join("hangs")).unwrap();
    let mut stability = OpenOptions::new().create(true).write(true).truncate(true).open(
        fuzzer_dir.join("stability_stats")
    ).unwrap();
    writeln!(stability, "execs,time,unstable_cnt").unwrap();
    drop(stability);

    log::trace!("Loading initial inputs...");
    // In case the corpus is empty (on first run), reset
    state
        .load_initial_inputs(&mut fuzzer, &mut executor, &mut mgr, &corpus_dirs)
        .unwrap_or_else(|err| {
            panic!(
                "Failed to load initial corpus at {:?}: {:?}",
                &corpus_dirs, err
            )
        });
    println!("We imported {} inputs from disk.", state.corpus().count());

    state.add_metadata(tokens);

    // Set the start time of our Fuzzer
    *state.start_time_mut() = current_time();

    // Tell [`SeedFeedback`] that we're done loading seeds; rendering it benign.
    fuzzer.feedback_mut().done_loading_seeds();

    stderr().flush().unwrap();

    let mut stages = tuple_list!(
        calibration,
        mutational_stage,
        timeout_verify_stage,
        afl_stats_stage,
    );

    fuzzer
        .fuzz_loop(&mut stages, &mut executor, &mut state, &mut mgr)
        .expect("Error in the fuzzing loop");
}

