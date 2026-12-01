//! ext
//!

use crate::tcl::*;

use utl::i8zp;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::{c_int, c_longlong}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};

/// TclLst
pub struct TclLst<'a>(pub &'a [*mut Tcl_Obj]);

/// impl Display for TclLst
impl std::fmt::Display for TclLst<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut s = Vec::<&str>::new();
    (0..self.0.len()).into_iter().for_each(|k| {
      s.push(self.0.as_str_or_default(k, "").map_or("", |s| s));
    });
    write!(f, "[list {}]", s.join(" "))
  }
}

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
  /// as_list
  fn as_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize) ->
    Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default
  fn as_list_or_default<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>>;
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
      // ??? check s_ptr.is_null()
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

  /// as_list
  fn as_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize) ->
    Result<&'a Self, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else {
unsafe {
      let mut objc: c_int = 0;
      let mut objv: *mut *mut Tcl_Obj = null_mut();
      if Tcl_ListObjGetElements(interp, self[i],
        &mut objc, &mut objv) != TCL_OK { Err("invalid list".into()) }
      else {
        let elms: &Self = if objc <= 0 || objv.is_null() { &[] }
        else { std::slice::from_raw_parts(objv, objc as usize) };
        Ok(elms)
      }
}
    }
  }

  /// as_list_or_default
  fn as_list_or_default<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else {
unsafe {
      if Tcl_Eval(interp, i8zp!(&format!("list {}", d))) != TCL_OK {
        Err("invalid list".into())
      } else {
        let lst: *mut Tcl_Obj = Tcl_GetObjResult(interp);
        let elms: &Self = if lst.is_null() { &[] }
        else {
          // must keep lifetime of Tcl_GetObjResult
          // (Tcl_Eval or Tcl_SetObjResult will destroy it)
          // be careful to get last error
      let mut objc: c_int = 0;
      let mut objv: *mut *mut Tcl_Obj = null_mut();
      if Tcl_ListObjGetElements(interp, lst,
        &mut objc, &mut objv) != TCL_OK { return Err("invalid list".into()); }
      else {
        // Tcl_IncrRefCount(lst);
        let elms: &Self = if objc <= 0 || objv.is_null() { &[] }
        else { std::slice::from_raw_parts(objv, objc as usize) };
        // Tcl_DecrRefCount(lst);
        elms
      }
        };
        Ok(elms) // should clone all items as soon as possible
      }
}
    }
  }
}
