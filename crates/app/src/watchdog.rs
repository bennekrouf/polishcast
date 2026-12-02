//! Restarts PolishCast when its window loop stops running.
//!
//! The loop in `views::recording` runs every 100 ms and answers the menu bar item, the
//! shortcut's recording and `polishcast mcp`. Once it wedged (blank window, nothing answering)
//! after hours hidden in the menu bar. The loop reports in here; if it goes quiet while no
//! recording runs, the app starts a fresh copy of itself and quits.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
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
        if silent > STALL && !BUSY.load(Ordering::Relaxed) {
            restart();
        }
    });
}

fn restart() {
    if let Ok(exe) = std::env::current_exe() {
        // The new copy starts once this one has quit and released the instance lock.
        #[cfg(unix)]
        let _ = std::process::Command::new("sh")
            .arg("-c")
            .arg("sleep 2; exec \"$0\"")
            .arg(&exe)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        #[cfg(not(unix))]
        let _ = std::process::Command::new(&exe).spawn();
    }
    std::process::exit(0);
}
