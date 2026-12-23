//! dct
//!

use crate::{tcl::*, ext::*};

// use utl::i8zp;
use indexmap::IndexMap;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::c_int; // {c_int, c_longlong}; // i32 i64
use std::ptr::null_mut; // {null_mut, null};
use std::marker::{PhantomData, PhantomPinned};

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
    TclD(TclDict::new().map_or(null_mut(), |o| o), interp) // suppress failure
  }
}

/// trait TclPairs
pub trait TclPairs {
  /// dict_len
  fn dict_len(self, interp: *mut Tcl_Interp) ->
    Result<usize, Box<dyn Error>>;
  /// search_first
  fn search_first(self, interp: *mut Tcl_Interp) ->
    Result<(SearchStatus, String, TclObj), Box<dyn Error>>;
  /// search_next
  fn search_next(self, s: &mut SearchStatus) ->
    Result<(String, TclObj), Box<dyn Error>>;
  /// search_done
  fn search_done(self, s: &mut SearchStatus) ->
    Result<(), Box<dyn Error>>;
  /// get
  fn get(self, interp: *mut Tcl_Interp, k: &str) ->
    Result<TclObj, Box<dyn Error>>;
  /// put
  fn put(self, interp: *mut Tcl_Interp, k: &str, o: TclObj) ->
    Result<(), Box<dyn Error>>;
  /// to_string_dict_care_nested
  /// better to use WObj::parse for list in dict (or pre-known structure)
  ///
  /// - b == true: for Display
  /// - b == false: for Debug (item as {item} *to surface hidden BUG*)
  fn to_string_dict_care_nested(self, interp: *mut Tcl_Interp, b: bool) ->
    String;
  /// to_string_dict
  fn to_string_dict(self, interp: *mut Tcl_Interp) ->
    String;

  /// new // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn new() -> Result<TclObj, Box<dyn Error>>;
}

/// TclPairs for TclDict
impl TclPairs for TclDict {
  /// dict_len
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
  fn search_first(self, interp: *mut Tcl_Interp) ->
    Result<(SearchStatus, String, TclObj), Box<dyn Error>> {
    // if search.is_null() { return Err(null_err()); }
    let mut ss = SearchStatus::new();
    let mut key: TclObj = null_mut();
    let mut val: TclObj = null_mut();
unsafe {
    if Tcl_DictObjFirst(interp, self,
      ss.search_ptr_mut(), &mut key, &mut val, ss.done_ptr_mut()) != TCL_OK {
      Err(interp.get_result_str()?.into())
    } else {
      Ok((ss, TclStr(&key).to_string(), val))
    }
}
  }

  /// search_next
  fn search_next(self, s: &mut SearchStatus) ->
    Result<(String, TclObj), Box<dyn Error>> {
    // if search.is_null() { return Err(null_err()); }
    let mut key: TclObj = null_mut();
    let mut val: TclObj = null_mut();
unsafe {
    Tcl_DictObjNext(s.search_ptr_mut(), &mut key, &mut val, s.done_ptr_mut());
}
    Ok((TclStr(&key).to_string(), val))
  }

  /// search_done
  fn search_done(self, s: &mut SearchStatus) ->
    Result<(), Box<dyn Error>> {
    // if search.is_null() { return Err(null_err()); }
unsafe {
    Tcl_DictObjDone(s.search_ptr_mut());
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

  /// put
  fn put(self, interp: *mut Tcl_Interp, k: &str, o: TclObj) ->
    Result<(), Box<dyn Error>> {
unsafe {
    let pk = TclObj::from_str(k)?;
    if Tcl_DictObjPut(interp, self, pk, o) != TCL_OK {
      decr_ref_count(pk); // ** fake Tcl_DecrRefCount
      Err("invalid dict (put)".into())
    } else {
      Ok(())
    }
}
  }

  /// to_string_dict_care_nested
  /// better to use WObj::parse for list in dict (or pre-known structure)
  ///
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
        |e| (format!("{{{} {}}}", e, i), null_mut()), // not suppress failure
        |lst| (
          lst.as_str(i * 2).map_or_else(|e| e.to_string(), |s| s.to_string()),
          lst[i * 2 + 1]));
      r.push({
        let v = format!("{}", TclStr(&s)); // to keep string safe
        match s.is_dict(interp) {
        Err(e) => format!("{{is_dict: {} {}}}", e, i), // not suppress failure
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

  /// new // ** Who shall Tcl_DecrRefCount/free this pointer to allocated memories?
  fn new() -> Result<TclObj, Box<dyn Error>> {
unsafe {
    let o = Tcl_NewDictObj();
    if o.is_null() { Err(null_err()) }
    else { Ok(o) }
}
  }
}

/// SearchStatus (has only constructor new with default values)
#[derive(Default)]
#[repr(C)]
pub struct SearchStatus {
  // fake Tcl_DictSearch
  search: [u8; 24], // ** version both 8.6 and 9.0 on 64bit
  // done
  done: c_int,
  // private not for instanciate
  _data: (),
  // private not for instanciate
  _marker: PhantomData<(*mut u8, PhantomPinned)> // !Send / !Sync / !Unpin
}

/// impl SearchStatus
impl SearchStatus {
  /// new
  #[inline]
  pub fn new() -> Self {
    Self{search: [0u8; 24], done: 0, ..Default::default()}
  }
  /// search_ptr_mut
  #[inline]
  pub fn search_ptr_mut(&mut self) -> *mut Tcl_DictSearch {
    &mut self.search[0] as *mut u8 as *mut Tcl_DictSearch
  }
  /// done_ptr_mut
  #[inline]
  pub fn done_ptr_mut(&mut self) -> *mut c_int {
    &mut self.done
  }
  /// is_done
  #[inline]
  pub fn is_done(&self) -> bool {
    self.done != 0
  }
}
