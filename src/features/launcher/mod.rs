//! The root search: the commands, plus everything else that matches the query: a keyword web
//! search, the calculator, conversions, applications, system commands, files and case styles.

pub mod view;

use super::apps::{App, Catalog};
use super::convert::{self, Conversion, Rates};
use super::files::{self, File};
use super::system::{self, Action};
use super::web::{self, Engine, Search};
use super::{calculator, change_case, change_case::Case};
use crate::text::matches;

/// At most this many applications in the results, so commands stay in view.
const MAX_APPS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    ClipboardHistory,
    ChangeCase,
    SearchFiles,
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
            Command::ChangeCase => "Change Case",
            Command::SearchFiles => "Search Files",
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
            Command::ChangeCase => "Convert the selected text",
            Command::SearchFiles => "Find files and folders in your home",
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
            Command::ChangeCase => "change case text casse majuscule minuscule",
            Command::SearchFiles => "files folders documents find fichiers dossiers chercher",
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
    /// The query starts with a search engine's keyword; or, last in the list, the whole query searched.
    Web(Search),
    /// The search field holds arithmetic; its answer is computed from the query.
    Calc,
    Convert(Conversion),
    App(App),
    Command(Command),
    System(Action),
    File(File),
    Case(Case),
}

/// Where the root search looks besides its own commands.
pub struct Sources<'a> {
    pub apps: &'a Catalog,
    pub files: &'a mut files::Index,
    pub engines: &'a [Engine],
    pub rates: &'a Rates,
}

/// What the root list shows for `query`, in order: a keyword web search, the calculator, a
/// conversion, applications, commands, system commands, files, case styles, then the engine of
/// a lone keyword or a web search of the whole query. `ask_accessibility` adds the permission command.
pub fn items(query: &str, ask_accessibility: bool, sources: Sources) -> Vec<RootItem> {
    let mut commands = vec![
        Command::ClipboardHistory,
        Command::ChangeCase,
        Command::SearchFiles,
        Command::ClipboardSettings,
        Command::HotkeySetup,
    ];
    if ask_accessibility {
        commands.insert(3, Command::Accessibility);
    }
    commands.extend([Command::Settings, Command::Quit]);

    let q = query.trim();
    let mut items = Vec::new();
    // A keyword alone ("g") is also the start of app names, so its "Open Google" comes last.
    let (keyword_search, keyword_alone) = match web::parse(q, sources.engines) {
        Some(s) if s.terms.is_empty() => (None, Some(s)),
        found => (found, None),
    };
    items.extend(keyword_search.clone().map(RootItem::Web));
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
    items.extend(system::search(q).into_iter().map(RootItem::System));
    if q.chars().count() >= files::ROOT_MIN_CHARS {
        items.extend(sources.files.search(q, files::ROOT_LIMIT).into_iter().map(RootItem::File));
    }
    if !q.is_empty() {
        items.extend(change_case::root_items(q).into_iter().map(RootItem::Case));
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
        let sources =
            Sources { apps, files: &mut files::Index::default(), engines: &engines, rates: &Rates::default() };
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
        assert_eq!(search("", false, &none).len(), 7);
        assert_eq!(search("", true, &none)[3], RootItem::Command(Command::Accessibility));
        assert_eq!(results("2+2", &none), [RootItem::Calc]);
        assert_eq!(results("snake", &none), [RootItem::Case(Case::Snake)]);
        assert_eq!(results("quitter", &none), [RootItem::Command(Command::Quit)]);
        assert_eq!(results("verrouiller", &none), [RootItem::System(Action::LockScreen)]);
        assert!(matches!(results("10 km", &none)[..], [RootItem::Convert(_)]));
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
    fn apps_come_before_commands() {
        let quicktime = App { name: "QuickTime Player".into(), file_name: "QuickTime Player".into(), path: "/q.app".into() };
        let apps = Catalog::with_apps(vec![quicktime.clone()]);
        assert_eq!(search("", false, &apps).len(), 7);
        assert_eq!(results("qui", &apps), [RootItem::App(quicktime), RootItem::Command(Command::Quit)]);
    }
}
