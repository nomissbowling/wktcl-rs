//! core
//!

use crate::*;

use std::{result::Result, error::Error};

/// wdct_test
pub fn wdct_test() -> Result<(), Box<dyn Error>> {
  let a = "a";
  let b = "b";
  let c = "c";
  let d = "d";
  let wd = WObj::from(vec![
    (a, WObj::from(b)),
    (c, WObj::from(d))]);
  assert_eq!(format!("{:?}", wd),
    "[dict create {a} {b} {c} {d}]");
  assert_eq!(format!("{}", wd),
    "{a b c d}");
  assert_eq!(wd.scheme(), "{ss}");
  let wdn = WObj::from(vec![
    (d, WObj::from(None)),
    (a, WObj::from(vec![
      WObj::from(b),
      WObj::from(c)])),
    (c, WObj::from(d))]);
  assert_eq!(format!("{:?}", wdn),
    "[dict create {d} [dict create] {a} [list {b} {c}] {c} {d}]");
  assert_eq!(format!("{}", wdn),
    "{d {} a {b c} c d}");
  assert_eq!(wdn.scheme(), "{{}[ss]s}");
  let wdnn = WObj::from(vec![
    (d, WObj::from(vec![
      (d, WObj::from(c)),
      (c, WObj::from(None)),
      (b, WObj::from(a))])),
    (a, WObj::from(vec![
      WObj::from(b),
      WObj::from(c)])),
    (c, WObj::from(d))]);
  assert_eq!(format!("{:?}", wdnn),
    "[dict create {d} [dict create {d} {c} {c} [dict create] {b} {a}] {a} [list {b} {c}] {c} {d}]");
  assert_eq!(format!("{}", wdnn),
    "{d {d c c {} b a} a {b c} c d}");
  assert_eq!(wdnn.scheme(), "{{s{}s}[ss]s}");
  Ok(())
}

/// wlst_test
pub fn wlst_test() -> Result<(), Box<dyn Error>> {
  let a = "a";
  let wln = WObj::from(vec![
    WObj::from(a),
    WObj::from(vec![
      WObj::from(a),
      WObj::from(vec![WObj::from(a)]),
      WObj::from(a)]),
    WObj::from(a)]);
  assert_eq!(format!("{:?}", wln),
    "[list {a} [list {a} [list {a}] {a}] {a}]");
  assert_eq!(format!("{}", wln),
    "{a {a {a} a} a}");
  assert_eq!(wln.scheme(), "[s[s[s]s]s]");
  let wlnn = WObj::from(vec![
    WObj::from(a),
    WObj::from(vec![
      WObj::from(a),
      WObj::from(a),
      WObj::from(vec![
        WObj::from(a),
        WObj::from(a),
        WObj::from(a),
        WObj::from(()),
        WObj::from(a),
        WObj::from(a)]),
      WObj::from(a)]),
    WObj::from(a)]);
  assert_eq!(format!("{:?}", wlnn),
    "[list {a} [list {a} {a} [list {a} {a} {a} [list] {a} {a}] {a}] {a}]");
  assert_eq!(format!("{}", wlnn),
    "{a {a a {a a a {} a a} a} a}");
  assert_eq!(wlnn.scheme(), "[s[ss[sss[]ss]s]s]");
  Ok(())
}

/// wstr_test
pub fn wstr_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(format!("{}", WObj::from("abc")), "abc");
  Ok(())
}

/// wobj_test
pub fn wobj_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(wdct_test()?, ());
  assert_eq!(wlst_test()?, ());
  assert_eq!(wstr_test()?, ());
  Ok(())
}

/// tcl_test
pub fn tcl_test() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// lib_test
pub fn lib_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ());
  assert_eq!(wobj_test()?, ());
  Ok(())
}
