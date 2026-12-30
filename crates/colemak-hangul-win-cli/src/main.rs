use std::env;
use std::process::ExitCode;

use colemak_hangul_win_core::engine::{SC_BACKSPACE, SC_CAPSLOCK, SC_RALT, VK_HANGUL, VK_RMENU};
use colemak_hangul_win_core::{EngineConfig, InputEngine, InputMode, Modifiers, Profile, SPEC_VERSION, keymap};

fn parse_profile(s: &str) -> Option<Profile> {
    match s {
        "qwerty" => Some(Profile::Qwerty),
        "colemak" => Some(Profile::Colemak),
        "colemakp" => Some(Profile::Colemakp),
        _ => None,
    }
}

fn parse_mode(s: &str) -> Option<InputMode> {
    match s {
        "en" | "english" => Some(InputMode::English),
        "ko" | "hangul" => Some(InputMode::Hangul),
        _ => None,
    }
}

fn cmd_keymap(args: &[String]) -> ExitCode {
    let mut profile = Profile::Colemakp;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--profile" {
            let Some(val) = args.get(i + 1) else {
                eprintln!("error: --profile requires a value (qwerty|colemak|colemakp)");
                return ExitCode::FAILURE;
            };
            let Some(p) = parse_profile(val) else {
                eprintln!("error: unknown profile {val:?}");
                return ExitCode::FAILURE;
            };
            profile = p;
            i += 2;
        } else {
            eprintln!("error: unexpected argument {:?}", args[i]);
            return ExitCode::FAILURE;
        }
    }

    println!("colemak-hangul-win keymap (spec v{SPEC_VERSION}, profile={profile:?}, 47 keys)");
    println!("{:<14} {:<10} {:<10} {:<10}", "Code", "ScanCode", "Base", "Shift");
    for k in &keymap::KEYS {
        let (b, s) = profile.pair(k);
        println!("{:<14} {:#06x}     {:<10} {:<10}", k.code, k.scancode, b, s);
    }
    ExitCode::SUCCESS
}

fn cmd_simulate(args: &[String]) -> ExitCode {
    let mut profile = Profile::Colemakp;
    let mut mode = InputMode::English;
    let mut capslock_as_backspace = false;
    let mut tokens: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--profile" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("error: --profile requires a value");
                    return ExitCode::FAILURE;
                };
                let Some(p) = parse_profile(val) else {
                    eprintln!("error: unknown profile {val:?}");
                    return ExitCode::FAILURE;
                };
                profile = p;
                i += 2;
            }
            "--mode" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("error: --mode requires a value (en|ko)");
                    return ExitCode::FAILURE;
                };
                let Some(m) = parse_mode(val) else {
                    eprintln!("error: unknown mode {val:?}");
                    return ExitCode::FAILURE;
                };
                mode = m;
                i += 2;
            }
            "--capslock-to-backspace" => {
                capslock_as_backspace = true;
                i += 1;
            }
            other => {
                for part in other.split(',').filter(|s| !s.is_empty()) {
                    tokens.push(part.to_string());
                }
                i += 1;
            }
        }
    }

    let mut engine = InputEngine::new(EngineConfig {
        profile,
        capslock_as_backspace,
    });
    engine.set_mode(mode);

    let mut output = String::new();
    for tok in &tokens {
        let mut mods = Modifiers::default();
        let mut key_name = tok.as_str();
        while let Some((prefix, rest)) = key_name.split_once('+') {
            match prefix.to_ascii_lowercase().as_str() {
                "shift" => mods.shift = true,
                "ctrl" => mods.ctrl = true,
                "alt" => mods.alt = true,
                "win" => mods.win = true,
                "caps" | "capslock" => mods.caps_lock = true,
                _ => {
                    eprintln!("error: unknown modifier {prefix:?} in token {tok:?}");
                    return ExitCode::FAILURE;
                }
            }
            key_name = rest;
        }

        let action = match key_name {
            "AltRight" | "RAlt" => {
                let action = engine.on_key_down(SC_RALT, VK_RMENU, mods);
                let _ = engine.on_key_up(SC_RALT, VK_RMENU);
                action
            }
            "Hangul" | "VK_HANGUL" => engine.on_key_down(0, VK_HANGUL, mods),
            "Backspace" => engine.on_key_down(SC_BACKSPACE, 0x08, mods),
            "CapsLock" => engine.on_key_down(SC_CAPSLOCK, 0x14, mods),
            "Space" => {
                let mut a = engine.on_key_down(0x39, 0x20, mods);
                if !a.consumed {
                    a.committed.push(' ');
                }
                a
            }
            code => {
                let Some(sc) = keymap::scancode_for_code(code) else {
                    eprintln!("error: unknown key code {code:?}");
                    return ExitCode::FAILURE;
                };
                engine.on_key_down(sc, 0, mods)
            }
        };

        output.push_str(&action.committed);
        println!(
            "{:<18} mode={:<7} committed={:?} composing={:?}",
            tok,
            format!("{:?}", engine.mode()),
            action.committed,
            action.composing
        );
    }

    if let Some(tail) = engine.flush() {
        output.push(tail);
    }
    println!("Final output: {output}");
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: colemak-hangul-win-cli <keymap|simulate> [options]");
        return ExitCode::FAILURE;
    };
    match cmd {
        "keymap" => cmd_keymap(&args[1..]),
        "simulate" => cmd_simulate(&args[1..]),
        other => {
            eprintln!("error: unknown subcommand {other:?} (expected keymap|simulate)");
            ExitCode::FAILURE
        }
    }
}
