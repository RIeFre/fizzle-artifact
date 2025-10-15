mod corpus;
mod feedback;

use std::cell::RefCell;
use std::fmt::Debug;
use std::fs::{self, OpenOptions};
use std::io::{stderr, Write};
use std::ffi::OsString;
use std::net::SocketAddrV4;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use butterfly_fuzz::{supported_havoc_mutations, PacketCrossoverInsertMutator, PacketCrossoverReplaceMutator, PacketDeleteMutator, PacketDuplicateMutator, PacketHavocMutator, PacketReorderMutator, PacketSpliceMutator};
use clap::{builder::TypedValueParser, Parser};
use corpus::{set_corpus_filepath, set_solution_filepath};
use feedback::filepath::CustomFilepathToTestcaseFeedback;
use feedback::seed::SeedFeedback;
use libafl::corpus::{CachedOnDiskCorpus, CorpusId};
use libafl::mutators::StdScheduledMutator;
use libafl::schedulers::powersched::{BaseSchedule, PowerSchedule};
use libafl::schedulers::{StdWeightedScheduler, WeightedScheduler};
use libafl::{feedback_and, feedback_or_fast, HasFeedback};
use libafl::feedbacks::{CaptureTimeoutFeedback, TimeFeedback};
use libafl::monitors::SimpleMonitor;
use libafl::observers::TimeObserver;
use libafl::stages::{AflStatsStage, CalibrationTime, FuzzTime, IfStage, StdPowerMutationalStage, TimeTrackingStageWrapper, TimeoutsToVerify, VerifyTimeoutsStage};
use libafl::state::{HasExecutions, HasStartTime};
use libafl::{
    corpus::{Corpus, OnDiskCorpus}, events::SimpleEventManager, executors::HasObservers, feedback_or, feedbacks::{CrashFeedback, MaxMapFeedback}, fuzzer::{Fuzzer, StdFuzzer}, mutators::Tokens, observers::{CanTrack, HitcountsMapObserver, StdMapObserver}, schedulers::{IndexesLenTimeMinimizerScheduler}, state::{HasCorpus, StdState}, HasMetadata
};

use libafl_bolts::serdeany::RegistryBuilder;
use libafl_aflnet::AflnetExecutor;
use libafl_bolts::current_time;
use libafl_bolts::{
    AsSliceMut, Truncate, current_nanos,
    rands::StdRand,
    shmem::{ShMem, ShMemProvider, UnixShMemProvider},
    tuples::{Handled, tuple_list},
};
use netfuzzbench_common::*;
use nix::sys::signal::Signal;
use serde::de::DeserializeOwned;
use socket2::Protocol;

pub const MAP_SIZE: usize = 8388608; // Largest permissible coverage map size
#[allow(unused)]
const OUTPUT_GRACE: u64 = 25;

pub type LibaflFuzzState<P> =
    StdState<CachedOnDiskCorpus<Packets<P>>, Packets<P>, StdRand, OnDiskCorpus<Packets<P>>>;

/// The commandline args this fuzzer accepts
#[derive(Clone, Debug, Parser)]
#[command(
    name = "libAFL AFLNet Benchmark",
    about = "A fuzzer that uses the same input and state reset mechanisms as AFLNet, adapted to libAFL.",
    author = "Nathaniel Bennett <me[at]nathanielbennett[dotcom]>"
)]
struct Opt {
    #[arg(
        help = "The directory to read initial inputs from ('seeds')",
        short = 'i',
        long = "input-dir",
        required = true
    )]
    in_dir: PathBuf,
    #[arg(
        help = "The directory to write results to",
        short = 'o',
        long = "output-dir",
        required = true
    )]
    out_dir: PathBuf,
    #[arg(
        help = "Timeout for each individual execution, in milliseconds",
        short = 't',
        long = "timeout",
        default_value = "1200"
    )]
    timeout: u64,
    /// power schedules compute a seed's performance score: explore(default), fast, exploit, seek, rare, mmopt, coe, lin
    #[arg(
        short = 'p'
    )]
    power_schedule: Option<BaseSchedule>,
    #[arg(
        help = "Starting seed for RNG",
        short = 'r',
        default_value = None
    )]
    rng: Option<u64>,
    #[arg(
        help = "If not set, the child's stdout and stderror will be redirected to /dev/null",
        short = 'd',
        long = "debug-child",
        default_value = "false"
    )]
    debug_child: bool,
    #[arg(
        help = "Signal used to stop child",
        short = 's',
        long = "signal",
        value_parser = str::parse::<Signal>,
        default_value = "SIGKILL"
    )]
    signal: Signal,
    #[arg(
        help = "Checks for false negatives via missed responses from the target",
        short = 'F',
        long = "false-negative-reduction"
    )]
    fnr: bool,
    #[arg(
        help = "The local port to bind to prior to connecting to the target",
        short = 'l',
        long = "local-port",
        default_value = None
    )]
    local_port: Option<u16>,
    #[arg(
        help = "Maximum timeout libAFL-AFLNet will wait when polling for responses",
        short = 'W',
        long = "poll-timeout",
        value_parser = str::parse::<u64>.map(Duration::from_millis),
        default_value = None
    )]
    poll_timeout: Option<Duration>,
    #[arg(
        help = "A timeout used to wait for server initialization",
        short = 'D',
        long = "startup-delay",
        value_parser = str::parse::<u64>.map(Duration::from_micros),
        default_value = None
    )]
    startup_delay: Option<Duration>,
    #[arg(
        help = "A timeout used to wait for after closing the connection",
        long = "close-delay",
        value_parser = str::parse::<u64>.map(Duration::from_millis),
        default_value = None
    )]
    close_delay: Option<Duration>,
    #[arg(
        help = "Socket send()/recv() timeout for each request/response",
        short = 'w',
        long = "sndrcv-timeout",
        value_parser = str::parse::<u64>.map(Duration::from_micros),
        default_value = None
    )]
    sendrcv_timeout: Option<Duration>,
    #[arg(
        help = "The remote socket address and transport protocol to connect to",
        short = 'N',
        long = "target-addr",
        required = true
    )]
    target_proto_addr: String,
    #[arg(
        help = "Send an explicit SIGTERM to the child process at the end of each run",
        short = 'K',
        long = "terminate-child"
    )]
    terminate_child: bool,
    #[arg(
        help = "Run inputs only once to obtain coverage info",
        long = "repr"
    )]
    repr: bool,
    #[arg(
        help = "Send a custom signal to the child process at the end of each run",
        long = "terminate-child-signal",
        default_value = None,
    )]
    terminate_child_signal: Option<i32>,
    #[arg(
        help = "A script to cleanup the context prior to beginning fuzzing",
        short = 'c',
        long = "cleanup-script",
        default_value = None,
    )]
    cleanup_script: Option<OsString>,
    #[arg(
        help = "The application protocol the fuzzer will use",
        short = 'P',
        long = "protocol",
        required = true,
    )]
    protocol: String,
    #[arg(
        help = "The instrumented binary we want to fuzz, as well as any of its arguments",
        name = "EXEC",
        required = true
    )]
    executable: String,
    #[arg(
        help = "Arguments passed to the target",
        name = "arguments",
        num_args(0..),
        allow_hyphen_values = true,
    )]
    arguments: Vec<String>,
    #[clap(skip)]
    exit_on_seed_issues: bool,
    #[clap(skip)]
    ignore_seed_issues: bool,
}

fn parse_remote(s: String) -> Option<(SocketAddrV4, Protocol)> {
    let (proto_str, addr_str) = s.split_once("://")?;

    let proto = match proto_str {
        "tcp" => Protocol::TCP,
        "udp" => Protocol::UDP,
        _ => return None,
    };

    let sockaddr: SocketAddrV4 = addr_str.parse().ok()?;
    Some((sockaddr, proto))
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

    let fuzzer_dir = opt.out_dir.clone();
    fs::create_dir_all(fuzzer_dir.join("crashes")).unwrap();
    fs::create_dir_all(fuzzer_dir.join("hangs")).unwrap();
    let mut stability = OpenOptions::new().create(true).write(true).truncate(true).open(
        fuzzer_dir.join("stability_stats")
    ).unwrap();
    writeln!(stability, "execs,time,unstable_cnt").unwrap();
    drop(stability);

    unsafe {
        std::env::set_var("AFL_MAP_SIZE", format!("{}", MAP_SIZE));
    }

    let corpus_dirs: Vec<PathBuf> = [opt.in_dir.clone()].to_vec();

    // The unix shmem provider supported by AFL++ for shared memory
    let mut shmem_provider = UnixShMemProvider::new().unwrap();

    // The coverage map shared between observer and executor
    let mut shmem = shmem_provider.new_shmem(MAP_SIZE).unwrap();
    // let the forkserver know the shmid
    unsafe {
        shmem.write_to_env("__AFL_SHM_ID").unwrap();
    }
    let shmem_buf = shmem.as_slice_mut();

    // Create an observation channel to keep track of the execution time.
    let time_observer = TimeObserver::new("time");

    // Create an observation channel using the signals map
    let edges_observer = unsafe {
        HitcountsMapObserver::new(StdMapObserver::new("shared_mem", shmem_buf)).track_indices()
    };


    // Create a AflStatsStage;
    let afl_stats_stage = AflStatsStage::builder()
        .stats_file(fuzzer_dir.join("fuzzer_stats"))
        .plot_file(fuzzer_dir.join("plot_data"))
        .report_interval(Duration::from_secs(5)) // TODO: change to whatever report interval we want
        .map_observer(&edges_observer)
        .uses_autotokens(false)
        .banner(opt.executable.clone())
        .version("0.1.0".to_string())
        .exec_timeout(opt.timeout)
        .target_mode("AFLNet".to_string())
        .build()
        .expect("invariant; should never occur");

    let map_feedback = MaxMapFeedback::new(&edges_observer);

    let calibration =if !opt.repr {
        Some(IfStage::new(
            |_, _, _, _| Ok(true),
                tuple_list!(TimeTrackingStageWrapper::<CalibrationTime, _, _>::new(
                libafl_aflcalibration::AflplusplusCalibrationStage::new(&map_feedback)
            ))
        ))
    } else {
        None
    };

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

    /*
    // A feedback to choose if an input is a solution or not
    // We want to do the same crash deduplication that AFL does
    let mut objective = feedback_and_fast!(
        // Must be a crash
        CrashFeedback::new(),
        // Take it only if trigger new coverage over crashes
        // Uses `with_name` to create a different history from the `MaxMapFeedback` in `feedback` above
        MaxMapFeedback::with_name("mapfeedback_metadata_objective", &edges_observer)
    );
    */

    // We need to share this reference as [`VerifyTimeoutsStage`] will toggle this
    // value before re-running the alleged timeouts so we don't keep capturing timeouts infinitely.
    let enable_capture_timeouts = Rc::new(RefCell::new(false));
    let capture_timeout_feedback = CaptureTimeoutFeedback::new(Rc::clone(&enable_capture_timeouts));

    let timeout_verify_stage = VerifyTimeoutsStage::new(
        enable_capture_timeouts,
        Duration::from_millis(opt.timeout),
    );

    let corpus = CachedOnDiskCorpus::<Packets<OpaquePacket<D>>>::new(fuzzer_dir.join("queue"), 1000).unwrap();

    /*
    let mut testcase = Testcase::new(Packets::new(vec![OpaquePacket::new(b"USER ubuntu\r\n"), OpaquePacket::new(b"PASS password\r\n"), OpaquePacket::new(b"SYST\r\n"), OpaquePacket::new(b"QUIT\r\n")]));
    testcase.add_metadata(SchedulerTestcaseMetadata::new(1));
    corpus.add(testcase).unwrap();
    */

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

    // TODO: fix corpus


    // create a State from scratch
    let mut state = StdState::new(
        // RNG
        StdRand::with_seed(opt.rng.unwrap_or(current_nanos())),
        corpus,
        OnDiskCorpus::<Packets<OpaquePacket<D>>>::new(fuzzer_dir).unwrap(),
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

    // If we should debug the child
    let debug_child = opt.debug_child;

    log::info!("fuzzing program cmd=`{}`, args=`{:?}`", &opt.executable, opt.arguments.as_slice());

    // Create the executor for the forkserver
    let args = opt.arguments;

    log::trace!("Creating AFLNetExecutorBuilder...");
    let observer_ref = edges_observer.handle();

    let (sockaddr, protocol) = parse_remote(opt.target_proto_addr).expect("could not parse destination addr (colon needed between addr and port)");

    let mut tokens = Tokens::new();

    log::trace!("Creating AFLNetExecutorBuilder...");
    let mut exec_builder = AflnetExecutor::builder(sockaddr, protocol)
        .program(opt.executable)
        .debug_child(debug_child)
        .shmem_provider(&mut shmem_provider)
        .autotokens(&mut tokens)
        .parse_afl_cmdline(args)
        .coverage_map_size(MAP_SIZE)
        .timeout(Duration::from_millis(opt.timeout))
        .kill_signal(opt.signal)
        .aflnet_false_negative_reduction(opt.fnr)
        .aflnet_terminate_child(opt.terminate_child, opt.terminate_child_signal);

    if let Some(cleanup) = opt.cleanup_script {
        exec_builder = exec_builder.aflnet_cleanup_script(cleanup);
    }

    if let Some(port) = opt.local_port {
        exec_builder = exec_builder.aflnet_local_port(port);
    }

    if let Some(timeout) = opt.poll_timeout {
        exec_builder = exec_builder.aflnet_poll_timeout(timeout);
    }

    if let Some(timeout) = opt.sendrcv_timeout {
        exec_builder = exec_builder.aflnet_send_recv_timeout(timeout);
    }

    if let Some(wait) = opt.startup_delay {
        exec_builder = exec_builder.aflnet_server_wait(wait);
    }

    if let Some(wait) = opt.close_delay {
        exec_builder = exec_builder.aflnet_post_close_timeout(wait);
    }

    log::trace!("Building AFLNetExecutor...");
    let mut executor = exec_builder.build(tuple_list!(edges_observer, time_observer))
        .unwrap();

    log::trace!("Checking if coverage map size needs to be truncated...");
    if let Some(dynamic_map_size) = executor.coverage_map_size() {
        executor.observers_mut()[&observer_ref]
            .as_mut()
            .truncate(dynamic_map_size);
    }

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

    if let Some(calib) = calibration {
        let mut stages = tuple_list!(
            calib,
            mutational_stage,
            timeout_verify_stage,
            afl_stats_stage,
        );
        fuzzer.fuzz_loop(&mut stages, &mut executor, &mut state, &mut mgr).unwrap();
    } else {
        let mut stages = tuple_list!(
            mutational_stage,
            timeout_verify_stage,
            afl_stats_stage,
        );
        fuzzer.fuzz_one(&mut stages, &mut executor, &mut state, &mut mgr).unwrap();
    }
}

pub fn generate_base_filename<'de, P>(state: &mut LibaflFuzzState<P>, id: CorpusId) -> String
where
    P: Packet + DeserializeOwned
{
    let id = id.0;
    let is_seed = state.must_load_initial_inputs();
    let name = if is_seed {
        // TODO set orig filename
        format!("id:{id:0>6},time:0,execs:0,orig:TODO",)
    } else {
        // TODO: change hardcoded values of op (operation aka stage_name) & rep (amount of stacked mutations applied)
        let src = if let Some(parent_id) = state.corpus().current() {
            parent_id.0
        } else {
            0
        };
        let execs = *state.executions();
        let time = (current_time() - *state.start_time()).as_secs();
        format!("id:{id:0>6},src:{src:0>6},time:{time},execs:{execs},op:havoc,rep:0",)
    };
    name
}
