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
use std::ptr::null_mut; // {null_mut, null};

/// main (for build bin)
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// wktcl_test
pub fn wktcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib

  let cwd = "./resource";
/*
  let pre_interp = TclI::create(cwd);
  assert_eq!(pre_interp.is_err(), false);
  let interp = pre_interp?.init(true)?; // with Tk
*/
  let interp = TclI::create(cwd)?.init(true)?; // one step Ok with Tk

  let set_o = "set o {Hello, Tcl}";
/*
  let o = interp.eval_to_obj(set_o);
  assert_eq!(o.is_err(), false);
  let o = o?;
*/
  let o = interp.eval_to_obj(set_o)?; // one step Ok
  assert_eq!(o.as_str()?, "Hello, Tcl");

  let set_r = "list Hello, Tcl";
//  let set_r = "set l [list {Hello,} Tcl]"; // is Ok too
/*
  let r = interp.eval_to_obj(set_r);
  assert_eq!(r.is_err(), false);
  let r = r?;
*/
  let r = interp.eval_to_obj(set_r)?; // one step Ok
  assert_eq!(r.as_str()?, "Hello, Tcl");
  let l = r.to_list(interp)?;
  assert_eq!(l.as_str(0)?, "Hello,");
  assert_eq!(l.as_str(1)?, "Tcl");
  assert_eq!(l.to_string_list(interp), "{Hello, Tcl}");

  let set_lst = "set lst [list Hello, Tcl]";
//  let set_lst = "list {Hello,} Tcl"; // is Ok too
/*
  let lst = interp.eval_to_list(set_lst);
  assert_eq!(lst.is_err(), false);
  let lst = lst?;
*/
  let lst = interp.eval_to_list(set_lst)?; // one step Ok
  assert_eq!(lst.as_str(0)?, "Hello,");
  assert_eq!(lst.as_str(1)?, "Tcl");
  assert_eq!(lst.to_string_list(interp), "{Hello, Tcl}");

  let set_s = "set s {Hello, Tcl}";
/*
  let s = interp.eval_to_str(set_s);
  assert_eq!(s.is_err(), false);
  let s = s?;
*/
  let s = interp.eval_to_str(set_s)?; // one step Ok
  assert_eq!(s, "Hello, Tcl");

  // repeat get last result object
  assert_eq!(interp.get_result_obj()?.as_str()?, "Hello, Tcl");
  assert_eq!(TclObj::from_result(interp)?.as_str()?, "Hello, Tcl");

  let s_i32 = interp.eval_to_obj("expr {65536 * 65536 - 1}")?;
  assert_eq!(s_i32.as_i32(interp)?, (65536u64 * 65536u64 - 1) as i32);
  let s_i64 = interp.eval_to_obj("expr {65536 * 65536}")?;
  assert_eq!(s_i64.as_i64(interp)?, 65536i64 * 65536i64);

/*
  let s_u32 = interp.eval_to_obj("expr {65536 * 65536 - 1}")?;
  assert_eq!(s_u32.as_u32(interp)?, (65536u64 * 65536u64 - 1) as u32);
  let s_u64 = interp.eval_to_obj("expr {65536 * 65536}")?; // God knows
  assert_eq!(s_u64.as_u64(interp)?, 65536u64 * 65536u64); // God knows
*/

  let s_i32_d = interp.eval_to_obj("expr {{}}")?; // empty
  assert_eq!(s_i32_d.as_i32_or_default(interp, -99)?, -99);
  let s_i64_d = interp.eval_to_obj("expr {{}}")?; // empty
  assert_eq!(s_i64_d.as_i64_or_default(interp, -999)?, -999);

  let s_i32_nd: TclObj = null_mut(); // force null
  assert!(s_i32_nd.as_i32_or_default(interp, 0).is_err()); // null pointer
  let s_i64_nd: TclObj = null_mut(); // force null
  assert!(s_i64_nd.as_i64_or_default(interp, 0).is_err()); // null pointer

  let s_i32_e = interp.eval_to_obj("expr {{}}")?; // empty
  assert!(s_i32_e.as_i32(interp).is_err()); // expect i32
  let s_i64_e = interp.eval_to_obj("expr {{}}")?; // empty
  assert!(s_i64_e.as_i64(interp).is_err()); // expect i64

  let s_i32_n: TclObj = null_mut(); // force null
  assert_eq!(s_i32_n.as_i32(interp).is_err(), true); // expect i32
  let s_i64_n: TclObj = null_mut(); // force null
  assert_eq!(s_i64_n.as_i64(interp).is_err(), true); // expect i64

  // eval puts always returns {} (display string to stdout)
  assert_eq!(interp.eval_to_obj("puts {abc}")?.as_str()?, "");
  assert_eq!(interp.eval_to_list("puts {def}")?.to_string_list(interp), "{}");
  assert_eq!(interp.eval_to_str("puts {ghi}")?, "");

  // with Tk: must call interp.init(true)? before
  let s_tk = r#"
wm title . "Hello, Rust"
wm geometry . 800x600+200+150
button .btn -text {Close} -command { exit }
pack .btn -fill both -expand 1 -padx 200 -pady 200
"#; // dummy "#"
  assert_eq!(interp.eval_to_str(s_tk)?, "");
  assert_eq!(interp.tk_mainloop(), ());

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
