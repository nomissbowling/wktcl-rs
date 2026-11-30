#![doc(html_root_url = "https://docs.rs/wktcl/0.0.3")]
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

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::{c_void, c_char, c_int, c_longlong}; // i8 i32 i64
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

/// as_i32
pub fn as_i32(interp: *mut Tcl_Interp,
  args: &[*mut Tcl_Obj], i: usize) -> Result<i32, Box<dyn Error>> {
  let mut v: c_int = 0;
  if args.len() <= i { Err("less args".into()) }
  else {
unsafe {
    if Tcl_GetIntFromObj(interp, args[i], &mut v) == TCL_OK { Ok(v as i32) }
    else { Err("i32".into()) }
}
  }
}

/// as_i32_or_default
pub fn as_i32_or_default(interp: *mut Tcl_Interp,
  args: &[*mut Tcl_Obj], i: usize, d: i32) -> Result<i32, Box<dyn Error>> {
  if args.len() <= i { Ok(d) } else { as_i32(interp, args, i) }
}

/// as_i64
pub fn as_i64(interp: *mut Tcl_Interp,
  args: &[*mut Tcl_Obj], i: usize) -> Result<i64, Box<dyn Error>> {
  let mut v: c_longlong = 0;
  if args.len() <= i { Err("less args".into()) }
  else {
unsafe {
    if Tcl_GetWideIntFromObj(interp, args[i], &mut v) == TCL_OK { Ok(v as i64) }
    else { Err("i64".into()) }
}
  }
}

/// as_i64_or_default
pub fn as_i64_or_default(interp: *mut Tcl_Interp,
  args: &[*mut Tcl_Obj], i: usize, d: i64) -> Result<i64, Box<dyn Error>> {
  if args.len() <= i { Ok(d) } else { as_i64(interp, args, i) }
}

/// as_str
pub fn as_str<'a>(args: &'a [*mut Tcl_Obj], i: usize) ->
  Result<&'a str, Box<dyn Error>> {
  if args.len() <= i { Err("less args".into()) }
  else {
unsafe {
    let mut slen: c_int = 0;
    let s_ptr = Tcl_GetStringFromObj(args[i], &mut slen);
    let u8s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
    Ok(std::str::from_utf8(u8s)?)
}
  }
}

/// as_str_or_default
pub fn as_str_or_default<'a>(args: &'a [*mut Tcl_Obj], i: usize, s: &'a str) ->
  Result<&'a str, Box<dyn Error>> {
  if args.len() <= i { Ok(s) } else { as_str(args, i) }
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

/// ptr for del command func
pub type TclCmdDeleteProc = unsafe extern "C" fn(client_data: *mut c_void);

/// ptr for obj command func
pub type TclObjCmdProc = unsafe extern "C" fn(
  client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int;

// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll (build.rs link .lib)
unsafe extern "C" {
  /// Tcl_DeleteCommand
  pub fn Tcl_DeleteCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char) -> c_int;
  /// Tcl_CreateObjCommand
  pub fn Tcl_CreateObjCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char, proc: TclObjCmdProc, client_data: *mut c_void,
    delete_proc: Option<TclCmdDeleteProc>) -> *mut c_void;
  /// Tcl_SetObjResult
  pub fn Tcl_SetObjResult(interp: *mut Tcl_Interp, obj_ptr: *mut Tcl_Obj);
  /// Tcl_NewStringObj
  pub fn Tcl_NewStringObj(bytes: *const c_char, length: c_int) -> *mut Tcl_Obj;

  /// Tcl_WrongNumArgs
  pub fn Tcl_WrongNumArgs(interp: *mut Tcl_Interp,
    objc: c_int, objv: *const *mut Tcl_Obj, message: *const c_char);
  /// Tcl_GetIntFromObj
  pub fn Tcl_GetIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, int_ptr: *mut c_int) -> c_int;
  /// Tcl_GetWideIntFromObj
  pub fn Tcl_GetWideIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, wide_ptr: *mut c_longlong) -> c_int;
  /// Tcl_GetStringFromObj
  pub fn Tcl_GetStringFromObj( // interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, length_ptr: *mut c_int) -> *const c_char;

  /// Tcl_FindExecutable
  pub fn Tcl_FindExecutable(argv0: *const c_char);
  /// Tcl_DeleteInterp
  pub fn Tcl_DeleteInterp(interp: *mut Tcl_Interp);
  /// Tcl_CreateInterp
  pub fn Tcl_CreateInterp() -> *mut Tcl_Interp;
  /// Tcl_Init
  pub fn Tcl_Init(interp: *mut Tcl_Interp) -> c_int;
  /// Tcl_Eval
  pub fn Tcl_Eval(interp: *mut Tcl_Interp, script: *const c_char) -> c_int;
  /// Tcl_GetStringResult
  pub fn Tcl_GetStringResult(interp: *mut Tcl_Interp) -> *const c_char;
  /// Tk_Init
  pub fn Tk_Init(interp: *mut Tcl_Interp) -> c_int;
  /// Tk_Mainloop
  pub fn Tk_MainLoop();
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
