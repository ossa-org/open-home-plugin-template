//! A whole plugin of Open Home that is small enough to read at once.
//!
//! [`Lamps`] is what a plugin does for the home: it shows things and does what it is asked.
//! [`view()`] is its own page. Replace [`LAMPS`] and [`Lamps::write`] with a real device.

mod lamps;
mod view;

pub use lamps::{LAMPS, Lamp, Lamps, MODEL};
pub use view::view;
