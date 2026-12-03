use core::num::NonZeroUsize;
use std::panic;
use std::sync::Mutex;
use std::thread;

#[derive(Debug)]
pub(crate) struct Parallelism;

impl Parallelism {
    pub(crate) fn map<Item, Out, Job>(items: Vec<Item>, job: Job) -> Vec<Out>
    where
        Item: Send,
        Out: Send,
        Job: Fn(Item) -> Out + Sync,
    {
        let count = thread::available_parallelism()
            .map_or(NonZeroUsize::MIN.get(), NonZeroUsize::get)
            .min(items.len());
        let rest = Mutex::new(items.into_iter().enumerate());
        let (job, rest) = (&job, &rest);
        thread::scope(|scope| {
            let mut runs = Vec::new();
            for _ in usize::MIN..count {
                runs.push(scope.spawn(move || {
                    let mut done = Vec::new();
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
            let mut all: Vec<(usize, Out)> = runs
                .into_iter()
                .flat_map(|run| match run.join() {
                    Ok(done) => done,
                    Err(cause) => panic::resume_unwind(cause),
                })
                .collect();
            all.sort_unstable_by_key(|&(index, _)| index);
            all.into_iter().map(|(_index, out)| out).collect()
        })
    }
}
