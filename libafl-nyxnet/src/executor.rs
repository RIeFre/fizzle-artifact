use core::marker::PhantomData;
use std::{
    io::{Read, Seek},
    ops::IndexMut,
    os::fd::IntoRawFd,
};

use libafl::{
    Error,
    executors::{Executor, ExitKind, HasObservers, HasTimeout},
    observers::{ObserversTuple, StdOutObserver},
    state::HasExecutions,
};
use libafl_bolts::{
    tuples::{Handle, RefIndexable},
};
use libnyx::NyxReturnValue;

use libafl_nyx::cmplog::CMPLOG_ENABLED;

use netfuzzbench_common::{Packet, Packets};

use crate::NyxHelper;

/// executor for nyx standalone mode
pub struct NyxnetExecutor<S, OT> {
    /// implement nyx function
    pub helper: NyxHelper,
    /// stdout
    stdout: Option<Handle<StdOutObserver>>,
    /// stderr
    // stderr: Option<StdErrObserver>,
    /// observers
    observers: OT,
    /// phantom data to keep generic type <I,S>
    phantom: PhantomData<S>,
}

impl NyxnetExecutor<(), ()> {
    /// Create a builder for [`NyxExeuctor`]
    #[must_use]
    pub fn builder() -> NyxnetExecutorBuilder {
        NyxnetExecutorBuilder::new()
    }
}

impl<EM, PKT, OT, S, Z> Executor<EM, Packets<PKT>, S, Z> for NyxnetExecutor<S, OT>
where
    S: HasExecutions,
    OT: ObserversTuple<Packets<PKT>, S>,
    PKT: Packet,
{
    fn run_target(
        &mut self,
        _fuzzer: &mut Z,
        state: &mut S,
        _mgr: &mut EM,
        input: &Packets<PKT>,
    ) -> Result<ExitKind, Error> {
        *state.executions_mut() += 1;

        let bytes = input.to_bytes();
        log::debug!("testing input with byte length of {}", bytes.len());
        let buffer = bytes.as_slice();

        if buffer.len() > self.helper.nyx_process.input_buffer_size() {
            log::error!("input length of packets exceeded available buffer size");
            return Err(Error::illegal_state(format!(
                "Input does not fit in the Nyx input buffer.\
                You may want to increase the Nyx input buffer size: {} > {}",
                buffer.len(),
                self.helper.nyx_process.input_buffer_size()
            )));
        }

        self.helper
            .nyx_stdout
            .set_len(0)
            .map_err(|e| {
                log::error!("failed to clear Nyx stdout: {}", e);
                Error::illegal_state(format!("Failed to clear Nyx stdout: {e}"))
        })?;

        let size = u32::try_from(buffer.len())
            .map_err(|_| Error::unsupported("Inputs larger than 4GB are not supported"))?;
        // Duplicate the file descriptor since QEMU(?) closes it and we
        // want to keep |self.helper.nyx_stdout| open.
        let hprintf_fd = nix::unistd::dup(&self.helper.nyx_stdout)
            .map_err(|e| {
                log::error!("failed to duplicate Nyx stdout fd: {}", e);
                Error::illegal_state(format!("Failed to duplicate Nyx stdout fd: {e}"))
        })?;

        self.helper.nyx_process.set_input(buffer, size);
        self.helper.nyx_process.set_hprintf_fd(hprintf_fd.into_raw_fd());

        unsafe {
            if CMPLOG_ENABLED == 1 {
                self.helper.nyx_process.option_set_redqueen_mode(true);
                self.helper.nyx_process.option_apply();
            }
        }

        // exec will take care of trace_bits, so no need to reset
        let exit_kind = match self.helper.nyx_process.exec() {
            NyxReturnValue::Normal => {
                log::trace!("Normal result reached for testcase");
                ExitKind::Ok
            }
            NyxReturnValue::Crash | NyxReturnValue::Asan => {
                log::trace!("Crash reached for testcase");
                ExitKind::Crash
            }
            NyxReturnValue::Timeout => {
                log::trace!("Timeout reached for testcase");
                ExitKind::Timeout
            }
            NyxReturnValue::InvalidWriteToPayload => {
                self.helper.nyx_process.shutdown();
                log::error!("Nyx InvalidWriteToPayload error encountered");
                return Err(Error::illegal_state(
                    "FixMe: Nyx InvalidWriteToPayload handler is missing",
                ));
            }
            NyxReturnValue::Error => {
                log::error!("Unspecified Nyx runtime error encountered");
                self.helper.nyx_process.shutdown();
                return Err(Error::illegal_state("Nyx runtime error has occurred"));
            }
            NyxReturnValue::IoError => {
                log::error!("QEMU-nyx died during test");
                self.helper.nyx_process.shutdown();
                return Err(Error::unknown("QEMU-nyx died"));
            }
            NyxReturnValue::Abort => {
                log::trace!("Abort occurred while running QEMU-nyx");
                self.helper.nyx_process.shutdown();
                return Err(Error::shutting_down());
            }
        };

        if let Some(ob) = self.stdout.clone() {
            let mut stdout = Vec::new();
            self.helper.nyx_stdout.rewind()?;
            self.helper
                .nyx_stdout
                .read_to_end(&mut stdout)
                .map_err(|e| {
                    log::error!("Failed to read Nyx stdout: {}", e);
                    Error::illegal_state(format!("Failed to read Nyx stdout: {e}"))
                })?;

            self.observers_mut().index_mut(&ob).observe(&stdout);
        }

        unsafe {
            if CMPLOG_ENABLED == 1 {
                self.helper.nyx_process.option_set_redqueen_mode(false);
                self.helper.nyx_process.option_apply();
            }
        }

        log::trace!("Finished run_target()");

        Ok(exit_kind)
    }
}

impl<S, OT> HasTimeout for NyxnetExecutor<S, OT> {
    fn timeout(&self) -> core::time::Duration {
        self.helper.timeout
    }

    fn set_timeout(&mut self, timeout: core::time::Duration) {
        let micros = 1000000;
        let mut timeout_secs = timeout.as_secs();
        let mut timeout_micros = timeout.as_micros() - u128::from(timeout.as_secs() * micros);
        // since timeout secs is a u8 -> convert any overflow into micro secs
        if timeout_secs > 255 {
            timeout_micros = u128::from((timeout_secs - 255) * micros);
            timeout_secs = 255;
        }

        self.helper.timeout = timeout;

        self.helper
            .set_timeout(timeout_secs as u8, timeout_micros as u32);
    }
}

impl<S, OT> NyxnetExecutor<S, OT> {
    /// Convert `trace_bits` ptr into real trace map
    ///
    /// # Safety
    /// Mutable borrow may only be used once at a time.
    pub unsafe fn trace_bits(self) -> &'static mut [u8] {
        unsafe {
            core::slice::from_raw_parts_mut(self.helper.bitmap_buffer, self.helper.bitmap_size)
        }
    }
}

pub struct NyxnetExecutorBuilder {
    stdout: Option<Handle<StdOutObserver>>,
    // stderr: Option<StdErrObserver>,
}

impl Default for NyxnetExecutorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl NyxnetExecutorBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            stdout: None,
            // stderr: None,
        }
    }

    pub fn stdout(&mut self, stdout: Handle<StdOutObserver>) -> &mut Self {
        self.stdout = Some(stdout);
        self
    }

    /*
    pub fn stderr(&mut self, stderr: StdErrObserver) -> &mut Self {
        self.stderr = Some(stderr);
        self
    }
    */

    pub fn build<S, OT>(&self, helper: NyxHelper, observers: OT) -> NyxnetExecutor<S, OT> {
        NyxnetExecutor {
            helper,
            stdout: self.stdout.clone(),
            // stderr: self.stderr.clone(),
            observers,
            phantom: PhantomData,
        }
    }
}

impl<S, OT> HasObservers for NyxnetExecutor<S, OT> {
    type Observers = OT;

    fn observers(&self) -> RefIndexable<&Self::Observers, Self::Observers> {
        RefIndexable::from(&self.observers)
    }

    fn observers_mut(&mut self) -> RefIndexable<&mut Self::Observers, Self::Observers> {
        RefIndexable::from(&mut self.observers)
    }
}


/*
use std::marker::PhantomData;

use libafl::{executors::{Executor, ExitKind}, inputs::{BytesInput, TargetBytesConverter}, mutators::MutatorsTuple, observers::ObserversTuple, state::{HasExecutions, HasMaxSize, HasRand}, Error};
use libafl_bolts::{ownedref::OwnedSlice, tuples::MatchName};
use libafl_nyx::executor::NyxExecutor;
use netfuzzbench_common::{Packet, Packets, PacketsTargetBytesConverter};


pub struct NyxnetExecutor<'a, OT, PKT, S>
where
    OT: ObserversTuple<OwnedSlice<'a, u8>, S> + MatchName,
    PKT: Packet,
    S: HasMaxSize + HasRand,
{
    target_bytes_converter: PacketsTargetBytesConverter,
    inner_executor: NyxExecutor<S, OT>,
    _phantom: PhantomData<&'a PKT>,
}

impl<'a, EM, OT, PKT, S, Z> Executor<EM, Packets<PKT>, S, Z> for NyxnetExecutor<'a, OT, PKT, S>
where
    OT: ObserversTuple<OwnedSlice<'a, u8>, S> + MatchName,
    PKT: Packet,
    S: HasExecutions + HasMaxSize + HasRand,
{
    fn run_target(
        &mut self,
        fuzzer: &mut Z,
        state: &mut S,
        mgr: &mut EM,
        input: &Packets<PKT>,
    ) -> Result<ExitKind, Error> {
        let target_input = self.target_bytes_converter.to_target_bytes(input);
        self.inner_executor.run_target(fuzzer, state, mgr, target_input)
    }
}

/*
impl<MT, OT, PKT, S> NyxnetExecutor<MT, OT, PKT, S>
where
    MT: MutatorsTuple<BytesInput, S>,
    OT: ObserversTuple<Packets<MT, PKT, S>, S>,
    PKT: Packet<MT, S>,
    S: HasMaxSize + HasRand,
{

}
*/

pub struct NyxExecutorBuilder {
}

impl Default for NyxExecutorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl NyxExecutorBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
        }
    }

    pub fn build<MT, OT, PKT, S>(&self, nyx_executor: NyxExecutor<S, OT>) -> NyxnetExecutor<OT, PKT, S>
    where
        OT: ObserversTuple<Packets<PKT>, S>,
        PKT: Packet,
        S: HasMaxSize + HasRand,
    {

        NyxnetExecutor {
            target_bytes_converter: PacketsTargetBytesConverter,
            inner_executor: nyx_executor,
            _phantom: Default::default(),
        }
    }
}
*/