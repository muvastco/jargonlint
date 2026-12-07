use core::num::NonZeroUsize;
use std::panic;
use std::sync::Mutex;
use std::thread;

#[derive(Debug)]
pub(crate) struct Parallelism;

impl Parallelism {
    pub(crate) fn both<Left, Right>(
        left: impl FnOnce() -> Left + Send,
        right: impl FnOnce() -> Right,
    ) -> (Left, Right)
    where
        Left: Send,
    {
        thread::scope(|scope| {
            let run = scope.spawn(left);
            let right = right();
            match run.join() {
                Ok(done) => (done, right),
                Err(cause) => panic::resume_unwind(cause),
            }
        })
    }

    pub(crate) fn map<Item, Out, Job>(threads: NonZeroUsize, items: Vec<Item>, job: Job) -> Vec<Out>
    where
        Item: Send,
        Out: Send,
        Job: Fn(Item) -> Out + Sync,
    {
        let total = items.len();
        let count = thread::available_parallelism()
            .map_or(NonZeroUsize::MIN, |available| available.min(threads))
            .get()
            .min(items.len());
        let rest = Mutex::new(items.into_iter().enumerate());
        let (job, rest) = (&job, &rest);
        thread::scope(|scope| {
            let mut runs = Vec::with_capacity(count);
            for _ in usize::MIN..count {
                runs.push(scope.spawn(move || {
                    let mut done = Vec::with_capacity(usize::MIN);
                    loop {
                        let next = rest.lock().ok().and_then(|mut left| left.next());
                        let Some(item) = next else {
                            break;
                        };
                        done.push((item.0, job(item.1)));
                    }
                    done
                }));
            }
            let mut all: Vec<(usize, Out)> = Vec::with_capacity(total);
            all.extend(runs.into_iter().flat_map(|run| match run.join() {
                Ok(done) => done,
                Err(cause) => panic::resume_unwind(cause),
            }));
            all.sort_unstable_by_key(|&(index, _)| index);
            all.into_iter().map(|(_index, out)| out).collect()
        })
    }
}
