//! The root search: the commands, plus everything else that matches the query: processes to
//! quit, a keyword web search, emoji, the calculator, conversions, applications, system commands,
//! window layouts, snippets, files, case styles and the AI (a question, or an action on the selection).

pub mod view;

use super::ai::{self, Task};
use super::apps::{App, Catalog};
use super::convert::{self, Conversion, Rates};
use super::emoji::{self, Glyph};
use super::extensions::{self, runner, Extension, Item};
use super::files::{self, File};
use super::processes::{self, Process, Processes};
use super::snippets::{self, Snippet, Snippets};
use super::system::{self, Action};
use super::web::{self, Engine, Search};
use super::windows;
use super::{calculator, change_case, change_case::Case};
use crate::text::matches;

/// At most this many applications in the results, so commands stay in view.
const MAX_APPS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    ClipboardHistory,
    AiChat,
    ChangeCase,
    SearchFiles,
    Snippets,
    Emoji,
    Processes,
    ExtensionStore,
    ExtensionsFolder,
    Welcome,
    ClipboardSettings,
    HotkeySetup,
    Accessibility,
    Settings,
    Quit,
}

impl Command {
    pub fn title(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Clipboard History",
            Command::AiChat => "AI Chat",
            Command::ChangeCase => "Change Case",
            Command::SearchFiles => "Search Files",
            Command::Snippets => "Snippets",
            Command::Emoji => "Emoji & Symbols",
            Command::Processes => "Running Processes",
            Command::ExtensionStore => "Extension Store",
            Command::ExtensionsFolder => "Open Extensions Folder",
            Command::Welcome => "Welcome Tour",
            Command::ClipboardSettings => "Clipboard Settings",
            Command::HotkeySetup => "Use ⌘ Space for Beamstream",
            Command::Accessibility => "Allow Accessibility Access",
            Command::Settings => "Beamstream Settings",
            Command::Quit => "Quit Beamstream",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Search what you copied",
            Command::AiChat => "Ask Ollama, Claude or OpenAI",
            Command::ChangeCase => "Convert the selected text",
            Command::SearchFiles => "Find files and folders in your home",
            Command::Snippets => "Paste saved texts",
            Command::Emoji => "Search and paste emoji and symbols",
            Command::Processes => "Quit apps and processes, see CPU and memory",
            Command::ExtensionStore => "Install extensions from GitHub",
            Command::ExtensionsFolder => "Add an extension: one folder each",
            Command::Welcome => "What Beamstream does, and its hotkey",
            Command::ClipboardSettings => "Keep history for, primary action",
            Command::HotkeySetup => "Turn off Spotlight's shortcut",
            Command::Accessibility => "Needed to paste and read selected text",
            Command::Settings => "Hotkey, launch at login, search keywords",
            Command::Quit => "Stop running in the background",
        }
    }

    /// Extra words that should find this command when searching.
    fn keywords(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "clipboard history paste copy presse-papiers historique",
            Command::AiChat => "ai ia chat ask question ollama llm gpt assistant demander",
            Command::ChangeCase => "change case text casse majuscule minuscule",
            Command::SearchFiles => "files folders documents find fichiers dossiers chercher",
            Command::Snippets => "snippets text templates signature address textes modeles",
            Command::Emoji => "emoji symbols smiley arrow emoticone symboles fleche",
            Command::Processes => "processes kill quit force activity monitor cpu memory processus tuer moniteur",
            Command::ExtensionStore => "store extensions plugins install download github catalog magasin installer telecharger",
            Command::ExtensionsFolder => "extensions plugins install add scripts installer ajouter",
            Command::Welcome => "welcome tour help onboarding start bienvenue aide",
            Command::ClipboardSettings => "settings preferences clipboard reglages",
            Command::HotkeySetup => "hotkey shortcut spotlight cmd space raccourci",
            Command::Accessibility => "accessibility permission",
            Command::Settings => "settings preferences hotkey shortcut login startup web search keywords reglages raccourci demarrage",
            Command::Quit => "quit exit quitter",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum RootItem {
    /// The query is "quit" or "kill" and part of a process name.
    Process(Process),
    /// A result of the extension whose keyword starts the query.
    ExtensionItem(Extension, Item),
    /// The query starts with a search engine's keyword; or, last in the list, the whole query searched.
    Web(Search),
    /// The query starts with ":".
    Emoji(Glyph),
    /// The search field holds arithmetic; its answer is computed from the query.
    Calc,
    /// Asks the AI this question: last in the list, or first after the "ai" keyword.
    Ask(String),
    /// An AI action on the selected text.
    AiTask(Task),
    Convert(Conversion),
    App(App),
    Command(Command),
    System(Action),
    /// Keep Awake is on; the text says until when.
    StopAwake(String),
    Window(windows::Action),
    /// An installed extension; ↩ opens its own view.
    Extension(Extension),
    Snippet(Snippet),
    File(File),
    Case(Case),
}

/// Where the root search looks besides its own commands.
pub struct Sources<'a> {
    pub apps: &'a Catalog,
    pub files: &'a mut files::Index,
    pub engines: &'a [Engine],
    pub rates: &'a Rates,
    pub snippets: &'a Snippets,
    pub processes: &'a Processes,
    pub extensions: &'a [Extension],
    pub extension_results: &'a runner::Results,
    /// The AI model that would answer, when one is installed.
    pub ai_model: Option<&'a str>,
    /// Text is selected in the app in front, so AI actions can use it.
    pub has_selection: bool,
    /// While Keep Awake runs, until when, as its row shows it.
    pub awake: Option<&'a str>,
}

/// What the root list shows for `query`, in order: processes for "quit …", a keyword web search,
/// emoji for ":…", the calculator, a conversion, applications, commands, system commands, window
/// layouts, snippets, files, case styles, AI actions on the selection, asking the AI, then the
/// engine of a lone keyword or a web search of the whole query. `ask_accessibility` adds the
/// permission command.
pub fn items(query: &str, ask_accessibility: bool, sources: Sources) -> Vec<RootItem> {
    let mut commands = vec![
        Command::ClipboardHistory,
        Command::AiChat,
        Command::ChangeCase,
        Command::SearchFiles,
        Command::Snippets,
        Command::Emoji,
        Command::Processes,
        Command::ExtensionStore,
        Command::ExtensionsFolder,
        Command::ClipboardSettings,
        Command::HotkeySetup,
    ];
    if ask_accessibility {
        commands.insert(9, Command::Accessibility);
    }
    commands.extend([Command::Settings, Command::Welcome, Command::Quit]);

    let q = query.trim();
    let mut items = Vec::new();
    // "ai what is …" asks straight away.
    let keyword_question = ai::keyword_question(q).filter(|_| sources.ai_model.is_some());
    items.extend(keyword_question.map(|question| RootItem::Ask(question.to_string())));
    if let Some(name) = processes::root_query(q) {
        let found = sources.processes.search(name).into_iter().take(processes::ROOT_LIMIT);
        items.extend(found.map(RootItem::Process));
    }
    if let Some((ext, _)) = extensions::route(query, sources.extensions) {
        let latest = sources.extension_results.latest(&ext.id);
        let found = latest.items.iter().take(extensions::ROOT_LIMIT);
        items.extend(found.map(|item| RootItem::ExtensionItem(ext.clone(), item.clone())));
    }
    // A keyword alone ("g") is also the start of app names, so its "Open Google" comes last.
    let (keyword_search, keyword_alone) = match web::parse(q, sources.engines) {
        Some(s) if s.terms.is_empty() => (None, Some(s)),
        found => (found, None),
    };
    items.extend(keyword_search.clone().map(RootItem::Web));
    if q.starts_with(':') && q.len() > 1 {
        items.extend(emoji::search(q, emoji::ROOT_LIMIT).into_iter().map(RootItem::Emoji));
    }
    if calculator::evaluate(q).is_some() {
        items.push(RootItem::Calc);
    }
    items.extend(convert::convert(q, sources.rates).map(RootItem::Convert));
    items.extend(sources.apps.search(q, MAX_APPS).into_iter().map(RootItem::App));
    items.extend(
        commands
            .into_iter()
            .filter(|c| q.is_empty() || matches(q, &format!("{} {} {}", c.title(), c.subtitle(), c.keywords())))
            .map(RootItem::Command),
    );
    if let Some(until) = sources.awake.filter(|_| !q.is_empty() && matches(q, "stop keeping awake caffeinate")) {
        items.push(RootItem::StopAwake(until.to_string()));
    }
    items.extend(system::search(q).into_iter().map(RootItem::System));
    items.extend(windows::search(q).into_iter().map(RootItem::Window));
    items.extend(extensions::search(sources.extensions, q).into_iter().cloned().map(RootItem::Extension));
    if !q.is_empty() {
        let found = sources.snippets.search(q).into_iter().take(snippets::ROOT_LIMIT);
        items.extend(found.map(RootItem::Snippet));
    }
    if q.chars().count() >= files::ROOT_MIN_CHARS {
        items.extend(sources.files.search(q, files::ROOT_LIMIT).into_iter().map(RootItem::File));
    }
    if !q.is_empty() {
        items.extend(change_case::root_items(q).into_iter().map(RootItem::Case));
    }
    if sources.has_selection && sources.ai_model.is_some() && !q.is_empty() {
        items.extend(ai::root_tasks(q).into_iter().map(RootItem::AiTask));
    }
    // Not for what already has its answer (arithmetic, a conversion) or its own search (":" emoji).
    let lone_keyword = matches!(q.to_lowercase().as_str(), "ai" | "ia");
    let answered = q.starts_with(':') || items.iter().any(|i| matches!(i, RootItem::Calc | RootItem::Convert(_)));
    if sources.ai_model.is_some() && !q.is_empty() && keyword_question.is_none() && !lone_keyword && !answered {
        items.push(RootItem::Ask(q.to_string()));
    }
    if keyword_search.is_none() {
        items.extend(keyword_alone.or_else(|| web::fallback(q, sources.engines)).map(RootItem::Web));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(query: &str, ask_accessibility: bool, apps: &Catalog) -> Vec<RootItem> {
        let engines = web::default_engines();
        let snippets = Snippets::with(vec![Snippet { name: "Signature".into(), text: "Camille".into() }]);
        let sources = Sources {
            apps,
            files: &mut files::Index::default(),
            engines: &engines,
            rates: &Rates::default(),
            snippets: &snippets,
            processes: &Processes::default(),
            extensions: &[],
            extension_results: &runner::Results::default(),
            ai_model: None,
            has_selection: false,
            awake: None,
        };
        items(query, ask_accessibility, sources)
    }

    /// The results without the web search of the whole query that ends every list.
    fn results(query: &str, apps: &Catalog) -> Vec<RootItem> {
        let mut found = search(query, false, apps);
        assert!(matches!(found.pop(), Some(RootItem::Web(_))), "{query}");
        found
    }

    #[test]
    fn root_items_for_query() {
        let none = Catalog::with_apps(Vec::new());
        assert_eq!(search("", false, &none).len(), 14);
        assert_eq!(search("", true, &none)[9], RootItem::Command(Command::Accessibility));
        assert_eq!(results("2+2", &none), [RootItem::Calc]);
        assert_eq!(results("snake", &none), [RootItem::Case(Case::Snake)]);
        assert_eq!(results("quitter", &none), [RootItem::Command(Command::Quit)]);
        assert_eq!(results("verrouiller", &none), [RootItem::System(Action::LockScreen)]);
        assert!(matches!(results("10 km", &none)[..], [RootItem::Convert(_)]));
        assert_eq!(results("centrer", &none), [RootItem::Window(windows::Action::Center)]);
        assert!(results("camille", &none).iter().any(|i| matches!(i, RootItem::Snippet(s) if s.name == "Signature")));
        assert!(matches!(&results(":rocket", &none)[0], RootItem::Emoji(g) if g.text == "🚀"));
    }

    #[test]
    fn keyword_search_comes_first() {
        let none = Catalog::with_apps(Vec::new());
        let found = search("g quit", false, &none);
        assert!(matches!(&found[0], RootItem::Web(s) if s.engine.keyword == "g" && s.terms == "quit"));
        assert_eq!(found.iter().filter(|i| matches!(i, RootItem::Web(_))).count(), 1);
        let alone = search("gh", false, &none);
        assert!(matches!(alone.last(), Some(RootItem::Web(s)) if s.engine.keyword == "gh" && s.terms.is_empty()));
    }

    #[test]
    fn stop_awake_shows_only_when_on() {
        let none = Catalog::with_apps(Vec::new());
        let engines = web::default_engines();
        let snippets = Snippets::with(Vec::new());
        let awake_search = |query: &str, awake: Option<&str>| {
            let sources = Sources {
                apps: &none,
                files: &mut files::Index::default(),
                engines: &engines,
                rates: &Rates::default(),
                snippets: &snippets,
                processes: &Processes::default(),
                extensions: &[],
                extension_results: &runner::Results::default(),
                ai_model: None,
                has_selection: false,
                awake,
            };
            items(query, false, sources)
        };
        let stop = RootItem::StopAwake("On until 15:30".into());
        assert!(!awake_search("awake", None).contains(&stop));
        assert_eq!(awake_search("awake", Some("On until 15:30"))[0], stop);
        assert!(!awake_search("lock", Some("On until 15:30")).contains(&stop));
    }

    #[test]
    fn asks_the_ai_when_a_model_is_installed() {
        let none = Catalog::with_apps(Vec::new());
        let engines = web::default_engines();
        let snippets = Snippets::with(Vec::new());
        let ai_search = |query: &str, has_selection: bool| {
            let sources = Sources {
                apps: &none,
                files: &mut files::Index::default(),
                engines: &engines,
                rates: &Rates::default(),
                snippets: &snippets,
                processes: &Processes::default(),
                extensions: &[],
                extension_results: &runner::Results::default(),
                ai_model: Some("gemma3:4b"),
                has_selection,
                awake: None,
            };
            items(query, false, sources)
        };
        let found = ai_search("why is the sky blue", false);
        assert_eq!(found[found.len() - 2], RootItem::Ask("why is the sky blue".into()));
        assert_eq!(ai_search("ai why is the sky blue", false)[0], RootItem::Ask("why is the sky blue".into()));
        assert!(ai_search("traduire", true).contains(&RootItem::AiTask(Task::Translate)));
        assert!(!ai_search("traduire", false).contains(&RootItem::AiTask(Task::Translate)));
        let asks = |query: &str| ai_search(query, false).iter().any(|i| matches!(i, RootItem::Ask(_)));
        assert!(!asks("ai"));
        assert!(!asks("12*7"));
        assert!(!asks("10 km to mi"));
        assert!(!asks(":fire"));
    }

    #[test]
    fn apps_come_before_commands() {
        let quicktime = App { name: "QuickTime Player".into(), file_name: "QuickTime Player".into(), path: "/q.app".into() };
        let apps = Catalog::with_apps(vec![quicktime.clone()]);
        assert_eq!(search("", false, &apps).len(), 14);
        assert_eq!(
            results("qui", &apps),
            [RootItem::App(quicktime), RootItem::Command(Command::Processes), RootItem::Command(Command::Quit)]
        );
    }
}
