//! dct
//!

use crate::{tcl::*, ext::*};

// use utl::i8zp;

use std::{result::Result, error::Error}; // str::Utf8Error
use std::os::raw::c_int; // {c_int, c_longlong}; // i32 i64
// use std::ptr::null_mut; // {null_mut, null};

/// TclDict: alias of [*mut Tcl_Obj]
pub type TclDict = [TclObj];

/// TclDct: wrapper struct for TclDict with Tcl_Interp
pub struct TclDct<'a>(pub &'a TclDict, pub *mut Tcl_Interp);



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
}

/// TclPairs for TclDict
impl TclPairs for TclDict {
}
