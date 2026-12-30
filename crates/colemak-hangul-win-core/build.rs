use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[derive(Deserialize)]
struct Spec {
    version: String,
    keys: Vec<KeyEntry>,
}

#[derive(Deserialize)]
struct KeyEntry {
    code: String,
    scancode: String,
    qwerty: LayerPair,
    colemak: LayerPair,
    colemakp: LayerPair,
}

#[derive(Deserialize)]
struct LayerPair {
    base: String,
    shift: String,
}

fn parse_single_char(value: &str, label: &str) -> char {
    let mut chars = value.chars();
    let ch = chars
        .next()
        .unwrap_or_else(|| panic!("{label}: expected 1 char, got empty string"));
    assert!(
        chars.next().is_none(),
        "{label}: expected 1 char, got {value:?}"
    );
    ch
}

fn parse_hex_scancode(value: &str, code: &str) -> u16 {
    let stripped = value
        .strip_prefix("0x")
        .unwrap_or_else(|| panic!("{code}: invalid scancode {value:?}"));
    u16::from_str_radix(stripped, 16)
        .unwrap_or_else(|e| panic!("{code}: invalid hex scancode {value:?}: {e}"))
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR missing");
    let spec_path = Path::new(&manifest_dir).join("../../spec/colemakp.json");
    println!("cargo:rerun-if-changed={}", spec_path.display());

    let raw = fs::read_to_string(&spec_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", spec_path.display()));
    let spec: Spec = serde_json::from_str(&raw).expect("failed to parse spec/colemakp.json");
    assert_eq!(
        spec.keys.len(),
        47,
        "expected 47 ANSI-104 printable keys in spec/colemakp.json"
    );

    let mut out = String::new();
    writeln!(out, "pub const SPEC_VERSION: &str = {:?};", spec.version).unwrap();
    writeln!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct KeyMapping {{\n    pub code: &'static str,\n    pub scancode: u16,\n    pub qwerty: (char, char),\n    pub colemak: (char, char),\n    pub colemakp: (char, char),\n}}"
    )
    .unwrap();
    writeln!(out, "pub const KEYS: [KeyMapping; 47] = [").unwrap();
    for k in &spec.keys {
        let sc = parse_hex_scancode(&k.scancode, &k.code);
        let qw_b = parse_single_char(&k.qwerty.base, &format!("{}.qwerty.base", k.code));
        let qw_s = parse_single_char(&k.qwerty.shift, &format!("{}.qwerty.shift", k.code));
        let cm_b = parse_single_char(&k.colemak.base, &format!("{}.colemak.base", k.code));
        let cm_s = parse_single_char(&k.colemak.shift, &format!("{}.colemak.shift", k.code));
        let cp_b = parse_single_char(&k.colemakp.base, &format!("{}.colemakp.base", k.code));
        let cp_s = parse_single_char(&k.colemakp.shift, &format!("{}.colemakp.shift", k.code));
        writeln!(
            out,
            "    KeyMapping {{ code: {:?}, scancode: {sc:#04x}, qwerty: ({qw_b:?}, {qw_s:?}), colemak: ({cm_b:?}, {cm_s:?}), colemakp: ({cp_b:?}, {cp_s:?}) }},",
            k.code
        )
        .unwrap();
    }
    writeln!(out, "];").unwrap();

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR missing");
    let dest = Path::new(&out_dir).join("keymap_generated.rs");
    fs::write(&dest, out).unwrap_or_else(|e| panic!("failed to write {}: {e}", dest.display()));
}
