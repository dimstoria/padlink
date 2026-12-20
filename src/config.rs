use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// One shortcut button. Fill exactly one of `keys`, `open`, `text` or `steps`.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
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
    /// Several actions run one after another, with pauses in between.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,
    /// The button keeps an on/off state that flips on every press.
    #[serde(default, skip_serializing_if = "is_false")]
    pub toggle: bool,
}

/// One action inside a multi-action button.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Step {
    Keys { keys: Vec<String> },
    Text { text: String },
    Open { open: String },
    /// Pause in milliseconds.
    Wait { ms: u64 },
}

/// The longest pause a step may ask for.
pub const MAX_WAIT_MS: u64 = 10_000;

/// An icon that is a picture starts with this, followed by the file name in the icons folder.
pub const IMG_PREFIX: &str = "img:";
/// Largest icon picture that may be uploaded.
pub const MAX_ICON_BYTES: usize = 256 * 1024;

const ICON_TYPES: &[(&str, &str)] = &[
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("webp", "image/webp"),
    ("gif", "image/gif"),
    ("svg", "image/svg+xml"),
];

/// Content type for a picture extension, or None if the format is not allowed.
pub fn icon_type(ext: &str) -> Option<&'static str> {
    let ext = ext.to_ascii_lowercase();
    ICON_TYPES.iter().find(|(e, _)| *e == ext).map(|(_, mime)| *mime)
}

/// A file name that is safe to join to the icons folder: plain letters, digits, dot, dash
/// and underscore, ending in an allowed picture extension.
pub fn icon_name_ok(name: &str) -> bool {
    if name.is_empty() || name.len() > 80 || name.starts_with('.') {
        return false;
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
        return false;
    }
    matches!(name.rsplit_once('.'), Some((_, ext)) if icon_type(ext).is_some())
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Config {
    pub port: u16,
    pub token: String,
    pub buttons: Vec<Button>,
}

/// Reads and checks config.json.
pub fn load(path: &Path) -> Result<Config, String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Notepad may save a byte-order mark, which JSON does not allow.
    let config: Config =
        serde_json::from_str(data.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    validate(&config)?;
    Ok(config)
}

/// Writes config.json through a temporary file, so a crash never leaves it half written.
/// The config is checked first; an invalid config is never written.
pub fn save(path: &Path, config: &Config) -> Result<(), String> {
    validate(config)?;
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Checks everything the server relies on. Returns the first problem found, in Indonesian.
pub fn validate(config: &Config) -> Result<(), String> {
    if config.port == 0 {
        return Err("port tidak boleh 0".into());
    }
    if config.token.len() < 16 {
        return Err("token minimal 16 karakter".into());
    }
    let mut seen = HashSet::new();
    for button in &config.buttons {
        let label = button.label.trim();
        if label.is_empty() {
            return Err("nama tombol tidak boleh kosong".into());
        }
        let page = button.page.as_deref().unwrap_or("Utama").trim().to_string();
        if !seen.insert((page.clone(), label.to_string())) {
            return Err(format!("tombol \"{label}\" ganda di halaman \"{page}\""));
        }
        let forms = [
            !button.keys.is_empty(),
            button.open.is_some(),
            button.text.is_some(),
            !button.steps.is_empty(),
        ]
        .iter()
        .filter(|on| **on)
        .count();
        if forms != 1 {
            return Err(format!(
                "tombol \"{label}\" harus punya tepat satu aksi (keys, open, text, atau steps)"
            ));
        }
        if let Some(file) = button.icon.as_deref().and_then(|i| i.strip_prefix(IMG_PREFIX))
            && !icon_name_ok(file)
        {
            return Err(format!("gambar ikon \"{file}\" di \"{label}\" tidak valid"));
        }
        for name in &button.keys {
            check_key(name)?;
        }
        for step in &button.steps {
            match step {
                Step::Keys { keys } => {
                    if keys.is_empty() {
                        return Err(format!("langkah keys di \"{label}\" kosong"));
                    }
                    for name in keys {
                        check_key(name)?;
                    }
                }
                Step::Text { text } => {
                    if text.is_empty() {
                        return Err(format!("langkah text di \"{label}\" kosong"));
                    }
                }
                Step::Open { open } => {
                    if open.is_empty() {
                        return Err(format!("langkah open di \"{label}\" kosong"));
                    }
                }
                Step::Wait { ms } => {
                    if *ms > MAX_WAIT_MS {
                        return Err(format!(
                            "jeda di \"{label}\" lebih dari {MAX_WAIT_MS} ms"
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn check_key(name: &str) -> Result<(), String> {
    if crate::actions::parse_key(name).is_none() {
        return Err(format!("nama tombol tidak dikenal: {name}"));
    }
    Ok(())
}

pub fn default_config() -> Result<Config, getrandom::Error> {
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
        steps: Vec::new(),
        toggle: false,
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
            // Icon names "svg:..." are the built-in pictures in web/index.html.
            open("Utama", "svg:location", "#2563eb", "Browser", "https://www.google.com"),
            open("Utama", "svg:play", "#dc2626", "YouTube", "https://www.youtube.com"),
            open("Utama", "svg:chat", "#16a34a", "WhatsApp", "https://web.whatsapp.com"),
            open("Utama", "svg:folder", "#ca8a04", "Explorer", "explorer"),
            open("Utama", "svg:paper", "#0891b2", "Notepad", "notepad"),
            open("Utama", "svg:menu", "#7c3aed", "Kalkulator", "calc"),
            keys("Utama", "svg:camera", "#db2777", "Screenshot", &["win", "shift", "s"]),
            keys("Utama", "svg:star", "#475569", "Desktop", &["win", "d"]),
            keys("Utama", "svg:show", "#475569", "Task Manager", &["ctrl", "shift", "esc"]),
            keys("Media", "svg:prev", "#4f46e5", "Sebelumnya", &["prev"]),
            keys("Media", "svg:play", "#4f46e5", "Play/Pause", &["playpause"]),
            keys("Media", "svg:play", "#4f46e5", "Berikutnya", &["next"]),
            keys("Media", "svg:voldown", "#0f766e", "Volume -", &["voldown"]),
            keys("Media", "svg:lock", "#b91c1c", "Mute", &["mute"]),
            keys("Media", "svg:volup", "#0f766e", "Volume +", &["volup"]),
            keys("Edit", "svg:paper", "#2563eb", "Copy", &["ctrl", "c"]),
            keys("Edit", "svg:bookmark", "#16a34a", "Paste", &["ctrl", "v"]),
            keys("Edit", "svg:edit", "#ca8a04", "Undo", &["ctrl", "z"]),
            keys("Edit", "svg:tick", "#7c3aed", "Simpan", &["ctrl", "s"]),
            keys("Edit", "svg:calendar", "#475569", "Alt+Tab", &["alt", "tab"]),
        ],
    })
}

pub fn load_or_create(path: &Path) -> Result<Config, Box<dyn std::error::Error>> {
    if !path.exists() {
        let config = default_config()?;
        std::fs::write(path, serde_json::to_string_pretty(&config)?)?;
    }
    Ok(load(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(label: &str) -> Button {
        Button {
            label: label.into(),
            icon: None,
            color: None,
            page: None,
            keys: vec!["ctrl".into(), "c".into()],
            open: None,
            text: None,
            steps: Vec::new(),
            toggle: false,
        }
    }

    fn config_with(buttons: Vec<Button>) -> Config {
        Config { port: 8765, token: "0123456789abcdef".into(), buttons }
    }

    #[test]
    fn default_buttons_only_use_known_keys() {
        let config = default_config().unwrap();
        assert_eq!(config.token.len(), 32);
        validate(&config).unwrap();
    }

    #[test]
    fn old_v0_1_0_config_still_loads() {
        let text = r#"{"port":8765,"token":"0123456789abcdef","buttons":[
            {"label":"Copy","keys":["ctrl","c"]},
            {"label":"Web","open":"https://example.com","page":"Media"}]}"#;
        let config: Config = serde_json::from_str(text).unwrap();
        validate(&config).unwrap();
        assert!(config.buttons[0].steps.is_empty());
        assert!(!config.buttons[0].toggle);
    }

    #[test]
    fn two_actions_are_rejected() {
        let mut b = plain("Dua");
        b.text = Some("halo".into());
        assert!(validate(&config_with(vec![b])).is_err());
    }

    #[test]
    fn duplicate_label_on_same_page_is_rejected() {
        let a = plain("Copy");
        let mut b = plain("Copy");
        b.page = Some("Utama".into());
        assert!(validate(&config_with(vec![a, b])).is_err());
    }

    #[test]
    fn same_label_on_different_pages_is_allowed() {
        let a = plain("Copy");
        let mut b = plain("Copy");
        b.page = Some("Edit".into());
        validate(&config_with(vec![a, b])).unwrap();
    }

    #[test]
    fn wait_over_limit_is_rejected() {
        let mut b = plain("Tunggu");
        b.keys.clear();
        b.steps = vec![Step::Wait { ms: MAX_WAIT_MS + 1 }];
        assert!(validate(&config_with(vec![b])).is_err());
    }

    #[test]
    fn unknown_key_in_step_is_rejected() {
        let mut b = plain("Langkah");
        b.keys.clear();
        b.steps = vec![Step::Keys { keys: vec!["hyper".into()] }];
        assert!(validate(&config_with(vec![b])).is_err());
    }

    #[test]
    fn icon_file_names_are_checked() {
        assert!(icon_name_ok("a1b2.png"));
        assert!(icon_name_ok("logo-spotify_2.JPG"));
        assert!(!icon_name_ok("../secret.png"));
        assert!(!icon_name_ok("sub/x.png"));
        assert!(!icon_name_ok(".hidden.png"));
        assert!(!icon_name_ok("virus.exe"));
        assert!(!icon_name_ok("noext"));
    }

    #[test]
    fn picture_icon_with_bad_name_is_rejected() {
        let mut b = plain("Gambar");
        b.icon = Some("img:../x.png".into());
        assert!(validate(&config_with(vec![b])).is_err());
        let mut ok = plain("Gambar");
        ok.icon = Some("img:logo.png".into());
        validate(&config_with(vec![ok])).unwrap();
    }

    #[test]
    fn save_then_load_gives_same_config() {
        let dir = std::env::temp_dir().join(format!("padlink-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let mut b = plain("Macro");
        b.keys.clear();
        b.steps = vec![Step::Keys { keys: vec!["ctrl".into(), "c".into()] }, Step::Wait { ms: 200 }];
        b.toggle = true;
        let config = config_with(vec![b]);
        save(&path, &config).unwrap();
        assert_eq!(load(&path).unwrap(), config);
        assert!(!dir.join("config.json.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
