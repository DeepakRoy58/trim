// Live checks for the actions behind the row buttons. Each test spawns its own
// throwaway process under a trim-test-* scope, so nothing here can touch a real
// app, and a guard always wakes and reaps it even when an assertion fails.
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct TestProc {
    child: Child,
    scope: String,
}

impl TestProc {
    fn spawn(scope: &str) -> Self {
        // ignores SIGTERM so only the kill path can end it; no inherited pipes
        let child = Command::new("sh")
            .arg("-c")
            .arg("trap '' TERM; while :; do :; done")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn test process");
        Self {
            child,
            scope: scope.to_string(),
        }
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }
}

impl Drop for TestProc {
    fn drop(&mut self) {
        // never leave anything frozen behind
        let _ = trim_control::resume(&self.scope);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn cpu_ticks(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let close = stat.rfind(')')?;
    let fields: Vec<&str> = stat[close + 2..].split_whitespace().collect();
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    Some(utime + stime)
}

/// Waits until CPU time stops moving (the freeze is asynchronous) and returns
/// the stable value. None means the process kept burning CPU.
fn wait_stable(pid: u32, timeout: Duration) -> Option<u64> {
    let start = Instant::now();
    let mut last = cpu_ticks(pid)?;
    let mut stable_since = Instant::now();
    while start.elapsed() < timeout {
        std::thread::sleep(Duration::from_millis(100));
        let now = cpu_ticks(pid)?;
        if now != last {
            last = now;
            stable_since = Instant::now();
        } else if stable_since.elapsed() >= Duration::from_millis(500) {
            return Some(now);
        }
    }
    None
}

fn is_zombie(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .map(|s| s.contains(") Z "))
        .unwrap_or(false)
}

#[test]
fn freeze_stops_and_wake_resumes_cpu() {
    let name = format!("trim-test-freeze-{}", std::process::id());
    let test = TestProc::spawn(&name);
    let pid = test.pid();
    std::thread::sleep(Duration::from_millis(200));

    if let Err(e) = trim_control::freeze(&name, &[pid]) {
        println!("cgroup not writable here, skipping: {e}");
        return;
    }
    // freeze is asynchronous: wait until CPU time is actually stable
    let frozen =
        wait_stable(pid, Duration::from_secs(3)).expect("process kept using CPU while frozen");
    std::thread::sleep(Duration::from_millis(600));
    let still = cpu_ticks(pid).unwrap();
    assert_eq!(frozen, still, "CPU time moved while frozen");

    trim_control::resume(&name).expect("wake");
    let start = Instant::now();
    let mut resumed = still;
    while start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(100));
        resumed = cpu_ticks(pid).unwrap();
        if resumed > frozen {
            break;
        }
    }
    assert!(resumed > frozen, "CPU time did not resume after wake");
}

#[test]
fn limit_writes_and_reads_back() {
    let name = format!("trim-test-limit-{}", std::process::id());
    let test = TestProc::spawn(&name);
    let pid = test.pid();
    std::thread::sleep(Duration::from_millis(200));
    let size = 512 * 1024 * 1024;

    match trim_control::limit(&name, &[pid], size) {
        Ok(back) => assert_eq!(back, size, "memory.high read back differently"),
        Err(e) => {
            println!("cgroup not writable here, skipping: {e}");
            return;
        }
    }

    let state = trim_core::actions::load();
    let recorded = state
        .limits
        .iter()
        .find(|l| l.group_id == name)
        .expect("limit is in the undo state");
    assert_eq!(recorded.cap_bytes, size);

    trim_control::remove_limit(&name).expect("remove cap");
    let after = trim_core::actions::load();
    assert!(!after.limits.iter().any(|l| l.group_id == name));
}

#[test]
fn close_ends_an_app_that_ignores_sigterm() {
    let name = format!("trim-test-close-{}", std::process::id());
    let mut test = TestProc::spawn(&name);
    let pid = test.pid();
    std::thread::sleep(Duration::from_millis(200));

    let started = Instant::now();
    let result = trim_control::quit(&name, pid, &[pid]);
    let took = started.elapsed();
    // reap here so the zombie check below is about the kill, not the wait
    let _ = test.child.wait();

    assert!(result.is_ok(), "quit failed: {result:?}");
    assert!(
        took >= Duration::from_secs(3),
        "gave up before the polite wait: {took:?}"
    );
    assert!(took < Duration::from_secs(6), "took too long: {took:?}");
    let gone = std::fs::metadata(format!("/proc/{pid}")).is_err() || is_zombie(pid);
    assert!(gone, "process {pid} survived close");
}

#[test]
fn the_desktop_shell_is_protected() {
    for name in [
        "quickshell",
        "waybar",
        "pipewire",
        "hyprland",
        "trim-window",
    ] {
        assert!(
            trim_core::protected::is_protected(name),
            "{name} must never be touched"
        );
    }
}
