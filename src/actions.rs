use std::time::Duration;

use enigo::{Direction, Enigo, Key, Keyboard};

use crate::config::{Button, Step};

pub fn numpad(enigo: &mut Enigo, name: &str) -> Result<(), String> {
    let key = match name {
        "0" => Key::Numpad0,
        "1" => Key::Numpad1,
        "2" => Key::Numpad2,
        "3" => Key::Numpad3,
        "4" => Key::Numpad4,
        "5" => Key::Numpad5,
        "6" => Key::Numpad6,
        "7" => Key::Numpad7,
        "8" => Key::Numpad8,
        "9" => Key::Numpad9,
        "+" => Key::Add,
        "-" => Key::Subtract,
        "*" => Key::Multiply,
        "/" => Key::Divide,
        "." => Key::Decimal,
        "enter" => Key::Return,
        "backspace" => Key::Backspace,
        "numlock" => Key::Numlock,
        "tab" => Key::Tab,
        _ => return Err(format!("Tombol numpad tidak dikenal: {name}")),
    };
    enigo.key(key, Direction::Click).map_err(|e| e.to_string())
}

pub fn parse_key(name: &str) -> Option<Key> {
    let lower = name.to_lowercase();
    Some(match lower.as_str() {
        "ctrl" => Key::Control,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "win" => Key::Meta,
        "enter" => Key::Return,
        "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "home" => Key::Home,
        "end" => Key::End,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "f24" => Key::F24,
        "volup" => Key::VolumeUp,
        "voldown" => Key::VolumeDown,
        "mute" => Key::VolumeMute,
        "playpause" => Key::MediaPlayPause,
        "next" => Key::MediaNextTrack,
        "prev" => Key::MediaPrevTrack,
        other => {
            let mut chars = other.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Key::Unicode(c),
                _ => return None,
            }
        }
    })
}

pub fn run(enigo: &mut Enigo, button: &Button) -> Result<(), String> {
    if !button.steps.is_empty() {
        return run_steps(enigo, &button.steps);
    }
    if let Some(target) = &button.open {
        return open_target(target);
    }
    if let Some(text) = &button.text {
        return enigo.text(text).map_err(|e| e.to_string());
    }
    if button.keys.is_empty() {
        return Err("Tombol ini belum punya aksi.".into());
    }
    press_keys(enigo, &button.keys)
}

/// Runs the steps of a multi-action button one after another.
pub fn run_steps(enigo: &mut Enigo, steps: &[Step]) -> Result<(), String> {
    for step in steps {
        match step {
            Step::Keys { keys } => press_keys(enigo, keys)?,
            Step::Text { text } => enigo.text(text).map_err(|e| e.to_string())?,
            Step::Open { open } => open_target(open)?,
            Step::Wait { ms } => std::thread::sleep(Duration::from_millis(*ms)),
        }
    }
    Ok(())
}

fn open_target(target: &str) -> Result<(), String> {
    open::that_detached(target).map_err(|e| format!("Gagal membuka {target}: {e}"))
}

/// Presses the keys together, then releases them in reverse order.
fn press_keys(enigo: &mut Enigo, names: &[String]) -> Result<(), String> {
    let keys = names
        .iter()
        .map(|n| parse_key(n).ok_or_else(|| format!("Nama tombol tidak dikenal: {n}")))
        .collect::<Result<Vec<_>, _>>()?;

    let mut held = Vec::new();
    let mut result = Ok(());
    for key in keys {
        result = enigo.key(key, Direction::Press);
        if result.is_err() {
            break;
        }
        held.push(key);
    }
    // Always release, so Ctrl or Win never stays stuck down.
    for key in held.into_iter().rev() {
        result = result.and(enigo.key(key, Direction::Release));
    }
    result.map_err(|e| e.to_string())
}
