#![doc(html_root_url = "https://docs.rs/wk_tcl/0.0.43")]
//! wk_tcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! # build cdylib
//! - cargo test --package wk_tcl --release -- --nocapture
//! - cargo test --package wk_tcl --release -- --show-output
//! - cargo build --package wk_tcl --release
//! - cargo build --release
//!
//! - dumpbin /exports .\\target\\release\\wk_tcl.dll
//!
//! # load on tclsh / tkcon.tcl / wish
//! - load ./target/release/libwk_tcl.so Wktcl
//! - load ./target/release/wk_tcl.dll Wktcl
//!
//! # test
//! - puts [iadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [iadd 3 5 abc]  ;# => Hello, abc: 8 !
//! - puts [oadd 3 5]  ;# => Hello, default string: 8 !
//! - puts [oadd 3 5 def]  ;# => Hello, def: 8 !
//!
//! # unload
//! - unload ./target/release/libwk_tcl.so
//! - unload ./target/release/wk_tcl.dll
//!

use wktcl::{*, core::*};

use std::{result::Result, error::Error};
use std::os::raw::{c_void, c_int};
use std::ptr::null_mut; // {null_mut, null};

/// hello (see also lib/src/bin/wktcl_test.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn hello(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "(no parameter)";
command_result_error!({
  if objc > 1 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  interp.set_result_str("Hello Rust")?;
//  common_path_log(LOGFILE, "hello", true);
//  return Err("test error".into());
  Ok(TCL_OK)
}, |_e| {
//  common_path_log(LOGFILE, &format!("Err({}): {}", e, objc), false);
  TCL_ERROR
}) // fail silently (the body block shall return no Err())
}

/// iadd
#[unsafe(no_mangle)]
unsafe extern "C" fn iadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "i32 i64 s";
command_result!(interp, 1, objc, objv, wna, {
  if objc > 4 { // || objc < 3 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  let args = TclList::as_slice(objc as usize, objv);
  let a = args.as_i32_or_default(interp, 1, 1)? as i64;
  let b = args.as_i64_or_default(interp, 2, 1)?;
  let s = args.as_str_or_default(3, "default iadd")?;
  interp.set_result_str(&format!("Hello, {}: {} !", s, a + b))?;
  Ok(TCL_OK)
})
}

/// oadd
#[unsafe(no_mangle)]
unsafe extern "C" fn oadd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "i32 i64 s";
command_result!(interp, 1, objc, objv, wna, {
  if objc > 4 { // || objc < 3 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  let args = TclList::as_slice(objc as usize, objv);
  let a = args.as_i32_or_default(interp, 1, 0)? as i64;
  let b = args.as_i64_or_default(interp, 2, 0)?;
  let s = args.as_str_or_default(3, "default oadd")?;
  interp.set_result_str(&format!("Hello, {}: {} !", s, a + b))?;
  Ok(TCL_OK)
})
}

/// addl (see also lib/src/bin/wktcl_test.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn addl(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "i32 {i64 i64 i64} s";
command_result!(interp, 1, objc, objv, wna, {
  if objc > 4 { // || objc < 3 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  let args = TclList::as_slice(objc as usize, objv);
  let a = args.as_i32_or_default(interp, 1, 0)? as i64;
//  let l = args.as_list_or_default_str(interp, 2, "1 [list 2 3] 0")?; // BUG
//  let l = args.as_list_or_default_str(interp, 2, "1 {[list 2 3]} 0")?;
  let l = args.as_list_or_default_eval(interp, 2, "1 [list 2 3] 0")?;
//  let l = args.as_list_or_default_list(interp, 2, l)?; // *be careful dup ref*
  let s = args.as_str_or_default(3, "default addl")?;
  // "{} {:?} {}" output all item as {item} *to surface hidden BUG*
  // "{} {} {}" output list in list as {string}
  interp.set_result_str(&format!("{} {} {}", s, TclLst(l, interp), a))?;
  Ok(TCL_OK)
})
}

/// addd (see also lib/src/bin/wktcl_test.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn addd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "{xx i64 yy {ww i64} zz i32} {i64 i64 i64} {abc s}";
command_result!(interp, 1, objc, objv, wna, {
  if objc != 4 { // objc > 4 || objc < 3 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  let args = TclList::as_slice(objc as usize, objv);
  let mut pi = ParseInfo::new(b"[s{w{w}i}[www]{s}]", interp); // [0] must be s
  let p = WObj::parse_list(args, &mut pi)?;
  let l = p.l()?;
  let d = l[1].d()?;
  let s = format!("{}:{}:{}", d["xx"], d["yy"].d()?["ww"], d["zz"]);
  // "{} {:?} {}" output all item as {item} *to surface hidden BUG*
  // "{} {} {}" output list in list as {string}
  interp.set_result_str(&format!("{}\n{}\n{}", s, l[2], l[3].d()?["abc"]))?;
  Ok(TCL_OK)
})
}

/// init on load
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_Init(interp: *mut Tcl_Interp) ->
  c_int {
  let tcl_ver: &str = env!("CARGO_CUSTOM_TCL_VER"); // at compile
/*
  if let Err(e) = interp.tcl_init_stubs(tcl_ver, 0) {
    eprintln!("tcl init stubs: {}", e);
    return TCL_ERROR;
  }
  if let Err(e) = interp.tk_init_stubs(tcl_ver, 0) {
    eprintln!("tk init stubs: {}", e);
    return TCL_ERROR;
  }
*/
  interp.create_obj_command("hello", hello, null_mut(), None); // null()
  interp.create_obj_command("iadd", iadd, null_mut(), None); // null()
  interp.create_obj_command("oadd", oadd, null_mut(), None); // null()
  interp.create_obj_command("addl", addl, null_mut(), None); // null()
  interp.create_obj_command("addd", addd, null_mut(), None); // null()
  let pkg: &str = env!("CARGO_PKG_NAME"); // at compile
  let ver: &str = env!("CARGO_PKG_VERSION"); // at compile
/* // (see also 'package forget' in safe unload)
  if let Err(e) = interp.pkg_provide(pkg, ver) {
    eprintln!("pkg provide: {}", e);
    return TCL_ERROR;
  }
*/
  let ci = format!(r#"set custom_info "$tcl_library\n$tk_library\n{}:{}:{}""#,
    tcl_ver, pkg, ver);
  if let Err(e) = interp.eval_to_obj_ex(TCL_EVAL_GLOBAL, &ci) {
    eprintln!("set custom_info: {}", e);
    return TCL_ERROR;
  }
//  common_path_log(LOGFILE, "=== Wktcl_Init REACHED ===", true)
  TCL_OK
}

/// unload
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_Unload(interp: *mut Tcl_Interp, flg: c_int) ->
  c_int {
//  common_path_log(LOGFILE, "=== Wktcl_Unload REACHED ===", false)
  unsafe { Wktcl_SafeUnload(interp, flg) }
//  TCL_OK
}

/// safe unload
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Wktcl_SafeUnload(interp: *mut Tcl_Interp, _: c_int) ->
  c_int {
  interp.delete_command("hello");
  interp.delete_command("iadd");
  interp.delete_command("oadd");
  interp.delete_command("addl");
  interp.delete_command("addd");
/* // after unload (pkg_provide)
  let pkg: &str = env!("CARGO_PKG_NAME"); // at compile
  let s = format!("package forget {}", pkg);
  if let Err(e) = interp.eval_to_obj_ex(TCL_EVAL_GLOBAL, &s) {
    eprintln!("package forget: {}", e);
    return TCL_ERROR;
  }
*/
//  common_path_log(LOGFILE, "=== Wktcl_SafeUnload REACHED ===", false)
  TCL_OK
}

/// wk_tcl test
pub fn wk_tcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use wktcl::core::*; // lib
  use crate::*; // main

  /// test wk_tcl
  #[test]
  fn test_wk_tcl() -> Result<(), Box<dyn Error>> {
    assert_eq!(tcl_test()?, ()); // same as lib
    assert_eq!(wk_tcl_test()?, ());
    Ok(())
  }
}
