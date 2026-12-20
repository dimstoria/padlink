//! Picture icons for buttons. Files live in an `icons` folder next to config.json.

use std::path::{Path, PathBuf};

use base64::Engine;

use crate::config::{MAX_ICON_BYTES, icon_name_ok, icon_type};

pub fn dir_for(config_path: &Path) -> PathBuf {
    config_path.parent().unwrap_or(Path::new(".")).join("icons")
}

/// The picture as a data URL, so the phone can show it without sending the token.
/// None if the file is missing or the name is not allowed.
pub fn data_url(dir: &Path, name: &str) -> Option<String> {
    if !icon_name_ok(name) {
        return None;
    }
    let ext = name.rsplit_once('.')?.1;
    let mime = icon_type(ext)?;
    let bytes = std::fs::read(dir.join(name)).ok()?;
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Saves an uploaded picture under a random name and returns that name.
pub fn store(dir: &Path, ext: &str, bytes: &[u8]) -> Result<String, String> {
    let ext = ext.to_ascii_lowercase();
    if icon_type(&ext).is_none() {
        return Err("Format gambar harus PNG, JPG, WEBP, GIF, atau SVG.".into());
    }
    if bytes.is_empty() || bytes.len() > MAX_ICON_BYTES {
        return Err("Ukuran gambar maksimal 256 KB.".into());
    }
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let hex: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let name = format!("{hex}.{ext}");
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(&name), bytes).map_err(|e| e.to_string())?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("padlink-icons-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn stored_picture_comes_back_as_data_url() {
        let dir = temp_dir("ok");
        let name = store(&dir, "PNG", b"\x89PNG-test").unwrap();
        assert!(name.ends_with(".png"));
        let url = data_url(&dir, &name).unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bad_format_and_size_are_rejected() {
        let dir = temp_dir("bad");
        assert!(store(&dir, "exe", b"x").is_err());
        assert!(store(&dir, "png", &vec![0u8; MAX_ICON_BYTES + 1]).is_err());
        assert!(store(&dir, "png", b"").is_err());
    }

    #[test]
    fn path_tricks_give_no_data() {
        let dir = temp_dir("trick");
        assert!(data_url(&dir, "../config.json").is_none());
        assert!(data_url(&dir, "missing.png").is_none());
    }
}
