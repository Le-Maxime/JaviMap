// Background GitHub release checker (reuses WinHTTP + system proxy from img.rs).
//
// Reads current version from manifest.ini, respects "check_updates" in progress.json
// (defaults to true), and atomically writes update_status.json for the Lua overlay.
// Also watches update_check.req so toggling "Check for updates" ON triggers a check.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

const RELEASES_API_URL: &str = "https://api.github.com/repos/ctform/JaviMap/releases/latest";
const RELEASES_WEB_URL: &str = "https://github.com/ctform/JaviMap/releases/latest";

fn read_current_version(dir: &Path) -> String {
    let text = match std::fs::read_to_string(dir.join("manifest.ini")) {
        Ok(s) => s,
        Err(_) => return String::new(),
    };
    for line in text.lines() {
        let line = line.trim();
        if let Some((k, v)) = line.split_once('=') {
            if k.trim().eq_ignore_ascii_case("version") {
                return v.trim().trim_start_matches(['v', 'V']).to_string();
            }
        }
    }
    String::new()
}

fn should_check_updates(dir: &Path) -> bool {
    let text = match std::fs::read_to_string(dir.join("progress.json")) {
        Ok(s) => s,
        Err(_) => return true,
    };
    // Look for "check_updates" : false (tolerant of whitespace)
    let key = "\"check_updates\"";
    if let Some(pos) = text.find(key) {
        let after = text[pos + key.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val = after_colon.trim_start();
            if val.starts_with("false") {
                return false;
            }
        }
    }
    true
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let after = json[pos + needle.len()..].trim_start();
    let after = after.strip_prefix(':')?.trim_start();
    let after = after.strip_prefix('"')?;
    let mut out = String::new();
    let mut esc = false;
    for ch in after.chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn parse_semver(v: &str) -> Option<(u32, u32, u32)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = v.split('.').map(|p| {
        let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse::<u32>().ok()
    });
    let maj = parts.next()??;
    let min = parts.next().flatten().unwrap_or(0);
    let pat = parts.next().flatten().unwrap_or(0);
    Some((maj, min, pat))
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn write_status(dir: &Path, current: &str, latest: &str, available: bool) {
    let clean_cur = current.replace('"', "");
    let clean_lat = latest.replace('"', "");
    let json = format!(
        "{{\"current\":\"{clean_cur}\",\"latest\":\"{clean_lat}\",\"available\":{available},\"url\":\"{RELEASES_WEB_URL}\"}}"
    );
    let tmp = dir.join(".update_status.tmp");
    let out = dir.join("update_status.json");
    if std::fs::write(&tmp, json.as_bytes()).is_ok() {
        let _ = std::fs::remove_file(&out);
        let _ = std::fs::rename(&tmp, &out);
    }
}

fn run_check(dir: &Path, log_fn: usize) {
    let current = read_current_version(dir);
    if current.is_empty() {
        crate::img::log_line(log_fn, "gta6-map-pad-hold: update check skipped (no version in manifest.ini)");
        return;
    }
    let proxy = crate::img::system_proxy_hostport();
    match crate::img::http_get(RELEASES_API_URL, proxy.as_deref()) {
        Ok(bytes) => {
            let body = String::from_utf8_lossy(&bytes);
            if let Some(tag) = extract_json_string(&body, "tag_name") {
                let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();
                let available = is_newer(&latest, &current);
                write_status(dir, &current, &latest, available);
                crate::img::log_line(
                    log_fn,
                    &format!("gta6-map-pad-hold: update check ok current={current} latest={latest} available={available}"),
                );
            } else {
                crate::img::log_line(log_fn, "gta6-map-pad-hold: update check failed (tag_name missing)");
            }
        }
        Err(e) => {
            crate::img::log_line(log_fn, &format!("gta6-map-pad-hold: update check failed err={e}"));
        }
    }
}

fn worker_loop(dir: PathBuf, log_fn: usize, generation: u64) {
    // Wait briefly so game startup isn't slowed down.
    for _ in 0..10 {
        if crate::GENERATION.load(Ordering::Acquire) != generation {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }

    let req_path = dir.join("update_check.req");
    let mut last_req = std::fs::read_to_string(&req_path).unwrap_or_default().trim().to_string();
    let mut checked = false;

    if should_check_updates(&dir) {
        run_check(&dir, log_fn);
        checked = true;
    } else {
        crate::img::log_line(log_fn, "gta6-map-pad-hold: update check disabled by user setting");
    }

    loop {
        if crate::GENERATION.load(Ordering::Acquire) != generation {
            break;
        }
        std::thread::sleep(Duration::from_millis(1000));
        let req = std::fs::read_to_string(&req_path).unwrap_or_default().trim().to_string();
        if !req.is_empty() && req != last_req {
            last_req = req;
            if should_check_updates(&dir) {
                run_check(&dir, log_fn);
                checked = true;
            }
        } else if !checked && should_check_updates(&dir) {
            run_check(&dir, log_fn);
            checked = true;
        }
    }
}

pub fn spawn_worker(dir: PathBuf, log_fn: usize) {
    let generation = crate::GENERATION.load(Ordering::Acquire);
    let _ = std::thread::Builder::new()
        .name("gta6-map-update-worker".into())
        .spawn(move || worker_loop(dir, log_fn, generation));
}
