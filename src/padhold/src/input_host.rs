//! Host-specific input policy. Add future launcher adapters here.
//! All profiles currently use the separate raw reader and ViceHook input API.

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
    fn only_vodka_uses_vodka_policy() {
        assert!(InputHost::Vodka.is_vodka());
        assert!(!InputHost::ViceHook.is_vodka());
    }
}
