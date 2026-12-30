//! Categories and productivity (SPEC §5.3). A category is resolved once per
//! distinct activity, from the names that the privacy gate let into the
//! database, so this module never sees anything that was not stored.
//!
//! - [`Tree`]: the categories and rules; a [`Change`] edits it, in memory.
//! - [`preview`]: what a change would move. [`save`]: stores it and resolves
//!   the activities again; [`undo`] restores the rules before.
//! - [`update`]: resolves what is new. Commands call it before they read;
//!   [`refresh`] resolves all again. Both do nothing with the module off.
//!
//! Patterns, titles and addresses are never logged.
#![forbid(unsafe_code)]

mod apply;
mod change;
mod classify;
mod entries;
mod labels;
mod model;
mod preview;
mod resolve;
mod stats;
mod tree;

pub use apply::{UndoStep, next_undo, save, undo, undo_steps};
pub use change::{Change, RuleDraft};
pub use classify::{classify_new, recompute, refresh, stored_subjects, update};
pub use entries::{Entry, EntryKind, Hit, Page, entries, search};
pub use labels::{Label, Labels};
pub use model::{Category, MatchType, Outcome, Productivity, Rule, Subject};
pub use preview::{Move, Preview, conflicts, preview};
pub use resolve::Rules;
pub use stats::{CategoryTime, Shares, TopRow, shares, shares_by_day, top};
pub use tree::Tree;
