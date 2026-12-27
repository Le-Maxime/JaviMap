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
            "# auto: VODKA -> relay, other hosts -> legacy\n\
             # legacy: in-process raw mouse (ViceHook/LMB)\n\
             # relay: separate javimap-raw-reader.exe (VODKA)\n\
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

pub fn resolve(mode: InputMode, is_vodka: bool) -> InputBackend {
    match mode {
        InputMode::Legacy => InputBackend::Legacy,
        InputMode::Relay => InputBackend::Relay,
        InputMode::Auto if is_vodka => InputBackend::Relay,
        InputMode::Auto => InputBackend::Legacy,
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
    fn resolves_auto_by_host() {
        assert_eq!(resolve(InputMode::Auto, false), InputBackend::Legacy);
        assert_eq!(resolve(InputMode::Auto, true), InputBackend::Relay);
        assert_eq!(resolve(InputMode::Legacy, true), InputBackend::Legacy);
        assert_eq!(resolve(InputMode::Relay, false), InputBackend::Relay);
    }
}
