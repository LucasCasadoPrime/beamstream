//! HTTP through `curl`, for every AI provider: a plain request, or an answer streamed line by line.
//! Headers that may hold a key go through a private temporary file, never the command line, where
//! other processes could read them.

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// curl's exit code when nothing listens at the address.
const COULD_NOT_CONNECT: i32 = 7;
/// Printed by curl after the body, so the status can be read back from the last line.
const STATUS_MARKER: &str = "\nbeamstream-http-status:";

/// Why a request got no answer.
#[derive(Debug, PartialEq)]
pub enum Problem {
    /// Nothing listens at the address (Ollama isn't running).
    NotRunning,
    /// The server refused the request; its own message, when it gave one.
    Refused { status: u16, body: String },
    Other(String),
}

/// A request's headers, written to a file only this user can read for as long as curl runs.
struct HeaderFile(Option<PathBuf>);

impl HeaderFile {
    fn new(headers: &[(&str, String)]) -> Result<HeaderFile, Problem> {
        if headers.is_empty() {
            return Ok(HeaderFile(None));
        }
        let name = format!("beamstream-headers-{}-{}", std::process::id(), chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0));
        let path = std::env::temp_dir().join(name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| Problem::Other(e.to_string()))?;
        for (name, value) in headers {
            writeln!(file, "{name}: {value}").map_err(|e| Problem::Other(e.to_string()))?;
        }
        Ok(HeaderFile(Some(path)))
    }

    fn args(&self) -> Vec<String> {
        self.0.iter().flat_map(|p| ["-H".to_string(), format!("@{}", p.display())]).collect()
    }
}

impl Drop for HeaderFile {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

fn curl(timeout_secs: u32, headers: &HeaderFile) -> Command {
    let mut c = Command::new("curl");
    c.args(["-sS", "--max-time", &timeout_secs.to_string(), "-w", &format!("{STATUS_MARKER}%{{http_code}}")]);
    c.args(headers.args());
    c
}

/// Splits what curl printed into the body and the HTTP status.
fn split_status(out: &str) -> (&str, u16) {
    match out.rfind(STATUS_MARKER) {
        Some(at) => (&out[..at], out[at + STATUS_MARKER.len()..].trim().parse().unwrap_or(0)),
        None => (out, 0),
    }
}

/// A GET request's body.
pub fn get(url: &str, headers: &[(&str, String)], timeout_secs: u32) -> Result<String, Problem> {
    let header_file = HeaderFile::new(headers)?;
    let out = curl(timeout_secs, &header_file).arg(url).output().map_err(|e| Problem::Other(e.to_string()))?;
    if !out.status.success() {
        return Err(curl_problem(out.status.code(), &String::from_utf8_lossy(&out.stderr)));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = split_status(&text);
    if status >= 400 {
        return Err(Problem::Refused { status, body: body.to_string() });
    }
    Ok(body.to_string())
}

/// POSTs `body` as JSON and calls `on_line` for each line of the answer as it arrives; stops early,
/// ending curl, when `on_line` returns false.
pub fn stream(
    url: &str,
    headers: &[(&str, String)],
    body: &str,
    timeout_secs: u32,
    mut on_line: impl FnMut(&str) -> bool,
) -> Result<(), Problem> {
    let header_file = HeaderFile::new(headers)?;
    let mut child = curl(timeout_secs, &header_file)
        .args(["-N", "-H", "Content-Type: application/json", "--data-binary", "@-", url])
        // The body goes through stdin, so nothing typed ever becomes part of the command.
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Problem::Other(e.to_string()))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
    }
    // Lines that weren't part of the stream: an error body, then the status.
    let mut rest = String::new();
    let mut stopped = false;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            rest.push_str(&line);
            rest.push('\n');
            if !on_line(&line) {
                stopped = true;
                break;
            }
        }
    }
    if stopped {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(());
    }
    let output = child.wait_with_output().map_err(|e| Problem::Other(e.to_string()))?;
    if !output.status.success() {
        return Err(curl_problem(output.status.code(), &String::from_utf8_lossy(&output.stderr)));
    }
    let (body, status) = split_status(rest.trim_end());
    if status >= 400 {
        return Err(Problem::Refused { status, body: body.to_string() });
    }
    Ok(())
}

fn curl_problem(code: Option<i32>, stderr: &str) -> Problem {
    if code == Some(COULD_NOT_CONNECT) {
        return Problem::NotRunning;
    }
    let first = stderr.lines().find(|l| !l.trim().is_empty()).unwrap_or("No answer");
    Problem::Other(first.trim().trim_start_matches("curl: ").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn reads_the_status_after_the_body() {
        assert_eq!(split_status("{\"ok\":1}\nbeamstream-http-status:200"), ("{\"ok\":1}", 200));
        assert_eq!(split_status("{\"error\":{}}\nbeamstream-http-status:401\n"), ("{\"error\":{}}", 401));
        assert_eq!(split_status("no marker"), ("no marker", 0));
    }

    #[test]
    fn a_closed_port_means_not_running() {
        assert_eq!(curl_problem(Some(7), "curl: (7) Failed to connect"), Problem::NotRunning);
        assert_eq!(curl_problem(Some(28), "curl: (28) Operation timed out\n"), Problem::Other("(28) Operation timed out".into()));
    }

    #[test]
    fn headers_stay_out_of_the_command_line_and_are_removed() {
        let file = HeaderFile::new(&[("x-api-key", "secret".to_string())]).unwrap();
        let args = file.args();
        assert!(!args.iter().any(|a| a.contains("secret")));
        let path = file.0.clone().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "x-api-key: secret\n");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        drop(file);
        assert!(!path.exists());
    }
}
