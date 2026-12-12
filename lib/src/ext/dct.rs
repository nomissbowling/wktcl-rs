//! dct
//!

use crate::{tcl::*, ext::*};

// use utl::i8zp;
use indexmap::IndexMap;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::c_int; // {c_int, c_longlong}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};

/// TclDict: alias of *mut Tcl_Obj
pub type TclDict = TclObj;

/// TclDct: wrapper struct for TclDict with Tcl_Interp
pub struct TclDct<'a>(pub &'a TclDict, pub *mut Tcl_Interp);

/// impl Debug for TclDct
impl std::fmt::Debug for TclDct<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.0.to_string_dict_care_nested(self.1, false))
  }
}

/// impl Display for TclDct
impl std::fmt::Display for TclDct<'_> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.0.to_string_dict(self.1))
  }
}

/// impl From<TclDct> for String
impl From<TclDct<'_>> for String {
  fn from(dct: TclDct) -> Self {
    dct.to_string()
  }
}

/// TclD: wrapper struct for TclDict with Tcl_Interp
pub struct TclD(pub TclObj, pub *mut Tcl_Interp);

/// impl From<*mut Tcl_Interp> for TclD
impl From<*mut Tcl_Interp> for TclD {
  fn from(interp: *mut Tcl_Interp) -> Self {
    TclD(unsafe { Tcl_NewDictObj() }, interp)
  }
}

/// trait TclPairs
pub trait TclPairs {
  /// dict_len // must not use dict_len in nest without Tcl_IncrRefCount
  fn dict_len(self, interp: *mut Tcl_Interp) ->
    Result<usize, Box<dyn Error>>;
  /// search_first
  fn search_first(self, interp: *mut Tcl_Interp, search: *mut Tcl_DictSearch,
    key_ptr_ptr: *mut *mut Tcl_Obj, value_ptr_ptr: *mut *mut Tcl_Obj,
    done_ptr: *mut c_int) ->
    Result<(), Box<dyn Error>>;
  /// search_next
  fn search_next(self, search: *mut Tcl_DictSearch,
    key_ptr_ptr: *mut *mut Tcl_Obj, value_ptr_ptr: *mut *mut Tcl_Obj,
    done_ptr: *mut c_int) ->
    Result<(), Box<dyn Error>>;
  /// search_done
  fn search_done(self, search: *mut Tcl_DictSearch) ->
    Result<(), Box<dyn Error>>;
  /// get
  fn get(self, interp: *mut Tcl_Interp, k: &str) ->
    Result<TclObj, Box<dyn Error>>;
  /// to_string_dict_care_nested
  fn to_string_dict_care_nested(self, interp: *mut Tcl_Interp, b: bool) ->
    String;
  /// to_string_dict
  fn to_string_dict(self, interp: *mut Tcl_Interp) ->
    String;
}

/// TclPairs for TclDict
impl TclPairs for TclDict {
  /// dict_len // must not use dict_len in nest without Tcl_IncrRefCount
  fn dict_len(self, interp: *mut Tcl_Interp) ->
    Result<usize, Box<dyn Error>> {
unsafe {
    let mut sz: c_int = 0;
    if Tcl_DictObjSize(interp, self, &mut sz) != TCL_OK {
      Err("invalid dict (size)".into())
    } else {
      Ok(sz as usize)
    }
}
  }

  /// search_first
  fn search_first(self, interp: *mut Tcl_Interp, search: *mut Tcl_DictSearch,
    key_ptr_ptr: *mut *mut Tcl_Obj, value_ptr_ptr: *mut *mut Tcl_Obj,
    done_ptr: *mut c_int) ->
    Result<(), Box<dyn Error>> {
    if search.is_null() { return Err("null pointer".into()); }
unsafe {
    if Tcl_DictObjFirst(interp, self,
      search, key_ptr_ptr, value_ptr_ptr, done_ptr) != TCL_OK {
      Err(interp.get_result_str()?.into())
    } else {
      Ok(())
    }
}
  }

  /// search_next
  fn search_next(self, search: *mut Tcl_DictSearch,
    key_ptr_ptr: *mut *mut Tcl_Obj, value_ptr_ptr: *mut *mut Tcl_Obj,
    done_ptr: *mut c_int) ->
    Result<(), Box<dyn Error>> {
    if search.is_null() { return Err("null pointer".into()); }
unsafe {
    Tcl_DictObjNext(search, key_ptr_ptr, value_ptr_ptr, done_ptr);
}
    Ok(())
  }

  /// search_done
  fn search_done(self, search: *mut Tcl_DictSearch) ->
    Result<(), Box<dyn Error>> {
    if search.is_null() { return Err("null pointer".into()); }
unsafe {
    Tcl_DictObjDone(search);
    Ok(())
}
  }

  /// get
  fn get(self, interp: *mut Tcl_Interp, k: &str) ->
    Result<TclObj, Box<dyn Error>> {
unsafe {
    let pk = TclObj::from_str(k)?;
    let mut o: TclObj = null_mut();
    if Tcl_DictObjGet(interp, self, pk, &mut o) != TCL_OK {
      decr_ref_count(pk); // ** fake Tcl_DecrRefCount
      Err("invalid dict (get)".into())
    } else {
      if o.is_null() { Err("no key".into()) } else { Ok(o) }
    }
}
  }

  /// to_string_dict_care_nested
  /// - b == true: for Display
  /// - b == false: for Debug (item as {item} *to surface hidden BUG*)
  fn to_string_dict_care_nested(self, interp: *mut Tcl_Interp, b: bool) ->
    String {
    let sz = match self.dict_len(interp) {
    Err(e) => { return e.to_string(); },
    Ok(sz) => sz
    };
    let mut r = Vec::<String>::new();
    let mut dct = IndexMap::<String, TclObj>::new();
    let lst = self.to_list(interp);
    (0..sz).into_iter().for_each(|i| {
      let (k, s) = lst.as_ref().map_or_else(
        |e| (format!("{{{}}}", e), null_mut()), // not suppress failure
        |lst| (
          lst.as_str(i * 2).map_or_else(|e| e.to_string(), |s| s.to_string()),
          lst[i * 2 + 1]));
      r.push({
        let v = format!("{}", TclStr(&s)); // to keep string safe
        match s.is_dict(interp) {
        Err(e) => format!("{{is_dict: {}}}", e), // not suppress failure
        Ok((isd, _len)) => {
          let (i, o) = if b {("", "")} else {("{", "}")};
          format!("{}{}{} {}", i, k, o,
            if isd { s.to_string_dict_care_nested(interp, b) } // recursive
            else { format!("{}{}{}", i, v, o) })
        }}
      });
      dct.entry(k).or_insert(s);
    });
    // output {a b c d} or [dict create a b c d]
    let l = format!("[dict create{}", if sz > 0 {" "} else {""});
    let (i, o) = if b {("{", "}")} else {(l.as_str(), "]")};
    format!("{}{}{}", i, r.join(" "), o)
  }

  /// to_string_dict
  fn to_string_dict(self, interp: *mut Tcl_Interp) ->
    String {
    self.to_string_dict_care_nested(interp, true)
  }
}
