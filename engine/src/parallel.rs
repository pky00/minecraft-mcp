//! Splitting one job across the computer's cores.
//!
//! A job is cut into numbered chunks, and `run` does every chunk and then returns. If helpers
//! have been started with `start`, the chunks are shared out among them and the caller. If not,
//! the caller does them one after another. The chunks are the same either way, so the result is
//! the same to the last bit however many cores did the work.
//!
//! The helpers are threads that are made once and then wait. Making a thread costs about as much
//! as the work one tick has to share out, so making new ones every tick would lose what it gained.

use std::sync::{Condvar, Mutex, OnceLock};

/// A job the helpers can call. The pointer is good only while `run` is waiting for the job.
#[derive(Clone, Copy)]
struct Job(*const (dyn Fn(usize) + Sync));

// The pointer is only handed to helpers while the job it points to is alive and may be shared.
unsafe impl Send for Job {}

struct State {
    job: Option<Job>,
    /// The next chunk nobody has taken yet.
    next: usize,
    chunks: usize,
    /// Chunks taken or waiting that are not finished.
    unfinished: usize,
}

struct Pool {
    state: Mutex<State>,
    work: Condvar,
    done: Condvar,
    /// One job at a time.
    gate: Mutex<()>,
    threads: usize,
}

static POOL: OnceLock<Pool> = OnceLock::new();

fn help(pool: &'static Pool) {
    loop {
        let (job, chunk) = {
            let mut state = pool.state.lock().unwrap();
            loop {
                if let Some(job) = state.job {
                    if state.next < state.chunks {
                        let chunk = state.next;
                        state.next += 1;
                        break (job, chunk);
                    }
                }
                state = pool.work.wait(state).unwrap();
            }
        };
        // SAFETY: `run` put this pointer there and is waiting until `unfinished` reaches zero,
        // which cannot happen before this call returns. So the job is still alive.
        unsafe { (*job.0)(chunk) };
        let mut state = pool.state.lock().unwrap();
        state.unfinished -= 1;
        if state.unfinished == 0 {
            pool.done.notify_all();
        }
    }
}

/// Starts the helpers, so that jobs from now on use `threads` cores in all. It can be done once;
/// later calls change nothing.
pub fn start(threads: usize) {
    let threads = threads.max(1);
    if POOL
        .set(Pool {
            state: Mutex::new(State { job: None, next: 0, chunks: 0, unfinished: 0 }),
            work: Condvar::new(),
            done: Condvar::new(),
            gate: Mutex::new(()),
            threads,
        })
        .is_err()
    {
        return;
    }
    let pool = POOL.get().unwrap();
    // The caller of `run` does chunks too, so it counts as one of the threads.
    for _ in 1..threads {
        std::thread::spawn(move || help(pool));
    }
}

/// How many cores jobs are shared among. 1 if no helpers were started.
pub fn threads() -> usize {
    POOL.get().map_or(1, |pool| pool.threads)
}

/// Does `job(chunk)` for every chunk from 0 up to `chunks`, and returns when all are done. The
/// chunks may run at the same time and in any order, so they must not depend on each other.
pub fn run<F: Fn(usize) + Sync>(chunks: usize, job: F) {
    let pool = match POOL.get() {
        Some(pool) if pool.threads > 1 && chunks > 1 => pool,
        _ => {
            for chunk in 0..chunks {
                job(chunk);
            }
            return;
        }
    };
    let _one_at_a_time = pool.gate.lock().unwrap();
    let borrowed: &(dyn Fn(usize) + Sync) = &job;
    // SAFETY: this only forgets how long `job` lives. The helpers use the pointer between the
    // moment it is put in the state below and the moment `unfinished` reaches zero, and this
    // function does not return, or let go of `job`, before then.
    let pointer = Job(unsafe { std::mem::transmute::<&(dyn Fn(usize) + Sync), *const (dyn Fn(usize) + Sync)>(borrowed) });
    {
        let mut state = pool.state.lock().unwrap();
        state.job = Some(pointer);
        state.next = 0;
        state.chunks = chunks;
        state.unfinished = chunks;
    }
    pool.work.notify_all();
    // The caller does chunks too, until none are left to take.
    loop {
        let chunk = {
            let mut state = pool.state.lock().unwrap();
            if state.next >= state.chunks {
                break;
            }
            state.next += 1;
            state.next - 1
        };
        job(chunk);
        pool.state.lock().unwrap().unfinished -= 1;
    }
    let mut state = pool.state.lock().unwrap();
    while state.unfinished > 0 {
        state = pool.done.wait(state).unwrap();
    }
    state.job = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn every_chunk_is_done_exactly_once_with_or_without_helpers() {
        let done: Vec<AtomicU64> = (0..37).map(|_| AtomicU64::new(0)).collect();
        run(done.len(), |chunk| {
            done[chunk].fetch_add(1, Ordering::Relaxed);
        });
        assert!(done.iter().all(|count| count.load(Ordering::Relaxed) == 1));

        start(4);
        for _ in 0..200 {
            let total = AtomicU64::new(0);
            run(16, |chunk| {
                total.fetch_add(chunk as u64 + 1, Ordering::Relaxed);
            });
            assert_eq!(total.load(Ordering::Relaxed), 136);
        }
        assert_eq!(threads(), 4);
    }
}
