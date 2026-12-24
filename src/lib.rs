#[cfg(feature = "core")]
mod builder;
#[cfg(feature = "core")]
mod capture;
#[cfg(feature = "core")]
mod display;
#[cfg(feature = "core")]
mod doc;
#[cfg(feature = "core")]
mod error;
#[cfg(feature = "build")]
mod parsing;
#[cfg(feature = "build")]
mod stitching;

#[doc(hidden)]
#[cfg(feature = "core")]
pub mod __internal {
    pub use crate::builder::{end_cell, prose, start_cell};
    pub use crate::doc::finish;
    pub use crate::error::handle_errors;
    pub use futures_util;
}

#[cfg(feature = "core")]
pub use crate::display::*;

#[cfg(feature = "build")]
pub use stitching::generate_rust_code;
