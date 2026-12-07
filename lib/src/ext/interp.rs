//! interp
//!

use crate::{tcl::*, ext::*};

use utl::i8zp;

use std::{result::Result, error::Error};
use std::os::raw::{c_void, c_int}; // {c_void, c_int, c_longlong}; // i32 i64
// use std::ptr::null_mut; // {null_mut, null};

/// TclI: alias of *mut Tcl_Interp
pub type TclI = *mut Tcl_Interp;

/// trait TclInterp
pub trait TclInterp {
  /// delete_command
  fn delete_command(self, cmd: &str) -> c_int;
  /// create_obj_command
  fn create_obj_command(self, cmd: &str, proc: TclObjCmdProc,
    client_data: *mut c_void, delete_proc: Option<TclCmdDeleteProc>) ->
    TclCommand;
/*
  /// tcl_init_stubs
  fn tcl_init_stubs(self, version: &str, exact: c_int) -> c_int;
  /// tk_init_stubs
  fn tk_init_stubs(self, version: &str, exact: c_int) -> c_int;
*/
  /// pkg_provide
  fn pkg_provide(self, pkg: &str, version: &str) -> c_int;

  /// delete
  fn delete(self);
  /// create
  fn create(p: &str) -> Result<Self, Box<dyn Error>> where Self: Sized;
  /// init
  fn init(self, tk: bool) -> Result<Self, Box<dyn Error>> where Self: Sized;
  /// tk_mainloop
  fn tk_mainloop(self);

  /// wrong_num_args
  fn wrong_num_args(self, objc: c_int, objv: *const TclObj, wna: &str) ->
    Result<(), Box<dyn Error>>;

  /// set_result_obj
  fn set_result_obj(self, o: TclObj) ->
    Result<(), Box<dyn Error>>;
  /// set_result_list
  fn set_result_list(self, lst: &TclList) ->
    Result<(), Box<dyn Error>>;
  /// set_result_str
  fn set_result_str(self, s: &str) ->
    Result<(), Box<dyn Error>>;

  /// get_result_obj
  fn get_result_obj(self) ->
    Result<TclObj, Box<dyn Error>>;
 /// get_result_list
  fn get_result_list<'a>(self) ->
    Result<&'a TclList, Box<dyn Error>>;
 /// get_result_str
  fn get_result_str<'a>(self) ->
    Result<&'a str, Box<dyn Error>>;

  /// eval_to_obj_ex
  fn eval_to_obj_ex(self, f: c_int, s: &str) ->
    Result<TclObj, Box<dyn Error>>;
  /// eval_to_obj
  fn eval_to_obj(self, s: &str) ->
    Result<TclObj, Box<dyn Error>>;
  /// eval_to_list
  fn eval_to_list<'a>(self, s: &'a str) ->
    Result<&'a TclList, Box<dyn Error>>;
  /// eval_to_str
  fn eval_to_str<'a>(self, s: &'a str) ->
    Result<&'a str, Box<dyn Error>>;
}

/// TclInterp for TclI
impl TclInterp for TclI {
  /// delete_command
  fn delete_command(self, cmd: &str) -> c_int {
unsafe {
    Tcl_DeleteCommand(self, i8zp!(cmd))
}
  }

  /// create_obj_command
  fn create_obj_command(self, cmd: &str, proc: TclObjCmdProc,
    client_data: *mut c_void, delete_proc: Option<TclCmdDeleteProc>) ->
    TclCommand {
unsafe {
    Tcl_CreateObjCommand(self, i8zp!(cmd), proc, client_data, delete_proc)
}
  }

/*
  /// tcl_init_stubs
  fn tcl_init_stubs(self, version: &str, exact: c_int) -> c_int {
unsafe {
    if Tcl_InitStubs(self, i8zp!(version), exact).is_null() { // *const c_char
      TCL_ERROR
    } else {
      TCL_OK
    }
}
  }

  /// tk_init_stubs
  fn tk_init_stubs(self, version: &str, exact: c_int) -> c_int {
unsafe {
    if Tk_InitStubs(self, i8zp!(version), exact).is_null() { // *const c_char
      TCL_ERROR
    } else {
      TCL_OK
    }
}
  }
*/

  /// pkg_provide
  fn pkg_provide(self, pkg: &str, version: &str) -> c_int {
unsafe {
    Tcl_PkgProvide(self, i8zp!(pkg), i8zp!(version))
}
  }

  /// delete
  fn delete(self) {
unsafe {
    Tcl_DeleteInterp(self);
}
  }

  /// create
  fn create(p: &str) -> Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    Tcl_FindExecutable(i8zp!(p));
    let interp = Tcl_CreateInterp();
    if interp.is_null() { Err("can not create Interpreter".into()) }
    else { Ok(interp) }
}
  }

  /// init
  fn init(self, tk: bool) -> Result<Self, Box<dyn Error>> where Self: Sized {
unsafe {
    // let base = "/tcltk86/lib"; // for debug
    // let set_tcl_library = format!("set tcl_library {{{}/tcl8.6}}", base);
    // let set_tk_library = format!("set tk_library {{{}/tk8.6}}", base);
    // self.eval_to_obj_ex(TCL_EVAL_GLOBAL, &set tcl_library)?;
    if Tcl_Init(self) != TCL_OK { Err("can not init Interpreter".into()) }
    else {
      if tk { // not use && operator to be safe
        // self.eval_to_obj_ex(TCL_EVAL_GLOBAL, &set tk_library")?;
        if Tk_Init(self) != TCL_OK { Err("can not init Tk".into()) }
        else { Ok(self) }
      } else {
        Ok(self)
      }
    }
}
  }

  /// tk_mainloop
  fn tk_mainloop(self) {
unsafe {
    Tk_MainLoop();
}
  }

  /// wrong_num_args
  fn wrong_num_args(self, objc: c_int, objv: *const TclObj, wna: &str) ->
    Result<(), Box<dyn Error>> {
    if objv.is_null() { Err("null pointer".into()) }
    else {
unsafe {
      Tcl_WrongNumArgs(self, objc, objv, i8zp!(wna));
}
      Ok(())
    }
  }

  /// set_result_obj
  fn set_result_obj(self, o: TclObj) ->
    Result<(), Box<dyn Error>> {
    if o.is_null() { Err("null pointer".into()) }
    else {
unsafe {
      Tcl_SetObjResult(self, o);
}
      Ok(())
    }
  }

  /// set_result_list
  fn set_result_list(self, lst: &TclList) ->
    Result<(), Box<dyn Error>> {
    self.set_result_str(&lst.to_string_list(self))
  }

  /// set_result_str
  fn set_result_str(self, s: &str) ->
    Result<(), Box<dyn Error>> {
    self.set_result_obj(TclObj::from_str(s)?)
  }

  /// get_result_obj
  fn get_result_obj(self) ->
    Result<TclObj, Box<dyn Error>> {
    TclObj::from_result(self)
  }

 /// get_result_list
  fn get_result_list<'a>(self) ->
    Result<&'a TclList, Box<dyn Error>> {
    self.get_result_obj()?.to_list(self)
  }

 /// get_result_str
  fn get_result_str<'a>(self) ->
    Result<&'a str, Box<dyn Error>> {
    self.get_result_obj()?.as_str()
  }

  /// eval_to_obj_ex
  fn eval_to_obj_ex(self, f: c_int, s: &str) ->
    Result<TclObj, Box<dyn Error>> {
    TclObj::from_eval_ex(f, s, self)
  }

  /// eval_to_obj
  fn eval_to_obj(self, s: &str) ->
    Result<TclObj, Box<dyn Error>> {
    TclObj::from_eval(s, self)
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
