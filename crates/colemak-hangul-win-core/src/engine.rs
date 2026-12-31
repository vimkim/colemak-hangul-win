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
pub const SC_SPACE: u16 = 0x39;
pub const SC_CAPSLOCK: u16 = 0x3a;
pub const SC_HANGUL: u16 = 0x72;
pub const SC_HANGUL_PS2: u16 = 0xf2;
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
}

impl InputEngine {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            mode: InputMode::English,
            hangul: HangulComposer::new(),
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
    }

    fn is_right_alt(scancode: u16, vk: u16) -> bool {
        scancode == SC_RALT || vk == VK_RMENU
    }

    fn is_hangul_key(scancode: u16, vk: u16) -> bool {
        vk == VK_HANGUL || matches!(scancode, SC_HANGUL | 0xe072 | SC_HANGUL_PS2 | 0xe0f2)
    }

    fn is_shift_key(scancode: u16, vk: u16) -> bool {
        matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT) || matches!(scancode, SC_LSHIFT | SC_RSHIFT)
    }

    /// Read-only predicate for TSF `OnTestKeyDown` so state is never mutated twice.
    pub fn will_handle_key_down(&self, scancode: u16, vk: u16, mods: Modifiers) -> bool {
        if Self::is_hangul_key(scancode, vk) {
            return true;
        }
        if Self::is_right_alt(scancode, vk) && !mods.ctrl && !mods.win {
            return true;
        }
        if mods.ctrl || mods.alt || mods.win {
            return false;
        }
        if scancode == SC_SPACE && self.hangul.is_composing() {
            return true;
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

    /// Returns `true` if a key-down that `will_handle_key_down` passes through
    /// should flush an active Hangul composition before reaching the host app
    /// (e.g. `Ctrl+*`, `Alt+*`, `Win+*`, arrows, `Enter`, `Delete`, `Home`, `End`, `Tab`, `Esc`).
    ///
    /// In TSF, returning `FALSE` from `OnTestKeyDown` skips `OnKeyDown`, so hosts
    /// that do not terminate composition on shortcuts like `Ctrl+A` (e.g. Qt6 /
    /// KakaoTalk) would otherwise leave `hangul` composing and cause a following
    /// `Backspace` to be eaten instead of deleting the selection.
    pub fn should_flush_on_passthrough_key_down(
        &self,
        scancode: u16,
        vk: u16,
        mods: Modifiers,
    ) -> bool {
        if !self.hangul.is_composing() || self.will_handle_key_down(scancode, vk, mods) {
            return false;
        }
        !(scancode == SC_CAPSLOCK && !mods.ctrl && !mods.alt && !mods.win)
    }

    /// Stateless predicate for TSF `OnTestKeyUp` so `Right Alt` / Hangul key releases
    /// are always consumed and never activate the host window's menu bar.
    pub fn will_handle_key_up(&self, scancode: u16, vk: u16) -> bool {
        Self::is_right_alt(scancode, vk) || Self::is_hangul_key(scancode, vk)
    }

    pub fn on_key_down(&mut self, scancode: u16, vk: u16, mods: Modifiers) -> KeyAction {
        self.on_key_down_with_repeat(scancode, vk, mods, false)
    }

    /// Processes a key-down using Windows hardware `lParam` bit 30 (`is_repeat`) to ignore
    /// auto-repeat without maintaining sticky key-up state.
    pub fn on_key_down_with_repeat(
        &mut self,
        scancode: u16,
        vk: u16,
        mods: Modifiers,
        is_repeat: bool,
    ) -> KeyAction {
        if Self::is_hangul_key(scancode, vk)
            || (Self::is_right_alt(scancode, vk) && !mods.ctrl && !mods.win)
        {
            if is_repeat {
                return KeyAction {
                    committed: String::new(),
                    composing: self.hangul.composing(),
                    consumed: true,
                    pass_backspace: false,
                };
            }
            let committed = self.toggle_mode().into_iter().collect();
            return KeyAction {
                committed,
                composing: None,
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

        // Consume Space while composing so classic Win32 Edit controls (e.g. KakaoTalk
        // login email box) cannot receive WM_CHAR(' ') before the Hangul syllable commits.
        if scancode == SC_SPACE && self.hangul.is_composing() {
            let mut committed = String::new();
            if let Some(flushed) = self.hangul.flush() {
                committed.push(flushed);
            }
            committed.push(' ');
            return KeyAction {
                committed,
                composing: None,
                consumed: true,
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
                let Some(mapping) = keymap::mapping_by_scancode(scancode) else {
                    let flushed = self.hangul.flush();
                    return KeyAction {
                        committed: flushed.into_iter().collect(),
                        composing: None,
                        consumed: false,
                        pass_backspace: false,
                    };
                };
                let qwerty_ch = if mods.shift {
                    mapping.qwerty.1
                } else {
                    mapping.qwerty.0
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
                    let ch = if self.config.profile == Profile::Colemakp
                        && mapping.colemakp != mapping.colemak
                    {
                        if mods.shift {
                            mapping.colemakp.1
                        } else {
                            mapping.colemakp.0
                        }
                    } else {
                        qwerty_ch
                    };
                    let mut committed = String::new();
                    if let Some(flushed) = self.hangul.flush() {
                        committed.push(flushed);
                    }
                    committed.push(ch);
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

    /// Statelessly consumes `Right Alt` / Hangul key-up events so the host window's
    /// menu bar is never activated and missed key-ups can never wedge toggling.
    pub fn on_key_up(&mut self, scancode: u16, vk: u16) -> KeyAction {
        if Self::is_right_alt(scancode, vk) || Self::is_hangul_key(scancode, vk) {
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
    fn right_alt_toggles_statelessly_even_if_key_up_is_missed() {
        let mut engine = InputEngine::new(EngineConfig::default());
        assert_eq!(engine.mode(), InputMode::English);

        let ralt_mods = Modifiers {
            alt: true,
            ..Modifiers::default()
        };
        assert!(engine.will_handle_key_down(SC_RALT, VK_RMENU, ralt_mods));

        // First press toggles English -> Hangul (no key-up sent).
        let down1 = engine.on_key_down_with_repeat(SC_RALT, VK_RMENU, ralt_mods, false);
        assert!(down1.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        // Hardware auto-repeat (lParam bit 30 == 1) must NOT toggle.
        let repeat = engine.on_key_down_with_repeat(SC_RALT, VK_RMENU, ralt_mods, true);
        assert!(repeat.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        // Next non-repeat press toggles Hangul -> English even though previous key-up was missed.
        let down2 = engine.on_key_down_with_repeat(SC_RALT, VK_RMENU, ralt_mods, false);
        assert!(down2.consumed);
        assert_eq!(engine.mode(), InputMode::English);

        // Key-up for Right Alt and Hangul key (0x72 / 0x15) are consumed statelessly.
        assert!(engine.will_handle_key_up(SC_RALT, VK_RMENU));
        assert!(engine.on_key_up(SC_RALT, VK_RMENU).consumed);
        assert!(engine.will_handle_key_up(SC_HANGUL, VK_HANGUL));
        assert!(engine.on_key_up(SC_HANGUL, VK_HANGUL).consumed);
        assert!(!engine.will_handle_key_up(sc("KeyX"), 0));

        // Ctrl+Right Alt (AltGr-like chord) must NOT toggle.
        let ctrl_ralt = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::default()
        };
        assert!(!engine.will_handle_key_down(SC_RALT, VK_RMENU, ctrl_ralt));

        // Left Alt (scancode 0x38, VK_LMENU 0xA4) must pass through untouched.
        assert!(!engine.will_handle_key_down(0x38, 0xA4, ralt_mods));
        assert!(!engine.on_key_down(0x38, 0xA4, ralt_mods).consumed);

        // Hangul hardware scancode 0x72 / 0xe072 toggles cleanly.
        assert!(engine.will_handle_key_down(SC_HANGUL, 0, Modifiers::default()));
        assert!(engine.on_key_down_with_repeat(SC_HANGUL, 0, Modifiers::default(), false).consumed);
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
    fn will_handle_key_up_is_stateless_for_toggle_keys() {
        let engine = InputEngine::new(EngineConfig::default());
        assert!(engine.will_handle_key_up(SC_RALT, VK_RMENU));
        assert!(engine.will_handle_key_up(0, VK_HANGUL));
        assert!(engine.will_handle_key_up(SC_HANGUL, 0));
        assert!(!engine.will_handle_key_up(sc("KeyX"), 0));
        assert!(!engine.will_handle_key_up(0x38, 0xA4));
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

    #[test]
    fn space_while_composing_commits_hangul_then_space() {
        let mut engine = InputEngine::new(EngineConfig::default());
        engine.set_mode(InputMode::Hangul);
        let none = Modifiers::default();

        // Not composing: Space passes through.
        assert!(!engine.will_handle_key_down(SC_SPACE, 0x20, none));
        assert!(!engine.on_key_down(SC_SPACE, 0x20, none).consumed);

        // Compose '한' then press Space -> commits "한 " atomically.
        for code in ["KeyG", "KeyK", "KeyS"] {
            engine.on_key_down(sc(code), 0, none);
        }
        assert_eq!(engine.composing(), Some('한'));
        assert!(engine.will_handle_key_down(SC_SPACE, 0x20, none));
        let act = engine.on_key_down(SC_SPACE, 0x20, none);
        assert!(act.consumed);
        assert_eq!(act.committed, "한 ");
        assert_eq!(act.composing, None);
        assert_eq!(engine.composing(), None);

        // Win+Space / Ctrl+Space while composing must pass through to OS/app.
        engine.on_key_down(sc("KeyG"), 0, none);
        assert_eq!(engine.composing(), Some('ㅎ'));
        let win = Modifiers {
            win: true,
            ..Modifiers::default()
        };
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        assert!(!engine.will_handle_key_down(SC_SPACE, 0x20, win));
        assert!(!engine.will_handle_key_down(SC_SPACE, 0x20, ctrl));
    }

    #[test]
    fn colemakp_hangul_inverts_13_swap_keys_and_preserves_semicolon() {
        let mut engine = InputEngine::new(EngineConfig {
            profile: Profile::Colemakp,
            capslock_as_backspace: false,
        });
        engine.set_mode(InputMode::Hangul);
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };

        let swaps = [
            ("Backquote", "~", "`"),
            ("Digit1", "!", "1"),
            ("Digit2", "@", "2"),
            ("Digit3", "#", "3"),
            ("Digit4", "$", "4"),
            ("Digit5", "%", "5"),
            ("Digit6", "^", "6"),
            ("Digit7", "&", "7"),
            ("Digit8", "*", "8"),
            ("Digit9", "(", "9"),
            ("Digit0", ")", "0"),
            ("BracketLeft", "{", "["),
            ("BracketRight", "}", "]"),
        ];
        for (code, exp_base, exp_shift) in swaps {
            assert_eq!(engine.on_key_down(sc(code), 0, none).committed, exp_base, "{code}");
            assert_eq!(engine.on_key_down(sc(code), 0, shift).committed, exp_shift, "Shift+{code}");
        }

        // Composing flush with inverted Digit1.
        for code in ["KeyG", "KeyK", "KeyS"] {
            engine.on_key_down(sc(code), 0, none);
        }
        assert_eq!(engine.on_key_down(sc("Digit1"), 0, none).committed, "한!");
        for code in ["KeyG", "KeyK", "KeyS"] {
            engine.on_key_down(sc(code), 0, none);
        }
        assert_eq!(engine.on_key_down(sc("Digit1"), 0, shift).committed, "한1");

        // Semicolon must stay ';' / ':' in Hangul mode (never Colemak 'o' / 'O').
        assert_eq!(engine.on_key_down(sc("Semicolon"), 0, none).committed, ";");
        assert_eq!(engine.on_key_down(sc("Semicolon"), 0, shift).committed, ":");
    }

    #[test]
    fn kbd101b_right_ctrl_vk_hangul_toggles_mode() {
        let mut engine = InputEngine::new(EngineConfig::default());
        assert_eq!(engine.mode(), InputMode::English);

        assert!(engine.will_handle_key_down(0xe01d, VK_HANGUL, Modifiers::default()));
        let down = engine.on_key_down_with_repeat(0xe01d, VK_HANGUL, Modifiers::default(), false);
        assert!(down.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        let repeat = engine.on_key_down_with_repeat(0xe01d, VK_HANGUL, Modifiers::default(), true);
        assert!(repeat.consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);

        assert!(engine.will_handle_key_up(0xe01d, VK_HANGUL));
        assert!(engine.on_key_up(0xe01d, VK_HANGUL).consumed);
        assert_eq!(engine.mode(), InputMode::Hangul);
    }

    #[test]
    fn ps2_hangul_scancodes_toggle_mode() {
        let mut engine = InputEngine::new(EngineConfig::default());
        for sc in [SC_HANGUL_PS2, 0xe0f2] {
            let before = engine.mode();
            assert!(engine.will_handle_key_down(sc, 0, Modifiers::default()));
            let down = engine.on_key_down_with_repeat(sc, 0, Modifiers::default(), false);
            assert!(down.consumed);
            assert_ne!(engine.mode(), before);
            assert!(engine.will_handle_key_up(sc, 0));
            assert!(engine.on_key_up(sc, 0).consumed);
        }
    }

    #[test]
    fn colemak_hangul_keeps_number_row_and_brackets_uninverted() {
        let mut engine = InputEngine::new(EngineConfig {
            profile: Profile::Colemak,
            capslock_as_backspace: false,
        });
        engine.set_mode(InputMode::Hangul);
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };

        assert_eq!(engine.on_key_down(sc("Digit1"), 0, none).committed, "1");
        assert_eq!(engine.on_key_down(sc("Digit1"), 0, shift).committed, "!");
        assert_eq!(engine.on_key_down(sc("BracketLeft"), 0, none).committed, "[");
        assert_eq!(engine.on_key_down(sc("BracketLeft"), 0, shift).committed, "{");
    }

    #[test]
    fn passthrough_key_down_flushes_composition_for_shortcuts_and_navigation() {
        let mut engine = InputEngine::new(EngineConfig::default());
        engine.set_mode(InputMode::Hangul);
        let none = Modifiers::default();
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let alt = Modifiers {
            alt: true,
            ..Modifiers::default()
        };

        for code in ["KeyD", "KeyK", "KeyS", "KeyS", "KeyU", "KeyD"] {
            engine.on_key_down(sc(code), 0, none);
        }
        assert_eq!(engine.composing(), Some('녕'));

        assert!(engine.should_flush_on_passthrough_key_down(0x1D, 0x11, ctrl));
        assert!(engine.should_flush_on_passthrough_key_down(sc("KeyA"), 'A' as u16, ctrl));
        assert!(engine.should_flush_on_passthrough_key_down(0x1C, 0x0D, none));
        assert!(engine.should_flush_on_passthrough_key_down(0xE04B, 0x25, none));
        assert!(engine.should_flush_on_passthrough_key_down(0xE053, 0x2E, none));

        assert!(!engine.should_flush_on_passthrough_key_down(SC_LSHIFT, VK_SHIFT, shift));
        assert!(!engine.should_flush_on_passthrough_key_down(SC_BACKSPACE, 0x08, none));
        assert!(!engine.should_flush_on_passthrough_key_down(SC_SPACE, 0x20, none));
        assert!(!engine.should_flush_on_passthrough_key_down(SC_RALT, VK_RMENU, alt));
        assert!(!engine.should_flush_on_passthrough_key_down(SC_CAPSLOCK, 0x14, none));

        assert_eq!(engine.flush(), Some('녕'));
        assert_eq!(engine.composing(), None);
        assert!(!engine.will_handle_key_down(SC_BACKSPACE, 0x08, none));
        assert!(!engine.should_flush_on_passthrough_key_down(sc("KeyA"), 'A' as u16, ctrl));
    }
}
