//! obj
//!

use crate::{tcl::*, ext::*};

use utl::i8zp;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::{c_int, c_longlong, c_double}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};

/// TclObj: alias of *mut Tcl_Obj
pub type TclObj = *mut Tcl_Obj;

/// TclStr: wrapper struct for TclObj without Tcl_Interp
pub struct TclStr<'a>(pub &'a TclObj);

/// impl Debug for TclStr
impl std::fmt::Debug for TclStr<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{{{}}}", self.to_string())
  }
}

/// impl Display for TclStr
impl std::fmt::Display for TclStr<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.0.as_str().map_or_else(
      |e| format!("Err: {}", e), |s| s.to_string()))
  }
}

/// impl From<TclStr> for String
impl From<TclStr<'_>> for String {
  fn from(s: TclStr) -> Self {
    s.to_string()
  }
}

/// TclS: wrapper struct for TclObj without Tcl_Interp
pub struct TclS(pub TclObj);

/// impl From<i32> for TclS
impl From<i32> for TclS {
  fn from(i: i32) -> Self {
    TclS(TclObj::from_i32(i).map_or(null_mut(), |o| o)) // suppress failure
  }
}

/// impl From<i64> for TclS
impl From<i64> for TclS {
  fn from(w: i64) -> Self {
    TclS(TclObj::from_i64(w).map_or(null_mut(), |o| o)) // suppress failure
  }
}

/// trait TclO
pub trait TclO {
  /// as_f64
  fn as_f64(self, interp: *mut Tcl_Interp) ->
    Result<f64, Box<dyn Error>>;
  /// as_f64_or_default
  fn as_f64_or_default(self, interp: *mut Tcl_Interp, d: f64) ->
    Result<f64, Box<dyn Error>>;
  /// as_i64
  fn as_i64(self, interp: *mut Tcl_Interp) ->
    Result<i64, Box<dyn Error>>;
  /// as_i64_or_default
  fn as_i64_or_default(self, interp: *mut Tcl_Interp, d: i64) ->
    Result<i64, Box<dyn Error>>;
  /// as_i32
  fn as_i32(self, interp: *mut Tcl_Interp) ->
    Result<i32, Box<dyn Error>>;
  /// as_i32_or_default
  fn as_i32_or_default(self, interp: *mut Tcl_Interp, d: i32) ->
    Result<i32, Box<dyn Error>>;
  /// as_bool
  fn as_bool(self, interp: *mut Tcl_Interp) ->
    Result<bool, Box<dyn Error>>;
  /// as_bool_or_default
  fn as_bool_or_default(self, interp: *mut Tcl_Interp, d: bool) ->
    Result<bool, Box<dyn Error>>;

  /// as_vu8
  fn as_vu8(self) ->
    Result<Vec<u8>, Box<dyn Error>>;

  /// as_str
  fn as_str<'a>(self) ->
    Result<&'a str, Box<dyn Error>>;

  /// is_dict
  fn is_dict(self, interp: *mut Tcl_Interp) ->
    Result<(bool, usize), Box<dyn Error>>;
  /// is_list
  fn is_list(self, interp: *mut Tcl_Interp) ->
    Result<(bool, usize), Box<dyn Error>>;
  /// prep_list // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn prep_list(self, interp: *mut Tcl_Interp) ->
    Option<(usize, *mut TclObj)>;

  /// from_f64 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_f64(f: f64) -> Result<TclObj, Box<dyn Error>>;
  /// from_i64 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_i64(w: i64) -> Result<TclObj, Box<dyn Error>>;
  /// from_i32 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_i32(i: i32) -> Result<TclObj, Box<dyn Error>>;
  /// from_bool // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_bool(b: bool) -> Result<TclObj, Box<dyn Error>>;

  /// from_vu8 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_vu8(u: Vec<u8>) -> Result<TclObj, Box<dyn Error>>;

  /// from_str
  fn from_str(s: &str) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
  /// from_eval_ex
  fn from_eval_ex(f: c_int, s: &str, interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
  /// from_eval
  fn from_eval(s: &str, interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
  /// from_result
  fn from_result(interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
  /// from_obj
  fn from_obj(o: TclObj) ->
    Result<Self, Box<dyn Error>> where Self: Sized;

  /// to_list
  fn to_list<'a>(self, interp: *mut Tcl_Interp) ->
    Result<&'a TclList, Box<dyn Error>>;
}

/// TclO for TclObj
impl TclO for TclObj {
  /// as_f64
  fn as_f64(self, interp: *mut Tcl_Interp) ->
    Result<f64, Box<dyn Error>> {
unsafe {
    let mut v: c_double = 0.0;
    if !self.is_null()
    && Tcl_GetDoubleFromObj(interp, self, &mut v) == TCL_OK { Ok(v as f64) }
    else { Err("expect f64".into()) }
}
  }

  /// as_f64_or_default
  fn as_f64_or_default(self, interp: *mut Tcl_Interp, d: f64) ->
    Result<f64, Box<dyn Error>> {
    if self.as_str()? == "" { Ok(d) } else { self.as_f64(interp) }
  }

  /// as_i64
  fn as_i64(self, interp: *mut Tcl_Interp) ->
    Result<i64, Box<dyn Error>> {
unsafe {
    let mut v: c_longlong = 0;
    if !self.is_null()
    && Tcl_GetWideIntFromObj(interp, self, &mut v) == TCL_OK { Ok(v as i64) }
    else { Err("expect i64".into()) }
}
  }

  /// as_i64_or_default
  fn as_i64_or_default(self, interp: *mut Tcl_Interp, d: i64) ->
    Result<i64, Box<dyn Error>> {
    if self.as_str()? == "" { Ok(d) } else { self.as_i64(interp) }
  }

  /// as_i32
  fn as_i32(self, interp: *mut Tcl_Interp) ->
    Result<i32, Box<dyn Error>> {
unsafe {
    let mut v: c_int = 0;
    if !self.is_null()
    && Tcl_GetIntFromObj(interp, self, &mut v) == TCL_OK { Ok(v as i32) }
    else { Err("expect i32".into()) }
}
  }

  /// as_i32_or_default
  fn as_i32_or_default(self, interp: *mut Tcl_Interp, d: i32) ->
    Result<i32, Box<dyn Error>> {
    if self.as_str()? == "" { Ok(d) } else { self.as_i32(interp) }
  }

  /// as_bool
  fn as_bool(self, interp: *mut Tcl_Interp) ->
    Result<bool, Box<dyn Error>> {
unsafe {
    let mut v: c_int = 0;
    if !self.is_null()
    && Tcl_GetBooleanFromObj(interp, self, &mut v) == TCL_OK { Ok(v != 0) }
    else { Err("expect bool".into()) }
}
  }

  /// as_bool_or_default
  fn as_bool_or_default(self, interp: *mut Tcl_Interp, d: bool) ->
    Result<bool, Box<dyn Error>> {
    if self.as_str()? == "" { Ok(d) } else { self.as_bool(interp) }
  }

  /// as_vu8
  fn as_vu8(self) ->
    Result<Vec<u8>, Box<dyn Error>> {
    if self.is_null() { return Err("null pointer".into()); }
unsafe {
    let mut ulen: c_int = 0;
    let u_ptr = Tcl_GetByteArrayFromObj(self, &mut ulen);
    if ulen <= 0 || u_ptr.is_null() { Ok(vec![]) }
    else {
      let u = std::slice::from_raw_parts(u_ptr as *const u8, ulen as usize);
      Ok(u.to_vec())
    }
}
  }

  /// as_str
  fn as_str<'a>(self) ->
    Result<&'a str, Box<dyn Error>> {
    if self.is_null() { return Err("null pointer".into()); }
unsafe {
    let mut slen: c_int = 0;
    let s_ptr = Tcl_GetStringFromObj(self, &mut slen);
    if slen <= 0 || s_ptr.is_null() { Ok("") }
    else {
      let s = std::slice::from_raw_parts(s_ptr as *const u8, slen as usize);
      Ok(std::str::from_utf8(s)?)
    }
}
  }

  /// is_dict
  fn is_dict(self, interp: *mut Tcl_Interp) ->
    Result<(bool, usize), Box<dyn Error>> {
/* // must not use dict_len in nest without Tcl_IncrRefCount
    match self.dict_len(interp) {
    Err(e) => Err(e),
    Ok(l) => Ok((true, l)) // not same code (dict_len()? > 0)
    }
*/
    match self.is_list(interp) { // check through is_list
    Err(e) => Err(e), // not arrive here
    Ok((isl, l)) => Ok(if isl {(l % 2 == 0, l / 2)} else {(false, 0)})
    }
  }

  /// is_list
  fn is_list(self, interp: *mut Tcl_Interp) ->
    Result<(bool, usize), Box<dyn Error>> {
    Ok(if let Some((objc, objv)) = self.prep_list(interp) {
      if objc <= 0 || objv.is_null() {(true, objc)} else {(objc >= 2, objc)}
    } else {
      (false, 0)
    })
  }

  /// prep_list // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn prep_list(self, interp: *mut Tcl_Interp) ->
    Option<(usize, *mut TclObj)> {
    if self.is_null() { Some((0, null_mut())) }
    else {
unsafe {
      let mut objc: c_int = 0;
      let mut objv: *mut TclObj = null_mut();
      if Tcl_ListObjGetElements(interp, self, &mut objc, &mut objv) != TCL_OK {
        None
      } else {
        Some((objc as usize, objv))
      }
}
    }
  }

  /// from_f64 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_f64(f: f64) -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewDoubleObj(f);
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
}
  }

  /// from_i64 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_i64(w: i64) -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewWideIntObj(w);
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
}
  }

  /// from_i32 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_i32(i: i32) -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewIntObj(i);
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
}
  }

  /// from_bool // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_bool(b: bool) -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewBooleanObj(if b {1} else {0});
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
}
  }

  /// from_vu8 // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn from_vu8(u: Vec<u8>) -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewByteArrayObj(u.as_ptr(), u.len() as c_int);
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
}
  }

  /// from_str
  fn from_str(s: &str) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    Self::from_obj(Tcl_NewStringObj(i8zp!(s), -1))
    // Tcl_SetObjResult(interp, Tcl_NewStringObj(i8zp!(s), -1));
    // Self::from_result(interp)
}
  }

  /// from_eval_ex
  fn from_eval_ex(f: c_int, s: &str, interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    if Tcl_EvalEx(interp, i8zp!(s), -1, f) != TCL_OK {
      Err(interp.get_result_str()?.into())
    } else {
      Self::from_result(interp)
    }
}
  }

  /// from_eval
  fn from_eval(s: &str, interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    if Tcl_Eval(interp, i8zp!(s)) != TCL_OK {
      Err(interp.get_result_str()?.into())
    } else {
      Self::from_result(interp)
    }
}
  }

  /// from_result
  fn from_result(interp: *mut Tcl_Interp) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    Self::from_obj(Tcl_GetObjResult(interp))
    // Tcl_IncrRefCount(o) Tcl_DecrRefCount(o)
    // must keep lifetime of Tcl_GetObjResult
    // (Tcl_Eval or Tcl_SetObjResult will destroy it)
    // be careful to get last error
    // should clone all items as soon as possible
}
  }

  /// from_obj
  fn from_obj(o: TclObj) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
    if o.is_null() { Err("null pointer".into()) }
    else { Ok(o) }
  }

  /// to_list
  fn to_list<'a>(self, interp: *mut Tcl_Interp) ->
    Result<&'a TclList, Box<dyn Error>> {
    if self.is_list(interp)?.0 { TclList::from(interp, self) }
    else { Err("not list".into()) }
  }
}
