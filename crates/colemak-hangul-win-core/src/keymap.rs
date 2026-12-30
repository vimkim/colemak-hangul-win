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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutRemap {
    pub qwerty_vk: u16,
    pub target_vk: u16,
    pub target_scancode: u16,
}

fn base_char_to_vk(ch: char) -> Option<u16> {
    match ch {
        'a'..='z' => Some(u16::from(ch as u8 - b'a') + 0x41),
        ';' => Some(0xBA), // VK_OEM_1
        _ => None,
    }
}

/// Derives the Colemak `VK_*`/scancode remap for `Ctrl`/`Alt`/`Win` shortcuts from the SSOT.
///
/// Matches `KBDCMK.DLL` and `colemakp.dll`: only the 17 Colemak letter/semicolon keys differ
/// from QWERTY, leaving all 13 `colemakp` number/bracket swaps untouched.
pub fn shortcut_remap_by_scancode(scancode: u16, profile: Profile) -> Option<ShortcutRemap> {
    if matches!(profile, Profile::Qwerty) {
        return None;
    }
    let mapping = mapping_by_scancode(scancode)?;
    if mapping.colemak == mapping.qwerty {
        return None;
    }
    let qwerty_vk = base_char_to_vk(mapping.qwerty.0)?;
    let target_vk = base_char_to_vk(mapping.colemak.0)?;
    let target_scancode = KEYS.iter().find(|k| k.qwerty.0 == mapping.colemak.0)?.scancode;
    Some(ShortcutRemap {
        qwerty_vk,
        target_vk,
        target_scancode,
    })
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

    #[test]
    fn shortcut_remap_has_exact_17_key_bijection_for_colemak_and_colemakp() {
        for profile in [Profile::Colemak, Profile::Colemakp] {
            let mut count = 0usize;
            let mut src_vks = BTreeSet::new();
            let mut dst_vks = BTreeSet::new();
            let mut dst_scs = BTreeSet::new();
            for key in &KEYS {
                if let Some(remap) = shortcut_remap_by_scancode(key.scancode, profile) {
                    count += 1;
                    src_vks.insert(remap.qwerty_vk);
                    dst_vks.insert(remap.target_vk);
                    dst_scs.insert(remap.target_scancode);
                }
            }
            assert_eq!(count, 17, "profile {profile:?}");
            assert_eq!(src_vks.len(), 17, "profile {profile:?}");
            assert_eq!(dst_vks, src_vks, "profile {profile:?} must be a bijection");
            assert_eq!(dst_scs.len(), 17, "profile {profile:?}");
        }

        let qwerty_count = KEYS
            .iter()
            .filter(|k| shortcut_remap_by_scancode(k.scancode, Profile::Qwerty).is_some())
            .count();
        assert_eq!(qwerty_count, 0);
    }

    #[test]
    fn shortcut_remap_spot_checks() {
        assert_eq!(
            shortcut_remap_by_scancode(0x21, Profile::Colemakp), // KeyF -> T
            Some(ShortcutRemap {
                qwerty_vk: 0x46,
                target_vk: 0x54,
                target_scancode: 0x14,
            })
        );
        assert_eq!(
            shortcut_remap_by_scancode(0x14, Profile::Colemakp), // KeyT -> G
            Some(ShortcutRemap {
                qwerty_vk: 0x54,
                target_vk: 0x47,
                target_scancode: 0x22,
            })
        );
        assert_eq!(
            shortcut_remap_by_scancode(0x19, Profile::Colemakp), // KeyP -> ;
            Some(ShortcutRemap {
                qwerty_vk: 0x50,
                target_vk: 0xBA,
                target_scancode: 0x27,
            })
        );
        assert_eq!(
            shortcut_remap_by_scancode(0x27, Profile::Colemakp), // Semicolon -> O
            Some(ShortcutRemap {
                qwerty_vk: 0xBA,
                target_vk: 0x4F,
                target_scancode: 0x18,
            })
        );

        for unchanged in [
            "KeyC",
            "KeyV",
            "Digit1",
            "BracketLeft",
            "BracketRight",
            "Backquote",
        ] {
            let sc = scancode_for_code(unchanged).unwrap();
            assert_eq!(
                shortcut_remap_by_scancode(sc, Profile::Colemakp),
                None,
                "{unchanged} must not be remapped for shortcuts"
            );
        }
    }
}
