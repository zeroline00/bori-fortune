use crate::paths::data_dir;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Birth {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    #[serde(default)]
    pub lunar: bool,
    #[serde(default)]
    pub leap: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub language: Option<String>,
    pub size: u32,
    pub birth: Option<Birth>,
    pub ai: String, // "claude" | "ollama" | "off"
    pub claude_model: String,
    pub ollama_model: Option<String>,
    pub ai_notice_seen: bool,
    pub anchor: Option<(f64, f64)>, // bottom-centre of the pet, physical pixels
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            size: 160,
            birth: None,
            ai: "claude".into(),
            claude_model: "haiku".into(),
            ollama_model: None,
            ai_notice_seen: false,
            anchor: None,
        }
    }
}

impl Settings {
    pub fn lang(&self) -> String {
        let chosen = self.language.clone().or_else(sys_locale::get_locale).unwrap_or_default();
        if chosen.starts_with("ko") { "ko".into() } else { "en".into() }
    }

    pub fn load() -> Self {
        std::fs::read_to_string(data_dir().join("settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = data_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join("settings.json");
        std::fs::write(&path, serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        // holds a birthday: readable by this user only
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
}
