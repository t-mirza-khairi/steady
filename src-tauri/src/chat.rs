//! Chat with Claude, in the app window or in a terminal (`pelacak-belajar --chat`). Claude Code runs
//! the agent loop and owns the login; this file passes messages along and asks before a tool changes data.
use crate::files::AppResult;
use crate::{commands, files, mcp};
use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Error, ErrorKind, Result, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

const PREFIX: &str = "mcp__pelacak-belajar__";

const PROMPT: &str = "Kamu asisten belajar di dalam aplikasi Steady. Jawab dalam bahasa Indonesia yang santai dan ringkas, \
tanpa Markdown karena tampil sebagai teks biasa. Tool yang mengubah data akan dikonfirmasi ke pengguna oleh aplikasi. \
Kalau pengguna menolak, jangan ulangi panggilan yang sama.";

#[derive(Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Text { text: String },
    /// `fields` is `input` with readable labels.
    Ask { id: String, title: String, fields: Vec<(String, String)>, input: Value },
    End { error: Option<String> },
}

fn start() -> Result<(Child, ChildStdin, BufReader<ChildStdout>)> {
    let root = commands::root();
    let rules = files::read_optional(&root.join("CLAUDE.md")).map_err(Error::other)?.unwrap_or_default();
    let config = json!({ "mcpServers": { "pelacak-belajar": {
        "command": std::env::current_exe()?, "args": ["--mcp"], "env": { "STUDY_DIR": root },
    } } });
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let mut claude = Command::new("claude")
        // Apps opened from Finder do not get the shell's PATH.
        .env("PATH", format!("{}:{}/.local/bin:/opt/homebrew/bin:/usr/local/bin", var("PATH"), var("HOME")))
        .args(["-p", "--verbose", "--input-format", "stream-json", "--output-format", "stream-json"])
        // Without saved settings, no allow rule or hook can skip the confirmation.
        .args(["--setting-sources", "", "--permission-mode", "manual", "--permission-prompt-tool", "stdio"])
        .args(["--tools", "", "--disable-slash-commands", "--strict-mcp-config", "--mcp-config", &config.to_string()])
        .args(["--allowedTools", &read_only_tools().join(",")])
        .args(["--system-prompt", &format!("{PROMPT}\n\n{rules}")])
        // A key in the environment would be billed instead of the user's Claude login.
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => Error::other(format!("Claude Code atau folder {} tidak ditemukan.", root.display())),
            _ => e,
        })?;
    let to_claude = claude.stdin.take().unwrap();
    let from_claude = BufReader::new(claude.stdout.take().unwrap());
    Ok((claude, to_claude, from_claude))
}

pub fn read_only_tools() -> Vec<String> {
    mcp::tools()
        .iter()
        .filter(|t| t["annotations"]["readOnlyHint"] == true)
        .map(|t| format!("{PREFIX}{}", t["name"].as_str().unwrap()))
        .collect()
}

/// Labels a call with the descriptions from the tool list. Every input value is kept.
fn ask_event(id: &str, tool: &str, input: &Value) -> Event {
    let name = tool.trim_start_matches(PREFIX);
    let tool = mcp::tools().into_iter().find(|t| t["name"] == name).unwrap_or_default();
    let title = tool["description"].as_str().and_then(|d| d.split('.').next()).unwrap_or(name);
    let fields = input.as_object().into_iter().flatten().map(|(key, value)| {
        let description = tool["inputSchema"]["properties"][key]["description"].as_str();
        let label = description.and_then(|d| d.split([',', '.']).next()).unwrap_or(key);
        let shown = match value {
            Value::String(s) => s.clone(),
            Value::Bool(b) => if *b { "ya" } else { "tidak" }.into(),
            Value::Null => "kosong".into(),
            other => other.to_string(),
        };
        (label.to_string(), shown)
    });
    Event::Ask { id: id.into(), title: title.into(), fields: fields.collect(), input: input.clone() }
}

fn parse(line: &str) -> Result<Vec<Event>> {
    let event: Value = serde_json::from_str(line)?;
    Ok(match event["type"].as_str().unwrap_or_default() {
        // API errors also arrive as assistant text; the result event reports them.
        "assistant" if event["error"].is_null() => {
            let blocks = event["message"]["content"].as_array().into_iter().flatten();
            blocks.filter_map(|b| b["text"].as_str()).map(|t| Event::Text { text: t.into() }).collect()
        }
        "control_request" => {
            let request = &event["request"];
            match (request["subtype"].as_str(), event["request_id"].as_str(), request["tool_name"].as_str()) {
                (Some("can_use_tool"), Some(id), Some(tool)) => vec![ask_event(id, tool, &request["input"])],
                _ => return Err(Error::other("Claude Code mengirim permintaan yang tidak dikenal.")),
            }
        }
        "result" => {
            let reason = event["result"].as_str().or(event["subtype"].as_str()).unwrap_or("tanpa keterangan");
            vec![Event::End { error: (event["is_error"] == true).then(|| reason.into()) }]
        }
        _ => vec![],
    })
}

fn send(to_claude: &mut impl Write, message: Value) -> Result<()> {
    writeln!(to_claude, "{message}")?;
    to_claude.flush()
}

fn send_text(to_claude: &mut impl Write, text: &str) -> Result<()> {
    send(to_claude, json!({ "type": "user", "message": { "role": "user", "content": text } }))
}

fn send_answer(to_claude: &mut impl Write, id: &str, input: &Value, allow: bool) -> Result<()> {
    let decision = if allow {
        json!({ "behavior": "allow", "updatedInput": input })
    } else {
        json!({ "behavior": "deny", "message": "Pengguna menolak." })
    };
    send(to_claude, json!({ "type": "control_response", "response": { "subtype": "success", "request_id": id, "response": decision } }))
}

// App window

struct Running {
    claude: Child,
    to_claude: ChildStdin,
}

#[derive(Default)]
pub struct Chat(Mutex<Option<Running>>);

fn stop(running: Option<Running>) {
    if let Some(mut r) = running {
        let _ = r.claude.kill();
        let _ = r.claude.wait();
    }
}

/// Sends Claude's events to the window until this process ends or is replaced by a new chat.
fn forward(app: AppHandle, id: u32, from_claude: impl BufRead) {
    let chat = app.state::<Chat>();
    let mut error = "Claude Code berhenti.".to_string();
    for line in from_claude.lines() {
        let events = match line.and_then(|l| parse(&l)) {
            Ok(events) => events,
            Err(e) => {
                error = e.to_string();
                break;
            }
        };
        let running = chat.0.lock().unwrap();
        if running.as_ref().is_none_or(|r| r.claude.id() != id) {
            return;
        }
        for event in events {
            let _ = app.emit("chat", event);
        }
    }
    let mut running = chat.0.lock().unwrap();
    if running.as_ref().is_some_and(|r| r.claude.id() == id) {
        stop(running.take());
        let _ = app.emit("chat", Event::End { error: Some(error) });
    }
}

#[tauri::command(async)]
pub fn chat_send(app: AppHandle, chat: State<Chat>, text: String) -> AppResult<()> {
    let mut running = chat.0.lock().unwrap();
    if running.is_none() {
        let (claude, to_claude, from_claude) = start().map_err(|e| e.to_string())?;
        let id = claude.id();
        *running = Some(Running { claude, to_claude });
        std::thread::spawn(move || forward(app, id, from_claude));
    }
    send_text(&mut running.as_mut().unwrap().to_claude, &text).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn chat_answer(chat: State<Chat>, id: String, input: Value, allow: bool) -> AppResult<()> {
    let mut running = chat.0.lock().unwrap();
    let r = running.as_mut().ok_or("Percakapan ini sudah berakhir.")?;
    send_answer(&mut r.to_claude, &id, &input, allow).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn chat_reset(chat: State<Chat>) {
    stop(chat.0.lock().unwrap().take());
}

// Terminal

pub fn run() -> Result<()> {
    let (mut claude, to_claude, from_claude) = start()?;
    println!("Steady chat. Ketik /keluar untuk selesai.");
    let result = converse(std::io::stdin().lock(), std::io::stdout(), to_claude, from_claude);
    // converse dropped Claude's stdin, which tells it to exit.
    claude.wait()?;
    result
}

/// `None` when the user's input has ended.
fn ask(user: &mut impl BufRead, screen: &mut impl Write, question: &str) -> Result<Option<String>> {
    write!(screen, "{question}")?;
    screen.flush()?;
    let mut line = String::new();
    Ok((user.read_line(&mut line)? > 0).then(|| line.trim().to_string()))
}

pub fn converse(mut user: impl BufRead, mut screen: impl Write, mut to_claude: impl Write, from_claude: impl BufRead) -> Result<()> {
    let mut lines = from_claude.lines();
    while let Some(text) = ask(&mut user, &mut screen, "\nKamu: ")? {
        match text.as_str() {
            "" => continue,
            "/keluar" => break,
            _ => send_text(&mut to_claude, &text)?,
        }
        let mut answering = true;
        while answering {
            let line = lines.next().ok_or_else(|| Error::other("Claude Code berhenti sebelum menjawab."))??;
            for event in parse(&line)? {
                match event {
                    Event::Text { text } => writeln!(screen, "\nSteady: {text}")?,
                    Event::Ask { id, title, fields, input } => {
                        writeln!(screen, "\nSteady minta izin: {title}")?;
                        for (label, value) in fields {
                            // Debug quoting keeps control characters from changing what the terminal shows.
                            writeln!(screen, "  {label}: {value:?}")?;
                        }
                        let answer = ask(&mut user, &mut screen, "Izinkan? (y/t) ")?.unwrap_or_default().to_lowercase();
                        send_answer(&mut to_claude, &id, &input, ["y", "ya"].contains(&answer.as_str()))?;
                    }
                    Event::End { error } => {
                        if let Some(reason) = error {
                            writeln!(screen, "\nGagal: {reason}")?;
                        }
                        answering = false;
                    }
                }
            }
        }
    }
    Ok(())
}
