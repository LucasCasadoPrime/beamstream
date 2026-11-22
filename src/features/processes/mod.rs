//! Running apps and processes, with their CPU and memory, to quit or force quit:
//! "quit slack" or "kill chrome" in the root search, or the Running Processes view.
//! Only the user's own processes are listed; system ones can't be stopped from here anyway.

pub mod view;

use crate::app::shared::Shared;
use crate::text::fold;
use eframe::egui;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How often the list is read again while it is on screen.
pub const REFRESH_EVERY: Duration = Duration::from_secs(2);
/// Matches among the root search's results.
pub const ROOT_LIMIT: usize = 5;
/// Words that start a root search for processes.
const VERBS: [&str; 5] = ["quit ", "kill ", "force quit ", "quitter ", "tuer "];

static READING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub pid: i32,
    pub name: String,
    /// Percent of one core, averaged over the last moments.
    pub cpu: f32,
    pub memory_kb: u64,
    /// The bundle of an app with a Dock icon; None for background processes.
    pub app: Option<PathBuf>,
}

impl Process {
    /// "4.2% CPU · 512 MB".
    pub fn usage(&self) -> String {
        format!("{:.1}% CPU  ·  {}", self.cpu, format_memory(self.memory_kb))
    }
}

#[derive(Default)]
pub struct Processes {
    pub list: Vec<Process>,
    read_at: Option<Instant>,
}

impl Processes {
    /// Apps first, then names that start with the query, then the busiest; only those whose name
    /// holds every word of `query`.
    pub fn search(&self, query: &str) -> Vec<Process> {
        let q = fold(query.trim());
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut found: Vec<(bool, &Process)> = self
            .list
            .iter()
            .filter_map(|p| {
                let name = fold(&p.name);
                words.iter().all(|w| name.contains(w)).then(|| (name.starts_with(&q), p))
            })
            .collect();
        found.sort_by(|(a_prefix, a), (b_prefix, b)| {
            b.app.is_some().cmp(&a.app.is_some()).then(b_prefix.cmp(a_prefix)).then(b.cpu.total_cmp(&a.cpu))
        });
        found.into_iter().map(|(_, p)| p.clone()).collect()
    }

    /// Drops a process that was just stopped, without waiting for the next reading.
    pub fn forget(&mut self, pid: i32) {
        self.list.retain(|p| p.pid != pid);
    }
}

/// The process name typed after "quit" or "kill" in the root search.
pub fn root_query(query: &str) -> Option<&str> {
    let q = query.trim_start();
    let lower = q.to_lowercase();
    let verb = VERBS.iter().find(|v| lower.starts_with(*v))?;
    let rest = q[verb.len()..].trim();
    (!rest.is_empty()).then_some(rest)
}

/// Reads the processes again in the background when the list is older than `REFRESH_EVERY`.
pub fn refresh(shared: Arc<Shared>, ctx: egui::Context) {
    let fresh = shared.processes.lock().unwrap().read_at.is_some_and(|t| t.elapsed() < REFRESH_EVERY);
    if fresh || READING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        if let Some(list) = read() {
            let mut p = shared.processes.lock().unwrap();
            p.list = list;
            p.read_at = Some(Instant::now());
        }
        READING.store(false, Ordering::SeqCst);
        ctx.request_repaint();
    });
}

fn read() -> Option<Vec<Process>> {
    // x: the user's processes, terminal or not. comm: the full executable path, last since it has spaces.
    let out = std::process::Command::new("ps").args(["-xo", "pid=,pcpu=,rss=,comm="]).output().ok()?;
    let mut list = parse_ps(&String::from_utf8_lossy(&out.stdout));
    let own = std::process::id() as i32;
    list.retain(|p| p.pid != own);
    #[cfg(target_os = "macos")]
    for app in crate::platform::running_apps() {
        if let Some(p) = list.iter_mut().find(|p| p.pid == app.pid) {
            p.name = app.name;
            p.app = app.bundle;
        }
    }
    Some(list)
}

/// Parses `ps -o pid=,pcpu=,rss=,comm=` lines, naming each process after its executable.
fn parse_ps(output: &str) -> Vec<Process> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let cpu = fields.next()?.replace(',', ".").parse().ok()?;
            let memory_kb = fields.next()?.parse().ok()?;
            let path = fields.collect::<Vec<_>>().join(" ");
            let name = path.rsplit('/').next().filter(|n| !n.is_empty())?.to_string();
            Some(Process { pid, name, cpu, memory_kb, app: None })
        })
        .collect()
}

pub fn format_memory(kb: u64) -> String {
    match kb {
        kb if kb >= 1024 * 1024 => format!("{:.1} GB", kb as f64 / (1024.0 * 1024.0)),
        kb if kb >= 1024 => format!("{} MB", kb / 1024),
        kb => format!("{kb} KB"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_searches() {
        let ps = "  101   5.0  20480 /usr/libexec/trustd\n  404   0.0  1024 /usr/sbin/usbd\n  202  12,5 1048576 /Applications/Google Chrome.app/Contents/MacOS/Google Chrome\n  303   3.1  4096 /Applications/Slack.app/Contents/MacOS/Slack\nbad line\n";
        let mut list = parse_ps(ps);
        assert_eq!(list.len(), 4);
        assert_eq!((list[2].pid, list[2].name.as_str(), list[2].cpu), (202, "Google Chrome", 12.5));
        assert_eq!(list[2].usage(), "12.5% CPU  ·  1.0 GB");
        list[3].app = Some("/Applications/Slack.app".into());
        let p = Processes { list, read_at: None };
        let pids = |q| p.search(q).iter().map(|p| p.pid).collect::<Vec<_>>();
        assert_eq!(pids(""), [303, 202, 101, 404]);
        assert_eq!(pids("chrome"), [202]);
        // A name starting with the query comes before a busier one that only contains it.
        assert_eq!(pids("us"), [404, 101]);
        assert!(p.search("zoom").is_empty());
    }

    #[test]
    fn root_queries() {
        assert_eq!(root_query("kill chrome"), Some("chrome"));
        assert_eq!(root_query("Quit  Slack "), Some("Slack"));
        assert_eq!(root_query("force quit zoom"), Some("zoom"));
        assert_eq!(root_query("quit"), None);
        assert_eq!(root_query("quitter"), None);
        assert_eq!(root_query("killer queen"), None);
        assert_eq!(format_memory(512), "512 KB");
    }
}
