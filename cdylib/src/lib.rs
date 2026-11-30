#![doc(html_root_url = "https://docs.rs/wk_tcl/0.0.5")]
//! wk_tcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --package wk_tcl --release -- --nocapture
//! - cargo test --package wk_tcl --release -- --show-output
//! - cargo build --package wk_tcl --release
//! - cargo build --release
//!
//! - dumpbin /exports .\\target\\release\\wk_tcl.dll
//!
//! # load on tclsh / tkcon.tcl / wish
//! - load ./target/release/libwk_tcl.so Wktcl
//! - load ./target/release/wk_tcl.dll Wktcl
//!
//! # test
//! - puts [iadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [iadd 3 5 abc]  ;# => Hello, abc: 8 !
//! - puts [oadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [oadd 3 5 def]  ;# => Hello, def: 8 !
//!
//! # unload
//! - unload ./target/release/libwk_tcl.so
//! - unload ./target/release/wk_tcl.dll
//!

use wktcl::{*, core::*};

use utl::i8zp;

use std::{result::Result, error::Error};
use std::os::raw::{c_void, c_int};
use std::ptr::null_mut; // {null_mut, null};

/// hello
#[unsafe(no_mangle)]
unsafe extern "C" fn hello(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  _objc: c_int, _objv: *const *mut Tcl_Obj) -> c_int {
unsafe {
  let obj = Tcl_NewStringObj(i8zp!("Hello Rust"), -1);
  Tcl_SetObjResult(interp, obj);
}
//  common_path_log(LOGFILE, "hello", true);
  TCL_OK
}

/// iadd
#[unsafe(no_mangle)]
unsafe extern "C" fn iadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int {
  let wna = "i32 i64 s";
(move || -> Result<c_int, Box<dyn Error>> {
unsafe {
  if objc > 4 { // || objc < 3 {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!(wna));
    return Ok(TCL_ERROR);
  }
  let args = std::slice::from_raw_parts(objv, objc as usize);
  let a = args.as_i32_or_default(interp, 1, 1)? as i64;
  let b = args.as_i64_or_default(interp, 2, 1)?;
  let s = args.as_str_or_default(3, "default iadd")?;
  let obj = Tcl_NewStringObj(i8zp!(&format!("Hello, {}: {} !", s, a + b)), -1);
  Tcl_SetObjResult(interp, obj);
  Ok(TCL_OK)
}
})().map_or_else(|err| {
unsafe {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!(&format!("{}: {}", err, wna)));
    TCL_ERROR
}
  }, |r| r)
}

/// oadd
#[unsafe(no_mangle)]
unsafe extern "C" fn oadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int {
  let wna = "i32 i64 s";
(move || -> Result<c_int, Box<dyn Error>> {
unsafe {
  if objc > 4 { // || objc < 3 {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!(wna));
    return Ok(TCL_ERROR);
  }
  let args = std::slice::from_raw_parts(objv, objc as usize);
  let a = args.as_i32_or_default(interp, 1, 0)? as i64;
  let b = args.as_i64_or_default(interp, 2, 0)?;
  let s = args.as_str_or_default(3, "default oadd")?;
  let obj = Tcl_NewStringObj(i8zp!(&format!("Hello, {}: {} !", s, a + b)), -1);
  Tcl_SetObjResult(interp, obj);
  Ok(TCL_OK)
}
})().map_or_else(|err| {
unsafe {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!(&format!("{}: {}", err, wna)));
    TCL_ERROR
}
  }, |r| r)
}

/// init on load
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_Init(interp: *mut Tcl_Interp) ->
  c_int {
unsafe {
  Tcl_CreateObjCommand(interp, i8zp!("hello"), hello, null_mut(), None); // null()
  Tcl_CreateObjCommand(interp, i8zp!("iadd"), iadd, null_mut(), None); // null()
  Tcl_CreateObjCommand(interp, i8zp!("oadd"), oadd, null_mut(), None); // null()
}
//  common_path_log(LOGFILE, "=== Wktcl_Init REACHED ===", true)
  TCL_OK
}

/// unload
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_Unload(interp: *mut Tcl_Interp, flg: c_int) ->
  c_int {
//  common_path_log(LOGFILE, "=== Wktcl_Unload REACHED ===", false)
  unsafe { Wktcl_SafeUnload(interp, flg) }
//  TCL_OK
}

/// safe unload
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_SafeUnload(interp: *mut Tcl_Interp, _: c_int) ->
  c_int {
unsafe {
  Tcl_DeleteCommand(interp, i8zp!("hello"));
  Tcl_DeleteCommand(interp, i8zp!("iadd"));
  Tcl_DeleteCommand(interp, i8zp!("oadd"));
}
//  common_path_log(LOGFILE, "=== Wktcl_SafeUnload REACHED ===", false)
  TCL_OK
}

/// wk_tcl test
pub fn wk_tcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use wktcl::core::*; // lib
  use crate::*; // main

  /// test wk_tcl
  #[test]
  fn test_wk_tcl() -> Result<(), Box<dyn Error>> {
    assert_eq!(tcl_test()?, ()); // same as lib
    assert_eq!(wk_tcl_test()?, ());
    Ok(())
  }
}
