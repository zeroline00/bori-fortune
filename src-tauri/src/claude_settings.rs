//! Adds and removes our own hooks in a Claude Code settings.json, leaving everything else alone.
use serde_json::{json, Map, Value};
use std::{fs, path::{Path, PathBuf}};

const EVENTS: [(&str, Option<&str>); 6] = [
    ("UserPromptSubmit", None),
    ("Notification", Some("permission_prompt")),
    ("PostToolUse", None),
    ("Stop", None),
    ("StopFailure", None),
    ("SessionEnd", None),
];

fn is_ours(hook: &Value) -> bool {
    let command = hook["command"].as_str().unwrap_or_default().to_ascii_lowercase();
    let name = command.rsplit(['/', '\\']).next().unwrap_or_default();
    name.starts_with("bori-fortune") && hook["args"] == json!(["--hook"])
}

fn strip(root: &mut Map<String, Value>) {
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    for groups in hooks.values_mut() {
        let Some(groups) = groups.as_array_mut() else { continue };
        groups.retain_mut(|group| {
            let Some(list) = group.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = list.len();
            list.retain(|h| !is_ours(h));
            !(list.is_empty() && before > 0)
        });
    }
    hooks.retain(|_, v| v.as_array().is_none_or(|a| !a.is_empty()));
    if hooks.is_empty() {
        root.remove("hooks");
    }
}

pub fn entries(exe: &str) -> Value {
    let mut out = Map::new();
    for (event, matcher) in EVENTS {
        let mut group = Map::new();
        if let Some(m) = matcher {
            group.insert("matcher".into(), json!(m));
        }
        group.insert("hooks".into(), json!([{ "type": "command", "command": exe, "args": ["--hook"], "async": true }]));
        out.insert(event.into(), json!([group]));
    }
    Value::Object(out)
}

/// exe = Some: connect (replacing any older entry of ours). None: disconnect.
pub fn apply(mut root: Value, exe: Option<&str>) -> Result<Value, String> {
    let map = root.as_object_mut().ok_or("not_object")?;
    if map.get("hooks").is_some_and(|h| !h.is_object()) {
        return Err("not_object".into());
    }
    strip(map);
    if let Some(exe) = exe {
        let hooks = map.entry("hooks").or_insert_with(|| json!({})).as_object_mut().ok_or("not_object")?;
        for (event, groups) in entries(exe).as_object().unwrap() {
            let list = hooks.entry(event.clone()).or_insert_with(|| json!([])).as_array_mut().ok_or("not_object")?;
            list.extend(groups.as_array().unwrap().iter().cloned());
        }
    }
    Ok(root)
}

fn read(path: &Path) -> Result<Value, String> {
    match fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(json!({})),
        Ok(text) => serde_json::from_str(&text).map_err(|_| "broken".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.to_string()),
    }
}

pub fn connected(dir: &Path) -> bool {
    read(&dir.join("settings.json")).ok().is_some_and(|v| {
        v["hooks"].as_object().is_some_and(|h| {
            h.values().filter_map(Value::as_array).flatten()
                .filter_map(|g| g["hooks"].as_array()).flatten()
                .any(is_ours)
        })
    })
}

pub fn write(dir: &Path, exe: Option<&str>) -> Result<(), String> {
    if !dir.is_dir() {
        return Err("no_dir".into());
    }
    let mut path = dir.join("settings.json");
    if let Ok(real) = fs::canonicalize(&path) {
        path = real; // keep a symlinked settings file a symlink
    }
    let next = apply(read(&path)?, exe)?;
    let permissions = fs::metadata(&path).ok().map(|m| m.permissions());
    if permissions.is_some() {
        fs::copy(&path, path.with_extension("json.bori-backup")).map_err(|e| e.to_string())?;
    }
    let tmp: PathBuf = path.with_extension("json.bori-tmp");
    let mut text = serde_json::to_string_pretty(&next).map_err(|e| e.to_string())?;
    text.push('\n');
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    if let Some(p) = permissions {
        fs::set_permissions(&tmp, p).map_err(|e| e.to_string())?;
    }
    fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn existing() -> Value {
        json!({"model": "opus", "hooks": {
            "Stop": [{"hooks": [{"type": "command", "command": "/usr/local/bin/other.sh"}]}],
            "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "check"}]}]
        }, "z_last": 1})
    }

    #[test]
    fn connect_then_disconnect_restores_the_file() {
        let exe = "/Applications/Bori Fortune.app/Contents/MacOS/bori-fortune";
        let on = apply(existing(), Some(exe)).unwrap();
        assert_eq!(on["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert_eq!(on["hooks"]["Notification"][0]["matcher"], "permission_prompt");
        let twice = apply(on.clone(), Some(exe)).unwrap();
        assert_eq!(on, twice, "connecting again does not duplicate");
        let off = apply(on, None).unwrap();
        assert_eq!(serde_json::to_string(&off).unwrap(), serde_json::to_string(&existing()).unwrap());
    }

    #[test]
    fn a_broken_file_is_left_untouched() {
        let dir = std::env::temp_dir().join(format!("bori-settings-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), "{ broken").unwrap();
        assert_eq!(write(&dir, Some("/x/bori-fortune")), Err("broken".into()));
        assert_eq!(fs::read_to_string(dir.join("settings.json")).unwrap(), "{ broken");
        assert!(apply(json!([1]), None).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
