#![doc(html_root_url = "https://docs.rs/wktcl/0.0.5")]
//! wktcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --package wktcl --release -- --nocapture
//! - cargo test --package wktcl --release -- --show-output
//! - cargo build --package wktcl --release
//! - cargo build --release
//!

pub mod core;
pub mod logs;
pub use logs::*;
pub mod tcl;
pub use tcl::*;
pub mod ext;
pub use ext::*;

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use super::core::*;

  /// test lib
  #[test]
  fn test_lib() -> Result<(), Box<dyn Error>> {
    assert_eq!(lib_test()?, ());
    Ok(())
  }
}
