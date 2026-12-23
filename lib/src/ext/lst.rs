//! lst
//!

use crate::{tcl::*, ext::*};

// use utl::i8zp;

use std::{result::Result, error::Error}; // str::Utf8Error
// use std::os::raw::{c_int, c_longlong}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};

/// TclList: alias of [*mut Tcl_Obj]
pub type TclList = [TclObj];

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

/// TclL: wrapper struct for TclObj with Tcl_Interp
pub struct TclL(pub TclObj, pub *mut Tcl_Interp);

/// impl From<*mut Tcl_Interp> for TclL
impl From<*mut Tcl_Interp> for TclL {
  fn from(interp: *mut Tcl_Interp) -> Self {
    TclL(TclList::new().map_or(null_mut(), |o| o), interp) // suppress failure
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
    Result<(bool, usize), Box<dyn Error>>;
  /// to_string_list_care_nested
  /// better to use WObj::parse_list for dict in list (or pre-known structure)
  ///
  /// - b == true: for Display
  /// - b == false: for Debug (item as {item} *to surface hidden BUG*)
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
    d: TclObj) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_str
  ///
  /// - {1 [list 2 3] 0} ;# => {{1} {[list} {2} {3]} {0}} ;# *cause hidden BUG*
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_str<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_eval
  ///
  /// - {1 [list 2 3] 0} ;# => {{1} {{2 3}} {0}} ;# nest OK
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_eval<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>>;
  /// as_list_or_default_list
  fn as_list_or_default_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a Self) -> Result<&'a Self, Box<dyn Error>>;

  /// as_slice
  fn as_slice<'a>(argc: usize, argv: *const TclObj) ->
    &'a Self;
  /// from // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from<'a>(interp: *mut Tcl_Interp, lst: TclObj) ->
    Result<&'a Self, Box<dyn Error>>;

  /// new // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn new() -> Result<TclObj, Box<dyn Error>>;
}

/// TclArgs for TclList
impl TclArgs for TclList {
  /// as_i32
  fn as_i32(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i32, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else { self[i].as_i32(interp) }
  }

  /// as_i32_or_default
  fn as_i32_or_default(&self, interp: *mut Tcl_Interp, i: usize, d: i32) ->
    Result<i32, Box<dyn Error>> {
    if self.len() <= i { Ok(d) } else { self.as_i32(interp, i) }
  }

  /// as_i64
  fn as_i64(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<i64, Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else { self[i].as_i64(interp) }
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
    else { self[i].as_str() }
  }

  /// as_str_or_default
  fn as_str_or_default<'a>(&'a self, i: usize, s: &'a str) ->
    Result<&'a str, Box<dyn Error>> {
    if self.len() <= i { Ok(s) } else { self.as_str(i) }
  }

  /// is_list
  fn is_list(&self, interp: *mut Tcl_Interp, i: usize) ->
    Result<(bool, usize), Box<dyn Error>> {
    if self.len() <= i { Err("less args".into()) }
    else { self[i].is_list(interp) }
  }

  /// to_string_list_care_nested
  /// better to use WObj::parse_list for dict in list (or pre-known structure)
  ///
  /// - b == true: for Display
  /// - b == false: for Debug (item as {item} *to surface hidden BUG*)
  fn to_string_list_care_nested(&self, interp: *mut Tcl_Interp, b: bool) ->
    String {
    let mut r = Vec::<String>::new();
    (0..self.len()).into_iter().for_each(|k| { // always k < len
      r.push(self.is_list(interp, k).map_or_else(
        |e| format!("{{{} {}}}", e, k), // not suppress failure
        |(isl, _len)| {
          if isl {
            self.as_list(interp, k).map_or_else(
              |e| format!("{{{} {}}}", e, k), // not suppress failure
              |lst| lst.to_string_list_care_nested(interp, b)) // recursive
          } else {
            self.as_str(k).map_or_else(
              |e| format!("{{{} {}}}", e, k), // not suppress failure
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
    d: TclObj) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else { Self::from(interp, d) }
  }

  /// as_list_or_default_str
  ///
  /// - {1 [list 2 3] 0} ;# => {{1} {[list} {2} {3]} {0}} ;# *cause hidden BUG*
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_str<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else { Self::from(interp, TclObj::from_str(d)?) }
  }

  /// as_list_or_default_eval
  ///
  /// - {1 [list 2 3] 0} ;# => {{1} {{2 3}} {0}} ;# nest OK
  /// - {1 {[list 2 3]} 0} ;# => {{1} {[list 2 3]} {0}} ;# as inner string
  fn as_list_or_default_eval<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a str) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) }
    else {
      let s = format!("list {}", d);
//      interp.eval_to_list(&s) // borrow: ref. owned by cur. func. (temporary)
      interp.eval_to_obj(&s)?.to_list(interp) // Ok
//      Self::from(interp, interp.eval_to_obj(&s)?) // Ok
    }
  }

  /// as_list_or_default_list
  fn as_list_or_default_list<'a>(&'a self, interp: *mut Tcl_Interp, i: usize,
    d: &'a Self) -> Result<&'a Self, Box<dyn Error>> {
    if self.len() > i { self.as_list(interp, i) } else { Ok(d) }
  }

  /// as_slice
  fn as_slice<'a>(argc: usize, argv: *const TclObj) ->
    &'a Self {
unsafe {
    std::slice::from_raw_parts(argv, argc)
}
  }

  /// from // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from<'a>(interp: *mut Tcl_Interp, lst: TclObj) ->
    Result<&'a Self, Box<dyn Error>> {
    if lst.is_null() { return Err(null_err()); }
    if let Some((objc, objv)) = lst.prep_list(interp) {
      let elms: &Self = if objc <= 0 || objv.is_null() { &[] }
      else { Self::as_slice(objc, objv) };
      Ok(elms)
    } else {
      Err("invalid list".into())
    }
  }

  /// new // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn new() -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewListObj(0, 0 as *const TclObj);
    if o.is_null() { Err(null_err()) }
    else { Ok(o) }
}
  }
}
