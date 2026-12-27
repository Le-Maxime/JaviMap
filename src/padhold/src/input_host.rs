//! Host-specific input policy. Add future launcher adapters here.
//! The selected backend is controlled by `input_policy.rs` and can be changed
//! at runtime through the mod's `input_mode.txt`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputHost {
    ViceHook,
    Vodka,
}

impl InputHost {
    pub fn is_vodka(self) -> bool {
        matches!(self, Self::Vodka)
    }

    pub unsafe fn install_mouse_filter(self) -> usize {
        match self {
            Self::Vodka => crate::raw_filter::install(),
            Self::ViceHook => 0,
        }
    }
}

pub fn current() -> InputHost {
    if crate::raw_filter::is_vodka() {
        InputHost::Vodka
    } else {
        InputHost::ViceHook
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_truekeys_disabling_vodka_input() {
        assert_eq!(enabled_setting("Enabled = 1\nEnabled = 0 # truekeys"), Some(false));
        assert_eq!(enabled_setting("Enabled = on"), Some(true));
        assert_eq!(enabled_setting("other = 0"), None);
    }

    #[test]
    fn only_vodka_uses_vodka_policy() {
        assert!(InputHost::Vodka.is_vodka());
        assert!(!InputHost::ViceHook.is_vodka());
    }
}

// VODKA can be the host while another input mod owns keyboard and mouse.
fn enabled_setting(text: &str) -> Option<bool> {
    text.lines().filter_map(|line| {
        let (key, value) = line.split('#').next()?.split_once('=')?;
        if !key.trim().trim_start_matches('\u{feff}').eq_ignore_ascii_case("Enabled") { return None; }
        match value.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "no" => Some(false),
            "1" | "on" | "true" | "yes" => Some(true),
            _ => None,
        }
    }).last()
}

pub fn vodka_cursor_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        if !current().is_vodka() { return false; }
        std::env::var_os("LARP_MNK_BINDINGS")
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| enabled_setting(&text))
            .unwrap_or(true)
    })
}
