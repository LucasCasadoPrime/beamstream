//! What an extension's command prints: the results to show, each with what ↩ and ⌘↩ do.
//! See docs/extensions.md for the format.

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Item {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    /// Shown on the right of the row.
    #[serde(default)]
    pub accessory: String,
    /// An emoji or a short text drawn as the row's icon.
    #[serde(default)]
    pub icon: Option<String>,
    /// What ↩ does.
    #[serde(default)]
    pub action: Option<Action>,
    /// What ⌘↩ does.
    #[serde(default)]
    pub alt: Option<Action>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Action {
    /// Shown in the footer instead of the default ("Copy Time" rather than "Copy").
    #[serde(default)]
    pub label: Option<String>,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Kind {
    /// Opens a web address, a file or a folder with its default app.
    Open { target: String },
    /// Puts the text on the clipboard.
    Copy { text: String },
    /// Pastes the text into the app in front, then puts the clipboard back.
    Paste { text: String },
    /// Runs the extension's command again with these arguments instead of the query; the first
    /// line it prints is shown in the footer.
    Run { args: Vec<String> },
}

impl Action {
    /// For the footer: the extension's label, else "Open", "Copy", "Paste" or "Run".
    pub fn label(&self) -> String {
        let default = match self.kind {
            Kind::Open { .. } => "Open",
            Kind::Copy { .. } => "Copy",
            Kind::Paste { .. } => "Paste",
            Kind::Run { .. } => "Run",
        };
        self.label.clone().unwrap_or_else(|| default.to_string())
    }
}

/// The items in the command's output: `{"items": [...]}` or a bare `[...]`.
pub fn parse(output: &str) -> Result<Vec<Item>, String> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Output {
        Wrapped { items: Vec<Item> },
        Bare(Vec<Item>),
    }
    let text = output.trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    match serde_json::from_str::<Output>(text) {
        Ok(Output::Wrapped { items } | Output::Bare(items)) => Ok(items),
        Err(e) => Err(format!("Output is not valid result JSON: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_shapes_and_actions() {
        let wrapped = r#"{"items": [{"title": "Paris", "subtitle": "14:05", "icon": "🇫🇷",
            "action": {"type": "copy", "text": "14:05", "label": "Copy Time"}, "alt": {"type": "run", "args": ["fav", "paris"]}}]}"#;
        let items = parse(wrapped).unwrap();
        assert_eq!(items[0].title, "Paris");
        let action = items[0].action.clone().unwrap();
        assert_eq!((action.kind, action.label.as_deref()), (Kind::Copy { text: "14:05".into() }, Some("Copy Time")));
        let alt = items[0].alt.clone().unwrap();
        assert_eq!((alt.kind.clone(), alt.label()), (Kind::Run { args: vec!["fav".into(), "paris".into()] }, "Run".into()));

        let bare = r#"[{"title": "Docs", "action": {"type": "open", "target": "https://example.com"}}]"#;
        assert_eq!(parse(bare).unwrap()[0].action.as_ref().map(Action::label).as_deref(), Some("Open"));
        assert_eq!(parse("  \n").unwrap(), []);
        assert!(parse("hello").is_err());
        assert!(parse(r#"[{"title": "x", "action": {"type": "launch"}}]"#).is_err());
    }
}
