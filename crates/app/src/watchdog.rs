//! Restarts PolishCast when its window loop stops running.
//!
//! The loop in `views::recording` runs every 100 ms and answers the menu bar item, the
//! shortcut's recording and `polishcast mcp`. Once it wedged (blank window, nothing answering)
//! after hours hidden in the menu bar. The loop reports in here; if it goes quiet while no
//! recording or background job runs, the app starts a fresh copy of itself and quits.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Silence that counts as wedged. `Instant` doesn't run while the Mac sleeps, so a night's
/// sleep isn't silence.
const STALL: Duration = Duration::from_secs(45);

static START: OnceLock<Instant> = OnceLock::new();
/// Milliseconds after START of the loop's last report.
static LAST: AtomicU64 = AtomicU64::new(0);
/// A recording is under way: never restart then.
static BUSY: AtomicBool = AtomicBool::new(false);
/// Exports and other jobs writing files: never restart while one runs.
static JOBS: AtomicUsize = AtomicUsize::new(0);
/// Argument of the copy started by a restart.
pub const RESTARTED: &str = "--restarted";

/// Holds restarts off until dropped: move it into the job's thread.
pub struct Job;

pub fn job() -> Job {
    JOBS.fetch_add(1, Ordering::Relaxed);
    Job
}

impl Drop for Job {
    fn drop(&mut self) {
        JOBS.fetch_sub(1, Ordering::Relaxed);
    }
}

fn now_ms() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// The loop is alive. `busy`: a recording or countdown is under way.
pub fn beat(busy: bool) {
    BUSY.store(busy, Ordering::Relaxed);
    LAST.store(now_ms(), Ordering::Relaxed);
}

pub fn spawn() {
    beat(false);
    let _ = std::thread::Builder::new().name("watchdog".into()).spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        let silent = Duration::from_millis(now_ms().saturating_sub(LAST.load(Ordering::Relaxed)));
        if silent > STALL && !BUSY.load(Ordering::Relaxed) && JOBS.load(Ordering::Relaxed) == 0 {
            restart();
        }
    });
}

fn restart() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg(RESTARTED).spawn();
    }
    std::process::exit(0);
}

/// In the copy started by a restart: waits for the old one to quit and release the
/// instance lock, which it would otherwise hand over to and exit.
pub fn wait_for_previous() {
    if std::env::args().nth(1).as_deref() == Some(RESTARTED) {
        std::thread::sleep(Duration::from_secs(2));
    }
}
