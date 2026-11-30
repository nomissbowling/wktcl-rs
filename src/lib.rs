#![doc(html_root_url = "https://docs.rs/wktcl/0.0.1")]
//! wktcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --release -- --nocapture
//! - cargo test --release -- --show-output
//! - cargo build --release
//!
//! - dumpbin /exports .\\target\\release\\wktcl.dll
//!
//! - # load ./target/release/libwktcl.so Wktcl
//! - load ./target/release/wktcl.dll Wktcl
//! - puts [iadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [iadd 3 5 abc]  ;# => Hello, abc: 8 !
//! - puts [oadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [oadd 3 5 def]  ;# => Hello, def: 8 !
//! - # unload ./target/release/libwktcl.so
//! - unload ./target/release/wktcl.dll
//!

pub mod core;

use asciiz::u8z::U8zBuf;

/// macro i8zp! unsafe
#[macro_export]
macro_rules! i8zp {
  ($s: expr) => { U8zBuf::from_u8array($s.as_bytes()).as_i8p() };
}
// pub use i8zp

use std::os::raw::{c_char, c_int, c_longlong, c_void}; // i8 i32 i64
use std::ptr::null_mut; // {null_mut, null};
use std::io::Write;
use std::fs::OpenOptions;

/// LOGFILE
pub const LOGFILE: &str = "/tmp/tcl_module_debug.log";
/// TCL_OK
pub const TCL_OK: c_int = 0;
/// TCL_ERROR
pub const TCL_ERROR: c_int = 1;

/// create empty file
pub fn create_empty(p: &str) {
  let _ = OpenOptions::new().create(true).write(true).truncate(true).open(p);
  // let mut f = OpenOptions::new()....open(p).expect("empty");
  // f.write_all(b"").expect("null");
  // drop(f);
}

/// create file append mode
pub fn create_append(p: &str) -> std::fs::File {
  OpenOptions::new().create(true).append(true).open(p).expect("append")
}

/// output to log
pub fn out_log(p: &str, s: &str) {
  let mut f = create_append(p);
  let _ = writeln!(f, "{}", s);
}

/// common func for write code path to log (true: create empty, false: append)
pub fn common_path_log(p: &str, s: &str, flg: bool) -> c_int {
  eprintln!("{}", s);
  if flg { create_empty(p); }
  out_log(p, s);
  TCL_OK
}

/// fake Tcl_Interp
#[repr(C)]
pub struct Tcl_Interp {_private: [u8; 0]}

/// fake Tcl_Obj
#[repr(C)]
pub struct Tcl_Obj {_private: [u8; 0]}

/// fake Tcl_Command
#[repr(C)]
pub struct Tcl_Command {_private: [u8; 0]}

/// ptr for obj command func
pub type TclObjCmdProc = unsafe extern "C" fn(
  client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int;

/// ptr for del command func
pub type TclCmdDeleteProc = unsafe extern "C" fn(client_data: *mut c_void);

// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll (build.rs link .lib)
unsafe extern "C" {
  pub fn Tcl_CreateObjCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char, proc: TclObjCmdProc, client_data: *mut c_void,
    delete_proc: Option<TclCmdDeleteProc>) -> *mut c_void;
  pub fn Tcl_DeleteCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char) -> c_int;
  pub fn Tcl_SetObjResult(interp: *mut Tcl_Interp, obj_ptr: *mut Tcl_Obj);
  pub fn Tcl_NewStringObj(bytes: *const c_char, length: c_int) -> *mut Tcl_Obj;

  pub fn Tcl_WrongNumArgs(interp: *mut Tcl_Interp,
    objc: c_int, objv: *const *mut Tcl_Obj, message: *const c_char);
  pub fn Tcl_GetIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, int_ptr: *mut c_int) -> c_int;
  pub fn Tcl_GetWideIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, wide_ptr: *mut c_longlong) -> c_int;
  pub fn Tcl_GetStringFromObj( // interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, length_ptr: *mut c_int) -> *const c_char;

  pub fn Tcl_FindExecutable(argv0: *const c_char);
  pub fn Tcl_CreateInterp() -> *mut Tcl_Interp;
  pub fn Tcl_DeleteInterp(interp: *mut Tcl_Interp);
  pub fn Tcl_Init(interp: *mut Tcl_Interp) -> c_int;
  pub fn Tcl_Eval(interp: *mut Tcl_Interp, script: *const c_char) -> c_int;
  pub fn Tcl_GetStringResult(interp: *mut Tcl_Interp) -> *const c_char;
  pub fn Tk_Init(interp: *mut Tcl_Interp) -> c_int;
  pub fn Tk_MainLoop();
}

/// hello
#[unsafe(no_mangle)]
unsafe extern "C" fn hello(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  _objc: c_int, _objv: *const *mut Tcl_Obj) -> c_int {
unsafe {
  let obj = Tcl_NewStringObj(i8zp!("Hello Rust"), -1);
  Tcl_SetObjResult(interp, obj);
}
  TCL_OK
}

/// iadd
#[unsafe(no_mangle)]
unsafe extern "C" fn iadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int {
unsafe {
  if objc > 4 || objc < 3 {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!("i32 i64 s"));
    return TCL_ERROR;
  }
  let args = std::slice::from_raw_parts(objv, objc as usize);

  let mut a: c_int = 0;
  if Tcl_GetIntFromObj(interp, args[1], &mut a) != TCL_OK { return TCL_ERROR; }
  let a = a as i32;

  let mut b: c_longlong = 0;
  if Tcl_GetWideIntFromObj(interp, args[2], &mut b) != TCL_OK { return TCL_ERROR; }
  let b = b as i64;

  let s = if objc < 4 {
    "default string"
  } else {
    let mut slen: c_int = 0;
    let s_ptr = Tcl_GetStringFromObj(args[3], &mut slen);
    let u8s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
    match std::str::from_utf8(u8s) {
    Ok(s) => s,
    Err(_) => { return TCL_ERROR; }
    }
  };

  let obj = Tcl_NewStringObj(i8zp!(&format!("Hello, {}: {} !", s, a as i64 + b)), -1);
  Tcl_SetObjResult(interp, obj);
}
  TCL_OK
}

/// oadd
#[unsafe(no_mangle)]
unsafe extern "C" fn oadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int {
unsafe {
  if objc > 4 || objc < 3 {
    Tcl_WrongNumArgs(interp, 1, objv, i8zp!("i32 i64 s"));
    return TCL_ERROR;
  }
  let args = std::slice::from_raw_parts(objv, objc as usize);

  let mut a: c_int = 0;
  if Tcl_GetIntFromObj(interp, args[1], &mut a) != TCL_OK { return TCL_ERROR; }
  let a = a as i32;

  let mut b: c_longlong = 0;
  if Tcl_GetWideIntFromObj(interp, args[2], &mut b) != TCL_OK { return TCL_ERROR; }
  let b = b as i64;

  let s = if objc < 4 {
    "default string"
  } else {
    let mut slen: c_int = 0;
    let s_ptr = Tcl_GetStringFromObj(args[3], &mut slen);
    let u8s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
    match std::str::from_utf8(u8s) {
    Ok(s) => s,
    Err(_) => { return TCL_ERROR; }
    }
  };

  let obj = Tcl_NewStringObj(i8zp!(&format!("Hello, {}: {} !", s, a as i64 + b)), -1);
  Tcl_SetObjResult(interp, obj);
}
  TCL_OK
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
