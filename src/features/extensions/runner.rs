//! Runs extension commands in the background, one at a time per extension, and keeps the latest
//! results. While a command runs, only the newest query typed meanwhile is run next.

use super::manifest::Extension;
use super::protocol::{self, Item};
use crate::app::shared::Shared;
use eframe::egui;
use std::collections::HashMap;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A command still running after this is stopped.
const TIMEOUT: Duration = Duration::from_secs(5);
/// More output than any list of results needs; the rest is ignored.
const MAX_OUTPUT: u64 = 1024 * 1024;
const POLL: Duration = Duration::from_millis(10);
/// Where Homebrew and other tools live: apps opened from Finder get a minimal PATH.
const EXTRA_PATH: &str = "/opt/homebrew/bin:/usr/local/bin";

#[derive(Default)]
pub struct Results {
    runs: HashMap<String, Run>,
}

#[derive(Default)]
struct Run {
    /// The query the items answer.
    answered: Option<String>,
    items: Vec<Item>,
    error: Option<String>,
    /// The query being run now, if any.
    running: Option<String>,
    /// The newest query typed while running, run next.
    next: Option<String>,
}

/// An extension's latest results, possibly for an earlier query while the new one runs.
pub struct Latest<'a> {
    pub items: &'a [Item],
    pub error: Option<&'a str>,
    pub running: bool,
}

impl Results {
    pub fn latest(&self, id: &str) -> Latest<'_> {
        match self.runs.get(id) {
            Some(run) => Latest { items: &run.items, error: run.error.as_deref(), running: run.running.is_some() },
            None => Latest { items: &[], error: None, running: false },
        }
    }

    /// Makes the next request run again even for the same query, for results that change on their own.
    pub fn forget(&mut self, id: &str) {
        if let Some(run) = self.runs.get_mut(id) {
            run.answered = None;
        }
    }

    pub fn forget_all(&mut self) {
        self.runs.values_mut().for_each(|run| run.answered = None);
    }
}

/// Runs the extension for `query` unless its results already answer it.
pub fn request(shared: Arc<Shared>, ctx: egui::Context, ext: &Extension, query: &str) {
    {
        let mut results = shared.extension_results.lock().unwrap();
        let run = results.runs.entry(ext.id.clone()).or_default();
        if let Some(current) = &run.running {
            if current != query {
                run.next = Some(query.to_string());
            }
            return;
        }
        if run.answered.as_deref() == Some(query) {
            return;
        }
        run.running = Some(query.to_string());
    }
    let ext = ext.clone();
    let mut query = query.to_string();
    std::thread::spawn(move || loop {
        let outcome = execute(&ext, std::slice::from_ref(&query)).and_then(|out| protocol::parse(&out));
        // Decided under the same lock as the results, so a request never starts a second runner.
        let next = {
            let mut results = shared.extension_results.lock().unwrap();
            let run = results.runs.entry(ext.id.clone()).or_default();
            match outcome {
                Ok(items) => (run.items, run.error) = (items, None),
                Err(e) => (run.items, run.error) = (Vec::new(), Some(e)),
            }
            run.answered = Some(query.clone());
            run.running = run.next.take().filter(|next| *next != query);
            run.running.clone()
        };
        ctx.request_repaint();
        match next {
            Some(next) => query = next,
            None => break,
        }
    });
}

/// Runs a result's "run" action: the command with `args`, its first printed line shown in the footer.
/// The results are read again afterwards, since the action may have changed them.
pub fn run_action(shared: Arc<Shared>, ctx: egui::Context, ext: &Extension, args: Vec<String>) {
    let ext = ext.clone();
    std::thread::spawn(move || {
        let message = match execute(&ext, &args) {
            Ok(out) => out.lines().next().unwrap_or("").trim().to_string(),
            Err(e) => format!("{}: {e}", ext.manifest.name),
        };
        if !message.is_empty() {
            shared.notify(message);
        }
        shared.extension_results.lock().unwrap().forget(&ext.id);
        ctx.request_repaint();
    });
}

/// Runs the command with `args` through /bin/sh in the extension's folder and returns what it
/// printed, or the first line of its errors.
pub fn execute(ext: &Extension, args: &[String]) -> Result<String, String> {
    execute_within(ext, args, TIMEOUT)
}

/// `execute` with its time limit. The command runs in a process group of its own, so stopping it
/// also stops what it started; and its output is awaited only until the deadline, since a process
/// it left running could hold the output open forever.
fn execute_within(ext: &Extension, args: &[String], timeout: Duration) -> Result<String, String> {
    let path = format!("{EXTRA_PATH}:{}", std::env::var("PATH").unwrap_or_default());
    let mut child = Command::new("/bin/sh")
        .arg("-c")
        // The arguments reach the command as "$@", never as shell text.
        .arg(format!("{} \"$@\"", ext.manifest.command))
        .arg(&ext.id)
        .args(args)
        .current_dir(&ext.dir)
        .env("PATH", path)
        .env("BEAMSTREAM_EXTENSION_DIR", &ext.dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("Could not start: {e}"))?;
    let group = child.id();
    let stdout = read_in_background(child.stdout.take());
    let stderr = read_in_background(child.stderr.take());
    let deadline = Instant::now() + timeout;
    let stopped = || format!("Stopped after {} seconds", timeout.as_secs_f32().ceil());
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() > deadline => {
                kill_group(group);
                let _ = child.wait();
                return Err(stopped());
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(e) => return Err(e.to_string()),
        }
    };
    let left = || deadline.saturating_duration_since(Instant::now()).max(POLL);
    let Ok(out) = stdout.recv_timeout(left()) else {
        // The command ended but something it started still holds the output.
        kill_group(group);
        return Err(stopped());
    };
    if status.success() {
        return Ok(out);
    }
    let err = stderr.recv_timeout(left()).unwrap_or_default();
    Err(err.lines().find(|l| !l.trim().is_empty()).map_or_else(|| format!("Failed ({status})"), |l| l.trim().to_string()))
}

/// Stops every process of the group the command started in.
fn kill_group(group: u32) {
    let _ = Command::new("/bin/kill").args(["-KILL", "--", &format!("-{group}")]).status();
}

/// Reads up to `MAX_OUTPUT` of a pipe on another thread, so a full pipe never blocks the command,
/// and hands it over when the pipe closes.
fn read_in_background(pipe: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = pipe {
            let mut limited = pipe.take(MAX_OUTPUT);
            let _ = limited.read_to_end(&mut bytes);
            // Drain the rest without keeping it, so the command never blocks on a full pipe.
            let _ = std::io::copy(&mut limited.into_inner(), &mut std::io::sink());
        }
        let _ = send.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receive
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::extensions::manifest::Manifest;

    fn extension(command: &str) -> Extension {
        let manifest = Manifest { name: "Test".into(), description: String::new(), keyword: None, icon: None, command: command.into() };
        Extension { id: "test".into(), dir: std::env::temp_dir(), manifest }
    }

    #[test]
    fn passes_the_query_as_an_argument_and_reports_failures() {
        let echo = extension(r#"printf '[{"title": "%s"}]'"#);
        let out = execute(&echo, &["it's $HOME; `x`".into()]).unwrap();
        assert_eq!(protocol::parse(&out).unwrap()[0].title, "it's $HOME; `x`");
        assert_eq!(execute(&extension("echo oops >&2; exit 3"), &[]), Err("oops".into()));
        assert!(execute(&extension("exit 1"), &[]).unwrap_err().starts_with("Failed"));
    }

    #[test]
    fn a_process_left_running_does_not_block_the_extension() {
        // The shell exits at once, but `sleep` keeps the output open: this used to wait forever.
        let started = Instant::now();
        let result = execute_within(&extension("sleep 30 & echo '[]'"), &[], Duration::from_secs(1));
        assert_eq!(result, Err("Stopped after 1 seconds".into()));
        assert!(started.elapsed() < Duration::from_secs(5));
        let slow = execute_within(&extension("sleep 30"), &[], Duration::from_secs(1));
        assert!(slow.unwrap_err().starts_with("Stopped"));
    }
}
