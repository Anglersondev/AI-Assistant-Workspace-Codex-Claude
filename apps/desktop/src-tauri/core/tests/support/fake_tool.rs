//! Test double for external tools. Never shipped with the app.
//!
//! Copied as `<dir>/<name>[.exe]`, it reads `<dir>/<name>.spec.json`, appends
//! the call to `<dir>/<name>.calls.jsonl` and answers with the first rule whose
//! `args` equal the arguments it received, or with `default`. A rule may
//! also `write` files before answering.

use std::io::Write;
use std::{env, fs, thread, time::Duration};

use serde_json::{Value, json};

fn main() {
    let exe = env::current_exe().expect("current_exe");
    let stem = exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("tool")
        .to_string();
    let args: Vec<String> = env::args().skip(1).collect();
    let cwd = env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_default();

    let calls = exe.with_file_name(format!("{stem}.calls.jsonl"));
    if let Ok(mut log) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&calls)
    {
        // The configuration-folder variables, so tests can see which
        // account a call ran as.
        let folders: serde_json::Map<String, Value> = ["CLAUDE_CONFIG_DIR", "CODEX_HOME"]
            .into_iter()
            .filter_map(|name| env::var(name).ok().map(|v| (name.to_string(), json!(v))))
            .collect();
        // One write per line: calls made in parallel append whole lines and
        // never interleave (`writeln!` would write the newline separately).
        let line = format!("{}\n", json!({ "args": args, "cwd": cwd, "env": folders }));
        let _ = log.write_all(line.as_bytes());
    }

    let spec: Value = fs::read_to_string(exe.with_file_name(format!("{stem}.spec.json")))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    let rule = spec["rules"]
        .as_array()
        .and_then(|rules| {
            rules.iter().find(|r| {
                r["args"].as_array().is_some_and(|want| {
                    want.iter()
                        .map(|v| v.as_str().unwrap_or_default())
                        .eq(args.iter().map(String::as_str))
                })
            })
        })
        .cloned()
        .unwrap_or_else(|| spec["default"].clone());

    // Files the real tool would write, for example a config it patches, or
    // this tool's own spec so later calls answer differently.
    for file in rule["write"].as_array().into_iter().flatten() {
        if let (Some(path), Some(content)) = (file["path"].as_str(), file["content"].as_str()) {
            let _ = fs::write(path, content);
        }
    }
    if let Some(ms) = rule["sleep_ms"].as_u64() {
        thread::sleep(Duration::from_millis(ms));
    }
    let repeat = rule["repeat"].as_u64().unwrap_or(1) as usize;
    let stdout = rule["stdout"].as_str().unwrap_or_default().repeat(repeat);
    print!("{stdout}");
    eprint!("{}", rule["stderr"].as_str().unwrap_or_default());
    let _ = std::io::stdout().flush();
    std::process::exit(rule["code"].as_i64().unwrap_or(0) as i32);
}
