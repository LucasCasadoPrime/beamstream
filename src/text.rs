//! Small text helpers shared by the features: search matching and one-line previews.

/// True when every word of `query` appears in `haystack`, ignoring case.
pub fn matches(query: &str, haystack: &str) -> bool {
    let hay = haystack.to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

/// The first line of `text`, cut to `max` characters, with "…" when anything was left out.
pub fn one_line(text: &str, max: usize) -> String {
    let line = text.trim().lines().next().unwrap_or("").trim();
    let mut out: String = line.chars().take(max).collect();
    if line.chars().count() > max || text.trim().lines().count() > 1 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_and_previews() {
        assert!(matches("clip HIST", "Clipboard History"));
        assert!(!matches("clip case", "Clipboard History"));
        assert_eq!(one_line("  hello  ", 10), "hello");
        assert_eq!(one_line("hello world", 5), "hello…");
        assert_eq!(one_line("a\nb", 10), "a…");
    }
}
