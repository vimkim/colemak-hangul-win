include!(concat!(env!("OUT_DIR"), "/keymap_generated.rs"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Qwerty,
    Colemak,
    Colemakp,
}

impl Profile {
    pub fn pair(self, mapping: &KeyMapping) -> (char, char) {
        match self {
            Profile::Qwerty => mapping.qwerty,
            Profile::Colemak => mapping.colemak,
            Profile::Colemakp => mapping.colemakp,
        }
    }
}

pub fn mapping_by_scancode(scancode: u16) -> Option<&'static KeyMapping> {
    KEYS.iter().find(|k| k.scancode == scancode)
}

pub fn mapping_by_code(code: &str) -> Option<&'static KeyMapping> {
    KEYS.iter().find(|k| k.code == code)
}

pub fn lookup_by_scancode(scancode: u16, shift: bool, profile: Profile) -> Option<char> {
    let mapping = mapping_by_scancode(scancode)?;
    let (base, shifted) = profile.pair(mapping);
    Some(if shift { shifted } else { base })
}

pub fn lookup_by_code(code: &str, shift: bool, profile: Profile) -> Option<char> {
    let mapping = mapping_by_code(code)?;
    let (base, shifted) = profile.pair(mapping);
    Some(if shift { shifted } else { base })
}

pub fn scancode_for_code(code: &str) -> Option<u16> {
    mapping_by_code(code).map(|k| k.scancode)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn spec_has_complete_ascii_bijection() {
        let expected: BTreeSet<char> = (0x21u8..=0x7e).map(char::from).collect();
        for profile in [Profile::Qwerty, Profile::Colemak, Profile::Colemakp] {
            let mut seen = BTreeSet::new();
            for key in &KEYS {
                let (b, s) = profile.pair(key);
                seen.insert(b);
                seen.insert(s);
            }
            assert_eq!(seen, expected, "profile {profile:?} must cover all 94 ASCII chars");
        }
    }

    #[test]
    fn colemakp_swaps_exact_13_keys_relative_to_colemak() {
        let mut swapped_codes = Vec::new();
        for key in &KEYS {
            if key.colemakp != key.colemak {
                assert_eq!(key.colemakp.0, key.colemak.1, "{}", key.code);
                assert_eq!(key.colemakp.1, key.colemak.0, "{}", key.code);
                swapped_codes.push(key.code);
            }
        }
        assert_eq!(swapped_codes.len(), 13);
        assert_eq!(
            swapped_codes,
            vec![
                "Backquote",
                "Digit1",
                "Digit2",
                "Digit3",
                "Digit4",
                "Digit5",
                "Digit6",
                "Digit7",
                "Digit8",
                "Digit9",
                "Digit0",
                "BracketLeft",
                "BracketRight",
            ]
        );
    }

    #[test]
    fn colemakp_spot_checks() {
        assert_eq!(lookup_by_code("Digit1", false, Profile::Colemakp), Some('!'));
        assert_eq!(lookup_by_code("Digit1", true, Profile::Colemakp), Some('1'));
        assert_eq!(lookup_by_code("BracketLeft", false, Profile::Colemakp), Some('{'));
        assert_eq!(lookup_by_code("BracketLeft", true, Profile::Colemakp), Some('['));
        assert_eq!(lookup_by_code("BracketRight", false, Profile::Colemakp), Some('}'));
        assert_eq!(lookup_by_code("BracketRight", true, Profile::Colemakp), Some(']'));
        assert_eq!(lookup_by_code("KeyK", false, Profile::Colemakp), Some('e'));
        assert_eq!(lookup_by_code("KeyE", false, Profile::Colemakp), Some('f'));
        assert_eq!(lookup_by_code("KeyP", false, Profile::Colemakp), Some(';'));
        assert_eq!(lookup_by_code("Semicolon", false, Profile::Colemakp), Some('o'));
    }
}
