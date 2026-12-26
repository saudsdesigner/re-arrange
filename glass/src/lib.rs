#[cfg(windows)]
pub mod brain;
pub mod draw;
mod embers;
#[cfg(windows)]
pub mod eyes;
#[cfg(windows)]
pub mod paint;
#[cfg(windows)]
pub mod peek;
#[cfg(windows)]
pub mod scene;
#[cfg(windows)]
pub mod visits;
#[allow(dead_code)]
#[path = "../../app/src/words.rs"]
pub mod words;

#[cfg(windows)]
mod window;
#[cfg(windows)]
pub use window::{current, run, running, stop, Setup};
