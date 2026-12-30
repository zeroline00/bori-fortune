use std::path::PathBuf;

pub const APP_ID: &str = "io.github.zeroline00.borifortune";

/// Same folder Tauri reports as app_data_dir, but usable without starting the app (hook mode).
pub fn data_dir() -> PathBuf {
    std::env::var_os("BORI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::data_dir().unwrap_or_else(std::env::temp_dir).join(APP_ID))
}
