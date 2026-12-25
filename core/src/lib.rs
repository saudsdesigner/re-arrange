//! RE Arrange's engine. It only ever lists directories: no file is opened, locked,
//! read or changed, so it cannot get in the way of another program.

pub mod deep;
pub mod kinds;
pub mod scan;
pub mod shell;
pub mod signs;

pub use kinds::{Kind, KINDS};
pub use scan::{
    fingerprint, inspect, list, Entry, EntryType, Listing, Progress, Report, Scanner, Summary, Totals, PAPERS,
};

/// A copy under test keeps its settings apart, so it never changes those of the
/// copy in use.
pub fn testing() -> bool {
    cfg!(test) || std::env::var_os("RE_ARRANGE_WATCH").is_some()
}
