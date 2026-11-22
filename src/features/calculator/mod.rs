//! Calculator: the answer to arithmetic typed in the root search.

mod engine;
pub mod view;

pub use engine::evaluate;

/// The formatted answer when `query` is a calculation.
pub fn answer(query: &str) -> Option<String> {
    evaluate(query.trim()).map(engine::format)
}
