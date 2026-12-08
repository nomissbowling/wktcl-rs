//! core
//!

use crate::*;

use std::{result::Result, error::Error};

/// wdct_test
pub fn wdct_test() -> Result<(), Box<dyn Error>> {
  let a = "a".to_string();
  let b = "b".to_string();
  let c = "c".to_string();
  let d = "d".to_string();
  let wd = WObj::WDct([
    (a.clone(), WObj::WStr(b.clone())),
    (c.clone(), WObj::WStr(d.clone()))].try_into()?);
  assert_eq!(format!("{:?}", wd),
    "[dict create {a} {b} {c} {d}]");
  assert_eq!(format!("{}", wd),
    "{a b c d}");
  let wdn = WObj::WDct([
    (d.clone(), WObj::WDct([].try_into()?)),
    (a.clone(), WObj::WLst(vec![
      WObj::WStr(b.clone()),
      WObj::WStr(c.clone())])),
    (c.clone(), WObj::WStr(d.clone()))].try_into()?);
  assert_eq!(format!("{:?}", wdn),
    "[dict create {d} [dict create] {a} [list {b} {c}] {c} {d}]");
  assert_eq!(format!("{}", wdn),
    "{d {} a {b c} c d}");
  let wdnn = WObj::WDct([
    (d.clone(), WObj::WDct([
      (d.clone(), WObj::WStr(c.clone())),
      (c.clone(), WObj::WDct([].try_into()?)),
      (b.clone(), WObj::WStr(a.clone()))].try_into()?)),
    (a.clone(), WObj::WLst(vec![
      WObj::WStr(b.clone()),
      WObj::WStr(c.clone())])),
    (c.clone(), WObj::WStr(d.clone()))].try_into()?);
  assert_eq!(format!("{:?}", wdnn),
    "[dict create {d} [dict create {d} {c} {c} [dict create] {b} {a}] {a} [list {b} {c}] {c} {d}]");
  assert_eq!(format!("{}", wdnn),
    "{d {d c c {} b a} a {b c} c d}");
  Ok(())
}

/// wlst_test
pub fn wlst_test() -> Result<(), Box<dyn Error>> {
  let a = "a".to_string();
  let wln = WObj::WLst(vec![
    WObj::WStr(a.clone()),
    WObj::WLst(vec![
      WObj::WStr(a.clone()),
      WObj::WLst(vec![WObj::WStr(a.clone())]),
      WObj::WStr(a.clone())]),
    WObj::WStr(a.clone())]);
  assert_eq!(format!("{:?}", wln),
    "[list {a} [list {a} [list {a}] {a}] {a}]");
  assert_eq!(format!("{}", wln),
    "{a {a {a} a} a}");
  let wlnn = WObj::WLst(vec![
    WObj::WStr(a.clone()),
    WObj::WLst(vec![
      WObj::WStr(a.clone()),
      WObj::WStr(a.clone()),
      WObj::WLst(vec![
        WObj::WStr(a.clone()),
        WObj::WStr(a.clone()),
        WObj::WStr(a.clone()),
        WObj::WLst(vec![]),
        WObj::WStr(a.clone()),
        WObj::WStr(a.clone())]),
      WObj::WStr(a.clone())]),
    WObj::WStr(a.clone())]);
  assert_eq!(format!("{:?}", wlnn),
    "[list {a} [list {a} {a} [list {a} {a} {a} [list] {a} {a}] {a}] {a}]");
  assert_eq!(format!("{}", wlnn),
    "{a {a a {a a a {} a a} a} a}");
  Ok(())
}

/// wstr_test
pub fn wstr_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(format!("{}", WObj::WStr("abc".to_string())), "abc");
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
