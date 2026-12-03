//! wktcl_test
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --package wktcl --bin wktcl_test --release -- --nocapture
//! - cargo test --package wktcl --bin wktcl_test --release -- --show-output
//! - cargo run --package wktcl --bin wktcl_test --release
//! - cargo build --package wktcl --bin wktcl_test --release
//!

use wktcl::core::*;

use std::{result::Result, error::Error};

/// main (for build bin)
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// wktcl_test
pub fn wktcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use wktcl::core::*; // lib
  use crate::*; // main

  /// test wktcl
  #[test]
  fn test_wktcl() -> Result<(), Box<dyn Error>> {
    assert_eq!(tcl_test()?, ()); // same as lib
    assert_eq!(wktcl_test()?, ());
    Ok(())
  }
}
