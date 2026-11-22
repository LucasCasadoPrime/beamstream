//! One folder per feature. Each keeps its logic in `mod.rs` and its own model files,
//! and its drawing in `view.rs`; views only read data and report what was clicked.

pub mod apps;
pub mod calculator;
pub mod change_case;
pub mod clipboard;
pub mod convert;
pub mod files;
pub mod launcher;
pub mod preferences;
pub mod system;
pub mod web;
