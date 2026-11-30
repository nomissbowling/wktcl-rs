//! core
//!

use std::{result::Result, error::Error};

/// tcl_test
pub fn tcl_test() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// lib_test
pub fn lib_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ());
  Ok(())
}
