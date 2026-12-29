const HANGUL_BASE: u32 = 0xAC00;

const CHO_CHARS: [char; 19] = [
    'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ',
    'ㅌ', 'ㅍ', 'ㅎ',
];

const JUNG_CHARS: [char; 21] = [
    'ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ', 'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ',
    'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ',
];

const JONG_CHARS: [char; 28] = [
    '\0', 'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ', 'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅀ',
    'ㅁ', 'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jamo {
    Consonant(u8), // choseong index 0..19
    Vowel(u8),     // jungseong index 0..21
}

pub fn qwerty_char_to_jamo(ch: char) -> Option<Jamo> {
    match ch {
        // Shifted twin consonants and vowels
        'R' => Some(Jamo::Consonant(1)),  // ㄲ
        'E' => Some(Jamo::Consonant(4)),  // ㄸ
        'Q' => Some(Jamo::Consonant(8)),  // ㅃ
        'T' => Some(Jamo::Consonant(10)), // ㅆ
        'W' => Some(Jamo::Consonant(13)), // ㅉ
        'O' => Some(Jamo::Vowel(3)),      // ㅒ
        'P' => Some(Jamo::Vowel(7)),      // ㅖ
        // Lowercase (and non-paired uppercase mapped to lowercase)
        'r' => Some(Jamo::Consonant(0)),               // ㄱ
        's' | 'S' => Some(Jamo::Consonant(2)),         // ㄴ
        'e' => Some(Jamo::Consonant(3)),               // ㄷ
        'f' | 'F' => Some(Jamo::Consonant(5)),         // ㄹ
        'a' | 'A' => Some(Jamo::Consonant(6)),         // ㅁ
        'q' => Some(Jamo::Consonant(7)),               // ㅂ
        't' => Some(Jamo::Consonant(9)),               // ㅅ
        'd' | 'D' => Some(Jamo::Consonant(11)),        // ㅇ
        'w' => Some(Jamo::Consonant(12)),              // ㅈ
        'c' | 'C' => Some(Jamo::Consonant(14)),        // ㅊ
        'z' | 'Z' => Some(Jamo::Consonant(15)),        // ㅋ
        'x' | 'X' => Some(Jamo::Consonant(16)),        // ㅌ
        'v' | 'V' => Some(Jamo::Consonant(17)),        // ㅍ
        'g' | 'G' => Some(Jamo::Consonant(18)),        // ㅎ
        'k' | 'K' => Some(Jamo::Vowel(0)),             // ㅏ
        'o' => Some(Jamo::Vowel(1)),                   // ㅐ
        'i' | 'I' => Some(Jamo::Vowel(2)),             // ㅑ
        'j' | 'J' => Some(Jamo::Vowel(4)),             // ㅓ
        'p' => Some(Jamo::Vowel(5)),                   // ㅔ
        'u' | 'U' => Some(Jamo::Vowel(6)),             // ㅕ
        'h' | 'H' => Some(Jamo::Vowel(8)),             // ㅗ
        'y' | 'Y' => Some(Jamo::Vowel(12)),            // ㅛ
        'n' | 'N' => Some(Jamo::Vowel(13)),            // ㅜ
        'b' | 'B' => Some(Jamo::Vowel(17)),            // ㅠ
        'm' | 'M' => Some(Jamo::Vowel(18)),            // ㅡ
        'l' | 'L' => Some(Jamo::Vowel(20)),            // ㅣ
        _ => None,
    }
}

fn cho_to_jong(cho: u8) -> Option<u8> {
    match cho {
        0 => Some(1),   // ㄱ
        1 => Some(2),   // ㄲ
        2 => Some(4),   // ㄴ
        3 => Some(7),   // ㄷ
        5 => Some(8),   // ㄹ
        6 => Some(16),  // ㅁ
        7 => Some(17),  // ㅂ
        9 => Some(19),  // ㅅ
        10 => Some(20), // ㅆ
        11 => Some(21), // ㅇ
        12 => Some(22), // ㅈ
        14 => Some(23), // ㅊ
        15 => Some(24), // ㅋ
        16 => Some(25), // ㅌ
        17 => Some(26), // ㅍ
        18 => Some(27), // ㅎ
        // ㄸ(4), ㅃ(8), ㅉ(13) cannot be jongseong
        _ => None,
    }
}

fn jong_to_cho(jong: u8) -> u8 {
    match jong {
        1 => 0,   // ㄱ
        2 => 1,   // ㄲ
        4 => 2,   // ㄴ
        7 => 3,   // ㄷ
        8 => 5,   // ㄹ
        16 => 6,  // ㅁ
        17 => 7,  // ㅂ
        19 => 9,  // ㅅ
        20 => 10, // ㅆ
        21 => 11, // ㅇ
        22 => 12, // ㅈ
        23 => 14, // ㅊ
        24 => 15, // ㅋ
        25 => 16, // ㅌ
        26 => 17, // ㅍ
        27 => 18, // ㅎ
        _ => unreachable!("non-single jong index {jong}"),
    }
}

fn combine_vowel(first: u8, second: u8) -> Option<u8> {
    match (first, second) {
        (8, 0) => Some(9),   // ㅗ + ㅏ -> ㅘ
        (8, 1) => Some(10),  // ㅗ + ㅐ -> ㅙ
        (8, 20) => Some(11), // ㅗ + ㅣ -> ㅚ
        (13, 4) => Some(14), // ㅜ + ㅓ -> ㅝ
        (13, 5) => Some(15), // ㅜ + ㅔ -> ㅞ
        (13, 20) => Some(16),// ㅜ + ㅣ -> ㅟ
        (18, 20) => Some(19),// ㅡ + ㅣ -> ㅢ
        _ => None,
    }
}

fn split_vowel(compound: u8) -> Option<u8> {
    match compound {
        9..=11 => Some(8),   // ㅘ/ㅙ/ㅚ -> ㅗ
        14..=16 => Some(13), // ㅝ/ㅞ/ㅟ -> ㅜ
        19 => Some(18),      // ㅢ -> ㅡ
        _ => None,
    }
}

fn combine_jong(first: u8, second_cho: u8) -> Option<u8> {
    match (first, second_cho) {
        (1, 9) => Some(3),   // ㄱ + ㅅ -> ㄳ
        (4, 12) => Some(5),  // ㄴ + ㅈ -> ㄵ
        (4, 18) => Some(6),  // ㄴ + ㅎ -> ㄶ
        (8, 0) => Some(9),   // ㄹ + ㄱ -> ㄺ
        (8, 6) => Some(10),  // ㄹ + ㅁ -> ㄻ
        (8, 7) => Some(11),  // ㄹ + ㅂ -> ㄼ
        (8, 9) => Some(12),  // ㄹ + ㅅ -> ㄽ
        (8, 16) => Some(13), // ㄹ + ㅌ -> ㄾ
        (8, 17) => Some(14), // ㄹ + ㅍ -> ㄿ
        (8, 18) => Some(15), // ㄹ + ㅎ -> ㅀ
        (17, 9) => Some(18), // ㅂ + ㅅ -> ㅄ
        _ => None,
    }
}

/// Returns `(remaining_jong, detached_cho)` when splitting a compound jongseong.
fn split_jong(compound: u8) -> Option<(u8, u8)> {
    match compound {
        3 => Some((1, 9)),   // ㄳ -> ㄱ, ㅅ
        5 => Some((4, 12)),  // ㄵ -> ㄴ, ㅈ
        6 => Some((4, 18)),  // ㄶ -> ㄴ, ㅎ
        9 => Some((8, 0)),   // ㄺ -> ㄹ, ㄱ
        10 => Some((8, 6)),  // ㄻ -> ㄹ, ㅁ
        11 => Some((8, 7)),  // ㄼ -> ㄹ, ㅂ
        12 => Some((8, 9)),  // ㄽ -> ㄹ, ㅅ
        13 => Some((8, 16)), // ㄾ -> ㄹ, ㅌ
        14 => Some((8, 17)), // ㄿ -> ㄹ, ㅍ
        15 => Some((8, 18)), // ㅀ -> ㄹ, ㅎ
        18 => Some((17, 9)), // ㅄ -> ㅂ, ㅅ
        _ => None,
    }
}

fn compose_syllable(cho: u8, jung: u8, jong: u8) -> char {
    let code = HANGUL_BASE + (u32::from(cho) * 21 + u32::from(jung)) * 28 + u32::from(jong);
    char::from_u32(code).expect("valid Hangul syllable scalar value")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum State {
    #[default]
    Empty,
    Cho(u8),
    JungOnly(u8),
    ChoJung { cho: u8, jung: u8 },
    ChoJungJong { cho: u8, jung: u8, jong: u8 },
}

#[derive(Debug, Clone, Default)]
pub struct HangulComposer {
    state: State,
}

impl HangulComposer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_composing(&self) -> bool {
        !matches!(self.state, State::Empty)
    }

    pub fn composing(&self) -> Option<char> {
        match self.state {
            State::Empty => None,
            State::Cho(c) => Some(CHO_CHARS[usize::from(c)]),
            State::JungOnly(j) => Some(JUNG_CHARS[usize::from(j)]),
            State::ChoJung { cho, jung } => Some(compose_syllable(cho, jung, 0)),
            State::ChoJungJong { cho, jung, jong } => Some(compose_syllable(cho, jung, jong)),
        }
    }

    pub fn flush(&mut self) -> Option<char> {
        let ch = self.composing();
        self.state = State::Empty;
        ch
    }

    pub fn reset(&mut self) {
        self.state = State::Empty;
    }

    /// Feeds a Dubeolsik jamo. Returns any newly committed character.
    pub fn push_jamo(&mut self, jamo: Jamo) -> Option<char> {
        match (self.state, jamo) {
            (State::Empty, Jamo::Consonant(c)) => {
                self.state = State::Cho(c);
                None
            }
            (State::Empty, Jamo::Vowel(v)) => {
                self.state = State::JungOnly(v);
                None
            }
            (State::Cho(c), Jamo::Vowel(v)) => {
                self.state = State::ChoJung { cho: c, jung: v };
                None
            }
            (State::Cho(prev), Jamo::Consonant(c)) => {
                self.state = State::Cho(c);
                Some(CHO_CHARS[usize::from(prev)])
            }
            (State::JungOnly(v1), Jamo::Vowel(v2)) => {
                if let Some(combined) = combine_vowel(v1, v2) {
                    self.state = State::JungOnly(combined);
                    None
                } else {
                    self.state = State::JungOnly(v2);
                    Some(JUNG_CHARS[usize::from(v1)])
                }
            }
            (State::JungOnly(v), Jamo::Consonant(c)) => {
                self.state = State::Cho(c);
                Some(JUNG_CHARS[usize::from(v)])
            }
            (State::ChoJung { cho, jung }, Jamo::Vowel(v2)) => {
                if let Some(combined) = combine_vowel(jung, v2) {
                    self.state = State::ChoJung {
                        cho,
                        jung: combined,
                    };
                    None
                } else {
                    let committed = compose_syllable(cho, jung, 0);
                    self.state = State::JungOnly(v2);
                    Some(committed)
                }
            }
            (State::ChoJung { cho, jung }, Jamo::Consonant(c)) => {
                if let Some(jong) = cho_to_jong(c) {
                    self.state = State::ChoJungJong { cho, jung, jong };
                    None
                } else {
                    let committed = compose_syllable(cho, jung, 0);
                    self.state = State::Cho(c);
                    Some(committed)
                }
            }
            (State::ChoJungJong { cho, jung, jong }, Jamo::Consonant(c)) => {
                if let Some(combined) = combine_jong(jong, c) {
                    self.state = State::ChoJungJong {
                        cho,
                        jung,
                        jong: combined,
                    };
                    None
                } else {
                    let committed = compose_syllable(cho, jung, jong);
                    self.state = State::Cho(c);
                    Some(committed)
                }
            }
            (State::ChoJungJong { cho, jung, jong }, Jamo::Vowel(v)) => {
                if let Some((rem_jong, next_cho)) = split_jong(jong) {
                    let committed = compose_syllable(cho, jung, rem_jong);
                    self.state = State::ChoJung {
                        cho: next_cho,
                        jung: v,
                    };
                    Some(committed)
                } else {
                    let committed = compose_syllable(cho, jung, 0);
                    self.state = State::ChoJung {
                        cho: jong_to_cho(jong),
                        jung: v,
                    };
                    Some(committed)
                }
            }
        }
    }

    /// Removes one jamo from the active composition. Returns `true` if handled.
    pub fn backspace(&mut self) -> bool {
        match self.state {
            State::Empty => false,
            State::Cho(_) => {
                self.state = State::Empty;
                true
            }
            State::JungOnly(v) => {
                if let Some(base) = split_vowel(v) {
                    self.state = State::JungOnly(base);
                } else {
                    self.state = State::Empty;
                }
                true
            }
            State::ChoJung { cho, jung } => {
                if let Some(base) = split_vowel(jung) {
                    self.state = State::ChoJung { cho, jung: base };
                } else {
                    self.state = State::Cho(cho);
                }
                true
            }
            State::ChoJungJong { cho, jung, jong } => {
                if let Some((rem, _)) = split_jong(jong) {
                    self.state = State::ChoJungJong {
                        cho,
                        jung,
                        jong: rem,
                    };
                } else {
                    self.state = State::ChoJung { cho, jung };
                }
                true
            }
        }
    }
}

pub fn jong_char_for_debug(jong: u8) -> Option<char> {
    JONG_CHARS.get(usize::from(jong)).copied().filter(|&c| c != '\0')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_qwerty(s: &str) -> String {
        let mut composer = HangulComposer::new();
        let mut out = String::new();
        for ch in s.chars() {
            if let Some(j) = qwerty_char_to_jamo(ch) {
                if let Some(c) = composer.push_jamo(j) {
                    out.push(c);
                }
            } else {
                if let Some(c) = composer.flush() {
                    out.push(c);
                }
                out.push(ch);
            }
        }
        if let Some(c) = composer.flush() {
            out.push(c);
        }
        out
    }

    #[test]
    fn basic_words() {
        assert_eq!(type_qwerty("gksrmf"), "한글");
        assert_eq!(type_qwerty("dkssudgktpdy"), "안녕하세요");
    }

    #[test]
    fn compound_vowels() {
        assert_eq!(type_qwerty("dhk"), "와");
        assert_eq!(type_qwerty("dho"), "왜");
        assert_eq!(type_qwerty("dhl"), "외");
        assert_eq!(type_qwerty("dnj"), "워");
        assert_eq!(type_qwerty("dnp"), "웨");
        assert_eq!(type_qwerty("dnl"), "위");
        assert_eq!(type_qwerty("dml"), "의");
    }

    #[test]
    fn compound_finals_and_splitting() {
        assert_eq!(type_qwerty("ekfr"), "닭");
        assert_eq!(type_qwerty("ekfrk"), "달가");
        assert_eq!(type_qwerty("rkqt"), "값");
        assert_eq!(type_qwerty("rkqtl"), "갑시");
    }

    #[test]
    fn non_final_consonants_commit_previous() {
        assert_eq!(type_qwerty("rkEk"), "가따");
        assert_eq!(type_qwerty("rkQk"), "가빠");
        assert_eq!(type_qwerty("rkWk"), "가짜");
    }

    #[test]
    fn shifted_double_consonants_and_vowels() {
        assert_eq!(type_qwerty("Rkwk"), "까자");
        assert_eq!(type_qwerty("dO"), "얘");
        assert_eq!(type_qwerty("dP"), "예");
    }

    #[test]
    fn backspace_decomposes_step_by_step() {
        let mut c = HangulComposer::new();
        for ch in "ekfr".chars() {
            assert!(c.push_jamo(qwerty_char_to_jamo(ch).unwrap()).is_none());
        }
        assert_eq!(c.composing(), Some('닭'));
        assert!(c.backspace());
        assert_eq!(c.composing(), Some('달'));
        assert!(c.backspace());
        assert_eq!(c.composing(), Some('다'));
        assert!(c.backspace());
        assert_eq!(c.composing(), Some('ㄷ'));
        assert!(c.backspace());
        assert_eq!(c.composing(), None);
        assert!(!c.backspace());

        // Compound vowel decomposition: 와 -> 오 -> ㅇ -> None
        for ch in "dhk".chars() {
            assert!(c.push_jamo(qwerty_char_to_jamo(ch).unwrap()).is_none());
        }
        assert_eq!(c.composing(), Some('와'));
        assert!(c.backspace());
        assert_eq!(c.composing(), Some('오'));
        assert!(c.backspace());
        assert_eq!(c.composing(), Some('ㅇ'));
        assert!(c.backspace());
        assert_eq!(c.composing(), None);
    }
}
