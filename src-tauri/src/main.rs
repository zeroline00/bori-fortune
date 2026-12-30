#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod ask;
mod avatar;
mod claude_settings;
mod paths;
mod settings;
mod window;

use serde::Serialize;
use settings::Settings;
use std::{collections::BTreeMap, path::PathBuf, sync::{atomic::{AtomicBool, Ordering}, Mutex}, thread, time::Duration};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, Wry,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

/// Bori's home. Opened only when the user clicks, and only this address.
const INSTAGRAM: &str = "https://www.instagram.com/zeroline.toon/";

#[tauri::command]
fn open_instagram(handle: AppHandle) {
    let _ = handle.opener().open_url(INSTAGRAM, None::<&str>);
}

pub struct App {
    pub settings: Mutex<Settings>,
    pub bubble: Mutex<window::Bubble>,
    asking: AtomicBool,
}

#[derive(Serialize, Clone)]
struct View {
    settings: Settings,
    lang: String,
    avatar: BTreeMap<String, String>,
    version: &'static str,
}

fn view(app: &App) -> View {
    let settings = app.settings.lock().unwrap().clone();
    View { lang: settings.lang(), settings, avatar: avatar::all(), version: env!("CARGO_PKG_VERSION") }
}

fn changed(handle: &AppHandle) {
    let _ = handle.emit("changed", view(&handle.state::<App>()));
    let _ = build_tray_menu(handle).and_then(|menu| match handle.tray_by_id("main") {
        Some(tray) => tray.set_menu(Some(menu)),
        None => Ok(()),
    });
}

#[tauri::command]
fn get_view(app: State<App>) -> View {
    view(&app)
}

#[tauri::command]
fn update_settings(handle: AppHandle, app: State<App>, mut next: Settings) -> Result<(), String> {
    {
        let mut current = app.settings.lock().unwrap();
        next.anchor = current.anchor; // only the window code moves the pet
        next.size = next.size.clamp(96, 260);
        next.save()?;
        *current = next;
    }
    window::resize(&handle, &app);
    changed(&handle);
    Ok(())
}

#[tauri::command]
fn set_avatar(handle: AppHandle, slot: String, bytes: Vec<u8>) -> Result<(), String> {
    avatar::save(&slot, &bytes)?;
    changed(&handle);
    Ok(())
}

#[tauri::command]
fn reset_avatar(handle: AppHandle, slot: Option<String>) {
    match slot {
        Some(s) => avatar::remove(&s),
        None => avatar::SLOTS.iter().for_each(|s| avatar::remove(s)),
    }
    changed(&handle);
}

#[tauri::command]
fn sessions() -> Vec<agent::Session> {
    agent::read_sessions()
}

fn default_claude_dir() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".claude"))
}

#[derive(Serialize)]
struct Hooks {
    dir: String,
    connected: bool,
    preview: serde_json::Value,
}

fn exe() -> Result<String, String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    // macOS runs a freshly downloaded app from a random read-only place that will vanish
    if path.contains("/AppTranslocation/") {
        return Err("move_app".into());
    }
    Ok(path)
}

#[tauri::command]
fn hooks_status(dir: Option<String>) -> Result<Hooks, String> {
    let dir = dir.filter(|d| !d.trim().is_empty()).map(PathBuf::from).unwrap_or_else(default_claude_dir);
    Ok(Hooks {
        connected: claude_settings::connected(&dir),
        preview: serde_json::json!({ "hooks": claude_settings::entries(&exe()?) }),
        dir: dir.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
fn hooks_set(dir: String, connect: bool) -> Result<(), String> {
    let exe = if connect { Some(exe()?) } else { None };
    claude_settings::write(&PathBuf::from(dir), exe.as_deref())
}

#[tauri::command]
async fn ai_status() -> (bool, Vec<String>) {
    (ask::find_claude().is_some(), ask::ollama_models())
}

#[derive(Serialize, Clone)]
struct Done {
    error: Option<String>,
}

#[tauri::command]
fn ask_bori(handle: AppHandle, app: State<App>, prompt: String, system: String) -> Result<(), String> {
    let settings = app.settings.lock().unwrap().clone();
    if prompt.len() > 20_000 {
        return Err("too_long".into());
    }
    if app.asking.swap(true, Ordering::SeqCst) {
        return Err("busy".into());
    }
    thread::spawn(move || {
        let emit = |t: &str| {
            let _ = handle.emit("answer", t);
        };
        let result = match settings.ai.as_str() {
            "claude" => ask::claude(&settings.claude_model, &system, &prompt, emit),
            "ollama" => match settings.ollama_model.or_else(|| ask::ollama_models().into_iter().next()) {
                Some(model) => ask::ollama(&model, &system, &prompt, emit),
                None => Err("no_ollama".into()),
            },
            _ => Err("off".into()),
        };
        handle.state::<App>().asking.store(false, Ordering::SeqCst);
        let _ = handle.emit("answer-done", Done { error: result.err() });
    });
    Ok(())
}

#[tauri::command]
fn set_bubble(handle: AppHandle, app: State<App>, open: bool, width: f64, height: f64) {
    window::bubble(&handle, &app, open.then_some((width, height)));
}

#[tauri::command]
fn remember_position(handle: AppHandle, app: State<App>) {
    window::remember(&handle, &app);
}

#[tauri::command]
fn open_settings(handle: AppHandle) {
    show_settings(&handle);
}

fn show_settings(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let built = WebviewWindowBuilder::new(handle, "settings", WebviewUrl::App("settings/index.html".into()))
        .title("Bori Fortune")
        .inner_size(480.0, 680.0)
        .disable_drag_drop_handler()
        .center()
        .build();
    if let Ok(w) = built {
        let _ = w.set_focus();
    }
}

fn build_tray_menu(handle: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let settings = handle.state::<App>().settings.lock().unwrap().clone();
    let ko = settings.lang() == "ko";
    let t = |k: &'static str, e: &'static str| if ko { k } else { e };
    let item = |id: &str, text: &str| MenuItem::with_id(handle, id, text, true, None::<&str>);
    let check = |id: &str, text: &str, on: bool| CheckMenuItem::with_id(handle, id, text, true, on, None::<&str>);
    let size = Submenu::with_items(handle, t("크기", "Size"), true, &[
        &check("size:128", t("작게", "Small"), settings.size == 128)?,
        &check("size:160", t("보통", "Medium"), settings.size == 160)?,
        &check("size:220", t("크게", "Large"), settings.size == 220)?,
    ])?;
    let language = Submenu::with_items(handle, "Language · 언어", true, &[
        &check("lang:ko", "한국어", ko)?,
        &check("lang:en", "English", !ko)?,
    ])?;
    Menu::with_items(handle, &[
        &item("fortune", t("오늘 운세", "Today's fortune"))?,
        &item("ask", t("보리에게 물어보기", "Ask Bori"))?,
        &PredefinedMenuItem::separator(handle)?,
        &item("settings", t("설정 · 아바타…", "Settings & avatar…"))?,
        &size,
        &language,
        &item("visibility", t("숨기기 / 보이기", "Hide / show"))?,
        &check("autostart", t("로그인할 때 실행", "Open at login"), handle.autolaunch().is_enabled().unwrap_or(false))?,
        &PredefinedMenuItem::separator(handle)?,
        &item("instagram", t("보리 만화 보기 (Instagram)", "Bori comics (Instagram)"))?,
        &item("quit", t("종료", "Quit"))?,
    ])
}

fn on_menu(handle: &AppHandle, id: &str) {
    let app = handle.state::<App>();
    let pet = handle.get_webview_window("pet");
    match id {
        "fortune" | "ask" => {
            if let Some(w) = pet {
                let _ = w.show();
                let _ = w.set_focus();
            }
            let _ = handle.emit("menu", id);
        }
        "settings" => show_settings(handle),
        "instagram" => open_instagram(handle.clone()),
        "visibility" => {
            if let Some(w) = pet {
                let _ = if w.is_visible().unwrap_or(true) { w.hide() } else { w.show() };
            }
        }
        "autostart" => {
            let auto = handle.autolaunch();
            let _ = if auto.is_enabled().unwrap_or(false) { auto.disable() } else { auto.enable() };
            changed(handle);
        }
        "quit" => {
            window::remember(handle, &app);
            handle.exit(0);
        }
        other => {
            {
                let mut s = app.settings.lock().unwrap();
                if let Some(n) = other.strip_prefix("size:").and_then(|n| n.parse().ok()) {
                    s.size = n;
                } else if let Some(l) = other.strip_prefix("lang:") {
                    s.language = Some(l.to_string());
                }
                let _ = s.save();
            }
            window::resize(handle, &app);
            changed(handle);
        }
    }
}

fn main() {
    if std::env::args().any(|a| a == "--hook") {
        agent::run_hook();
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|handle, _, _| {
            if let Some(w) = handle.get_webview_window("pet") {
                let _ = w.show();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .manage(App {
            settings: Mutex::new(Settings::load()),
            bubble: Mutex::default(),
            asking: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            get_view, update_settings, set_avatar, reset_avatar, sessions, hooks_status, hooks_set,
            ai_status, ask_bori, set_bubble, remember_position, open_settings, open_instagram
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle().clone();
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().ok_or("icon")?)
                .tooltip("Bori Fortune")
                .menu(&build_tray_menu(&handle)?)
                .on_menu_event(|handle, event| on_menu(handle, event.id().as_ref()))
                .build(app)?;
            window::place(&handle, &handle.state::<App>());
            thread::spawn(move || {
                let mut last = Vec::new();
                loop {
                    let now = agent::read_sessions();
                    if now != last {
                        let _ = handle.emit("sessions", &now);
                        last = now;
                    }
                    thread::sleep(Duration::from_millis(1000));
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Bori Fortune");
}
