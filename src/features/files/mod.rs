//! Files: finds files and folders in the home folder by name, from Beamstream's own index
//! rather than Spotlight's.

pub mod index;
pub mod view;

pub use index::{File, Index};

/// Results in the dedicated Search Files view.
pub const VIEW_LIMIT: usize = 60;
/// Results among the root search's, so applications and commands stay in view.
pub const ROOT_LIMIT: usize = 5;
/// Queries shorter than this don't list files in the root search; the matches would be noise.
pub const ROOT_MIN_CHARS: usize = 2;
