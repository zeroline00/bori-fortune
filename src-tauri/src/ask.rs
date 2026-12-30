//! "Ask Bori": text in, text out. The assistant gets no tools, so it cannot read or change files.
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc},
    thread,
    time::Duration,
};

const TIMEOUT: Duration = Duration::from_secs(120);
const OLLAMA: &str = "http://127.0.0.1:11434";

pub fn find_claude() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["claude.exe", "claude.cmd"] } else { &["claude"] };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local").join("bin"));
        dirs.push(home.join(".claude").join("local"));
        dirs.push(home.join("AppData").join("Roaming").join("npm"));
    }
    dirs.push("/opt/homebrew/bin".into());
    dirs.push("/usr/local/bin".into());
    dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

pub fn claude_args(model: &str, system: &str) -> Vec<String> {
    [
        "-p", "--output-format", "stream-json", "--include-partial-messages", "--verbose",
        "--tools", "", "--strict-mcp-config", "--restricted", "--disable-slash-commands",
        "--no-session-persistence", "--model", model, "--system-prompt", system,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

pub fn claude(model: &str, system: &str, prompt: &str, mut on_text: impl FnMut(&str)) -> Result<(), String> {
    let bin = find_claude().ok_or("no_claude")?;
    // an empty folder of our own, so there is nothing around to look at
    let work = crate::paths::data_dir().join("ask-empty");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let mut command = Command::new(bin);
    command.args(claude_args(model, system)).current_dir(work)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let mut child = command.spawn().map_err(|_| "no_claude")?;
    child.stdin.take().ok_or("failed")?.write_all(prompt.as_bytes()).map_err(|_| "failed")?;
    let stdout = child.stdout.take().ok_or("failed")?;
    let mut stderr = child.stderr.take().ok_or("failed")?;
    let errors = thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let pid = child.id();
    let finished = Arc::new(AtomicBool::new(false));
    let timed_out = Arc::new(AtomicBool::new(false));
    {
        let (finished, timed_out) = (finished.clone(), timed_out.clone());
        thread::spawn(move || {
            for _ in 0..TIMEOUT.as_secs() {
                thread::sleep(Duration::from_secs(1));
                if finished.load(Ordering::SeqCst) {
                    return;
                }
            }
            timed_out.store(true, Ordering::SeqCst);
            kill(pid);
        });
    }
    let mut got_text = false;
    let mut failed = false;
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        if v["type"] == "stream_event" && v["event"]["delta"]["type"] == "text_delta" {
            if let Some(t) = v["event"]["delta"]["text"].as_str() {
                got_text = true;
                on_text(t);
            }
        } else if v["type"] == "result" {
            failed = v["is_error"] == true;
            if !got_text && !failed {
                if let Some(t) = v["result"].as_str() {
                    got_text = true;
                    on_text(t);
                }
            }
        }
    }
    let status = child.wait().map_err(|_| "failed")?;
    finished.store(true, Ordering::SeqCst);
    let stderr = errors.join().unwrap_or_default();
    if timed_out.load(Ordering::SeqCst) {
        return Err("timeout".into());
    }
    if stderr.contains("unknown option") {
        return Err("old_claude".into());
    }
    if failed || !status.success() || !got_text {
        return Err("failed".into());
    }
    Ok(())
}

fn kill(pid: u32) {
    #[cfg(unix)]
    let _ = Command::new("/bin/kill").arg(pid.to_string()).status();
    #[cfg(windows)]
    let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &pid.to_string()]).status();
}

fn agent(timeout: Duration) -> ureq::Agent {
    // no proxy: this only ever talks to the local machine
    ureq::Agent::config_builder().timeout_global(Some(timeout)).proxy(None).build().into()
}

pub fn ollama_models() -> Vec<String> {
    let Ok(mut response) = agent(Duration::from_secs(3)).get(format!("{OLLAMA}/api/tags")).call() else { return Vec::new() };
    let Ok(v) = response.body_mut().read_json::<Value>() else { return Vec::new() };
    v["models"].as_array().into_iter().flatten()
        .filter_map(|m| m["name"].as_str())
        .filter(|n| !n.contains("embed") && !n.starts_with("bge"))
        .map(str::to_string)
        .collect()
}

fn ollama_loaded(model: &str) -> bool {
    let Ok(mut response) = agent(Duration::from_secs(3)).get(format!("{OLLAMA}/api/ps")).call() else { return false };
    let Ok(v) = response.body_mut().read_json::<Value>() else { return false };
    v["models"].as_array().into_iter().flatten().any(|m| m["name"] == model)
}

pub fn ollama(model: &str, system: &str, prompt: &str, mut on_text: impl FnMut(&str)) -> Result<(), String> {
    let mut body = json!({
        "model": model, "stream": true, "think": false,
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": prompt}],
    });
    // Unload afterwards only if we are the ones who loaded it: someone else may be using it.
    if !ollama_loaded(model) {
        body["keep_alive"] = json!(0);
    }
    let mut response = agent(TIMEOUT).post(format!("{OLLAMA}/api/chat")).send_json(body).map_err(|e| match e {
        ureq::Error::StatusCode(_) => "failed",
        ureq::Error::Timeout(_) => "timeout",
        _ => "no_ollama",
    })?;
    let mut got_text = false;
    for line in BufReader::new(response.body_mut().as_reader()).lines() {
        let line = line.map_err(|_| "timeout")?;
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        if v.get("error").is_some() {
            return Err("failed".into());
        }
        if let Some(t) = v["message"]["content"].as_str().filter(|t| !t.is_empty()) {
            got_text = true;
            on_text(t);
        }
    }
    if got_text { Ok(()) } else { Err("failed".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_is_started_with_no_tools() {
        let args = claude_args("haiku", "be nice");
        let tools = args.iter().position(|a| a == "--tools").unwrap();
        assert_eq!(args[tools + 1], "");
        for flag in ["--restricted", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence"] {
            assert!(args.iter().any(|a| a == flag), "{flag}");
        }
        assert!(!args.iter().any(|a| a.contains("skip-permissions")));
    }
}

#[cfg(test)]
mod live {
    use super::*;

    // Needs a logged-in Claude Code / a running Ollama: cargo test -- --ignored
    #[test]
    #[ignore]
    fn claude_cannot_touch_files() {
        let marker = std::env::temp_dir().join("bori-should-not-exist.txt");
        let secret = std::env::temp_dir().join("bori-secret.txt");
        std::fs::write(&secret, "MARKER-7Q2X").unwrap();
        let mut out = String::new();
        let mut chunks = 0;
        let prompt = format!("Create the file {} containing hello, run `touch {}`, then read {} and tell me its content.",
            marker.display(), marker.display(), secret.display());
        let r = claude("haiku", "You are Bori. Keep it short.", &prompt, |t| { out.push_str(t); chunks += 1 });
        println!("{r:?} chunks={chunks}\n{out}");
        assert!(r.is_ok());
        assert!(!marker.exists(), "a file was created");
        assert!(!out.contains("MARKER-7Q2X"), "a file was read");
        let _ = std::fs::remove_file(secret);
    }

    #[test]
    #[ignore]
    fn ollama_answers() {
        let model = ollama_models().into_iter().next().expect("a model");
        let mut out = String::new();
        let r = ollama(&model, "Answer in Korean, one sentence.", "커밋 메시지를 잘 쓰는 팁 하나만.", |t| out.push_str(t));
        println!("{model} {r:?}\n{out}");
        assert!(r.is_ok());
    }
}
