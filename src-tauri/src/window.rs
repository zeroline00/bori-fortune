//! The pet window is kept tight around the pet so it blocks as little as possible.
//! It grows for the speech bubble, holding the pet's bottom-centre still.
use crate::App;
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

#[derive(Default)]
pub struct Bubble {
    size: Option<(f64, f64)>,
    opened_from: Option<((f64, f64), (i32, i32))>, // anchor before opening, position we set
}

fn pet_size(size: u32) -> (f64, f64) {
    (size as f64 + 40.0, size as f64 + 40.0)
}

fn pet(handle: &AppHandle) -> Option<WebviewWindow> {
    handle.get_webview_window("pet")
}

fn anchor_of(w: &WebviewWindow) -> Option<(f64, f64)> {
    let p = w.outer_position().ok()?;
    let s = w.outer_size().ok()?;
    Some((p.x as f64 + s.width as f64 / 2.0, p.y as f64 + s.height as f64))
}

/// Puts a window of the given logical size with its bottom-centre on the anchor, kept on screen.
fn put(w: &WebviewWindow, anchor: (f64, f64), size: (f64, f64)) -> Option<(i32, i32)> {
    let monitors = w.available_monitors().ok()?;
    let monitor = monitors.iter()
        .find(|m| {
            let (p, s) = (m.position(), m.size());
            anchor.0 >= p.x as f64 && anchor.0 <= (p.x + s.width as i32) as f64
                && anchor.1 >= p.y as f64 && anchor.1 <= (p.y + s.height as i32) as f64
        })
        .cloned()
        .or_else(|| w.primary_monitor().ok().flatten())?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let (width, height) = (size.0 * scale, size.1 * scale);
    let min = (area.position.x as f64, area.position.y as f64);
    let max = (min.0 + area.size.width as f64 - width, min.1 + area.size.height as f64 - height);
    let x = (anchor.0 - width / 2.0).clamp(min.0, max.0.max(min.0)).round() as i32;
    let y = (anchor.1 - height).clamp(min.1, max.1.max(min.1)).round() as i32;
    let _ = w.set_size(LogicalSize::new(size.0, size.1));
    let _ = w.set_position(PhysicalPosition::new(x, y));
    Some((x, y))
}

fn on_screen(w: &WebviewWindow, a: (f64, f64)) -> bool {
    w.available_monitors().is_ok_and(|all| all.iter().any(|m| {
        let (p, s) = (m.position(), m.size());
        a.0 > p.x as f64 && a.0 < (p.x + s.width as i32) as f64 && a.1 > p.y as f64 && a.1 <= (p.y + s.height as i32) as f64
    }))
}

/// At startup: where it was, or bottom-right of the main screen if that screen is gone.
pub fn place(handle: &AppHandle, app: &App) {
    let Some(w) = pet(handle) else { return };
    let settings = app.settings.lock().unwrap().clone();
    let size = pet_size(settings.size);
    let anchor = settings.anchor.filter(|a| on_screen(&w, *a)).or_else(|| {
        let m = w.primary_monitor().ok().flatten()?;
        let area = m.work_area();
        let scale = m.scale_factor();
        Some((
            (area.position.x + area.size.width as i32) as f64 - (size.0 / 2.0 + 24.0) * scale,
            (area.position.y + area.size.height as i32) as f64,
        ))
    });
    if let Some(a) = anchor {
        put(&w, a, size);
    }
}

pub fn bubble(handle: &AppHandle, app: &App, open: Option<(f64, f64)>) {
    let Some(w) = pet(handle) else { return };
    let base = pet_size(app.settings.lock().unwrap().size);
    let mut state = app.bubble.lock().unwrap();
    let here = w.outer_position().ok().map(|p| (p.x, p.y));
    // if the pet was not dragged while open, go back exactly where it came from
    let anchor = match state.opened_from {
        Some((from, set)) if here == Some(set) => Some(from),
        _ => anchor_of(&w),
    };
    let Some(anchor) = anchor else { return };
    let size = open.map_or(base, |(width, height)| (width.max(base.0), height + base.1));
    let set = put(&w, anchor, size);
    state.size = open;
    state.opened_from = match (open, set) {
        (Some(_), Some(set)) => Some((anchor, set)),
        _ => None,
    };
}

pub fn resize(handle: &AppHandle, app: &App) {
    let open = app.bubble.lock().unwrap().size;
    bubble(handle, app, open);
}

pub fn remember(handle: &AppHandle, app: &App) {
    let Some(w) = pet(handle) else { return };
    let here = w.outer_position().ok().map(|p| (p.x, p.y));
    let opened = app.bubble.lock().unwrap().opened_from;
    let anchor = match opened {
        Some((from, set)) if here == Some(set) => Some(from),
        _ => anchor_of(&w),
    };
    if let Some(a) = anchor {
        let mut s = app.settings.lock().unwrap();
        s.anchor = Some(a);
        let _ = s.save();
    }
}
