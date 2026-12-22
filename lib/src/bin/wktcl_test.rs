//! wktcl_test
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! # build cdylib
//! - cargo test --package wk_tcl --release -- --nocapture
//! - cargo test --package wk_tcl --release -- --show-output
//! - cargo build --package wk_tcl --release
//! - cargo build --release
//!
//! # build
//! - cargo test --package wktcl --bin wktcl_test --release -- --nocapture
//! - cargo test --package wktcl --bin wktcl_test --release -- --show-output
//! - cargo run --package wktcl --bin wktcl_test --release
//! - cargo build --package wktcl --bin wktcl_test --release
//! - cargo build --release
//!

use wktcl::{*, core::*};

use std::{result::Result, error::Error};
use std::os::raw::{c_void, c_int};
use std::ptr::null_mut; // {null_mut, null};

/// main (for build bin)
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// cmdh (see also cdylib/src/lib.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn cmdh(_client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const TclObj) -> c_int {
  let wna = "(no parameter)";
command_result_error!({
  if objc > 1 {
    interp.wrong_num_args(1, objv, wna)?;
    return Ok(TCL_ERROR);
  }
  interp.set_result_str("Custom Command Rust")?;
//  common_path_log(LOGFILE, "custom", true);
//  return Err("test error".into());
  Ok(TCL_OK)
}, |_e| {
//  common_path_log(LOGFILE, &format!("Err({}): {}", e, objc), false);
  TCL_ERROR
}) // fail silently (the body block shall return no Err())
}

/// cmdl (see also cdylib/src/lib.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn cmdl(_client_data: *mut c_void, interp: *mut Tcl_Interp,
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
  let s = args.as_str_or_default(3, "default cmdl")?;
  // "{} {:?} {}" output all item as {item} *to surface hidden BUG*
  // "{} {} {}" output list in list as {string}
  interp.set_result_str(&format!("{} {} {}", s, TclLst(l, interp), a))?;
  Ok(TCL_OK)
})
}

/// cmdd (see also cdylib/src/lib.rs)
#[unsafe(no_mangle)]
unsafe extern "C" fn cmdd(_client_data: *mut c_void, interp: *mut Tcl_Interp,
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

/// wktcl_test
pub fn wktcl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ()); // same as lib

  let ei = EnvInfo::new(true); // true: set vp, false: skip vp
/*
  let pre_interp = TclI::create(&ei);
  assert_eq!(pre_interp.is_err(), false);
  let interp = pre_interp?.init(&ei, true)?; // with Tk
*/
  let interp = TclI::create(&ei)?.init(&ei, true)?; // one step Ok with Tk
  let p = interp.eval_to_str("file nativename [info nameofexecutable]")?;
  assert_eq!(p, ei.argv0); // compare as nativename

  // add command
/* // tcl_init_stubs tk_init_stubs only for cdylib
  interp.tcl_init_stubs(tcl_ver, 0)?;
  interp.tk_init_stubs(tcl_ver, 0)?;
*/
  interp.create_obj_command("cmdh", cmdh, null_mut(), None); // null()
  interp.create_obj_command("cmdl", cmdl, null_mut(), None); // null()
  interp.create_obj_command("cmdd", cmdd, null_mut(), None); // null()
  let pkg: &str = env!("CARGO_PKG_NAME"); // at compile
  let ver: &str = env!("CARGO_PKG_VERSION"); // at compile
/* // pkg_provide only for cdylib (see also 'package forget' in safe unload)
  interp.pkg_provide(pkg, ver)?;
*/
  let ci = format!(r#"set custom_info "$tcl_library\n$tk_library\n{}:{}:{}""#,
    ei.get("tcl_ver"), pkg, ver);
  interp.eval_to_obj_ex(TCL_EVAL_GLOBAL, &ci)?;

  let check_o_debug_dict = "[dict create {Hello,} {Tcl} {on} [dict create {Rust} [dict create {tcl} {interpreter}] {world} {!!!}]]";
  let check_o_debug_list = "[list {Hello,} {Tcl} {on} [list {Rust} [list {tcl} {interpreter}] {world} {!!!}]]";
  let check_o_disp = "{Hello, Tcl on {Rust {tcl interpreter} world !!!}}";
  let check_o_str = "Hello, Tcl on {Rust {tcl interpreter} world !!!}";
  let set_o = "set o {Hello, Tcl on {Rust {tcl interpreter} world !!!}}";
/*
  let o = interp.eval_to_obj(set_o);
  assert_eq!(o.is_err(), false);
  let o = o?;
*/
  let o = interp.eval_to_obj(set_o)?; // one step Ok
  assert_eq!(o.as_str()?, check_o_str);
  let od = TclDct(&o, interp);
  assert_eq!(format!("{:?}", od), check_o_debug_dict);
  assert_eq!(format!("{}", od), check_o_disp);
  let wd: WObj = od.into(); // keep values safe
  assert_eq!(format!("{:?}", wd), check_o_debug_dict);
  assert_eq!(format!("{}", wd), check_o_disp);
  let ol = TclLst(o.to_list(interp)?, interp);
  assert_eq!(format!("{:?}", ol), check_o_debug_list);
  assert_eq!(format!("{}", ol), check_o_disp);
  let wo: WObj = ol.into(); // keep values safe
  assert_eq!(format!("{:?}", wo), check_o_debug_list);
  assert_eq!(format!("{}", wo), check_o_disp);
  assert_eq!(wo, wd);
  assert_eq!(wd.scheme(), "{s{{s}s}}");
  assert_eq!(wo.scheme(), "[sss[s[ss]ss]]");

  let check_r_debug_dict = "[dict create {Hello,} {Tcl}]";
  let check_r_debug_list = "[list {Hello,} {Tcl}]";
  let check_r_disp = "{Hello, Tcl}";
  let check_r_str = "Hello, Tcl";
  let set_r = "list Hello, Tcl";
//  let set_r = "set l [list {Hello,} Tcl]"; // is Ok too
/*
  let r = interp.eval_to_obj(set_r);
  assert_eq!(r.is_err(), false);
  let r = r?;
*/
  let r = interp.eval_to_obj(set_r)?; // one step Ok
  assert_eq!(r.to_string_dict_care_nested(interp, false), check_r_debug_dict);
  assert_eq!(r.to_string_dict(interp), check_r_disp);
  assert_eq!(r.as_str()?, check_r_str);
  let l = r.to_list(interp)?;
  let wl: WObj = TclLst(l, interp).into(); // keep values safe
  assert_eq!(l.as_str(0)?, "Hello,");
  assert_eq!(l.as_str(1)?, "Tcl");
  assert_eq!(l.to_string_list(interp), check_r_disp);

  let set_lst = "set lst [list Hello, Tcl]";
//  let set_lst = "list {Hello,} Tcl"; // is Ok too
/*
  let lst = interp.eval_to_list(set_lst);
  assert_eq!(lst.is_err(), false);
  let lst = lst?;
*/
  let lst = interp.eval_to_list(set_lst)?; // one step Ok
  let wlst: WObj = TclLst(lst, interp).into(); // keep values safe
  assert_eq!(lst.as_str(0)?, "Hello,");
  assert_eq!(lst.as_str(1)?, "Tcl");
  assert_eq!(lst.to_string_list(interp), check_r_disp);

  let set_s = "set s {Hello, Tcl}";
/*
  let s = interp.eval_to_str(set_s);
  assert_eq!(s.is_err(), false);
  let s = s?;
*/
  let s = interp.eval_to_str(set_s)?; // one step Ok
  assert_eq!(s, check_r_str);

  // repeat get last result object
  assert_eq!(interp.get_result_obj()?.as_str()?, check_r_str);
  assert_eq!(TclStr(&interp.get_result_obj()?).to_string(), check_r_str);
  let rl = interp.get_result_list()?;
  let wrl: WObj = TclLst(rl, interp).into(); // keep values safe
  assert_eq!(rl.as_str(0)?, "Hello,");
  assert_eq!(rl.as_str(1)?, "Tcl");
  assert_eq!(rl.to_string_list(interp), check_r_disp);
  let tl = TclLst(rl, interp).to_string();
// reference to l or lst ware broken by eval(set_s) use just in time to success
//  assert_eq!(tl, TclLst(l, interp).to_string()); // l: above s (broken)
//  assert_eq!(tl, TclLst(lst, interp).to_string()); // lst: above s (broken)
  assert_eq!(format!("{:?}", wl), check_r_debug_list);
  assert_eq!(format!("{:?}", wlst), check_r_debug_list);
  assert_eq!(format!("{:?}", wrl), check_r_debug_list);
  assert_eq!(format!("{}", wl), check_r_disp);
  assert_eq!(format!("{}", wlst), check_r_disp);
  assert_eq!(format!("{}", wrl), check_r_disp);
  assert_eq!(wrl, wl);
  assert_eq!(wrl, wlst);
  assert_eq!(wrl.scheme(), "[ss]");
  let sl = TclList::from(interp, TclObj::from_str(check_r_str)?)?;
  assert_eq!(tl, TclLst(sl, interp).to_string());
  assert_eq!(interp.get_result_str()?, check_r_str);
  assert_eq!(TclObj::from_result(interp)?.as_str()?, check_r_str);

  // nest
  let nl = interp.eval_to_list("list x {y z {1 {3 4} 2}} w")?;
  let wnl: WObj = TclLst(nl, interp).into(); // keep values safe
  assert_eq!(wnl.scheme(), "[s[ss[s[ss]s]]s]");
  let dwnl = format!("{:?}", wnl);
  assert_eq!(dwnl, format!("{:?}", TclLst(nl, interp)));
  assert_eq!(dwnl, nl.to_string_list_care_nested(interp, false));
  assert_eq!(wnl.to_string(), format!("{}", TclLst(nl, interp)));
  assert_eq!(wnl.to_string(), nl.to_string_list(interp));

  let s_i32 = interp.eval_to_obj("expr {65536 * 65536 - 1}")?;
  assert_eq!(s_i32.as_i32(interp)?, (65536u64 * 65536u64 - 1) as i32);
  let s_i64 = interp.eval_to_obj("expr {65536 * 65536}")?;
  assert_eq!(s_i64.as_i64(interp)?, 65536i64 * 65536i64);

/*
  let s_u32 = interp.eval_to_obj("expr {65536 * 65536 - 1}")?;
  assert_eq!(s_u32.as_u32(interp)?, (65536u64 * 65536u64 - 1) as u32);
  let s_u64 = interp.eval_to_obj("expr {65536 * 65536}")?; // God knows
  assert_eq!(s_u64.as_u64(interp)?, 65536u64 * 65536u64); // God knows
*/

  let s_i32_d = interp.eval_to_obj("expr {{}}")?; // empty
  assert_eq!(s_i32_d.as_i32_or_default(interp, -99)?, -99);
  let s_i64_d = interp.eval_to_obj("expr {{}}")?; // empty
  assert_eq!(s_i64_d.as_i64_or_default(interp, -999)?, -999);

  let s_i32_nd: TclObj = null_mut(); // force null
  assert!(s_i32_nd.as_i32_or_default(interp, 0).is_err()); // null pointer
  let s_i64_nd: TclObj = null_mut(); // force null
  assert!(s_i64_nd.as_i64_or_default(interp, 0).is_err()); // null pointer

  let s_i32_e = interp.eval_to_obj("expr {{}}")?; // empty
  assert!(s_i32_e.as_i32(interp).is_err()); // expect i32
  let s_i64_e = interp.eval_to_obj("expr {{}}")?; // empty
  assert!(s_i64_e.as_i64(interp).is_err()); // expect i64

  let s_i32_n: TclObj = null_mut(); // force null
  assert_eq!(s_i32_n.as_i32(interp).is_err(), true); // expect i32
  let s_i64_n: TclObj = null_mut(); // force null
  assert_eq!(s_i64_n.as_i64(interp).is_err(), true); // expect i64

  // eval puts always returns {} (display string to stdout)
  assert_eq!(interp.eval_to_obj("puts {abc}")?.as_str()?, "");
  assert_eq!(interp.eval_to_list("puts {def}")?.to_string_list(interp), "{}");
  assert_eq!(interp.eval_to_str("puts {ghi}")?, "");

  // with Tk: must call interp.init(true)? before
  let s_tk = r#"
wm title . "Hello, Rust"
wm geometry . 800x600+200+150

proc m_time {p} {
  return [file mtime $p]
}

proc ts {t} {
  return [clock format $t -format {%Y-%m-%d %H:%M:%S}]
}

proc btn_clicked {} {
  puts {clicked}
  global message
  set message [cmdh]
  set cl [cmdl 9 [list 8 [list 1 [list 4 [list] 5] 3] 6] hello]
  set cd [cmdd [dict create xx 3 yy {ww 4} zz 5] {7 8 9} [dict create abc def]]
  .btime configure -text ${cl}\n${cd}
  return {done.}
}

set message {click first button to set message}

set ef [info nameofexecutable]
set ep [file dirname $ef]
set cwd [file normalize [file join $ep {..} {..} {..}]]
# lappend ::auto_path [file normalize $dirs]
set tx "${cwd}\n${ef}\n[ts [m_time $ep]]"
button .btime -text $tx -command { puts [btn_clicked] }
pack .btime -fill both -expand 1 -padx 20 -pady 20

button .bclose -text "${custom_info}\nClose" -command { [destroy .] }
pack .bclose -fill both -expand 1 -padx 20 -pady 20

button .bexit -text {Exit: ***not return to Tcl***} -command { exit }
pack .bexit -fill both -expand 1 -padx 20 -pady 20
"#; // dummy "#"
  assert_eq!(interp.eval_to_str(s_tk)?, "");
  assert_eq!(interp.tk_mainloop(), ());

  // come back here successfully when toplevel window closed right way
  // ***will not arrive here when done command exit on Tk***
  eprintln!("{}", "Tk: done.");

  // result of Tk
  assert_eq!(interp.get_result_obj()?.as_str()?, "");
  assert_eq!(interp.eval_to_str("file nativename $ef")?, ei.argv0);
  assert_eq!(interp.eval_to_str("puts $cwd")?, "");
  assert_eq!(interp.eval_to_str("puts $message")?, "");

  // del command
  interp.delete_command("cmdh");
  interp.delete_command("cmdl");
  interp.delete_command("cmdd");
/* // after unload (pkg_provide) only for cdylib
  let pkg: &str = env!("CARGO_PKG_NAME"); // at compile
  let s = format!("package forget {}", pkg);
  interp.eval_to_obj_ex(TCL_EVAL_GLOBAL, &s)?;
*/
  assert_eq!(interp.delete(), ());
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use wktcl::core::*; // lib
  use crate::*; // main

  /// test wktcl
  #[test]
  fn test_wktcl() -> Result<(), Box<dyn Error>> {
    assert_eq!(tcl_test()?, ()); // same as lib
    assert_eq!(wktcl_test()?, ());
    Ok(())
  }
}
