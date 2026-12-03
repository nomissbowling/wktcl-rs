//! wk_tcl_test
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --package wk_tcl --bin wk_tcl_test --release -- --nocapture
//! - cargo test --package wk_tcl --bin wk_tcl_test --release -- --show-output
//! - cargo run --package wk_tcl --bin wk_tcl_test --release
//!

use wktcl::core::*;
use wk_tcl::*;

use std::{result::Result, error::Error};

/// main (for build bin)
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// wk_tcl_test test
pub fn wk_tcl_test_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib
  assert_eq!(wk_tcl_test()?, ()); // same as lib
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use wktcl::core::*; // lib
  use wk_tcl::*; // lib
  use crate::*; // main

  /// test wk_tcl_test
  #[test]
  fn test_wk_tcl_test() -> Result<(), Box<dyn Error>> {
    assert_eq!(tcl_test()?, ()); // same as lib
    assert_eq!(wk_tcl_test()?, ()); // same as lib
    assert_eq!(wk_tcl_test_test()?, ());
    Ok(())
  }
}
