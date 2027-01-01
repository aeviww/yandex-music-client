//! Small files are written by one thread, in the order they were asked for: a slow disk or an
//! antivirus must not hold a frame.
use std::sync::{mpsc, OnceLock};

type Job = Box<dyn FnOnce() + Send>;

pub(crate) fn later(job: impl FnOnce() + Send + 'static) {
    static QUEUE: OnceLock<mpsc::Sender<Job>> = OnceLock::new();
    let queue = QUEUE.get_or_init(|| {
        let (queue, jobs) = mpsc::channel::<Job>();
        std::thread::spawn(move || jobs.into_iter().for_each(|job| job()));
        queue
    });
    let _ = queue.send(Box::new(job));
}

/// Waits until everything asked before is on the disk.
pub(crate) fn flush() {
    let (done, wait) = mpsc::channel();
    later(move || {
        let _ = done.send(());
    });
    let _ = wait.recv();
}
