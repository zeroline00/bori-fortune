use crate::paths::data_dir;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{collections::BTreeMap, fs, path::PathBuf};

pub const SLOTS: [&str; 4] = ["normal", "happy", "worried", "sleep"];
const MAX_BYTES: usize = 10 * 1024 * 1024;

fn dir() -> PathBuf {
    data_dir().join("avatar")
}

/// Only raster formats, recognised by content. SVG can carry scripts, so it is refused.
pub fn sniff(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some(("png", "image/png")),
        [0xFF, 0xD8, 0xFF, ..] => Some(("jpg", "image/jpeg")),
        [b'G', b'I', b'F', b'8', ..] => Some(("gif", "image/gif")),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(("webp", "image/webp")),
        _ => None,
    }
}

fn files(slot: &str) -> impl Iterator<Item = PathBuf> + '_ {
    ["png", "jpg", "gif", "webp"].iter().map(move |ext| dir().join(format!("{slot}.{ext}")))
}

pub fn save(slot: &str, bytes: &[u8]) -> Result<(), String> {
    if !SLOTS.contains(&slot) {
        return Err("slot".into());
    }
    if bytes.len() > MAX_BYTES {
        return Err("too_big".into());
    }
    let (ext, _) = sniff(bytes).ok_or("format")?;
    fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    remove(slot);
    fs::write(dir().join(format!("{slot}.{ext}")), bytes).map_err(|e| e.to_string())
}

pub fn remove(slot: &str) {
    if SLOTS.contains(&slot) {
        files(slot).for_each(|p| drop(fs::remove_file(p)));
    }
}

pub fn all() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for slot in SLOTS {
        for path in files(slot) {
            let Ok(bytes) = fs::read(&path) else { continue };
            if let Some((_, mime)) = sniff(&bytes) {
                out.insert(slot.to_string(), format!("data:{mime};base64,{}", STANDARD.encode(&bytes)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_images_by_content_only() {
        assert_eq!(sniff(b"\x89PNG\r\n").unwrap().0, "png");
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 ").unwrap().0, "webp");
        assert!(sniff(b"<svg xmlns='http://www.w3.org/2000/svg'>").is_none());
        assert!(sniff(b"").is_none());
    }
}
