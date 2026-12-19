use std::path::Path;

use serde::{Deserialize, Serialize};

/// One shortcut button. Fill exactly one of `keys`, `open` or `text`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub label: String,
    /// Emoji shown on the button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Button color, for example "#3b6ef5".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Tab the button appears on. Empty means "Utama".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Keys pressed together, for example ["ctrl", "c"].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    /// Program, file, folder or website to open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<String>,
    /// Text to type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub port: u16,
    pub token: String,
    pub buttons: Vec<Button>,
}

pub fn load(path: &Path) -> Result<Config, String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Notepad may save a byte-order mark, which JSON does not allow.
    let config: Config =
        serde_json::from_str(data.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    if config.token.len() < 16 {
        return Err("token minimal 16 karakter".into());
    }
    Ok(config)
}

pub fn load_or_create(path: &Path) -> Result<Config, Box<dyn std::error::Error>> {
    if !path.exists() {
        std::fs::write(path, serde_json::to_string_pretty(&default_config()?)?)?;
    }
    Ok(load(path)?)
}

fn default_config() -> Result<Config, getrandom::Error> {
    let mut random = [0u8; 16];
    getrandom::fill(&mut random)?;

    let button = |page: &str, icon: &str, color: &str, label: &str| Button {
        label: label.into(),
        icon: Some(icon.into()),
        color: Some(color.into()),
        page: Some(page.into()),
        keys: Vec::new(),
        open: None,
        text: None,
    };
    let keys = |page: &str, icon: &str, color: &str, label: &str, keys: &[&str]| Button {
        keys: keys.iter().map(|k| k.to_string()).collect(),
        ..button(page, icon, color, label)
    };
    let open = |page: &str, icon: &str, color: &str, label: &str, target: &str| Button {
        open: Some(target.into()),
        ..button(page, icon, color, label)
    };

    Ok(Config {
        port: 8765,
        token: random.iter().map(|b| format!("{b:02x}")).collect(),
        buttons: vec![
            open("Utama", "🌐", "#2563eb", "Browser", "https://www.google.com"),
            open("Utama", "▶️", "#dc2626", "YouTube", "https://www.youtube.com"),
            open("Utama", "💬", "#16a34a", "WhatsApp", "https://web.whatsapp.com"),
            open("Utama", "📁", "#ca8a04", "Explorer", "explorer"),
            open("Utama", "📝", "#0891b2", "Notepad", "notepad"),
            open("Utama", "🧮", "#7c3aed", "Kalkulator", "calc"),
            keys("Utama", "📸", "#db2777", "Screenshot", &["win", "shift", "s"]),
            keys("Utama", "🖥️", "#475569", "Desktop", &["win", "d"]),
            keys("Utama", "📊", "#475569", "Task Manager", &["ctrl", "shift", "esc"]),
            keys("Media", "⏮️", "#4f46e5", "Sebelumnya", &["prev"]),
            keys("Media", "⏯️", "#4f46e5", "Play/Pause", &["playpause"]),
            keys("Media", "⏭️", "#4f46e5", "Berikutnya", &["next"]),
            keys("Media", "🔉", "#0f766e", "Volume -", &["voldown"]),
            keys("Media", "🔇", "#b91c1c", "Mute", &["mute"]),
            keys("Media", "🔊", "#0f766e", "Volume +", &["volup"]),
            keys("Edit", "📋", "#2563eb", "Copy", &["ctrl", "c"]),
            keys("Edit", "📌", "#16a34a", "Paste", &["ctrl", "v"]),
            keys("Edit", "↩️", "#ca8a04", "Undo", &["ctrl", "z"]),
            keys("Edit", "💾", "#7c3aed", "Simpan", &["ctrl", "s"]),
            keys("Edit", "🔀", "#475569", "Alt+Tab", &["alt", "tab"]),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_buttons_only_use_known_keys() {
        let config = default_config().unwrap();
        assert_eq!(config.token.len(), 32);
        for button in &config.buttons {
            for name in &button.keys {
                assert!(crate::actions::parse_key(name).is_some(), "{name}");
            }
        }
    }
}
