//! Text case conversions offered by the "Change Case" command.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Lower,
    Upper,
    Title,
    Sentence,
    Camel,
    Pascal,
    Snake,
    Constant,
    Kebab,
    Dot,
    Path,
    Swap,
}

pub const ALL: [Case; 12] = [
    Case::Lower,
    Case::Upper,
    Case::Title,
    Case::Sentence,
    Case::Camel,
    Case::Pascal,
    Case::Snake,
    Case::Constant,
    Case::Kebab,
    Case::Dot,
    Case::Path,
    Case::Swap,
];

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::Lower => "lower case",
            Case::Upper => "UPPER CASE",
            Case::Title => "Title Case",
            Case::Sentence => "Sentence case",
            Case::Camel => "camelCase",
            Case::Pascal => "PascalCase",
            Case::Snake => "snake_case",
            Case::Constant => "CONSTANT_CASE",
            Case::Kebab => "kebab-case",
            Case::Dot => "dot.case",
            Case::Path => "path/case",
            Case::Swap => "sWAP cASE",
        }
    }

    /// Extra words that should find this case when searching.
    pub fn keywords(self) -> &'static str {
        match self {
            Case::Lower => "lowercase small minuscule",
            Case::Upper => "uppercase capital majuscule caps",
            Case::Title => "titlecase capitalize headline",
            Case::Sentence => "sentencecase phrase",
            Case::Camel => "camelcase",
            Case::Pascal => "pascalcase upper camel",
            Case::Snake => "snakecase underscore",
            Case::Constant => "constantcase screaming macro",
            Case::Kebab => "kebabcase dash hyphen",
            Case::Dot => "dotcase",
            Case::Path => "pathcase slash",
            Case::Swap => "swapcase invert toggle",
        }
    }

    pub fn apply(self, text: &str) -> String {
        match self {
            Case::Lower => text.to_lowercase(),
            Case::Upper => text.to_uppercase(),
            Case::Title => title_case(text),
            Case::Sentence => sentence_case(text),
            Case::Camel => join_words(text, "", |i, w| if i == 0 { w.to_lowercase() } else { capitalize(w) }),
            Case::Pascal => join_words(text, "", |_, w| capitalize(w)),
            Case::Snake => join_words(text, "_", |_, w| w.to_lowercase()),
            Case::Constant => join_words(text, "_", |_, w| w.to_uppercase()),
            Case::Kebab => join_words(text, "-", |_, w| w.to_lowercase()),
            Case::Dot => join_words(text, ".", |_, w| w.to_lowercase()),
            Case::Path => join_words(text, "/", |_, w| w.to_lowercase()),
            Case::Swap => text
                .chars()
                .flat_map(|c| {
                    if c.is_uppercase() {
                        c.to_lowercase().collect::<Vec<_>>()
                    } else if c.is_lowercase() {
                        c.to_uppercase().collect::<Vec<_>>()
                    } else {
                        vec![c]
                    }
                })
                .collect(),
        }
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars.flat_map(|c| c.to_lowercase())).collect(),
        None => String::new(),
    }
}

/// Splits text into words on anything that isn't a letter or digit, and on
/// camel-case humps ("fooBar" -> foo, Bar; "XMLHttp" -> XML, Http).
pub fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for chunk in text.split(|c: char| !c.is_alphanumeric()) {
        let chars: Vec<char> = chunk.chars().collect();
        let mut current = String::new();
        for (i, &c) in chars.iter().enumerate() {
            if i > 0 && !current.is_empty() {
                let prev = chars[i - 1];
                let next = chars.get(i + 1).copied();
                let hump = prev.is_lowercase() && c.is_uppercase();
                let acronym_end = prev.is_uppercase()
                    && c.is_uppercase()
                    && next.map(|n| n.is_lowercase()).unwrap_or(false);
                let digit_edge = prev.is_alphabetic() && c.is_numeric() || prev.is_numeric() && c.is_alphabetic();
                if hump || acronym_end || digit_edge {
                    out.push(std::mem::take(&mut current));
                }
            }
            current.push(c);
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

fn join_words(text: &str, sep: &str, f: impl Fn(usize, &str) -> String) -> String {
    words(text)
        .iter()
        .enumerate()
        .map(|(i, w)| f(i, w))
        .collect::<Vec<_>>()
        .join(sep)
}

fn title_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at_word_start = true;
    for c in text.chars() {
        if c.is_alphanumeric() || c == '\'' {
            if at_word_start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            at_word_start = false;
        } else {
            out.push(c);
            at_word_start = true;
        }
    }
    out
}

fn sentence_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at_sentence_start = true;
    for c in text.chars() {
        if c.is_alphabetic() {
            if at_sentence_start {
                out.extend(c.to_uppercase());
                at_sentence_start = false;
            } else {
                out.extend(c.to_lowercase());
            }
        } else {
            if matches!(c, '.' | '!' | '?' | '\n') {
                at_sentence_start = true;
            } else if c.is_numeric() {
                at_sentence_start = false;
            }
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        let s = "hello World fooBar XMLHttp-request 2go";
        assert_eq!(Case::Snake.apply(s), "hello_world_foo_bar_xml_http_request_2_go");
        assert_eq!(Case::Camel.apply("Hello big world"), "helloBigWorld");
        assert_eq!(Case::Pascal.apply("hello big world"), "HelloBigWorld");
        assert_eq!(Case::Constant.apply("helloBig world"), "HELLO_BIG_WORLD");
        assert_eq!(Case::Kebab.apply("Hello Big_World"), "hello-big-world");
        assert_eq!(Case::Title.apply("the QUICK brown fox"), "The Quick Brown Fox");
        assert_eq!(Case::Sentence.apply("HELLO there. how ARE you?"), "Hello there. How are you?");
        assert_eq!(Case::Swap.apply("Hello"), "hELLO");
        assert_eq!(Case::Upper.apply("éa"), "ÉA");
    }
}
