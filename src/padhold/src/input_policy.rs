//! Runtime-switchable input policy.
//!
//! `input_mode.txt` in the mod data directory selects the input backend:
//! `auto`, `legacy`, or `relay`. The main script loop re-reads it while the game
//! is running, so changing the file switches the backend without rebuilding.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    Auto,
    Legacy,
    Relay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputBackend {
    Legacy,
    Relay,
}

pub fn parse_mode(text: &str) -> Option<InputMode> {
    for line in text.lines() {
        let word = line
            .trim_start_matches('\u{feff}')
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if word.is_empty() {
            continue;
        }
        return match word.as_str() {
            "auto" => Some(InputMode::Auto),
            "legacy" | "vicehook" | "inprocess" => Some(InputMode::Legacy),
            "relay" | "reader" | "vodka" => Some(InputMode::Relay),
            _ => None,
        };
    }
    None
}

pub fn ensure_mode_file(dir: Option<&Path>) {
    let Some(dir) = dir else {
        return;
    };
    let path = dir.join("input_mode.txt");
    if !path.exists() {
        let _ = std::fs::write(
            path,
            "# auto: always relay (separate javimap-raw-reader.exe; never registers raw input in the game process)\n\
             # legacy: in-process raw mouse (can steal the game/larp_hle mouse registration; fallback only)\n\
             # relay: separate javimap-raw-reader.exe\n\
             auto\n",
        );
    }
}

pub fn read_mode(dir: Option<&Path>) -> InputMode {
    let Some(dir) = dir else {
        return InputMode::Auto;
    };
    std::fs::read_to_string(dir.join("input_mode.txt"))
        .ok()
        .and_then(|text| parse_mode(&text))
        .unwrap_or(InputMode::Auto)
}

// auto 一律走 relay（独立 javimap-raw-reader.exe 进程读鼠标，不在游戏进程里注册原始输入）：
// 这样不需要用户手动配 input_mode.txt —— VODKA 的导入过滤、LMB/larp_hle 自己的 Raw Input 线程都不会被抢注册。
// legacy（进程内 raw mouse）会顶掉同进程里已有的鼠标注册（LMB 上表现为游戏读不到鼠标），只留作手动兜底。
pub fn resolve(mode: InputMode, _is_vodka: bool) -> InputBackend {
    match mode {
        InputMode::Legacy => InputBackend::Legacy,
        InputMode::Relay | InputMode::Auto => InputBackend::Relay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modes_and_comments() {
        assert_eq!(parse_mode("auto\n"), Some(InputMode::Auto));
        assert_eq!(parse_mode("# comment\nlegacy\n"), Some(InputMode::Legacy));
        assert_eq!(parse_mode("vodka # test"), Some(InputMode::Relay));
        assert_eq!(parse_mode("unknown"), None);
    }

    #[test]
    fn auto_always_uses_relay_on_every_host() {
        // auto must never fall back to the in-process raw mouse (it steals LMB/larp_hle's raw input registration)
        assert_eq!(resolve(InputMode::Auto, false), InputBackend::Relay);
        assert_eq!(resolve(InputMode::Auto, true), InputBackend::Relay);
        assert_eq!(resolve(InputMode::Legacy, true), InputBackend::Legacy);
        assert_eq!(resolve(InputMode::Relay, false), InputBackend::Relay);
    }
}
