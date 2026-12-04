//! wktcl_test
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! # build cdylib
//! - cargo test --package wk_tcl --release -- --nocapture
//! - cargo test --package wk_tcl --release -- --show-output
//! - cargo build --package wk_tcl --release
//! - cargo build --release
//!
//! # build
//! - cargo test --package wktcl --bin wktcl_test --release -- --nocapture
//! - cargo test --package wktcl --bin wktcl_test --release -- --show-output
//! - cargo run --package wktcl --bin wktcl_test --release
//! - cargo build --package wktcl --bin wktcl_test --release
//! - cargo build --release
//!

use wktcl::{*, core::*};

use std::{result::Result, error::Error};

/// main (for build bin)
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// wktcl_test
pub fn wktcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib
/**/
  let pre_interp = TclI::create();
  assert_eq!(pre_interp.is_err(), false);
  let interp = pre_interp?.init()?;
/**/
//  let interp = TclI::create()?.init()?; // one step Ok
  let o = interp.eval_to_obj("puts {Hello, Tcl}")?;
  assert_ne!(o, std::ptr::null_mut());

  let lst = interp.eval_to_obj("set lst [list {Hello,} Tcl]")?;
  assert_ne!(lst, std::ptr::null_mut());

  assert_eq!(interp.delete(), ());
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
