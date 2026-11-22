//! Change Case: converts the text selected in the app in front.

mod case;
pub mod view;

pub use case::{Case, ALL};

use crate::text::{matches, one_line};

/// Shown through each case when no text is selected.
pub const SAMPLE: &str = "Selected text";

/// The case styles matching the search.
pub fn items(query: &str) -> Vec<Case> {
    let q = query.trim();
    ALL.into_iter().filter(|c| q.is_empty() || matches(q, &format!("{} {}", c.name(), c.keywords()))).collect()
}

/// The case styles offered in the root search, under "Change Case".
pub fn root_items(query: &str) -> Vec<Case> {
    ALL.into_iter().filter(|c| matches(query, &format!("change case {} {}", c.name(), c.keywords()))).collect()
}

/// `text` converted to `case`, on one line of at most `max` characters.
pub fn preview(case: Case, text: &str, max: usize) -> String {
    one_line(&case.apply(text), max)
}
