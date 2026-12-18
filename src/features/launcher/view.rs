//! The root list, grouped into sections: Processes, Web, Emoji, Calculator, Conversion,
//! Applications, Commands (or Results), System, Windows, Snippets, Files and Change Case.

use super::{Command, RootItem};
use crate::features::apps::icons::Icons;
use crate::features::{
    ai, apps, calculator, change_case, convert, emoji, extensions, files, preferences, processes, snippets, store, system,
    web, windows,
};
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{ACCENT, GRAY_ICON};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search for commands...";

fn icon(c: Command) -> Icon {
    match c {
        Command::ClipboardHistory => Icon::Glyph(ACCENT, "C"),
        Command::AiChat => ai::view::ICON,
        Command::ChangeCase => change_case::view::ICON,
        Command::SearchFiles => files::view::ICON,
        Command::Snippets => snippets::view::ICON,
        Command::Emoji => emoji::view::ICON,
        Command::Processes => processes::view::ICON,
        Command::ExtensionStore => store::view::ICON,
        Command::ExtensionsFolder => extensions::view::FOLDER_ICON,
        Command::Welcome => Icon::Glyph(ACCENT, "B"),
        Command::ClipboardSettings => Icon::Glyph(GRAY_ICON, "S"),
        Command::HotkeySetup => Icon::Glyph(Color32::from_rgb(170, 110, 255), "K"),
        Command::Accessibility => Icon::Glyph(Color32::from_rgb(255, 176, 50), "!"),
        Command::Settings => preferences::view::ICON,
        Command::Quit => Icon::Glyph(Color32::from_rgb(90, 90, 96), "Q"),
    }
}

/// What the root rows show besides the items themselves.
pub struct Context<'a> {
    pub query: &'a str,
    /// The calculator's result for the query, if any.
    pub answer: Option<&'a str>,
    /// Text selected in the app in front, previewed in case styles.
    pub selection: Option<&'a str>,
    /// Window layouts show their global shortcut.
    pub window_shortcuts: bool,
    /// The AI model that answers, named on the Ask row.
    pub ai_model: Option<&'a str>,
}

/// Draws the root items. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, items: &[RootItem], cx: &Context, icons: &mut Icons) -> Option<usize> {
    if items.is_empty() {
        widgets::empty(ui, "No results");
        return None;
    }
    let expression = cx.query.trim();
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("root").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut last_section = "";
        for (i, item) in items.iter().enumerate() {
            let section = match item {
                RootItem::Process(_) => "Processes",
                RootItem::ExtensionItem(ext, _) => ext.manifest.name.as_str(),
                RootItem::Web(_) => "Web",
                RootItem::Emoji(_) => "Emoji",
                RootItem::Calc => "Calculator",
                RootItem::Ask(_) | RootItem::AiTask(_) => "AI",
                RootItem::Convert(_) => "Conversion",
                RootItem::App(_) => "Applications",
                RootItem::Command(_) if expression.is_empty() => "Commands",
                RootItem::Command(_) => "Results",
                RootItem::System(_) | RootItem::StopAwake(_) => "System",
                RootItem::Window(_) => "Windows",
                RootItem::Extension(_) => "Extensions",
                RootItem::Snippet(_) => "Snippets",
                RootItem::File(_) => "Files",
                RootItem::Case(_) => "Change Case",
            };
            if section != last_section {
                widgets::section(ui, section);
                last_section = section;
            }
            let resp = match item {
                RootItem::Process(p) => processes::view::row(ui, list, i, p, icons),
                RootItem::ExtensionItem(_, item) => extensions::view::item_row(ui, list, i, item, icons),
                RootItem::Web(search) => web::view::row(ui, list, i, search),
                RootItem::Emoji(g) => emoji::view::row(ui, list, i, g, icons),
                RootItem::Calc => calculator::view::row(ui, list, i, cx.answer.unwrap_or_default(), expression),
                RootItem::Ask(question) => ai::view::ask_row(ui, list, i, question, cx.ai_model.unwrap_or("AI")),
                RootItem::AiTask(t) => ai::view::task_row(ui, list, i, *t, cx.selection),
                RootItem::Convert(c) => convert::view::row(ui, list, i, c),
                RootItem::App(a) => {
                    let texture = icons.get(ui.ctx(), &a.path);
                    apps::view::row(ui, list, i, a, texture)
                }
                RootItem::Command(c) => widgets::row(ui, list, i, icon(*c), c.title(), c.subtitle(), "Command"),
                RootItem::System(a) => system::view::row(ui, list, i, *a),
                RootItem::StopAwake(until) => system::view::stop_awake_row(ui, list, i, until),
                RootItem::Window(a) => windows::view::row(ui, list, i, *a, cx.window_shortcuts),
                RootItem::Extension(ext) => extensions::view::extension_row(ui, list, i, ext, icons),
                RootItem::Snippet(s) => snippets::view::root_row(ui, list, i, s),
                RootItem::File(f) => files::view::row(ui, list, i, f, icons),
                RootItem::Case(c) => change_case::view::root_row(ui, list, i, *c, cx.selection),
            };
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(item: Option<&RootItem>, target: &str) -> Vec<Shortcut> {
    match item {
        Some(RootItem::Process(_)) => processes::view::shortcuts(true),
        Some(RootItem::ExtensionItem(_, item)) => extensions::view::item_shortcuts(Some(item)),
        Some(RootItem::Extension(_)) => vec![("Open Extension".into(), "↩")],
        Some(RootItem::Web(_)) => web::view::shortcuts(),
        Some(RootItem::Ask(_)) => ai::view::root_shortcuts(None),
        Some(RootItem::AiTask(t)) => ai::view::root_shortcuts(Some(*t)),
        Some(RootItem::Emoji(_)) => emoji::view::shortcuts(target),
        Some(RootItem::Window(_)) => windows::view::shortcuts(),
        Some(RootItem::Snippet(_)) => snippets::view::root_shortcuts(target),
        // A conversion is copied and pasted like an answer.
        Some(RootItem::Calc | RootItem::Convert(_)) => calculator::view::shortcuts(target),
        Some(RootItem::App(_)) => apps::view::shortcuts(),
        Some(RootItem::System(a)) => system::view::shortcuts(*a),
        Some(RootItem::StopAwake(_)) => vec![(system::view::STOP_AWAKE.into(), "↩")],
        Some(RootItem::File(f)) => files::view::shortcuts(Some(f)),
        Some(RootItem::Case(_)) => change_case::view::root_shortcuts(),
        Some(RootItem::Command(_)) => vec![("Open Command".into(), "↩")],
        None => vec![],
    }
}
