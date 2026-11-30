//! ext
//!

use crate::tcl::*;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::{c_int, c_longlong}; // i32 i64

/// trait TclArgs
pub trait TclArgs {
  /// as_i32
  fn as_i32(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i32, Box<dyn Error>>;
  /// as_i32_or_default
  fn as_i32_or_default(&self, interp: *mut Tcl_Interp, i: usize, d: i32) ->
    Result<i32, Box<dyn Error>>;
  /// as_i64
  fn as_i64(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i64, Box<dyn Error>>;
  /// as_i64_or_default
  fn as_i64_or_default(&self, interp: *mut Tcl_Interp, i: usize, d: i64) ->
    Result<i64, Box<dyn Error>>;
  /// as_str
  fn as_str<'a>(&'a self, i: usize) ->
    Result<&'a str, Box<dyn Error>>;
  /// as_str_or_default
  fn as_str_or_default<'a>(&'a self, i: usize, s: &'a str) ->
    Result<&'a str, Box<dyn Error>>;
}

/// TclArgs for [*mut Tcl_Obj]
impl TclArgs for [*mut Tcl_Obj] {
  /// as_i32
  fn as_i32(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i32, Box<dyn Error>> {
    let mut v: c_int = 0;
    if self.len() <= i { Err("less args".into()) }
    else {
unsafe {
      if Tcl_GetIntFromObj(interp, self[i], &mut v) == TCL_OK { Ok(v as i32) }
      else { Err("expect i32".into()) }
}
    }
  }

  /// as_i32_or_default
  fn as_i32_or_default(&self, interp: *mut Tcl_Interp, i: usize, d: i32) ->
    Result<i32, Box<dyn Error>> {
    if self.len() <= i { Ok(d) } else { self.as_i32(interp, i) }
  }

  /// as_i64
  fn as_i64(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i64, Box<dyn Error>> {
    let mut v: c_longlong = 0;
    if self.len() <= i { Err("less args".into()) }
    else {
unsafe {
      if Tcl_GetWideIntFromObj(interp, self[i], &mut v) == TCL_OK { Ok(v as i64) }
      else { Err("expect i64".into()) }
}
    }
  }

  /// as_i64_or_default
  fn as_i64_or_default(&self, interp: *mut Tcl_Interp, i: usize, d: i64) ->
    Result<i64, Box<dyn Error>> {
    if self.len() <= i { Ok(d) } else { self.as_i64(interp, i) }
  }

  /// as_str
  fn as_str<'a>(&'a self, i: usize) ->
    Result<&'a str, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else {
unsafe {
      let mut slen: c_int = 0;
      let s_ptr = Tcl_GetStringFromObj(self[i], &mut slen);
      let u8s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
      Ok(std::str::from_utf8(u8s)?)
}
    }
  }

  /// as_str_or_default
  fn as_str_or_default<'a>(&'a self, i: usize, s: &'a str) ->
    Result<&'a str, Box<dyn Error>> {
    if self.len() <= i { Ok(s) } else { self.as_str(i) }
  }
}
