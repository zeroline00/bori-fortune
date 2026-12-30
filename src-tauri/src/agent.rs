//! Claude Code hook mode and the session states it leaves behind.
//! Only the session id, folder name, state and time are kept. Never prompt or reply text.
use crate::paths::data_dir;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io::Read, path::Path, time::{SystemTime, UNIX_EPOCH}};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Session {
    pub id: String,
    pub folder: String,
    pub state: String, // working | waiting | done | failed
    pub ts: u64,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// None: not an event we care about. Some(None): the session ended.
fn state_for(event: &Value) -> Option<Option<&'static str>> {
    match event["hook_event_name"].as_str()? {
        "UserPromptSubmit" | "PostToolUse" => Some(Some("working")),
        "Notification" => match event["notification_type"].as_str() {
            Some("permission_prompt") | None => Some(Some("waiting")),
            _ => None,
        },
        "Stop" => Some(Some("done")),
        "StopFailure" => Some(Some("failed")),
        "SessionEnd" => Some(None),
        _ => None,
    }
}

pub fn record(dir: &Path, event: &Value) -> std::io::Result<()> {
    let Some(state) = state_for(event) else { return Ok(()) };
    let id: String = event["session_id"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(64)
        .collect();
    if id.is_empty() {
        return Ok(());
    }
    let path = dir.join(format!("{id}.json"));
    let Some(state) = state else {
        let _ = fs::remove_file(path);
        return Ok(());
    };
    let cwd = event["cwd"].as_str().unwrap_or_default();
    let folder: String = cwd.rsplit(['/', '\\']).find(|p| !p.is_empty()).unwrap_or("?").chars().take(40).collect();
    let session = Session { id, folder, state: state.into(), ts: now() };
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.{}", session.id, std::process::id()));
    fs::write(&tmp, serde_json::to_vec(&session)?)?;
    fs::rename(tmp, path)
}

/// Entry point for `--hook`. Silent on every error: it must never disturb Claude Code.
pub fn run_hook() {
    let mut input = String::new();
    if std::io::stdin().take(4 * 1024 * 1024).read_to_string(&mut input).is_err() {
        return;
    }
    if let Ok(event) = serde_json::from_str::<Value>(&input) {
        let _ = record(&data_dir().join("sessions"), &event);
    }
}

pub fn read_sessions() -> Vec<Session> {
    let Ok(entries) = fs::read_dir(data_dir().join("sessions")) else { return Vec::new() };
    let mut out = Vec::new();
    for path in entries.flatten().map(|e| e.path()) {
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let Some(session) = fs::read(&path).ok().and_then(|b| serde_json::from_slice::<Session>(&b).ok()) else { continue };
        if now().saturating_sub(session.ts) > 24 * 3600 {
            let _ = fs::remove_file(&path);
            continue;
        }
        out.push(session);
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(name: &str, extra: Value) -> Value {
        let mut v = json!({"hook_event_name": name, "session_id": "abc-1", "cwd": "/home/me/shop", "prompt": "secret words"});
        v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        v
    }

    fn read(dir: &Path) -> Option<String> {
        fs::read_to_string(dir.join("abc-1.json")).ok()
    }

    #[test]
    fn follows_a_session_without_keeping_its_text() {
        let dir = std::env::temp_dir().join(format!("bori-agent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (name, extra, state) in [
            ("UserPromptSubmit", json!({}), "working"),
            ("Notification", json!({"notification_type": "permission_prompt"}), "waiting"),
            ("PostToolUse", json!({}), "working"),
            ("Notification", json!({"notification_type": "idle_prompt"}), "working"),
            ("Stop", json!({}), "done"),
            ("StopFailure", json!({}), "failed"),
        ] {
            record(&dir, &event(name, extra)).unwrap();
            let text = read(&dir).unwrap();
            let s: Session = serde_json::from_str(&text).unwrap();
            assert_eq!((s.state.as_str(), s.folder.as_str()), (state, "shop"), "{name}");
            assert!(!text.contains("secret") && !text.contains("/home/me"));
        }
        record(&dir, &event("SessionEnd", json!({}))).unwrap();
        assert!(read(&dir).is_none());
        record(&dir, &json!({"hook_event_name": "Stop", "session_id": "../../x"})).unwrap();
        assert!(dir.join("x.json").exists(), "path characters are stripped");
        let _ = fs::remove_dir_all(&dir);
    }
}
