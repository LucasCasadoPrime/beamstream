//! Emoji and symbols, searched by name and pasted into the app in front: ":fire" in the root
//! search, or anything in the Emoji & Symbols view ("flèche", "coeur", "check").
//! Emoji names come from Unicode (English) and GitHub shortcodes; symbols have French names too.

pub mod view;

use crate::text::fold;

/// Emoji among the root search's results, after ":".
pub const ROOT_LIMIT: usize = 8;
/// Results in the Emoji & Symbols view.
pub const VIEW_LIMIT: usize = 120;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Glyph {
    pub text: &'static str,
    pub name: &'static str,
    /// The GitHub shortcode without colons, for emoji.
    pub shortcode: Option<&'static str>,
    /// Drawn in color by the system; symbols are plain text.
    pub is_emoji: bool,
}

/// Typographic and technical symbols: the glyph, its English name, then French words.
const SYMBOLS: &[(&str, &str, &str)] = &[
    ("→", "right arrow", "flèche droite"),
    ("←", "left arrow", "flèche gauche"),
    ("↑", "up arrow", "flèche haut"),
    ("↓", "down arrow", "flèche bas"),
    ("↔", "left right arrow", "flèche double"),
    ("⇒", "rightwards double arrow", "implies flèche double implique"),
    ("⇔", "left right double arrow", "equivalent flèche double équivalent"),
    ("↩", "return key", "enter touche retour entrée"),
    ("⌘", "command key", "touche commande"),
    ("⌥", "option key", "alt touche option"),
    ("⌃", "control key", "touche contrôle"),
    ("⇧", "shift key", "touche majuscule"),
    ("⎋", "escape key", "touche échap"),
    ("⌫", "delete key", "backspace touche effacer"),
    ("•", "bullet", "puce"),
    ("·", "middle dot", "point médian"),
    ("…", "ellipsis", "points de suspension"),
    ("—", "em dash", "tiret cadratin"),
    ("–", "en dash", "tiret demi cadratin"),
    ("«", "left guillemet", "quote guillemet ouvrant"),
    ("»", "right guillemet", "quote guillemet fermant"),
    ("“", "left double quote", "guillemet anglais ouvrant"),
    ("”", "right double quote", "guillemet anglais fermant"),
    ("’", "apostrophe", "right single quote apostrophe typographique"),
    ("©", "copyright", ""),
    ("®", "registered", "marque déposée"),
    ("™", "trademark", "marque commerciale"),
    ("°", "degree", "degré"),
    ("±", "plus minus", "plus ou moins"),
    ("×", "multiplication", "times multiplié fois"),
    ("÷", "division", "divided divisé"),
    ("≠", "not equal", "différent"),
    ("≈", "almost equal", "approximately environ égal"),
    ("≤", "less than or equal", "inférieur ou égal"),
    ("≥", "greater than or equal", "supérieur ou égal"),
    ("∞", "infinity", "infini"),
    ("√", "square root", "racine carrée"),
    ("π", "pi", ""),
    ("∑", "sum", "sigma somme"),
    ("Δ", "delta", ""),
    ("µ", "micro", "mu"),
    ("½", "one half", "demi"),
    ("¼", "one quarter", "quart"),
    ("¾", "three quarters", "trois quarts"),
    ("²", "superscript two", "squared carré exposant"),
    ("³", "superscript three", "cubed cube exposant"),
    ("‰", "per mille", "pour mille"),
    ("€", "euro", ""),
    ("£", "pound sterling", "livre"),
    ("¥", "yen", ""),
    ("¢", "cent", ""),
    ("§", "section", "paragraphe"),
    ("¶", "pilcrow", "paragraph pied de mouche"),
    ("†", "dagger", "croix obèle"),
    ("✓", "check mark", "coche"),
    ("✗", "cross mark", "ballot x croix"),
    ("★", "black star", "étoile pleine"),
    ("☆", "white star", "étoile vide"),
    ("♥", "heart suit", "cœur"),
    ("№", "numero sign", "numéro"),
];

/// A glyph with what searches look at: every name, folded, and the exact ones as "|fire|".
struct Entry {
    glyph: Glyph,
    words: String,
    exact: String,
}

/// Emoji first in Unicode order, then symbols, so an empty search shows the familiar faces.
fn all() -> impl Iterator<Item = Entry> {
    let emoji = emojis::iter().map(|e| {
        let names: Vec<String> = std::iter::once(e.name()).chain(e.shortcodes()).map(|n| fold(&n.replace('_', " "))).collect();
        let glyph = Glyph { text: e.as_str(), name: e.name(), shortcode: e.shortcode(), is_emoji: true };
        Entry { glyph, words: names.join(" "), exact: format!("|{}|", names.join("|")) }
    });
    let symbols = SYMBOLS.iter().map(|&(text, name, french)| Entry {
        glyph: Glyph { text, name, shortcode: None, is_emoji: false },
        words: fold(&format!("{name} {french}")),
        exact: format!("|{}|", fold(name)),
    });
    emoji.chain(symbols)
}

/// The glyphs matching `query` (colons around it are ignored), best first; the first `limit`
/// of all of them for an empty query.
pub fn search(query: &str, limit: usize) -> Vec<Glyph> {
    let q = fold(query.trim().trim_start_matches(':').trim_end_matches(':').trim());
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut found: Vec<(u8, usize, Glyph)> =
        all().enumerate().filter_map(|(i, e)| Some((score(&e, &q, &words)?, i, e.glyph))).collect();
    found.sort_by_key(|&(s, i, _)| (s, i));
    found.into_iter().take(limit).map(|(_, _, g)| g).collect()
}

/// How well the names match, lower is better: a whole name, whole words, the start of words.
fn score(entry: &Entry, q: &str, words: &[&str]) -> Option<u8> {
    if words.is_empty() {
        return Some(0);
    }
    let hay: Vec<&str> = entry.words.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if entry.exact.contains(&format!("|{q}|")) {
        Some(0)
    } else if words.iter().all(|w| hay.contains(w)) {
        Some(1)
    } else if words.iter().all(|w| hay.iter().any(|h| h.starts_with(w))) {
        Some(2)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(found: Vec<Glyph>) -> Vec<&'static str> {
        found.into_iter().map(|g| g.text).collect()
    }

    #[test]
    fn finds_emoji_and_symbols() {
        assert_eq!(texts(search(":fire", 1)), ["🔥"]);
        assert_eq!(texts(search(":rocket:", 1)), ["🚀"]);
        assert_eq!(texts(search("thumbs up", 1)), ["👍"]);
        assert!(texts(search("fleche droite", 5)).contains(&"→"));
        assert_eq!(texts(search("coeur", 5)), ["♥"]);
        assert_eq!(texts(search("check", 10)).iter().filter(|t| **t == "✓").count(), 1);
        assert!(search("qwxzv", 5).is_empty());
        assert_eq!(search("", 3).len(), 3);
    }
}
