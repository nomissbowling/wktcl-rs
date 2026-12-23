//! interp
//!

use crate::{tcl::*, ext::*, core::EnvInfo};

use utl::i8zp;

use std::{result::Result, error::Error};
use std::os::raw::{c_void, c_int}; // {c_void, c_int, c_longlong}; // i32 i64
// use std::ptr::null_mut; // {null_mut, null};

/// null_err
pub fn null_err() -> Box<dyn Error> {
  "null pointer".into()
}

/// TclI: alias of *mut Tcl_Interp
pub type TclI = *mut Tcl_Interp;

/// trait TclInterp
pub trait TclInterp {
  /// delete_command
  fn delete_command(self, cmd: &str) -> c_int;
  /// create_obj_command (returns not null in most cases)
  fn create_obj_command(self, cmd: &str, proc: TclObjCmdProc,
    client_data: *mut c_void, delete_proc: Option<TclCmdDeleteProc>) ->
    TclCommand;
/*
  /// tcl_init_stubs
  fn tcl_init_stubs(self, version: &str, exact: c_int) ->
    Result<(), Box<dyn Error>>;
  /// tk_init_stubs
  fn tk_init_stubs(self, version: &str, exact: c_int) ->
    Result<(), Box<dyn Error>>;
*/
  /// pkg_provide
  fn pkg_provide(self, pkg: &str, version: &str) ->
    Result<(), Box<dyn Error>>;

  /// delete
  fn delete(self);
  /// create
  fn create(ei: &EnvInfo) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
  /// init
  fn init(self, ei: &EnvInfo, tk: bool) ->
    Result<Self, Box<dyn Error>> where Self: Sized;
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

  /// create_obj_command (returns not null in most cases)
  fn create_obj_command(self, cmd: &str, proc: TclObjCmdProc,
    client_data: *mut c_void, delete_proc: Option<TclCmdDeleteProc>) ->
    TclCommand {
unsafe {
    Tcl_CreateObjCommand(self, i8zp!(cmd), proc, client_data, delete_proc)
}
  }

/*
  /// tcl_init_stubs
  fn tcl_init_stubs(self, version: &str, exact: c_int) ->
    Result<(), Box<dyn Error>> {
unsafe {
    if Tcl_InitStubs(self, i8zp!(version), exact).is_null() { // *const c_char
      Err(self.get_result_str()?.into())
    } else {
      Ok(())
    }
}
  }

  /// tk_init_stubs
  fn tk_init_stubs(self, version: &str, exact: c_int) ->
    Result<(), Box<dyn Error>> {
unsafe {
    if Tk_InitStubs(self, i8zp!(version), exact).is_null() { // *const c_char
      Err(self.get_result_str()?.into())
    } else {
      Ok(())
    }
}
  }
*/

  /// pkg_provide
  fn pkg_provide(self, pkg: &str, version: &str) ->
    Result<(), Box<dyn Error>> {
unsafe {
    if Tcl_PkgProvide(self, i8zp!(pkg), i8zp!(version)) != TCL_OK {
      Err(self.get_result_str()?.into())
    } else {
      Ok(())
    }
}
  }

  /// delete
  fn delete(self) {
unsafe {
    Tcl_DeleteInterp(self);
}
  }

  /// create
  fn create(ei: &EnvInfo) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
    // must set tcl_library in init when copy cdylib to executable directory
    if let (&Some((v, p)), argv0) = ei.vpa() {
      let vn = v.split('.').collect::<String>();
      // .collect::<Vec<_>>().join("");
      // .fold(vec![], |mut a, b| {a.push(b); a}).join("");
      let base_bin = format!("/{}/bin", p);
      let ep = std::path::Path::new(argv0).parent().map_or(".".to_string(),
        |ep| format!("{}", ep.display())); // *(argv0: fullpath otherwise "")*
      [("tcl", "t"), ("tk", "t")].into_iter().map(|(a, b)|
        format!("{}{}{}", a, vn, b)).for_each(|f| {
        [".dylib", ".so", ".dll"].into_iter().for_each(|e| {
          let src = format!("{}/{}{}", base_bin, f, e);
          let dst = format!("{}/{}{}", ep, f, e); // *(assume ep != "")*
          // eprintln!("copy: {} -> {}", src, dst);
          let _ = std::fs::copy(src, dst); // suppress failure
        });
      });
    }
unsafe {
    Tcl_FindExecutable(i8zp!(ei.argv0.as_str()));
    let interp = Tcl_CreateInterp();
    if interp.is_null() { Err("can not create Interpreter".into()) }
    else { Ok(interp) }
}
  }

  /// init
  fn init(self, ei: &EnvInfo, tk: bool) ->
    Result<Self, Box<dyn Error>> where Self: Sized {
    // must set tcl_library in init when copy cdylib to executable directory
    let (v, base_lib, set_tcl_library) = if let (&Some((v, p)), _) = ei.vpa() {
      let bl = format!("/{}/lib", p);
      let set_tcl_library = format!("set tcl_library {{{}/tcl{}}}", bl, v);
      (Some(v), Some(bl), Some(set_tcl_library))
    } else {
      (None, None, None)
    };
    if let Some(set_tcl_library) = set_tcl_library {
      self.eval_to_obj_ex(TCL_EVAL_GLOBAL, &set_tcl_library)?;
    }
unsafe {
    if Tcl_Init(self) != TCL_OK { Err(self.get_result_str()?.into()) }
    else {
      if tk { // not use && operator to be safe
        if let Some(v) = v {
          if let Some(bl) = base_lib {
            let set_tk_library = format!("set tk_library {{{}/tk{}}}", bl, v);
            self.eval_to_obj_ex(TCL_EVAL_GLOBAL, &set_tk_library)?;
          }
        }
        if Tk_Init(self) != TCL_OK { Err(self.get_result_str()?.into()) }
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
    if objv.is_null() { Err(null_err()) }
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
    if o.is_null() { Err(null_err()) }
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
