use std::path::Path;
use std::sync::{Mutex, OnceLock};
use trim_core::actions::apply_action_state;
use trim_core::model::{AppGroup, CpuInfo, MemoryInfo, Pressure, Sample};

type GroupCache = (Vec<AppGroup>, Option<u32>);

static LATEST: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static GROUPS: OnceLock<Mutex<GroupCache>> = OnceLock::new();

fn latest() -> &'static Mutex<Option<String>> {
    LATEST.get_or_init(|| Mutex::new(None))
}

fn groups() -> &'static Mutex<GroupCache> {
    GROUPS.get_or_init(|| Mutex::new((Vec::new(), None)))
}

// per-app pss needs many smaps reads and takes seconds here, so it refreshes on
// its own thread while a cheap 1hz ticker keeps the charts smooth.
fn start_sampler() {
    std::thread::spawn(|| loop {
        let procs = trim_core::process::read_procs();
        let focused = trim_core::process::get_focused_pid();
        let (found, _sys) = trim_core::process::group_procs(&procs, focused);
        let mapped: Vec<AppGroup> = found
            .iter()
            .map(|g| AppGroup {
                name: g.name.clone(),
                group_id: g.group_id.clone(),
                pss_kb: g.pss_kb,
                approx: g.approx,
                focused: g.focused,
                color: g.color.clone(),
                pid_count: g.pids.len() as u32,
                cpu_percent: g.cpu_percent,
                members: g.members.clone(),
                cap_bytes: None,
                frozen: false,
                protected: g.protected,
            })
            .collect();
        if let Ok(mut slot) = groups().lock() {
            *slot = (mapped, focused);
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    });

    std::thread::spawn(|| loop {
        let mem = trim_core::sampler::read_meminfo().unwrap_or(MemoryInfo {
            total_kb: 0,
            available_kb: 0,
            swap_total_kb: 0,
            swap_free_kb: 0,
        });
        let pressure = trim_core::sampler::read_pressure();
        let cpu = CpuInfo {
            usage_percent: trim_core::sampler::read_cpu_usage(),
            temp_c: trim_core::sampler::read_cpu_temp(),
        };
        let (mut cached, focused_pid) = match groups().lock() {
            Ok(g) => g.clone(),
            Err(_) => (Vec::new(), None),
        };
        let (core_temps, core_labels) = trim_core::sampler::read_core_temps();
        apply_action_state(&mut cached);
        let used = mem.total_kb.saturating_sub(mem.available_kb);
        let sum: u64 = cached.iter().map(|g| g.pss_kb).sum();
        let sample = Sample {
            ts_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0),
            mem,
            pressure: Pressure { some_avg10: pressure.some_avg10, full_avg10: pressure.full_avg10 },
            cpu,
            processes: Vec::new(),
            app_groups: cached,
            sysmem_kb: used.saturating_sub(sum),
            focused_pid,
            core_temps,
            core_labels,
        };
        if let Ok(json) = serde_json::to_string(&sample) {
            if let Ok(mut slot) = latest().lock() {
                *slot = Some(json);
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    tauri::Builder::default()
        .register_uri_scheme_protocol("trim", |_ctx, request| {
            let path = request.uri().path().to_string();
            if path.ends_with(".png") {
                tauri::http::Response::builder()
                    .header("Content-Type", "image/png")
                    .body(include_bytes!("../icons/icon.png").to_vec())
                    .unwrap()
            } else {
                tauri::http::Response::builder()
                    .header("Content-Type", "text/html")
                    .body(include_str!("../../ui/index.html").as_bytes().to_vec())
                    .unwrap()
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_sample, get_setup, log_frontend,
            limit_group, remove_limit, freeze_group, resume_group, release_all, quit_group, freeze_reclaim_group, focus_window, get_alerts, start_trimd, get_history
        ])
        .setup(|app| {
            start_sampler();
            // the window is built here so the custom protocol is the only load path.
            tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External("trim://localhost/index.html".parse().unwrap()),
            )
            .title("Trim")
            .theme(Some(tauri::Theme::Light))
            .inner_size(1100.0, 720.0)
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running trim");
}

#[tauri::command]
async fn get_sample() -> Result<String, String> {
    if let Ok(slot) = latest().lock() {
        if let Some(sample) = slot.as_ref() {
            return Ok(sample.clone());
        }
    }
    // first call before the sampler has finished one pass.
    tauri::async_runtime::spawn_blocking(|| {
        let s = trim_core::sampler::sample();
        serde_json::to_string(&s).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn limit_group(group_id: String, name: String, pids: Vec<u32>, cap_bytes: u64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _back = trim_core::actions::limit(&group_id, &name, &pids, cap_bytes)?;
        Ok(format!("held {} at {} gib because you asked.", name, cap_bytes as f64 / 1073741824.0))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn remove_limit(group_id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        trim_core::actions::remove_limit(&group_id)?;
        Ok("removed the limit.".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn freeze_group(group_id: String, name: String, pids: Vec<u32>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        trim_core::actions::freeze(&group_id, &name, &pids)?;
        Ok(format!("froze {}.", name))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn freeze_reclaim_group(group_id: String, name: String, pids: Vec<u32>, target_bytes: u64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let method = trim_core::actions::freeze_reclaim(&group_id, &name, &pids, target_bytes)?;
        Ok(format!("froze {} and reclaimed memory via {}.", name, method))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn resume_group(group_id: String, name: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        trim_core::actions::resume(&group_id)?;
        Ok(format!("resumed {}.", name))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn release_all() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        trim_core::actions::release_all()?;
        Ok("released every limit and resumed every frozen app.".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn quit_group(group_id: String, root_pid: u32, pids: Vec<u32>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        trim_core::actions::quit(&group_id, root_pid, &pids)?;
        Ok(format!("quit {}.", group_id))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn start_trimd() -> Result<String, String> {
    let _ = std::process::Command::new("systemctl").args(["--user", "start", "trimd"]).status();
    Ok("started".to_string())
}

#[tauri::command]
async fn get_history() -> Result<String, String> {
    use std::io::{Read, Write};
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let sock = format!("{runtime}/trim.sock");
    let mut stream = std::os::unix::net::UnixStream::connect(&sock).map_err(|e| e.to_string())?;
    stream.write_all(b"{\"cmd\":\"history\"}\n").map_err(|e| e.to_string())?;
    let mut reader = std::io::BufReader::new(stream);
    let mut line = String::new();
    use std::io::BufRead;
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_string())
}

#[tauri::command]
async fn get_alerts() -> Result<String, String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = format!("{home}/.local/state/trim/alerts.jsonl");
    let content = std::fs::read_to_string(&path).unwrap_or_default();
    Ok(content)
}

#[tauri::command]
async fn focus_window(pid: u32) -> Result<String, String> {
    let status = std::process::Command::new("hyprctl")
        .args(["dispatch", "focuswindow", &format!("pid:{}", pid)])
        .status();
    match status {
        Ok(s) if s.success() => Ok("focused".to_string()),
        _ => Err("hyprctl focus failed".to_string()),
    }
}

#[tauri::command]
async fn log_frontend(message: String) -> Result<(), String> {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/trim-frontend.log")
    {
        let _ = writeln!(f, "{message}");
    }
    Ok(())
}

#[tauri::command]
async fn get_setup() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(probe_setup)
        .await
        .map_err(|e| e.to_string())
}

fn probe_setup() -> String {
    let zram = Path::new("/sys/block/zram0").exists();
    let earlyoom = Path::new("/usr/bin/earlyoom").exists()
        || Path::new("/usr/bin/systemd-oomd").exists()
        || Path::new("/lib/systemd/systemd-oomd").exists();
    let cgroup = std::fs::read_to_string("/sys/fs/cgroup/cgroup.subtree_control")
        .map(|s| s.contains("cpu"))
        .unwrap_or(false);
    let jetbrains = dirs_jetbrains();
    format!(
        "{{\"zram\":{},\"earlyoom\":{},\"cpu_delegated\":{},\"jetbrains\":{}}}",
        zram, earlyoom, cgroup, jetbrains
    )
}

fn dirs_jetbrains() -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    let candidates = [
        format!("{home}/.config/JetBrains"),
        format!("{home}/.local/share/JetBrains"),
    ];
    candidates.iter().any(|p| Path::new(p).exists())
}
