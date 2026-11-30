//! logs
//!

use crate::tcl;

use std::os::raw::c_int;
use std::io::Write;
use std::fs::OpenOptions;

/// LOGFILE
pub const LOGFILE: &str = "/tmp/tcl_module_debug.log";

/// create empty file
pub fn create_empty(p: &str) {
  let _ = OpenOptions::new().create(true).write(true).truncate(true).open(p);
  // let mut f = OpenOptions::new()....open(p).expect("empty");
  // f.write_all(b"").expect("null");
  // drop(f);
}

/// create file append mode
pub fn create_append(p: &str) -> std::fs::File {
  OpenOptions::new().create(true).append(true).open(p).expect("append")
}

/// output to log
pub fn out_log(p: &str, s: &str) {
  let mut f = create_append(p);
  let _ = writeln!(f, "{}", s);
}

/// common func for write code path to log (true: create empty, false: append)
pub fn common_path_log(p: &str, s: &str, flg: bool) -> c_int {
  eprintln!("{}", s);
  if flg { create_empty(p); }
  out_log(p, s);
  tcl::TCL_OK
}
