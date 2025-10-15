use std::{
    borrow::Cow, fs::OpenOptions, io::Write, marker::PhantomData, path::{Path, PathBuf}
};

use libafl::{
    corpus::Testcase, executors::ExitKind, feedbacks::{Feedback, FeedbackFactory, StateInitializer}, observers::MapObserver, state::{HasExecutions, HasStartTime}, HasMetadata
};
use libafl_bolts::{current_time, tuples::{Handle, MatchNameRef}, Error, Named};
use serde::{Deserialize, Serialize};

/// A [`CustomFilepathToTestcaseFeedback`] takes a closure which can set the file name and path for the testcase.
/// Is never interesting (use with an OR).
/// Note: If used as part of the `Objective` chain, then it will only apply to testcases which are
/// `Objectives`, vice versa for `Feedback`.
#[derive(Serialize, Deserialize)]
pub struct CustomFilepathToTestcaseFeedback<C, F, O> 
where
    C: AsRef<O> + Named
{
    /// Closure that returns the filename.
    func: F,
    /// An observer handle for getting coverage info from.
    map_observer_handle: Handle<C>,
    /// A handle for accumulating reached edges
    reached_history: Vec<bool>,
    /// The root output directory
    old_unstable_count: usize,
    out_dir: PathBuf,
    _phantom: PhantomData<O>,
}

impl<C, F, O> CustomFilepathToTestcaseFeedback<C, F, O>
where
    C: AsRef<O> + Named
{
    /// Create a new [`CustomFilepathToTestcaseFeedback`].
    pub fn new(func: F, map_observer_handle: Handle<C>, out_dir: PathBuf) -> Self {
        Self {
            func,
            map_observer_handle,
            reached_history: Vec::new(),
            old_unstable_count: 0,
            out_dir,
            _phantom: Default::default(),
        }
    }
}

impl<C, F, O, T> FeedbackFactory<CustomFilepathToTestcaseFeedback<C, F, O>, T>
    for CustomFilepathToTestcaseFeedback<C, F, O>
where
    C: AsRef<O> + Named + Clone,
    F: Clone,
{
    fn create_feedback(&self, _ctx: &T) -> CustomFilepathToTestcaseFeedback<C, F, O> {
        Self {
            func: self.func.clone(),
            map_observer_handle: self.map_observer_handle.clone(),
            reached_history: Vec::new(),
            old_unstable_count: 0,
            out_dir: self.out_dir.clone(),
            _phantom: Default::default(),
        }
    }
}

impl<C, F, O> Named for CustomFilepathToTestcaseFeedback<C, F, O> 
where 
    C: AsRef<O> + Named + Clone,
{
    fn name(&self) -> &Cow<'static, str> {
        static NAME: Cow<'static, str> = Cow::Borrowed("CustomFilepathToTestcaseFeedback");
        &NAME
    }
}

impl<C, F, O, S> StateInitializer<S> for CustomFilepathToTestcaseFeedback<C, F, O> 
where 
    C: AsRef<O> + Named,
{}

impl<C, F, EM, I, O, OT, S> Feedback<EM, I, OT, S> for CustomFilepathToTestcaseFeedback<C, F, O>
where
    C: AsRef<O> + Clone + Named,
    O: MapObserver,
    OT: MatchNameRef,
    S: HasExecutions + HasStartTime + HasMetadata,
    F: FnMut(&mut S, &OT, Handle<C>, &mut Vec<bool>, &mut Testcase<I>, &Path) -> Result<(), Error>,
{
    #[inline]
    fn is_interesting(
        &mut self,
        state: &mut S,
        _manager: &mut EM,
        _input: &I,
        _observers: &OT,
        _exit_kind: &ExitKind,
    ) -> Result<bool, Error> {

        let execs = *state.executions();
        let time = (current_time() - *state.start_time()).as_secs();
        let unstable = state.metadata_map().get::<libafl_aflcalibration::UnstableEntriesMetadata>().map_or(0, |m| m.unstable_entries().len());

        if unstable > self.old_unstable_count {
            self.old_unstable_count = unstable;
            let mut file = OpenOptions::new().append(true).open(
                self.out_dir.join("stability_stats")
            )?;
            writeln!(file, "{execs},{time},{unstable}")?;
        }

        Ok(false)
    }

    fn append_metadata(
        &mut self,
        state: &mut S,
        _manager: &mut EM,
        observers: &OT,
        testcase: &mut Testcase<I>,
    ) -> Result<(), Error> {
        (self.func)(state, observers, self.map_observer_handle.clone(), &mut self.reached_history, testcase, &self.out_dir)?;
        Ok(())
    }


    fn last_result(&self) -> Result<bool, Error> {
        Ok(false) 
    }
}

