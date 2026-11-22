//! Small text helpers shared by the features: search matching and one-line previews.

/// True when every word of `query` appears in `haystack`, ignoring case and accents.
pub fn matches(query: &str, haystack: &str) -> bool {
    let hay = fold(haystack);
    fold(query).split_whitespace().all(|w| hay.contains(w))
}

/// Lowercase without accents, so "fleche" finds "Flèche" and "oeuvre" finds "Œuvre".
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => out.push('a'),
            'ç' => out.push('c'),
            'è' | 'é' | 'ê' | 'ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' => out.push('i'),
            'ñ' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => out.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            c => out.push(c),
        }
    }
    out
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
        assert!(matches("moitié", "moitie gauche"));
        assert_eq!(one_line("  hello  ", 10), "hello");
        assert_eq!(one_line("hello world", 5), "hello…");
        assert_eq!(one_line("a\nb", 10), "a…");
        assert_eq!(fold("Flèche À Œuvre"), "fleche a oeuvre");
    }
}
