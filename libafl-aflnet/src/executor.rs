//! Expose an `Executor` based on a `Forkserver` in order to execute AFL++ binaries as AFLNet.

use core::slice;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::os::fd::AsFd;
use std::thread;
use std::{borrow::ToOwned, string::ToString, vec::Vec};
use std::{
    fmt::{self, Debug, Formatter},
    marker::PhantomData,
    time::Duration,
};
use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, ErrorKind, Read, Write},
    os::{
        fd::{AsRawFd, BorrowedFd},
        unix::{io::RawFd, process::CommandExt},
    },
    path::Path,
    process::{Child, Command, Stdio},
};

use libafl::state::{HasMaxSize, HasRand};
use libafl_bolts::current_time;
use libafl_bolts::{
    AsSliceMut, Truncate,
    fs::{InputFile, get_unique_std_input_file},
    os::{dup2, pipes::Pipe},
    shmem::{ShMem, ShMemProvider, UnixShMem, UnixShMemProvider},
    tuples::{Prepend, RefIndexable},
};
use libc::RLIM_INFINITY;
use netfuzzbench_common::{Packet, Packets};
use nix::errno::Errno;
use nix::poll::{PollFd, PollFlags};
use nix::sys::time::TimeValLike;
use nix::{
    poll::poll,
    sys::{
        select::{FdSet, pselect},
        signal::{SigSet, Signal, kill},
        time::TimeSpec,
        wait::waitpid,
    },
    unistd::Pid,
};

use libafl::{
    Error,
    executors::{Executor, ExitKind, HasObservers, HasTimeout},
    inputs::{HasTargetBytes, Input},
    mutators::Tokens,
    observers::{MapObserver, Observer, ObserversTuple},
    state::HasExecutions,
};
use socket2::{Domain, Protocol, Socket, Type};

const FORKSRV_FD: i32 = 198;
#[expect(clippy::cast_possible_wrap)]
const FS_NEW_ERROR: i32 = 0xeffe0000_u32 as i32;

const FS_NEW_VERSION_MIN: u32 = 1;
const FS_NEW_VERSION_MAX: u32 = 1;

#[expect(clippy::cast_possible_wrap)]
const FS_OPT_ENABLED: i32 = 0x80000001_u32 as i32;

#[expect(clippy::cast_possible_wrap)]
const FS_NEW_OPT_MAPSIZE: i32 = 1_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_OPT_MAPSIZE: i32 = 0x40000000_u32 as i32;

#[expect(clippy::cast_possible_wrap)]
const FS_OPT_SHDMEM_FUZZ: i32 = 0x01000000_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_NEW_OPT_SHDMEM_FUZZ: i32 = 2_u32 as i32;

#[expect(clippy::cast_possible_wrap)]
const FS_NEW_OPT_AUTODTCT: i32 = 0x00000800_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_OPT_AUTODTCT: i32 = 0x10000000_u32 as i32;

#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_MAP_SIZE: i32 = 1_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_MAP_ADDR: i32 = 2_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_SHM_OPEN: i32 = 4_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_SHMAT: i32 = 8_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_MMAP: i32 = 16_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_OLD_CMPLOG: i32 = 32_u32 as i32;
#[expect(clippy::cast_possible_wrap)]
const FS_ERROR_OLD_CMPLOG_QEMU: i32 = 64_u32 as i32;

/// Forkserver message. We'll reuse it in a testcase.
const FAILED_TO_START_FORKSERVER_MSG: &str = "Failed to start forkserver";

fn report_error_and_exit(status: i32) -> Result<(), Error> {
    /* Report on the error received via the forkserver controller and exit */
    match status {
    FS_ERROR_MAP_SIZE =>
        Err(Error::unknown(
            "AFL_MAP_SIZE is not set and fuzzing target reports that the required size is very large. Solution: Run the fuzzing target stand-alone with the environment variable AFL_DEBUG=1 set and set the value for __afl_final_loc in the AFL_MAP_SIZE environment variable for afl-fuzz.".to_string())),
    FS_ERROR_MAP_ADDR =>
        Err(Error::unknown(
            "the fuzzing target reports that hardcoded map address might be the reason the mmap of the shared memory failed. Solution: recompile the target with either afl-clang-lto and do not set AFL_LLVM_MAP_ADDR or recompile with afl-clang-fast.".to_string())),
    FS_ERROR_SHM_OPEN =>
        Err(Error::unknown("the fuzzing target reports that the shm_open() call failed.".to_string())),
    FS_ERROR_SHMAT =>
        Err(Error::unknown("the fuzzing target reports that the shmat() call failed.".to_string())),
    FS_ERROR_MMAP =>
        Err(Error::unknown("the fuzzing target reports that the mmap() call to the shared memory failed.".to_string())),
    FS_ERROR_OLD_CMPLOG =>
        Err(Error::unknown(
            "the -c cmplog target was instrumented with an too old AFL++ version, you need to recompile it.".to_string())),
    FS_ERROR_OLD_CMPLOG_QEMU =>
        Err(Error::unknown("The AFL++ QEMU/FRIDA loaders are from an older version, for -c you need to recompile it.".to_string())),
    _ =>
        Err(Error::unknown(format!("unknown error code {status} from fuzzing target!"))),
    }
}

/// The length of header bytes which tells shmem size
const SHMEM_FUZZ_HDR_SIZE: usize = 4;
const MAX_INPUT_SIZE_DEFAULT: usize = 1024 * 1024;
const MIN_INPUT_SIZE_DEFAULT: usize = 1;

/// The default signal to use to kill child processes
const KILL_SIGNAL_DEFAULT: Signal = Signal::SIGTERM;

/// Configure the target, `limit`, `setsid`, `pipe_stdin`, the code was borrowed from the [`Angora`](https://github.com/AngoraFuzzer/Angora) fuzzer
pub trait ConfigTarget {
    /// Sets the sid
    fn setsid(&mut self) -> &mut Self;
    /// Sets a mem limit
    fn setlimit(&mut self, memlimit: u64) -> &mut Self;
    /// enables core dumps (rlimit = infinity)
    fn set_coredump(&mut self, enable: bool) -> &mut Self;
    /// Sets the stdin
    fn setstdin(&mut self, fd: RawFd, use_stdin: bool) -> &mut Self;
    /// Sets the AFL forkserver pipes
    fn setpipe(
        &mut self,
        st_read: RawFd,
        st_write: RawFd,
        ctl_read: RawFd,
        ctl_write: RawFd,
    ) -> &mut Self;
}

impl ConfigTarget for Command {
    fn setsid(&mut self) -> &mut Self {
        let func = move || {
            unsafe {
                libc::setsid();
            };
            Ok(())
        };
        unsafe { self.pre_exec(func) }
    }

    fn setpipe(
        &mut self,
        st_read: RawFd,
        st_write: RawFd,
        ctl_read: RawFd,
        ctl_write: RawFd,
    ) -> &mut Self {
        let func = move || {
            match dup2(ctl_read, FORKSRV_FD) {
                Ok(()) => (),
                Err(_) => {
                    return Err(io::Error::last_os_error());
                }
            }

            match dup2(st_write, FORKSRV_FD + 1) {
                Ok(()) => (),
                Err(_) => {
                    return Err(io::Error::last_os_error());
                }
            }
            unsafe {
                libc::close(st_read);
                libc::close(st_write);
                libc::close(ctl_read);
                libc::close(ctl_write);
            }
            Ok(())
        };
        unsafe { self.pre_exec(func) }
    }

    fn setstdin(&mut self, fd: RawFd, use_stdin: bool) -> &mut Self {
        if use_stdin {
            let func = move || {
                match dup2(fd, libc::STDIN_FILENO) {
                    Ok(()) => (),
                    Err(_) => {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            };
            unsafe { self.pre_exec(func) }
        } else {
            self
        }
    }

    #[expect(trivial_numeric_casts)]
    fn setlimit(&mut self, memlimit: u64) -> &mut Self {
        if memlimit == 0 {
            return self;
        }
        // # Safety
        // This method does not do shady pointer foo.
        // It merely call libc functions.
        let func = move || {
            let memlimit: libc::rlim_t = (memlimit as libc::rlim_t) << 20;
            let r = libc::rlimit {
                rlim_cur: memlimit,
                rlim_max: memlimit,
            };
            #[cfg(target_os = "openbsd")]
            let ret = unsafe { libc::setrlimit(libc::RLIMIT_RSS, &r) };
            #[cfg(not(target_os = "openbsd"))]
            let ret = unsafe { libc::setrlimit(libc::RLIMIT_AS, &r) };
            if ret < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        };
        // # Safety
        // This calls our non-shady function from above.
        unsafe { self.pre_exec(func) }
    }

    fn set_coredump(&mut self, enable: bool) -> &mut Self {
        let func = move || {
            let r0 = libc::rlimit {
                rlim_cur: if enable { RLIM_INFINITY } else { 0 },
                rlim_max: if enable { RLIM_INFINITY } else { 0 },
            };
            let ret = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &r0) };
            if ret < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        };
        // # Safety
        // This calls our non-shady function from above.
        unsafe { self.pre_exec(func) }
    }
}

/// The [`Forkserver`] is communication channel with a child process that forks on request of the fuzzer.
/// The communication happens via pipe.
#[derive(Debug)]
pub struct Forkserver {
    /// The "actual" forkserver we spawned in the target
    fsrv_handle: Child,
    /// Status pipe
    st_pipe: Pipe,
    /// Control pipe
    ctl_pipe: Pipe,
    /// Pid of the current forked child (child of the forkserver) during execution
    child_pid: Option<Pid>,
    /// The last status reported to us by the in-target forkserver
    status: i32,
    /// If the last run timed out (in in-target i32)
    last_run_timed_out: i32,
    /// The signal this [`Forkserver`] will use to kill (defaults to [`self.kill_signal`])
    kill_signal: Signal,
}

impl Drop for Forkserver {
    fn drop(&mut self) {
        // Modelled after <https://github.com/AFLplusplus/AFLplusplus/blob/dee76993812fa9b5d8c1b75126129887a10befae/src/afl-forkserver.c#L1429>
        log::debug!("Dropping forkserver",);

        if let Some(pid) = self.child_pid {
            log::debug!("Sending {} to child {pid}", self.kill_signal);
            if let Err(err) = kill(pid, self.kill_signal) {
                log::warn!(
                    "Failed to deliver kill signal to child process {}: {err} ({})",
                    pid,
                    io::Error::last_os_error()
                );
            }
        }

        let forkserver_pid = Pid::from_raw(self.fsrv_handle.id().try_into().unwrap());
        if let Err(err) = kill(forkserver_pid, self.kill_signal) {
            log::warn!(
                "Failed to deliver {} signal to forkserver {}: {err} ({})",
                self.kill_signal,
                forkserver_pid,
                io::Error::last_os_error()
            );
            let _ = kill(forkserver_pid, Signal::SIGKILL);
        } else if let Err(err) = waitpid(forkserver_pid, None) {
            log::warn!(
                "Waitpid on forkserver {} failed: {err} ({})",
                forkserver_pid,
                io::Error::last_os_error()
            );
            let _ = kill(forkserver_pid, Signal::SIGKILL);
        }
    }
}

const fn fs_opt_get_mapsize(x: i32) -> i32 {
    ((x & 0x00fffffe) >> 1) + 1
}

#[expect(clippy::fn_params_excessive_bools)]
impl Forkserver {
    /// Create a new [`Forkserver`] that will kill child processes
    /// with the given `kill_signal`.
    /// Using `Forkserver::new(..)` will default to [`Signal::SIGTERM`].
    #[expect(clippy::too_many_arguments)]
    fn new(
        target: OsString,
        args: Vec<OsString>,
        envs: Vec<(OsString, OsString)>,
        input_filefd: RawFd,
        use_stdin: bool,
        memlimit: u64,
        is_persistent: bool,
        is_deferred_frksrv: bool,
        coverage_map_size: Option<usize>,
        debug_output: bool,
        kill_signal: Signal,
    ) -> Result<Self, Error> {
        let Some(coverage_map_size) = coverage_map_size else {
            return Err(Error::unknown(
                "Coverage map size unknown. Use coverage_map_size() to tell the forkserver about the map size.",
            ));
        };

        if env::var("AFL_MAP_SIZE").is_err() {
            log::warn!("AFL_MAP_SIZE not set. If it is unset, the forkserver may fail to start up");
        }

        if env::var("__AFL_SHM_ID").is_err() {
            return Err(Error::unknown("__AFL_SHM_ID not set. It is necessary to set this env, otherwise the forkserver cannot communicate with the fuzzer".to_string()));
        }

        let afl_debug = if let Ok(afl_debug) = env::var("AFL_DEBUG") {
            if afl_debug != "1" && afl_debug != "0" {
                return Err(Error::illegal_argument("AFL_DEBUG must be either 1 or 0"));
            }
            afl_debug == "1"
        } else {
            false
        };

        let mut st_pipe = Pipe::new().unwrap();
        let mut ctl_pipe = Pipe::new().unwrap();

        let (stdout, stderr) = if debug_output {
            (Stdio::inherit(), Stdio::inherit())
        } else {
            (Stdio::null(), Stdio::null())
        };

        let mut command = Command::new(target);
        // Setup args, stdio
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr);

        command.env("AFL_MAP_SIZE", format!("{coverage_map_size}"));

        // Persistent, deferred forkserver
        if is_persistent {
            command.env("__AFL_PERSISTENT", "1");
        }

        if is_deferred_frksrv {
            command.env("__AFL_DEFER_FORKSRV", "1");
        }

        let fsrv_handle = match command
            .env("LD_BIND_NOW", "1")
            .envs(envs)
            .setlimit(memlimit)
            .set_coredump(afl_debug)
            .setsid()
            .setstdin(input_filefd, use_stdin)
            .setpipe(
                st_pipe.read_end().unwrap(),
                st_pipe.write_end().unwrap(),
                ctl_pipe.read_end().unwrap(),
                ctl_pipe.write_end().unwrap(),
            )
            .spawn()
        {
            Ok(fsrv_handle) => fsrv_handle,
            Err(err) => {
                return Err(Error::illegal_state(format!(
                    "Could not spawn the forkserver: {err:#?}"
                )));
            }
        };

        // Ctl_pipe.read_end and st_pipe.write_end are unnecessary for the parent, so we'll close them
        ctl_pipe.close_read_end();
        st_pipe.close_write_end();

        Ok(Self {
            fsrv_handle,
            st_pipe,
            ctl_pipe,
            child_pid: None,
            status: 0,
            last_run_timed_out: 0,
            kill_signal,
        })
    }

    /// If the last run timed out (as in-target i32)
    #[must_use]
    pub fn last_run_timed_out_raw(&self) -> i32 {
        self.last_run_timed_out
    }

    /// If the last run timed out
    #[must_use]
    pub fn last_run_timed_out(&self) -> bool {
        self.last_run_timed_out_raw() != 0
    }

    /// Sets if the last run timed out (as in-target i32)
    #[inline]
    pub fn set_last_run_timed_out_raw(&mut self, last_run_timed_out: i32) {
        self.last_run_timed_out = last_run_timed_out;
    }

    /// Sets if the last run timed out
    #[inline]
    pub fn set_last_run_timed_out(&mut self, last_run_timed_out: bool) {
        self.last_run_timed_out = i32::from(last_run_timed_out);
    }

    /// The status
    #[must_use]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// Sets the status
    pub fn set_status(&mut self, status: i32) {
        self.status = status;
    }

    /// The child pid
    #[must_use]
    pub fn child_pid(&self) -> Pid {
        self.child_pid.unwrap()
    }

    /// Set the child pid
    pub fn set_child_pid(&mut self, child_pid: Pid) {
        self.child_pid = Some(child_pid);
    }

    /// Remove the child pid.
    pub fn reset_child_pid(&mut self) {
        self.child_pid = None;
    }

    /// Read from the st pipe
    pub fn read_st(&mut self) -> Result<i32, Error> {
        let mut buf: [u8; 4] = [0_u8; 4];
        let rlen = self.st_pipe.read(&mut buf)?;
        if rlen == size_of::<i32>() {
            Ok(i32::from_ne_bytes(buf))
        } else {
            // NOTE: The underlying API does not guarantee that the read will return
            //       exactly four bytes, but the chance of this happening is very low.
            //       This is a sacrifice of correctness for performance.
            Err(Error::illegal_state(format!(
                "Could not read from st pipe. Expected {} bytes, got {rlen} bytes",
                size_of::<i32>()
            )))
        }
    }

    /// Read bytes of any length from the st pipe
    pub fn read_st_of_len(&mut self, size: usize) -> Result<Vec<u8>, Error> {
        let mut buf = Vec::with_capacity(size);
        // SAFETY: `buf` will not be returned with `Ok` unless it is filled with `size` bytes.
        //         So it is ok to set the length to `size` such that the length of `&mut buf` is `size`
        //         and the `read_exact` call will try to read `size` bytes.
        #[allow(
            clippy::uninit_vec,
            reason = "The vec will be filled right after setting the length."
        )] // expect for some reason does not work
        unsafe {
            buf.set_len(size);
        }
        self.st_pipe.read_exact(&mut buf)?;
        Ok(buf)
    }

    /// Write to the ctl pipe
    pub fn write_ctl(&mut self, val: i32) -> Result<(), Error> {
        let slen = self.ctl_pipe.write(&val.to_ne_bytes())?;
        if slen == size_of::<i32>() {
            Ok(())
        } else {
            // NOTE: The underlying API does not guarantee that exactly four bytes
            //       are written, but the chance of this happening is very low.
            //       This is a sacrifice of correctness for performance.
            Err(Error::illegal_state(format!(
                "Could not write to ctl pipe. Expected {} bytes, wrote {slen} bytes",
                size_of::<i32>()
            )))
        }
    }

    /// Read a message from the child process.
    pub fn read_st_timed(&mut self, timeout: &TimeSpec) -> Result<Option<i32>, Error> {
        let mut buf: [u8; 4] = [0_u8; 4];
        let Some(st_read) = self.st_pipe.read_end() else {
            return Err(Error::os_error(
                io::Error::new(ErrorKind::BrokenPipe, "Read pipe end was already closed"),
                "read_st_timed failed",
            ));
        };

        // # Safety
        // The FDs are valid as this point in time.
        let st_read = unsafe { BorrowedFd::borrow_raw(st_read) };

        let mut readfds = FdSet::new();
        readfds.insert(st_read);
        // We'll pass a copied timeout to keep the original timeout intact, because select updates timeout to indicate how much time was left. See select(2)
        let sret = match pselect(
            Some(readfds.highest().unwrap().as_raw_fd() + 1),
            &mut readfds,
            None,
            None,
            Some(timeout),
            Some(&SigSet::empty()),
        ) {
            Ok(sret) => sret,
            Err(e) => return Err(Error::os_error(e.into(), e.desc()))
        };
        if sret > 0 {
            if self.st_pipe.read_exact(&mut buf).is_ok() {
                let val: i32 = i32::from_ne_bytes(buf);
                Ok(Some(val))
            } else {
                Err(Error::unknown(
                    "Unable to communicate with fork server (OOM?)".to_string(),
                ))
            }
        } else {
            Ok(None)
        }
    }
}

/// This [`Executor`] can run binaries compiled for AFL/AFL++ that make use of a forkserver.
///
/// Shared memory feature is also available, but you have to set things up in your code.
/// Please refer to AFL++'s docs. <https://github.com/AFLplusplus/AFLplusplus/blob/stable/instrumentation/README.persistent_mode.md>
pub struct AflnetExecutor<I, OT, S, SHM> {
    /// Checks for false negatives via missed responses. Equivalent to -F in AFLNet.
    false_negative_reduction: bool,
    /// The local port to connect from. Equivalent to -l in AFLNet.
    local_port: Option<u16>,
    /// Maximum timeout for polling for responses. Equivalent to -W in AFLNet.
    poll_timeout: Duration,
    /// The waiting time for server initialization. Equivalent to -D in AFLNet.
    server_wait: Duration,
    /// Receive/send socket timeout for each response. Equivalent to -w in AFLNet.
    sndrcv_timeout: Duration,
    /// The remote socket address to connect to. Equivalent to -N in AFLNet.
    target_addr: SocketAddrV4,
    /// Sends an explicit SIGTERM to the child process. Equivalent to -K in AFLNet.
    terminate_child: bool,
    /// The transport protocol to send packets over. Equivalent to -N in AFLNet.
    transport_protocol: Protocol,
    /// A script to clean up the context prior to beginning fuzzing. Equivalent to -c in AFLNet.
    cleanup_script: Option<OsString>,
    target: OsString,
    args: Vec<OsString>,
    input_file: InputFile,
    uses_shmem_testcase: bool,
    forkserver: Forkserver,
    observers: OT,
    map: Option<SHM>,
    phantom: PhantomData<(I, S)>,
    map_size: Option<usize>,
    timeout: TimeSpec,
    crash_exitcode: Option<i8>,

    post_close_timeout: Duration,
    kill_child_signal: Signal,
}

impl<I, OT, S, SHM> Debug for AflnetExecutor<I, OT, S, SHM>
where
    OT: Debug,
    SHM: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ForkserverExecutor")
            .field("target", &self.target)
            .field("args", &self.args)
            .field("input_file", &self.input_file)
            .field("uses_shmem_testcase", &self.uses_shmem_testcase)
            .field("forkserver", &self.forkserver)
            .field("observers", &self.observers)
            .field("map", &self.map)
            .finish_non_exhaustive()
    }
}

impl AflnetExecutor<(), (), (), UnixShMem> {
    /// Builder for `ForkserverExecutor`
    #[must_use]
    pub fn builder(target_addr: SocketAddrV4, transport: Protocol)
    -> AflnetExecutorBuilder<'static, UnixShMemProvider>
    {
        AflnetExecutorBuilder::new(target_addr, transport)
    }
}

impl<OT, PKT, S, SHM> AflnetExecutor<Packets<PKT>, OT, S, SHM>
where
    OT: ObserversTuple<Packets<PKT>, S>,
    PKT: Packet,
    S: HasMaxSize + HasRand,
    SHM: ShMem,
{
    /// The `target` binary that's going to run.
    pub fn target(&self) -> &OsString {
        &self.target
    }

    /// The `args` used for the binary.
    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    /// Get a reference to the [`Forkserver`] instance.
    pub fn forkserver(&self) -> &Forkserver {
        &self.forkserver
    }

    /// Get a mutable reference to the [`Forkserver`] instance.
    pub fn forkserver_mut(&mut self) -> &mut Forkserver {
        &mut self.forkserver
    }

    /// The [`InputFile`] used by this [`Executor`].
    pub fn input_file(&self) -> &InputFile {
        &self.input_file
    }

    /// The coverage map size if specified by the target
    pub fn coverage_map_size(&self) -> Option<usize> {
        self.map_size
    }

    /// Execute input and increase the execution counter.
    #[inline]
    fn execute_input(&mut self, state: &mut S, input: &Packets<PKT>) -> Result<ExitKind, Error>
    where
        S: HasExecutions,
    {
        *state.executions_mut() += 1;

        self.execute_input_uncounted(input)
    }

    /// Execute input, but side-step the execution counter.
    #[inline]
    fn execute_input_uncounted(&mut self, input: &Packets<PKT>) -> Result<ExitKind, Error> {
        let mut exit_kind = ExitKind::Ok;

        let timeout = Duration::from_micros(self.timeout.num_microseconds() as u64);
        let start = current_time();

        let last_run_timed_out = self.forkserver.last_run_timed_out_raw();

        if self.uses_shmem_testcase {
            debug_assert!(
                self.map.is_some(),
                "The uses_shmem_testcase() bool can only exist when a map is set"
            );
            // # Safety
            // Struct can never be created when uses_shmem_testcase is true and map is none.
            let map = unsafe { self.map.as_mut().unwrap_unchecked() };
            let input_size = 0u32;
            let input_size_in_bytes = input_size.to_ne_bytes();
            log::trace!("copying input size of 0 bytes to shared memory header");
            map.as_slice_mut()[..SHMEM_FUZZ_HDR_SIZE]
                .copy_from_slice(&input_size_in_bytes[..SHMEM_FUZZ_HDR_SIZE]);
        }

        self.forkserver.set_last_run_timed_out(false);


        if let Err(err) = self.forkserver.write_ctl(last_run_timed_out) {
            log::error!("Unable to requrest new process from fork server (OOM?): {:?}", err);
            return Err(Error::unknown(format!(
                "Unable to request new process from fork server (OOM?): {err:?}"
            )));
        }

        let pid = self.forkserver.read_st().map_err(|err| {
            log::error!("Unable to requrest new process from fork server (OOM?): {:?}", err);
            Error::unknown(format!(
                "Unable to request new process from fork server (OOM?): {err:?}"
            ))
        })?;

        if pid <= 0 {
            log::error!("Fork server is misbehaving (OOM?)");
            return Err(Error::unknown(
                "Fork server is misbehaving (OOM?)".to_string(),
            ));
        }

        log::debug!("setting child pid to {}", pid);
        self.forkserver.set_child_pid(Pid::from_raw(pid));

        log::trace!("Calling send_over_network()...");
        let _ = self.send_over_network(input, Pid::from_raw(pid));
        log::trace!("send_over_network() returned.");

        let rem_timeout = timeout.saturating_sub(current_time() - start);

        log::trace!("calling read_st_timed() on fork server...");
        if rem_timeout > Duration::ZERO {
            if let Some(status) = self.forkserver.read_st_timed(&rem_timeout.into())? {
                log::debug!("read_st_timed() returned status {status}");
                self.forkserver.set_status(status);
                let exitcode_is_crash = if let Some(crash_exitcode) = self.crash_exitcode {
                    log::debug!("exit code was {crash_exitcode}");
                    (libc::WEXITSTATUS(self.forkserver().status()) as i8) == crash_exitcode
                } else {
                    false
                };

                if exitcode_is_crash {
                    log::debug!("process returned crash exit code");
                }

                let unexpected_signal = libc::WIFSIGNALED(self.forkserver().status()) && (libc::WTERMSIG(self.forkserver.status()) != libc::SIGTERM || !self.terminate_child);
                if unexpected_signal {
                    log::debug!("process returned unexpected signal {}", libc::WTERMSIG(self.forkserver.status()));
                }

                if unexpected_signal || exitcode_is_crash {
                    exit_kind = ExitKind::Crash;
                }

                if !libc::WIFSTOPPED(self.forkserver().status()) {
                    log::debug!("WIFSTOPPED() was false");
                    self.forkserver.reset_child_pid();
                }

                return Ok(exit_kind)
            }
        }

        log::debug!("read_st_timed failed--test process timed out");
        self.forkserver.set_last_run_timed_out(true);

        // We need to kill the child in case he has timed out, or we can't get the correct pid in the next call to self.executor.forkserver_mut().read_st()?
        log::debug!("killing test process pid {} with signal {}", self.forkserver.child_pid(), self.forkserver.kill_signal);
        let _ = kill(self.forkserver().child_pid(), Signal::SIGKILL);
        if let Err(err) = self.forkserver.read_st() {
            log::error!("Could not kill timed-out child: {err:?}");
            return Err(Error::unknown(format!(
                "Could not kill timed-out child: {err:?}"
            )));
        }
        exit_kind = ExitKind::Timeout;

        if !libc::WIFSTOPPED(self.forkserver().status()) {
            log::debug!("WIFSTOPPED() was false");
            self.forkserver.reset_child_pid();
        }

        Ok(exit_kind)
    }

    /// This is nearly identical to the `send_over_network()` function of AFLNet
    fn send_over_network(&self, input: &Packets<PKT>, pid: Pid) -> Result<(), ()>
    where
        PKT: Packet,
    {
        // 1. Run cleanup script if applicable
        if let Some(cleanup_script) = self.cleanup_script.as_ref() {
            log::debug!("running cleanup script {:?}...", cleanup_script.as_os_str());
            Command::new(cleanup_script)
                .spawn()
                .unwrap()
                .wait()
                .unwrap();
        }
        
        // 2. Wait a bit for server initialization
        thread::sleep(self.server_wait);

        let ty = match self.transport_protocol {
            Protocol::SCTP | Protocol::TCP => Type::STREAM,
            Protocol::UDP => Type::DGRAM,
            _ => panic!("unsupported transport protocol {:?}", self.transport_protocol),
        };

        // 3. Create a TCP/UDP socket and connect to the endpoint
        let s = Socket::new(Domain::IPV4, ty, Some(self.transport_protocol)).unwrap();    

        s.set_write_timeout(Some(self.sndrcv_timeout)).unwrap();
        log::trace!("created {ty:?} socket with timeout {:?}", self.sndrcv_timeout);

        if let Some(port) = self.local_port {
            log::trace!("bound to local port {port}");
            s.bind(&SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), port).into()).unwrap();
        }

        for n in 0..=1000 {
            if s.connect(&self.target_addr.into()).is_ok() {
                break
            }

            log::warn!("connect() failed--retrying again after 1ms");
            
            thread::sleep(Duration::from_micros(1000));
            if n == 1000 {
                return Err(())
            }
        }

        // let mut msgs_sent = 0;
        let mut likely_buggy = false;

        // 4. Send/receive packets
        'handle_responses: {
            log::trace!("attempting to read any initial outstanding bytes from the server");
            if net_recv(&s, self.sndrcv_timeout, self.poll_timeout).is_none() {
                log::warn!("initial server read() failed");
                break 'handle_responses
            }

            for (idx, pkt) in input.iter().enumerate() {
                log::trace!("sending packet {} of {}", idx + 1, input.iter().count());
                let pkt_bytes = pkt.to_bytes();
                let sent = net_send(&s, self.sndrcv_timeout, pkt_bytes.as_slice());
                // msgs_sent += 1;

                if sent != pkt_bytes.len() as isize {
                    log::debug!("failed to send all bytes--breaking out of send loop");
                    break 'handle_responses
                }

                let Some(recvd) = net_recv(&s, self.sndrcv_timeout, self.poll_timeout) else {
                    log::debug!("failed to receive response for sent packet--breaking out of send loop");
                    break 'handle_responses
                };

                likely_buggy = recvd.len() == 0;
                if likely_buggy {
                    log::debug!("received 0 bytes (likely_buggy flag set)");
                } else {
                    log::trace!("received {} bytes (likely_buggy flag unset)", recvd.len());
                }
            }
        }

        net_recv(&s, self.sndrcv_timeout, self.poll_timeout);

        // 5. Wait a bit letting the server to complete its remaining task(s)

        // AFLNet Sets session_virgin_bits to 255 and then checks has_new_bits() here with no delay.
        // While we're not able to do that because of the constraints of LibAFL, the check is mostly
        // useless anyways--there's never any synchronization between AFLNet and the target process,
        // so the memset followed by the has_new_bits() check introduces a cache race. If the memset
        // gets flushed to L1 AND the fuzzed process then flushes writes to the L1 cache AND AFLNet
        // reads in those bytes prior to has_new_bits() completing, then the check will actually be
        // helpful. The three L1 cache flushes may take longer than the memset/has_new_bits() calls,
        // and even if not the process would have to be very lucky for the processor to happen to
        // flush the L1 cache at just the right time and in just the right order. So we consider
        // this omission to be minimal.

        drop(s);

        if self.post_close_timeout != Duration::ZERO {
            thread::sleep(self.post_close_timeout);
        }

        if self.false_negative_reduction && likely_buggy {
            log::debug!("fpr reduction enabled and likely_buggy observed--breaking early");
            return Ok(())
        }

        if self.terminate_child {
            log::trace!("terminating child with SIGTERM");
            let _ = kill(pid, self.kill_child_signal);

            // 6. Give the server a bit more time to gracefully terminate
            let mut ctr = 0;
            loop {
                if let Err(Errno::ESRCH) = kill(pid, None) {
                    break
                }

                thread::sleep(Duration::from_micros(100));
                ctr += 1;
                if (ctr % 1000) == 0 {
                    log::warn!("kill() called {ctr} times on child");

                    // Every 100ms, re-send a kill signal
                    let _ = kill(pid, self.kill_child_signal);
                }

                if ctr % 2_000 == 0 {
                    // Signals have accomplished nothing for 200ms--leave it to the forkserver
                    log::error!("early kill() never succeeded for child");
                    break
                }
            }
        }

        return Ok(())
    }
}

/// The builder for `ForkserverExecutor`
#[derive(Debug)]
#[expect(clippy::struct_excessive_bools)]
pub struct AflnetExecutorBuilder<'a, SP> {
    /// Checks for false negatives via missed responses. Equivalent to -F in AFLNet.
    false_negative_reduction: bool,
    /// The local port to connect from. Equivalent to -l in AFLNet.
    local_port: Option<u16>,
    /// Maximum timeout for polling for responses. Equivalent to -W in AFLNet.
    poll_timeout: Duration,
    /// The waiting time for server initialization. Equivalent to -D in AFLNet.
    server_wait: Duration,
    /// Receive/send socket timeout for each response. Equivalent to -w in AFLNet.
    sndrcv_timeout: Duration,
    /// The remote socket address to connect to. Equivalent to -N in AFLNet.
    target_addr: SocketAddrV4,
    /// Sends an explicit SIGTERM to the child process. Equivalent to -K in AFLNet.
    terminate_child: bool,
    /// The transport protocol to send packets over. Equivalent to -N in AFLNet.
    transport_protocol: Protocol,
    /// A script to clean up the context prior to beginning fuzzing. Equivalent to -c in AFLNet.
    cleanup_script: Option<OsString>,
    program: Option<OsString>,
    arguments: Vec<OsString>,
    envs: Vec<(OsString, OsString)>,
    debug_child: bool,
    use_stdin: bool,
    uses_shmem_testcase: bool,
    is_persistent: bool,
    is_deferred_frksrv: bool,
    autotokens: Option<&'a mut Tokens>,
    input_filename: Option<OsString>,
    shmem_provider: Option<&'a mut SP>,
    max_input_size: usize,
    min_input_size: usize,
    map_size: Option<usize>,
    kill_signal: Option<Signal>,
    timeout: Option<Duration>,
    crash_exitcode: Option<i8>,

    post_close_timeout: Duration,
    kill_child_signal: Signal,
}

impl<'a, SHM, SP> AflnetExecutorBuilder<'a, SP>
where
    SHM: ShMem,
    SP: ShMemProvider<ShMem = SHM>,
{
    /// Builds `ForkserverExecutor`.
    /// This Forkserver will attempt to provide inputs over shared mem when `shmem_provider` is given.
    /// Else this forkserver will pass the input to the target via `stdin`
    /// in case no input file is specified.
    /// If `debug_child` is set, the child will print to `stdout`/`stderr`.
    #[expect(clippy::pedantic)]
    pub fn build<OT, PKT, S>(
        mut self,
        observers: OT,
    ) -> Result<AflnetExecutor<Packets<PKT>, OT, S, SHM>, Error>
    where
        OT: ObserversTuple<Packets<PKT>, S>,
        PKT: Packet,
        S: HasMaxSize + HasRand,
    {
        log::trace!("Calling build_helper()...");
        let (forkserver, input_file, map) = self.build_helper()?;

        let target = self.program.take().unwrap();
        log::info!(
            "ForkserverExecutor: program: {:?}, arguments: {:?}, use_stdin: {:?}",
            target,
            self.arguments.clone(),
            self.use_stdin
        );

        if self.uses_shmem_testcase && map.is_none() {
            return Err(Error::illegal_state(
                "Map must always be set for `uses_shmem_testcase`",
            ));
        }

        let timeout: TimeSpec = match self.timeout {
            Some(t) => t.into(),
            None => Duration::from_millis(5000).into(),
        };
        if self.min_input_size > self.max_input_size {
            return Err(Error::illegal_argument(
                format!(
                    "Minimum input size ({}) must not exceed maximum input size ({})",
                    self.min_input_size, self.max_input_size
                )
                .as_str(),
            ));
        }

        Ok(AflnetExecutor {
            false_negative_reduction: self.false_negative_reduction,
            local_port: self.local_port,
            poll_timeout: self.poll_timeout,
            server_wait: self.server_wait,
            sndrcv_timeout: self.sndrcv_timeout,
            target_addr: self.target_addr,
            terminate_child: self.terminate_child,
            transport_protocol: self.transport_protocol,
            cleanup_script: self.cleanup_script,
            target,
            args: self.arguments.clone(),
            input_file,
            uses_shmem_testcase: self.uses_shmem_testcase,
            forkserver,
            observers,
            map,
            phantom: PhantomData,
            map_size: self.map_size,
            timeout,
            crash_exitcode: self.crash_exitcode,
            post_close_timeout: self.post_close_timeout,
            kill_child_signal: self.kill_child_signal,
        })
    }

    /// Builds `ForkserverExecutor` downsizing the coverage map to fit exaclty the AFL++ map size.
    #[expect(clippy::pedantic, clippy::type_complexity)]
    pub fn build_dynamic_map<A, MO, OT, I, S>(
        mut self,
        mut map_observer: A,
        other_observers: OT,
    ) -> Result<AflnetExecutor<I, (A, OT), S, SHM>, Error>
    where
        A: Observer<I, S> + AsMut<MO>,
        I: Input + HasTargetBytes,
        MO: MapObserver + Truncate, // TODO maybe enforce Entry = u8 for the cov map
        OT: ObserversTuple<I, S> + Prepend<MO>,
    {
        let (forkserver, input_file, map) = self.build_helper()?;

        let target = self.program.take().unwrap();
        log::info!(
            "ForkserverExecutor: program: {:?}, arguments: {:?}, use_stdin: {:?}, map_size: {:?}",
            target,
            self.arguments.clone(),
            self.use_stdin,
            self.map_size
        );

        if let Some(dynamic_map_size) = self.map_size {
            map_observer.as_mut().truncate(dynamic_map_size);
        }

        let observers = (map_observer, other_observers);

        if self.uses_shmem_testcase && map.is_none() {
            return Err(Error::illegal_state(
                "Map must always be set for `uses_shmem_testcase`",
            ));
        }

        let timeout: TimeSpec = match self.timeout {
            Some(t) => t.into(),
            None => Duration::from_millis(5000).into(),
        };

        Ok(AflnetExecutor {
            false_negative_reduction: self.false_negative_reduction,
            local_port: self.local_port,
            poll_timeout: self.poll_timeout,
            server_wait: self.server_wait,
            sndrcv_timeout: self.sndrcv_timeout,
            target_addr: self.target_addr,
            terminate_child: self.terminate_child,
            transport_protocol: self.transport_protocol,
            cleanup_script: self.cleanup_script,
            target,
            args: self.arguments.clone(),
            input_file,
            uses_shmem_testcase: self.uses_shmem_testcase,
            forkserver,
            observers,
            map,
            phantom: PhantomData,
            map_size: self.map_size,
            timeout,
            crash_exitcode: self.crash_exitcode,
            post_close_timeout: self.post_close_timeout,
            kill_child_signal: self.kill_child_signal,
        })
    }

    #[expect(clippy::pedantic)]
    fn build_helper(&mut self) -> Result<(Forkserver, InputFile, Option<SHM>), Error> {
        log::trace!("entered build_helper()...");
        let input_filename = match &self.input_filename {
            Some(name) => name.clone(),
            None => {
                self.use_stdin = true;
                OsString::from(get_unique_std_input_file())
            }
        };

        log::debug!("creating or opening input file {:?}", &input_filename);
        let input_file = InputFile::create(input_filename)?;

        let map = match &mut self.shmem_provider {
            None => {
                log::warn!("No shared memory provider assigned to AflnetExecutorBuilder");
                None
            },
            Some(provider) => {
                // setup shared memory
                log::trace!("setting up new shared memory with provider (max_input_size={})", self.max_input_size);
                let mut shmem = provider.new_shmem(self.max_input_size + SHMEM_FUZZ_HDR_SIZE)?;
                // # Safety
                // This is likely single threaded here, we're likely fine if it's not.
                unsafe {
                    shmem.write_to_env("__AFL_SHM_FUZZ_ID")?;
                }

                let size_in_bytes = (self.max_input_size + SHMEM_FUZZ_HDR_SIZE).to_ne_bytes();
                shmem.as_slice_mut()[..4].clone_from_slice(&size_in_bytes[..4]);
                Some(shmem)
            }
        };

        let mut forkserver = match &self.program {
            Some(t) => Forkserver::new(
                t.clone(),
                self.arguments.clone(),
                self.envs.clone(),
                input_file.as_raw_fd(),
                self.use_stdin,
                0,
                self.is_persistent,
                self.is_deferred_frksrv,
                self.map_size,
                self.debug_child,
                self.kill_signal.unwrap_or(KILL_SIGNAL_DEFAULT),
            )?,
            None => {
                return Err(Error::illegal_argument(
                    "ForkserverExecutorBuilder::build: target file not found".to_string(),
                ));
            }
        };

        // Initial handshake, read 4-bytes hello message from the forkserver.
        let version_status = forkserver.read_st().map_err(|err| {
            Error::illegal_state(format!("{FAILED_TO_START_FORKSERVER_MSG}: {err:?}"))
        })?;

        if (version_status & FS_NEW_ERROR) == FS_NEW_ERROR {
            report_error_and_exit(version_status & 0x0000ffff)?;
        }

        if Self::is_old_forkserver(version_status) {
            log::info!("Old fork server model is used by the target, this still works though.");
            self.initialize_old_forkserver(version_status, map.as_ref(), &mut forkserver)?;
        } else {
            self.initialize_forkserver(version_status, map.as_ref(), &mut forkserver)?;
        }
        Ok((forkserver, input_file, map))
    }

    fn is_old_forkserver(version_status: i32) -> bool {
        !(0x41464c00..0x41464cff).contains(&version_status)
    }

    /// Intialize forkserver > v4.20c
    #[expect(clippy::cast_possible_wrap)]
    #[expect(clippy::cast_sign_loss)]
    fn initialize_forkserver(
        &mut self,
        status: i32,
        map: Option<&SHM>,
        forkserver: &mut Forkserver,
    ) -> Result<(), Error> {
        let keep = status;
        let version: u32 = status as u32 - 0x41464c00_u32;
        match version {
            0 => {
                return Err(Error::illegal_state(
                    "Fork server version is not assigned, this should not happen. Recompile target.",
                ));
            }
            FS_NEW_VERSION_MIN..=FS_NEW_VERSION_MAX => {
                // good, do nothing
            }
            _ => {
                return Err(Error::illegal_state(
                    "Fork server version is not supported. Recompile the target.",
                ));
            }
        }

        let xored_status = (status as u32 ^ 0xffffffff) as i32;

        if let Err(err) = forkserver.write_ctl(xored_status) {
            return Err(Error::illegal_state(format!(
                "Writing to forkserver failed: {err:?}"
            )));
        }

        log::info!("All right - new fork server model version {version} is up");

        let status = forkserver.read_st().map_err(|err| {
            Error::illegal_state(format!("Reading from forkserver failed: {err:?}"))
        })?;

        if status & FS_NEW_OPT_MAPSIZE == FS_NEW_OPT_MAPSIZE {
            let fsrv_map_size = forkserver.read_st().map_err(|err| {
                Error::illegal_state(format!("Failed to read map size from forkserver: {err:?}"))
            })?;
            self.set_map_size(fsrv_map_size)?;
        }

        if status & FS_NEW_OPT_SHDMEM_FUZZ != 0 {
            if map.is_some() {
                log::info!("Using SHARED MEMORY FUZZING feature.");
                self.uses_shmem_testcase = true;
            } else {
                return Err(Error::illegal_state(
                    "Target requested sharedmem fuzzing, but you didn't prepare shmem",
                ));
            }
        }

        if status & FS_NEW_OPT_AUTODTCT != 0 {
            // Here unlike shmem input fuzzing, we are forced to read things
            // hence no self.autotokens.is_some() to check if we proceed
            let autotokens_size = forkserver.read_st().map_err(|err| {
                Error::illegal_state(format!(
                    "Failed to read autotokens size from forkserver: {err:?}",
                ))
            })?;

            let tokens_size_max = 0xffffff;

            if !(2..=tokens_size_max).contains(&autotokens_size) {
                return Err(Error::illegal_state(format!(
                    "Autotokens size is incorrect, expected 2 to {tokens_size_max} (inclusive), but got {autotokens_size}. Make sure your afl-cc verison is up to date."
                )));
            }
            log::info!("Autotokens size {autotokens_size:x}");
            let buf = forkserver
                .read_st_of_len(autotokens_size as usize)
                .map_err(|err| {
                    Error::illegal_state(format!("Failed to load autotokens: {err:?}"))
                })?;
            if let Some(t) = &mut self.autotokens {
                t.parse_autodict(&buf, autotokens_size as usize);
            }
        }

        let aflx = forkserver.read_st().map_err(|err| {
            Error::illegal_state(format!("Reading from forkserver failed: {err:?}"))
        })?;

        if aflx != keep {
            return Err(Error::unknown(format!(
                "Error in forkserver communication ({aflx:?}=>{keep:?})",
            )));
        }
        Ok(())
    }

    /// Intialize old forkserver. < v4.20c
    #[expect(clippy::cast_sign_loss)]
    fn initialize_old_forkserver(
        &mut self,
        status: i32,
        map: Option<&SHM>,
        forkserver: &mut Forkserver,
    ) -> Result<(), Error> {
        if status & FS_OPT_ENABLED == FS_OPT_ENABLED && status & FS_OPT_MAPSIZE == FS_OPT_MAPSIZE {
            let fsrv_map_size = fs_opt_get_mapsize(status);
            self.set_map_size(fsrv_map_size)?;
        }

        // Only with SHMEM or AUTODTCT we can send send_status back or it breaks!
        // If forkserver is responding, we then check if there's any option enabled.
        // We'll send 4-bytes message back to the forkserver to tell which features to use
        // The forkserver is listening to our response if either shmem fuzzing is enabled or auto dict is enabled
        // <https://github.com/AFLplusplus/AFLplusplus/blob/147654f8715d237fe45c1657c87b2fe36c4db22a/instrumentation/afl-compiler-rt.o.c#L1026>
        if status & FS_OPT_ENABLED == FS_OPT_ENABLED
            && (status & FS_OPT_SHDMEM_FUZZ == FS_OPT_SHDMEM_FUZZ
                || status & FS_OPT_AUTODTCT == FS_OPT_AUTODTCT)
        {
            let mut send_status = FS_OPT_ENABLED;

            if (status & FS_OPT_SHDMEM_FUZZ == FS_OPT_SHDMEM_FUZZ) && map.is_some() {
                log::info!("Using SHARED MEMORY FUZZING feature.");
                send_status |= FS_OPT_SHDMEM_FUZZ;
                self.uses_shmem_testcase = true;
            }

            if (status & FS_OPT_AUTODTCT == FS_OPT_AUTODTCT) && self.autotokens.is_some() {
                log::info!("Using AUTODTCT feature");
                send_status |= FS_OPT_AUTODTCT;
            }

            if send_status != FS_OPT_ENABLED {
                // if send_status is not changed (Options are available but we didn't use any), then don't send the next write_ctl message.
                // This is important

                if let Err(err) = forkserver.write_ctl(send_status) {
                    return Err(Error::illegal_state(format!(
                        "Writing to forkserver failed: {err:?}"
                    )));
                }

                if (send_status & FS_OPT_AUTODTCT) == FS_OPT_AUTODTCT {
                    let dict_size = forkserver.read_st().map_err(|err| {
                        Error::illegal_state(format!("Reading from forkserver failed: {err:?}"))
                    })?;

                    if !(2..=0xffffff).contains(&dict_size) {
                        return Err(Error::illegal_state(
                            "Dictionary has an illegal size".to_string(),
                        ));
                    }

                    log::info!("Autodict size {dict_size:x}");

                    let buf = forkserver
                        .read_st_of_len(dict_size as usize)
                        .map_err(|err| {
                            Error::unknown(format!("Failed to load autodictionary: {err:?}"))
                        })?;
                    if let Some(t) = &mut self.autotokens {
                        t.parse_autodict(&buf, dict_size as usize);
                    }
                }
            }
        } else {
            log::warn!("Forkserver Options are not available.");
        }

        Ok(())
    }

    #[expect(clippy::cast_sign_loss)]
    fn set_map_size(&mut self, fsrv_map_size: i32) -> Result<usize, Error> {
        // When 0, we assume that map_size was filled by the user or const
        /* TODO autofill map size from the observer

        if fsrv_map_size > 0 {
            self.map_size = Some(fsrv_map_size as usize);
        }
        */
        let mut actual_map_size = fsrv_map_size;
        if actual_map_size % 64 != 0 {
            actual_map_size = ((actual_map_size + 63) >> 6) << 6;
        }

        // TODO set AFL_MAP_SIZE
        if let Some(max_size) = self.map_size {
            if actual_map_size as usize > max_size {
                return Err(Error::illegal_state(format!(
                    "The target map size is {actual_map_size} but the allocated map size is {max_size}. \
                    Increase the initial size of the forkserver map to at least that size using the forkserver builder's `coverage_map_size`."
                )));
            }
        } else {
            return Err(Error::illegal_state(format!(
                "The target map size is {actual_map_size} but we did not create a coverage map before launching the target! \
                Set an initial forkserver map to at least that size using the forkserver builder's `coverage_map_size`."
            )));
        }

        // we'll use this later when we truncate the observer
        self.map_size = Some(actual_map_size as usize);

        Ok(actual_map_size as usize)
    }

    /// Use autodict?
    #[must_use]
    pub fn autotokens(mut self, tokens: &'a mut Tokens) -> Self {
        self.autotokens = Some(tokens);
        self
    }

    #[must_use]
    /// set the timeout for the executor
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    #[must_use]
    /// Parse afl style command line
    ///
    /// Replaces `@@` with the path to the input file generated by the fuzzer. If `@@` is omitted,
    /// `stdin` is used to pass the test case instead.
    ///
    /// Interprets the first argument as the path to the program as long as it is not set yet.
    /// You have to omit the program path in case you have set it already. Otherwise
    /// it will be interpreted as a regular argument, leading to probably unintended results.
    pub fn parse_afl_cmdline<IT, O>(self, args: IT) -> Self
    where
        IT: IntoIterator<Item = O>,
        O: AsRef<OsStr>,
    {
        let mut moved = self;

        let mut use_arg_0_as_program = false;
        if moved.program.is_none() {
            use_arg_0_as_program = true;
        }

        for item in args {
            if use_arg_0_as_program {
                moved = moved.program(item);
                // After the program has been set, unset `use_arg_0_as_program` to treat all
                // subsequent arguments as regular arguments
                use_arg_0_as_program = false;
            } else if item.as_ref() == "@@" {
                match &moved.input_filename.clone() {
                    Some(name) => {
                        // If the input file name has been modified, use this one
                        moved = moved.arg_input_file(name);
                    }
                    _ => {
                        moved = moved.arg_input_file_std();
                    }
                }
            } else {
                moved = moved.arg(item);
            }
        }

        // If we have not set an input file, use stdin as it is AFLs default
        moved.use_stdin = moved.input_filename.is_none();
        moved
    }

    /// The harness
    #[must_use]
    pub fn program<O>(mut self, program: O) -> Self
    where
        O: AsRef<OsStr>,
    {
        self.program = Some(program.as_ref().to_owned());
        self
    }

    /// Adds an argument to the harness's commandline
    ///
    /// You may want to use `parse_afl_cmdline` if you're going to pass `@@`
    /// represents the input file generated by the fuzzer (similar to the `afl-fuzz` command line).
    #[must_use]
    pub fn arg<O>(mut self, arg: O) -> Self
    where
        O: AsRef<OsStr>,
    {
        self.arguments.push(arg.as_ref().to_owned());
        self
    }

    /// Adds arguments to the harness's commandline
    ///
    /// You may want to use `parse_afl_cmdline` if you're going to pass `@@`
    /// represents the input file generated by the fuzzer (similar to the `afl-fuzz` command line).
    #[must_use]
    pub fn args<IT, O>(mut self, args: IT) -> Self
    where
        IT: IntoIterator<Item = O>,
        O: AsRef<OsStr>,
    {
        let mut res = vec![];
        for arg in args {
            res.push(arg.as_ref().to_owned());
        }
        self.arguments.append(&mut res);
        self
    }

    /// Set the max input size
    #[must_use]
    pub fn max_input_size(mut self, size: usize) -> Self {
        self.max_input_size = size;
        self
    }

    /// Set the min input size
    #[must_use]
    pub fn min_input_size(mut self, size: usize) -> Self {
        self.min_input_size = size;
        self
    }

    /// Adds an environmental var to the harness's commandline
    #[must_use]
    pub fn env<K, V>(mut self, key: K, val: V) -> Self
    where
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        self.envs
            .push((key.as_ref().to_owned(), val.as_ref().to_owned()));
        self
    }

    /// Adds environmental vars to the harness's commandline
    #[must_use]
    pub fn envs<IT, K, V>(mut self, vars: IT) -> Self
    where
        IT: IntoIterator<Item = (K, V)>,
        K: AsRef<OsStr>,
        V: AsRef<OsStr>,
    {
        let mut res = vec![];
        for (ref key, ref val) in vars {
            res.push((key.as_ref().to_owned(), val.as_ref().to_owned()));
        }
        self.envs.append(&mut res);
        self
    }

    /// Place the input at this position and set the filename for the input.
    ///
    /// Note: If you use this, you should ensure that there is only one instance using this
    /// file at any given time.
    #[must_use]
    pub fn arg_input_file<P: AsRef<Path>>(self, path: P) -> Self {
        let mut moved = self.arg(path.as_ref());

        let path_as_string = path.as_ref().as_os_str().to_os_string();

        assert!(
            // It's only save to set the input_filename, if it does not overwrite an existing one.
            (moved.input_filename.is_none() || moved.input_filename.unwrap() == path_as_string),
            "Already specified an input file under a different name. This is not supported"
        );

        moved.input_filename = Some(path_as_string);
        moved
    }

    /// Place the input at this position and set the default filename for the input.
    #[must_use]
    /// The filename includes the PID of the fuzzer to ensure that no two fuzzers write to the same file
    pub fn arg_input_file_std(self) -> Self {
        self.arg_input_file(get_unique_std_input_file())
    }

    /// If `debug_child` is set, the child will print to `stdout`/`stderr`.
    #[must_use]
    pub fn debug_child(mut self, debug_child: bool) -> Self {
        self.debug_child = debug_child;
        self
    }

    /// Call this if you want to run it under persistent mode; default is false
    #[must_use]
    pub fn is_persistent(mut self, is_persistent: bool) -> Self {
        self.is_persistent = is_persistent;
        self
    }

    /// Treats an execution as a crash if the provided exitcode is returned
    #[must_use]
    pub fn crash_exitcode(mut self, exitcode: i8) -> Self {
        self.crash_exitcode = Some(exitcode);
        self
    }

    /// Call this if the harness uses deferred forkserver mode; default is false
    #[must_use]
    pub fn is_deferred_frksrv(mut self, is_deferred_frksrv: bool) -> Self {
        self.is_deferred_frksrv = is_deferred_frksrv;
        self
    }

    /// Call this to set a defauult const coverage map size
    #[must_use]
    pub fn coverage_map_size(mut self, size: usize) -> Self {
        self.map_size = Some(size);
        self
    }

    /// Call this to set a signal to be used to kill child processes after executions
    #[must_use]
    pub fn kill_signal(mut self, kill_signal: Signal) -> Self {
        self.kill_signal = Some(kill_signal);
        self
    }

    pub fn aflnet_false_negative_reduction(mut self, fnr: bool) -> Self {
        self.false_negative_reduction = fnr;
        self
    }

    pub fn aflnet_local_port(mut self, port: u16) -> Self {
        self.local_port = Some(port);
        self
    }

    pub fn aflnet_poll_timeout(mut self, timeout: Duration) -> Self {
        self.poll_timeout = timeout;
        self
    }

    pub fn aflnet_server_wait(mut self, wait: Duration) -> Self {
        self.server_wait = wait;
        self
    }

    pub fn aflnet_send_recv_timeout(mut self, timeout: Duration) -> Self {
        self.sndrcv_timeout = timeout;
        self
    }

    pub fn aflnet_terminate_child(mut self, terminate: bool, sig: Option<i32>) -> Self {
        self.terminate_child = terminate;
        if let Some(signal) = sig {
            self.kill_child_signal = Signal::try_from(signal).expect("invalid signal number");
        }
        self
    }

    pub fn aflnet_cleanup_script(mut self, cleanup_script: impl Into<OsString>) -> Self {
        self.cleanup_script = Some(cleanup_script.into());
        self
    }

    pub fn aflnet_post_close_timeout(mut self, timeout: Duration) -> Self {
        self.post_close_timeout = timeout;
        self
    }
}

impl<'a> AflnetExecutorBuilder<'a, UnixShMemProvider> {
    /// Creates a new `AFL`-style [`ForkserverExecutor`] with the given target, arguments and observers.
    /// This is the builder for `ForkserverExecutor`
    /// This Forkserver will attempt to provide inputs over shared mem when `shmem_provider` is given.
    /// Else this forkserver will pass the input to the target via `stdin`
    /// in case no input file is specified.
    /// If `debug_child` is set, the child will print to `stdout`/`stderr`.
    #[must_use]
    pub fn new(target_addr: SocketAddrV4, transport: Protocol)
    -> AflnetExecutorBuilder<'a, UnixShMemProvider> {
        AflnetExecutorBuilder {
            false_negative_reduction: false,
            local_port: None,
            poll_timeout: Duration::from_millis(1),
            server_wait: Duration::from_micros(10000),
            sndrcv_timeout: Duration::from_micros(1000),
            target_addr,
            terminate_child: false,
            transport_protocol: transport,
            cleanup_script: None,
            program: None,
            arguments: vec![],
            envs: vec![],
            debug_child: false,
            use_stdin: false,
            uses_shmem_testcase: false,
            is_persistent: false,
            is_deferred_frksrv: false,
            autotokens: None,
            input_filename: None,
            shmem_provider: None,
            map_size: None,
            max_input_size: MAX_INPUT_SIZE_DEFAULT,
            min_input_size: MIN_INPUT_SIZE_DEFAULT,
            kill_signal: None,
            timeout: None,
            crash_exitcode: None,
            post_close_timeout: Duration::ZERO,
            kill_child_signal: Signal::SIGTERM,
        }
    }
}

impl<'a> AflnetExecutorBuilder<'a, UnixShMemProvider> {
    /// Shmem provider for forkserver's shared memory testcase feature.
    pub fn shmem_provider<SP>(
        self,
        shmem_provider: &'a mut SP,
    ) -> AflnetExecutorBuilder<'a, SP> {
        AflnetExecutorBuilder {
            false_negative_reduction: self.false_negative_reduction,
            local_port: self.local_port,
            poll_timeout: self.poll_timeout,
            server_wait: self.server_wait,
            sndrcv_timeout: self.sndrcv_timeout,
            target_addr: self.target_addr,
            terminate_child: self.terminate_child,
            transport_protocol: self.transport_protocol,
            cleanup_script: self.cleanup_script,
            // Set the new provider
            shmem_provider: Some(shmem_provider),
            // Copy all other values from the old Builder
            program: self.program,
            arguments: self.arguments,
            envs: self.envs,
            debug_child: self.debug_child,
            use_stdin: self.use_stdin,
            uses_shmem_testcase: self.uses_shmem_testcase,
            is_persistent: self.is_persistent,
            is_deferred_frksrv: self.is_deferred_frksrv,
            autotokens: self.autotokens,
            input_filename: self.input_filename,
            map_size: self.map_size,
            max_input_size: self.max_input_size,
            min_input_size: self.min_input_size,
            kill_signal: self.kill_signal,
            timeout: self.timeout,
            crash_exitcode: self.crash_exitcode,
            post_close_timeout: Duration::ZERO,
            kill_child_signal: Signal::SIGTERM,
        }
    }
}

impl<EM, OT, PKT, S, SHM, Z> Executor<EM, Packets<PKT>, S, Z> for AflnetExecutor<Packets<PKT>, OT, S, SHM>
where
    OT: ObserversTuple<Packets<PKT>, S>,
    PKT: Packet,
    S: HasExecutions + HasMaxSize + HasRand,
    SHM: ShMem,
{
    #[inline]
    fn run_target(
        &mut self,
        _fuzzer: &mut Z,
        state: &mut S,
        _mgr: &mut EM,
        input: &Packets<PKT>,
    ) -> Result<ExitKind, Error> {
        self.execute_input(state, input)
    }
}

impl<I, OT, S, SHM> HasTimeout for AflnetExecutor<I, OT, S, SHM> {
    #[inline]
    fn timeout(&self) -> Duration {
        self.timeout.into()
    }

    #[inline]
    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = TimeSpec::from_duration(timeout);
    }
}

impl<I, OT, S, SHM> HasObservers for AflnetExecutor<I, OT, S, SHM>
where
    OT: ObserversTuple<I, S>,
{
    type Observers = OT;

    #[inline]
    fn observers(&self) -> RefIndexable<&Self::Observers, Self::Observers> {
        RefIndexable::from(&self.observers)
    }

    #[inline]
    fn observers_mut(&mut self) -> RefIndexable<&mut Self::Observers, Self::Observers> {
        RefIndexable::from(&mut self.observers)
    }
}

fn net_recv(s: &Socket, timeout: Duration, poll_wait_msecs: Duration) -> Option<Vec<u8>> {
    const BUF_SIZE: usize = 1000;

    let mut pfds = [PollFd::new(s.as_fd(), PollFlags::POLLIN)];
    let mut buf: Vec<u8> = Vec::with_capacity(BUF_SIZE);
    let mut buf_idx = 0;

    let rv = poll(&mut pfds, poll_wait_msecs.as_millis() as u16);

    s.set_read_timeout(Some(timeout)).unwrap();

    if let Ok(1..) = rv {
        if pfds[0].revents().filter(|p| p.contains(PollFlags::POLLIN)).is_some() {
            // SAFETY: buf is reserved with capacity BUF_SIZE, so this slice is guaranteed in bounds
            let slice = unsafe { slice::from_raw_parts_mut(buf.as_mut_ptr().cast(), BUF_SIZE) };
            let mut n = match s.recv(slice) {
                Ok(n) => n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => 0,
                _ => return None,
            };

            while n > 0 {
                thread::sleep(Duration::from_micros(10));
                let new_buflen = buf.len() + n;
                unsafe {
                    buf.set_len(new_buflen);
                }
                buf_idx += n;
                buf.reserve(n);
                // SAFETY: reserve() keeps extra capacity at BUF_SIZE bytes, so this slice is guaranteed in bounds
                let slice = unsafe { slice::from_raw_parts_mut(buf.as_mut_ptr().add(buf_idx).cast(), BUF_SIZE) };
                n = s.recv(slice).unwrap_or(0);
            }
        }
    } else if rv.is_err() {
        return None
    }

    return Some(buf)
}

fn net_send(s: &Socket, timeout: Duration, data: &[u8]) -> isize {
    let mut byte_count = 0;
    let mut pfds = [PollFd::new(s.as_fd(), PollFlags::POLLOUT)];

    let rv = poll(&mut pfds, 1u16);
    s.set_write_timeout(Some(timeout)).unwrap();
    if let Ok(1..) = rv {
        if pfds[0].revents().filter(|p| p.contains(PollFlags::POLLOUT)).is_some() {
            while byte_count < data.len() {
                thread::sleep(Duration::from_micros(10));
                let Ok(n) = s.send_with_flags(&data[byte_count..], libc::MSG_NOSIGNAL) else {
                    return -1
                };

                if n == 0 {
                    break
                }

                byte_count += n;
            }
        }
    }

    byte_count as isize
}

