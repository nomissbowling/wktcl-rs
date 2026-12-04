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

  let set_o = "set o {Hello, Tcl}";
/**/
  let o = interp.eval_to_obj(set_o);
  assert_eq!(o.is_err(), false);
  let o = o?;
/**/
//  let o = interp.eval_to_obj(set_o)?; // one step Ok
  assert_eq!(o.as_str()?, "Hello, Tcl");

  let set_r = "list Hello, Tcl";
//  let set_r = "set l [list {Hello,} Tcl]"; // is Ok too
/**/
  let r = interp.eval_to_obj(set_r);
  assert_eq!(r.is_err(), false);
  let r = r?;
/**/
//  let r = interp.eval_to_obj(set_r)?; // one step Ok
  assert_eq!(r.as_str()?, "Hello, Tcl");
  let l = r.to_list(interp)?;
  assert_eq!(l.as_str(0)?, "Hello,");
  assert_eq!(l.as_str(1)?, "Tcl");
  assert_eq!(l.to_string_list(interp), "{Hello, Tcl}");

  let set_lst = "set lst [list Hello, Tcl]";
//  let set_lst = "list {Hello,} Tcl"; // is Ok too
/**/
  let lst = interp.eval_to_list(set_lst);
  assert_eq!(lst.is_err(), false);
  let lst = lst?;
/**/
//  let lst = interp.eval_to_list(set_lst)?; // one step Ok
  assert_eq!(lst.as_str(0)?, "Hello,");
  assert_eq!(lst.as_str(1)?, "Tcl");
  assert_eq!(lst.to_string_list(interp), "{Hello, Tcl}");

  let set_s = "set s {Hello, Tcl}";
/**/
  let s = interp.eval_to_str(set_s);
  assert_eq!(s.is_err(), false);
  let s = s?;
/**/
//  let s = interp.eval_to_str(set_s)?; // one step Ok
  assert_eq!(s, "Hello, Tcl");

  // eval puts always returns "" (display string to stdout)
  assert_eq!(interp.eval_to_obj("puts {abc}")?.as_str()?, "");
  assert_eq!(interp.eval_to_list("puts {def}")?.to_string_list(interp), "{}");
  assert_eq!(interp.eval_to_str("puts {ghi}")?, "");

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
