//! interp
//!

use crate::{tcl::*, ext::*};

// use utl::i8zp;

use std::{result::Result, error::Error};
// use std::os::raw::{c_int, c_longlong}; // i32 i64
// use std::ptr::null_mut; // {null_mut, null};

/// TclI: alias of *mut Tcl_Interp
pub type TclI = *mut Tcl_Interp;

/// trait TclInterp
pub trait TclInterp {
  /// delete
  fn delete(self);
  /// create
  fn create() -> Result<Self, Box<dyn Error>> where Self: Sized;
  /// init
  fn init(self) -> Result<Self, Box<dyn Error>> where Self: Sized;

  /// eval_to_obj
  fn eval_to_obj(self, s: &str) ->
    Result<TclObjMut, Box<dyn Error>>;
  /// eval_to_list
  fn eval_to_list<'a>(self, s: &'a str) ->
    Result<&'a TclList, Box<dyn Error>>;
  /// eval_to_str
  fn eval_to_str<'a>(self, s: &'a str) ->
    Result<&'a str, Box<dyn Error>>;
}

/// TclInterp for TclI
impl TclInterp for TclI {
  /// delete
  fn delete(self) {
unsafe {
    Tcl_DeleteInterp(self);
}
  }

  /// create
  fn create() -> Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    let interp = Tcl_CreateInterp();
    if interp.is_null() { Err("can not create Interpreter".into()) }
    else { Ok(interp) }
}
  }

  /// init
  fn init(self) -> Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    if Tcl_Init(self) != TCL_OK { Err("can not init Interpreter".into()) }
    else { Ok(self) }
}
  }

  /// eval_to_obj
  fn eval_to_obj(self, s: &str) ->
    Result<TclObjMut, Box<dyn Error>> {
    TclObjMut::from_eval(s, self)
  }

  /// eval_to_list
  fn eval_to_list<'a>(self, s: &'a str) ->
    Result<&'a TclList, Box<dyn Error>> {
    self.eval_to_obj(s)?.to_list(self)
  }

  /// eval_to_str
  fn eval_to_str<'a>(self, s: &'a str) ->
    Result<&'a str, Box<dyn Error>> {
    self.eval_to_obj(s)?.as_str()
  }
}
