use crate::hangul::{HangulComposer, qwerty_char_to_jamo};
use crate::keymap::{self, Profile};

pub const VK_HANGUL: u16 = 0x15;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_LSHIFT: u16 = 0xA0;
pub const VK_RSHIFT: u16 = 0xA1;
pub const VK_RMENU: u16 = 0xA5;
pub const SC_BACKSPACE: u16 = 0x0e;
pub const SC_LSHIFT: u16 = 0x2a;
pub const SC_RSHIFT: u16 = 0x36;
pub const SC_CAPSLOCK: u16 = 0x3a;
pub const SC_RALT: u16 = 0xe038;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    English,
    Hangul,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub win: bool,
    pub caps_lock: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineConfig {
    pub profile: Profile,
    pub capslock_as_backspace: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            profile: Profile::Colemakp,
            capslock_as_backspace: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyAction {
    pub committed: String,
    pub composing: Option<char>,
    pub consumed: bool,
    pub pass_backspace: bool,
}

impl KeyAction {
    fn pass() -> Self {
        Self {
            committed: String::new(),
            composing: None,
            consumed: false,
            pass_backspace: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InputEngine {
    config: EngineConfig,
    mode: InputMode,
    hangul: HangulComposer,
    ralt_down: bool,
}

impl InputEngine {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            mode: InputMode::English,
            hangul: HangulComposer::new(),
            ralt_down: false,
        }
    }

    pub fn config(&self) -> EngineConfig {
        self.config
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: InputMode) -> Option<char> {
        let flushed = self.hangul.flush();
        self.mode = mode;
        flushed
    }

    pub fn set_profile(&mut self, profile: Profile) -> Option<char> {
        let flushed = self.hangul.flush();
        self.config.profile = profile;
        flushed
    }

    pub fn toggle_mode(&mut self) -> Option<char> {
        let next = match self.mode {
            InputMode::English => InputMode::Hangul,
            InputMode::Hangul => InputMode::English,
        };
        self.set_mode(next)
    }

    pub fn composing(&self) -> Option<char> {
        self.hangul.composing()
    }

    pub fn flush(&mut self) -> Option<char> {
        self.hangul.flush()
    }

    pub fn reset(&mut self) {
        self.hangul.reset();
        self.ralt_down = false;
    }

    fn is_right_alt(scancode: u16, vk: u16) -> bool {
        scancode == SC_RALT || vk == VK_RMENU
    }

    fn is_shift_key(scancode: u16, vk: u16) -> bool {
        matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT) || matches!(scancode, SC_LSHIFT | SC_RSHIFT)
    }

    /// Read-only predicate for TSF `OnTestKeyDown` so state is never mutated twice.
    pub fn will_handle_key_down(&self, scancode: u16, vk: u16, mods: Modifiers) -> bool {
        if vk == VK_HANGUL {
            return true;
        }
        if Self::is_right_alt(scancode, vk) && !mods.ctrl && !mods.win {
            return true;
        }
        if mods.ctrl || mods.alt || mods.win {
            return false;
        }
        if Self::is_shift_key(scancode, vk) {
            return self.hangul.is_composing();
        }
        if scancode == SC_BACKSPACE {
            return self.hangul.is_composing();
        }
        if scancode == SC_CAPSLOCK && self.config.capslock_as_backspace && !mods.shift {
            return true;
        }
        keymap::mapping_by_scancode(scancode).is_some()
    }

    /// Read-only predicate for TSF `OnTestKeyUp` so the `Right Alt` release (`WM_SYSKEYUP`)
    /// is consumed and does not activate the host window's menu bar.
    pub fn will_handle_key_up(&self, scancode: u16, vk: u16) -> bool {
        Self::is_right_alt(scancode, vk) && self.ralt_down
    }

    pub fn on_key_down(&mut self, scancode: u16, vk: u16, mods: Modifiers) -> KeyAction {
        if vk == VK_HANGUL {
            let committed = self.toggle_mode().into_iter().collect();
            return KeyAction {
                committed,
                composing: None,
                consumed: true,
                pass_backspace: false,
            };
        }

        if Self::is_right_alt(scancode, vk) && !mods.ctrl && !mods.win {
            if !self.ralt_down {
                self.ralt_down = true;
                let committed = self.toggle_mode().into_iter().collect();
                return KeyAction {
                    committed,
                    composing: None,
                    consumed: true,
                    pass_backspace: false,
                };
            }
            // Ignore auto-repeat while Right Alt is held down.
            return KeyAction {
                committed: String::new(),
                composing: self.hangul.composing(),
                consumed: true,
                pass_backspace: false,
            };
        }

        if mods.ctrl || mods.alt || mods.win {
            let flushed = self.hangul.flush();
            return KeyAction {
                committed: flushed.into_iter().collect(),
                composing: None,
                consumed: false,
                pass_backspace: false,
            };
        }

        // Eat bare Shift key-down while composing Hangul so host apps (e.g. Terminal,
        // browsers, editors) do not terminate the active composition before twin jamo input.
        if Self::is_shift_key(scancode, vk) {
            return if self.hangul.is_composing() {
                KeyAction {
                    committed: String::new(),
                    composing: self.hangul.composing(),
                    consumed: true,
                    pass_backspace: false,
                }
            } else {
                KeyAction::pass()
            };
        }

        if scancode == SC_BACKSPACE {
            return if self.hangul.backspace() {
                KeyAction {
                    committed: String::new(),
                    composing: self.hangul.composing(),
                    consumed: true,
                    pass_backspace: false,
                }
            } else {
                KeyAction::pass()
            };
        }

        if scancode == SC_CAPSLOCK {
            if self.config.capslock_as_backspace && !mods.shift {
                return if self.hangul.backspace() {
                    KeyAction {
                        committed: String::new(),
                        composing: self.hangul.composing(),
                        consumed: true,
                        pass_backspace: false,
                    }
                } else {
                    KeyAction {
                        committed: String::new(),
                        composing: None,
                        consumed: true,
                        pass_backspace: true,
                    }
                };
            }
            return KeyAction::pass();
        }

        match self.mode {
            InputMode::English => {
                let Some(mapping) = keymap::mapping_by_scancode(scancode) else {
                    return KeyAction::pass();
                };
                let (base, shifted) = self.config.profile.pair(mapping);
                // CapsLock affects alphabetic letters only, never colemakp symbol swaps.
                let is_alpha = base.is_ascii_alphabetic() && shifted.is_ascii_alphabetic();
                let effective_shift = if is_alpha {
                    mods.shift ^ mods.caps_lock
                } else {
                    mods.shift
                };
                let ch = if effective_shift { shifted } else { base };
                KeyAction {
                    committed: ch.to_string(),
                    composing: None,
                    consumed: true,
                    pass_backspace: false,
                }
            }
            InputMode::Hangul => {
                let Some(qwerty_ch) =
                    keymap::lookup_by_scancode(scancode, mods.shift, Profile::Qwerty)
                else {
                    let flushed = self.hangul.flush();
                    return KeyAction {
                        committed: flushed.into_iter().collect(),
                        composing: None,
                        consumed: false,
                        pass_backspace: false,
                    };
                };

                if let Some(jamo) = qwerty_char_to_jamo(qwerty_ch) {
                    let committed = self.hangul.push_jamo(jamo).into_iter().collect();
                    KeyAction {
                        committed,
                        composing: self.hangul.composing(),
                        consumed: true,
                        pass_backspace: false,
                    }
                } else {
                    let mut committed = String::new();
                    if let Some(flushed) = self.hangul.flush() {
                        committed.push(flushed);
                    }
                    committed.push(qwerty_ch);
                    KeyAction {
                        committed,
                        composing: None,
                        consumed: true,
                        pass_backspace: false,
                    }
                }
            }
        }
    }

    /// Consumes the `Right Alt` key-up event corresponding to an instant key-down toggle
    /// so the host window's menu bar is never activated.
    pub fn on_key_up(&mut self, scancode: u16, vk: u16) -> KeyAction {
        if Self::is_right_alt(scancode, vk) && self.ralt_down {
            self.ralt_down = false;
            return KeyAction {
                committed: String::new(),
                composing: self.hangul.composing(),
                consumed: true,
                pass_backspace: false,
            };
        }
        KeyAction::pass()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sc(code: &str) -> u16 {
        keymap::scancode_for_code(code).unwrap()
    }

    #[test]
    fn capslock_only_affects_letters_not_colemakp_swaps() {
        let mut engine = InputEngine::new(EngineConfig::default());
        let caps = Modifiers {
            caps_lock: true,
            ..Modifiers::default()
        };
        assert_eq!(engine.on_key_down(sc("KeyK"), 0, caps).committed, "E");
        assert_eq!(engine.on_key_down(sc("Digit1"), 0, caps).committed, "!");
        assert_eq!(
            engine.on_key_down(sc("BracketLeft"), 0, caps).committed,
            "{"
        );
        let caps_shift = Modifiers {
            caps_lock: true,
            shift: true,
            ..Modifiers::default()
        };
        assert_eq!(engine.on_key_down(sc("KeyK"), 0, caps_shift).committed, "e");
        assert_eq!(
            engine.on_key_down(sc("Digit1"), 0, caps_shift).committed,
            "1"
        );
    }

    #[test]
    fn right_alt_toggles_on_key_down_ignores_repeat_and_consumes_key_up() {
        let mut engine = InputEngine::new(EngineConfig::default());
        assert_eq!(engine.mode(), InputMode::English);

        // Windows sets VK_MENU (alt=true) during Right Alt key-down itself.
        let ralt_mods = Modifiers {
            alt: true,
            ..Modifiers::default()
        };
        assert!(engine.will_handle_key_down(SC_RALT, VK_RMENU, ralt_mods));
        let down = engine.on_key_down(SC_RALT, VK_RMENU, ralt_mods);
        assert!(down.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        // Auto-repeat while held must NOT toggle again.
        let repeat = engine.on_key_down(SC_RALT, VK_RMENU, ralt_mods);
        assert!(repeat.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        // Key-up must be handled and consumed to suppress menu-bar focus.
        assert!(engine.will_handle_key_up(SC_RALT, VK_RMENU));
        let up = engine.on_key_up(SC_RALT, VK_RMENU);
        assert!(up.consumed);
        assert!(!engine.will_handle_key_up(SC_RALT, VK_RMENU));
        assert_eq!(engine.mode(), InputMode::Hangul);

        // Ctrl+Right Alt (AltGr-like chord) must NOT toggle.
        let ctrl_ralt = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::default()
        };
        assert!(!engine.will_handle_key_down(SC_RALT, VK_RMENU, ctrl_ralt));

        // Left Alt (scancode 0x38, VK_LMENU 0xA4) must pass through untouched.
        assert!(!engine.will_handle_key_down(0x38, 0xA4, ralt_mods));
        let lalt = engine.on_key_down(0x38, 0xA4, ralt_mods);
        assert!(!lalt.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);
    }

    #[test]
    fn vk_hangul_and_ctrl_shortcut_flush_composition() {
        let mut engine = InputEngine::new(EngineConfig::default());
        engine.on_key_down(0, VK_HANGUL, Modifiers::default());
        assert_eq!(engine.mode(), InputMode::Hangul);

        for code in ["KeyG", "KeyK", "KeyS"] {
            engine.on_key_down(sc(code), 0, Modifiers::default());
        }
        assert_eq!(engine.composing(), Some('한'));

        let ctrl_c = engine.on_key_down(
            sc("KeyC"),
            0,
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        assert!(!ctrl_c.consumed);
        assert_eq!(ctrl_c.committed, "한");
        assert_eq!(engine.composing(), None);

        let toggle = engine.on_key_down(0, VK_HANGUL, Modifiers::default());
        assert!(toggle.consumed);
        assert_eq!(engine.mode(), InputMode::English);
    }

    #[test]
    fn will_handle_key_down_does_not_mutate_state() {
        let engine = InputEngine::new(EngineConfig::default());
        assert!(engine.will_handle_key_down(sc("KeyK"), 0, Modifiers::default()));
        assert!(!engine.will_handle_key_down(sc("KeyK"), 0, Modifiers { ctrl: true, ..Modifiers::default() }));
        assert!(!engine.will_handle_key_down(sc("KeyK"), 0, Modifiers { win: true, ..Modifiers::default() }));
        assert!(!engine.will_handle_key_down(sc("KeyK"), 0, Modifiers { alt: true, ..Modifiers::default() }));
        assert!(engine.will_handle_key_down(0, VK_HANGUL, Modifiers::default()));
        assert!(engine.will_handle_key_down(SC_RALT, VK_RMENU, Modifiers::default()));
        assert_eq!(engine.mode(), InputMode::English);
    }

    #[test]
    fn will_handle_key_up_matches_active_right_alt_only() {
        let mut engine = InputEngine::new(EngineConfig::default());
        assert!(!engine.will_handle_key_up(SC_RALT, VK_RMENU));

        engine.on_key_down(SC_RALT, VK_RMENU, Modifiers::default());
        assert!(engine.will_handle_key_up(SC_RALT, VK_RMENU));
        assert!(!engine.will_handle_key_up(sc("KeyX"), 0));

        let up = engine.on_key_up(SC_RALT, VK_RMENU);
        assert!(up.consumed);
        assert!(!engine.will_handle_key_up(SC_RALT, VK_RMENU));
    }

    #[test]
    fn capslock_unmapped_passes_through_in_english_and_hangul() {
        let mut engine = InputEngine::new(EngineConfig {
            profile: Profile::Colemakp,
            capslock_as_backspace: false,
        });
        let en = engine.on_key_down(SC_CAPSLOCK, 0x14, Modifiers::default());
        assert!(!en.consumed);
        assert!(!en.pass_backspace);

        engine.set_mode(InputMode::Hangul);
        engine.on_key_down(sc("KeyG"), 0, Modifiers::default());
        engine.on_key_down(sc("KeyK"), 0, Modifiers::default());
        assert_eq!(engine.composing(), Some('하'));

        let ko = engine.on_key_down(SC_CAPSLOCK, 0x14, Modifiers::default());
        assert!(!ko.consumed);
        assert!(!ko.pass_backspace);
        assert_eq!(engine.composing(), Some('하'));
    }

    #[test]
    fn capslock_to_backspace_decomposes_hangul_and_passes_backspace_when_empty() {
        let mut engine = InputEngine::new(EngineConfig {
            profile: Profile::Colemakp,
            capslock_as_backspace: true,
        });
        let empty = engine.on_key_down(SC_CAPSLOCK, 0x14, Modifiers::default());
        assert!(empty.consumed);
        assert!(empty.pass_backspace);

        let shifted = engine.on_key_down(
            SC_CAPSLOCK,
            0x14,
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        );
        assert!(!shifted.consumed);
        assert!(!shifted.pass_backspace);

        engine.set_mode(InputMode::Hangul);
        engine.on_key_down(sc("KeyG"), 0, Modifiers::default());
        engine.on_key_down(sc("KeyK"), 0, Modifiers::default());
        let bksp = engine.on_key_down(SC_CAPSLOCK, 0x14, Modifiers::default());
        assert!(bksp.consumed);
        assert!(!bksp.pass_backspace);
        assert_eq!(bksp.composing, Some('ㅎ'));
    }

    #[test]
    fn shift_press_during_hangul_composition_is_eaten_without_flushing() {
        let mut engine = InputEngine::new(EngineConfig::default());
        engine.set_mode(InputMode::Hangul);
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };

        let mut out = String::new();
        for code in ["KeyW", "KeyH", "KeyG", "KeyD", "KeyK", "KeyW", "KeyU"] {
            out.push_str(&engine.on_key_down(sc(code), 0, none).committed);
        }
        assert_eq!(engine.composing(), Some('져'));

        // Raw Shift press before typing twin consonant 'ㅆ' (Shift+KeyT)
        assert!(engine.will_handle_key_down(SC_LSHIFT, VK_SHIFT, shift));
        let raw_shift = engine.on_key_down(SC_LSHIFT, VK_SHIFT, shift);
        assert!(raw_shift.consumed);
        assert_eq!(raw_shift.committed, "");
        assert_eq!(raw_shift.composing, Some('져'));

        out.push_str(&engine.on_key_down(sc("KeyT"), 0, shift).committed);
        assert_eq!(engine.composing(), Some('졌'));

        for code in ["KeyE", "KeyK"] {
            out.push_str(&engine.on_key_down(sc(code), 0, none).committed);
        }
        if let Some(ch) = engine.flush() {
            out.push(ch);
        }
        assert_eq!(out, "좋아졌다");
    }

    #[test]
    fn shift_press_when_not_composing_passes_through() {
        let mut engine = InputEngine::new(EngineConfig::default());
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        assert!(!engine.will_handle_key_down(SC_LSHIFT, VK_SHIFT, shift));
        assert!(!engine.on_key_down(SC_LSHIFT, VK_SHIFT, shift).consumed);

        engine.set_mode(InputMode::Hangul);
        assert!(!engine.will_handle_key_down(SC_RSHIFT, VK_RSHIFT, shift));
        assert!(!engine.on_key_down(SC_RSHIFT, VK_RSHIFT, shift).consumed);
    }
}
