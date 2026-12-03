//! ext
//!

use crate::tcl::*;

// use utl::i8zp;
// use asciiz::u8z::U8zBuf; // use as string in i8zp! macro

/// macro i8zp! unsafe
#[macro_export]
macro_rules! i8zp {
  ($s: expr) => { asciiz::u8z::U8zBuf::from_u8array($s.as_bytes()).as_i8p() };
}
// pub use i8zp

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::{c_int, c_longlong}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};

/// TclObjMut: alias of *mut Tcl_Obj
pub type TclObjMut = *mut Tcl_Obj;

/// TclList: alias of [*mut Tcl_Obj]
pub type TclList = [TclObjMut];

/// TclLst: wrapper struct for TclList with Tcl_Interp
pub struct TclLst<'a>(pub &'a TclList, pub *mut Tcl_Interp);

/// impl Debug for TclLst
impl std::fmt::Debug for TclLst<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.0.to_string_list_care_nested(self.1, false))
  }
}

/// impl Display for TclLst
impl std::fmt::Display for TclLst<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.0.to_string_list(self.1))
  }
}

/// impl From<TclLst> for String
impl From<TclLst<'_>> for String {
  fn from(lst: TclLst) -> Self {
    lst.to_string()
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
  /// is_list
  fn is_list(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<bool, Box<dyn Error>>;
  /// to_string_list_care_nested
  fn to_string_list_care_nested(&self, interp: *mut Tcl_Interp, b: bool) ->
    String;
  /// to_string_list
  fn to_string_list(&self, interp: *mut Tcl_Interp) ->
    String;
  /// as_list
  fn as_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize) ->
    Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_obj
  fn as_list_or_default_obj<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: TclObjMut) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_str
  fn as_list_or_default_str<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_eval
  fn as_list_or_default_eval<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_list
  fn as_list_or_default_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a Self) -> Result<&'a Self, Box<dyn Error>>;

  /// prep_list
  fn prep_list(interp: *mut Tcl_Interp, o: TclObjMut) ->
    Option<(c_int, *mut TclObjMut)>;
  /// as_slice
  fn as_slice<'a>(argc: c_int, argv: *const TclObjMut) ->
    &'a Self;
  /// from
  fn from<'a>(interp: *mut Tcl_Interp, lst: TclObjMut) ->
    Result<&'a Self, Box<dyn Error>>;
}

/// TclArgs for TclList
impl TclArgs for TclList {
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
      if slen <= 0 || s_ptr.is_null() { Ok("") }
      else {
        let s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
        Ok(std::str::from_utf8(s)?)
      }
}
    }
  }

  /// as_str_or_default
  fn as_str_or_default<'a>(&'a self, i: usize, s: &'a str) ->
    Result<&'a str, Box<dyn Error>> {
    if self.len() <= i { Ok(s) } else { self.as_str(i) }
  }

  /// is_list
  fn is_list(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<bool, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else {
      Ok(if let Some((objc, objv)) = Self::prep_list(interp, self[i]) {
        if objc <= 0 || objv.is_null() { true } else { objc >= 2 }
      } else {
        false
      })
    }
  }

  /// to_string_list_care_nested
  /// - b == true: for Display
  /// - b == false: for Debug (item as {item} *to surface hidden BUG*)
  fn to_string_list_care_nested(&self, interp: *mut Tcl_Interp, b: bool) ->
    String {
    let mut r = Vec::<String>::new();
    (0..self.len()).into_iter().for_each(|k| { // always k < len
      r.push(self.is_list(interp, k).map_or_else(
        |e| format!("{{{}}}", e), // not suppress failure
        |isl| {
          if isl {
            self.as_list(interp, k).map_or_else(
              |e| format!("{{{}}}", e), // not suppress failure
              |lst| lst.to_string_list_care_nested(interp, b)) // recursive
          } else {
            self.as_str(k).map_or_else(
              |e| format!("{{{}}}", e), // not suppress failure
              |s| {
                let (i, o) = if b {("", "")} else {("{", "}")};
                format!("{}{}{}", i, s, o)})
          }}));
    });
    // output {a b c} or [list a b c]
    let l = format!("[list{}", if self.len() > 0 {" "} else {""});
    let (i, o) = if b {("{", "}")} else {(l.as_str(), "]")};
    format!("{}{}{}", i, r.join(" "), o)
  }

  /// to_string_list
  fn to_string_list(&self, interp: *mut Tcl_Interp) ->
    String {
    self.to_string_list_care_nested(interp, true)
  }

  /// as_list
  fn as_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize) ->
    Result<&'a Self, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else { Self::from(interp, self[i]) }
  }

  /// as_list_or_default_obj
  fn as_list_or_default_obj<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: TclObjMut) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else { Self::from(interp, d) }
  }

  /// as_list_or_default_str
  /// - {1 [list 2 3] 0} ;# => {{1} {[list} {2} {3]} {0}} ;# *cause hidden BUG*
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_str<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else {
unsafe {
      let lst: TclObjMut = Tcl_NewStringObj(i8zp!(d), -1);
      // Tcl_SetObjResult(interp, lst);
      // let lst: TclObjMut = Tcl_GetObjResult(interp);
      Self::from(interp, lst)
}
    }
  }

  /// as_list_or_default_eval
  /// - {1 [list 2 3] 0} ;# => {{1} {{2 3}} {0}} ;# nest OK
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_eval<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else {
unsafe {
      if Tcl_Eval(interp, i8zp!(&format!("list {}", d))) != TCL_OK {
        Err("invalid list".into())
      } else {
        let lst: TclObjMut = Tcl_GetObjResult(interp);
        Self::from(interp, lst)
        // Tcl_IncrRefCount(lst) Tcl_DecrRefCount(lst)
        // must keep lifetime of Tcl_GetObjResult
        // (Tcl_Eval or Tcl_SetObjResult will destroy it)
        // be careful to get last error
        // should clone all items as soon as possible
      }
}
    }
  }

  /// as_list_or_default_list
  fn as_list_or_default_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a Self) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) } else { Ok(d) }
  }

  /// prep_list
  fn prep_list(interp: *mut Tcl_Interp, o: TclObjMut) ->
    Option<(c_int, *mut TclObjMut)> {
    if o.is_null() { Some((0, null_mut())) }
    else {
unsafe {
      let mut objc: c_int = 0;
      let mut objv: *mut TclObjMut = null_mut();
      if Tcl_ListObjGetElements(interp, o, &mut objc, &mut objv) != TCL_OK {
        None
      } else {
        Some((objc, objv))
      }
}
    }
  }

  /// as_slice
  fn as_slice<'a>(argc: c_int, argv: *const TclObjMut) ->
    &'a Self {
unsafe {
    std::slice::from_raw_parts(argv, argc as usize)
}
  }

  /// from
  fn from<'a>(interp: *mut Tcl_Interp, lst: TclObjMut) ->
    Result<&'a Self, Box<dyn Error>> {
    if let Some((objc, objv)) = Self::prep_list(interp, lst) {
      let elms: &Self = if objc <= 0 || objv.is_null() { &[] }
      else { Self::as_slice(objc, objv) };
      Ok(elms)
    } else {
      Err("invalid list".into())
    }
  }
}
