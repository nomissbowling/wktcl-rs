//! core
//!

use crate::*;

use std::{result::Result, error::Error};

/// EnvInfo
pub struct EnvInfo<'a> {
  /// (tcl_ver, lib_base) at compile time
  pub vp: Option<(&'a str, &'a str)>,
  /// argv0
  pub argv0: String
}

/// impl EnvInfo
impl<'a> EnvInfo<'a> {
  /// new
  pub fn new(vp: bool) -> Self {
//    let argv0 = ""; // always auto set argv[0] (depends on the environment)
    let argv0 = std::env::args().next().map_or("".to_string(), |a| a); // force
    EnvInfo{vp: if !vp { None } else { // at compile time
        Some((env!("CARGO_CUSTOM_TCL_VER"), env!("CARGO_CUSTOM_LIB_BASE")))
      }, argv0}
  }

  /// vpa
  pub fn vpa(&'a self) -> (&'a Option<(&'a str, &'a str)>, &'a str) {
    (&self.vp, self.argv0.as_str())
  }

  /// get
  pub fn get(&self, k: &str) -> String {
    self.vp.map_or("undefined".into(), |(tcl_ver, lib_base)| match k {
      "tcl_ver" => tcl_ver.into(),
      "lib_base" => lib_base.into(),
      _ => format!("EnvInfo has no key: {{{}}}", k)
      })
  }
}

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
  let ei = EnvInfo::new(true); // true: set vp, false: skip vp
  let interp = TclI::create(&ei)?.init(&ei, true)?; // with Tk
  let p = interp.eval_to_str("file nativename [info nameofexecutable]")?;
  assert_eq!(p, ei.argv0); // compare as nativename

  let d = TclDict::new()?;
  assert_eq!(format!("{}", TclDct(&d, interp)), "{}");
  let l = TclList::new()?;
  assert_eq!(format!("{}", TclLst(l.to_list(interp)?, interp)), "{}");
  let f = TclObj::from_f64(std::f64::consts::PI)?;
  assert_eq!(f.as_f64(interp)?, std::f64::consts::PI);
  let w = TclObj::from_i64(i64::MAX)?;
  assert_eq!(w.as_i64(interp)?, i64::MAX);
  let i = TclObj::from_i32(i32::MAX)?;
  assert_eq!(i.as_i32(interp)?, i32::MAX);
  let b = TclObj::from_bool(true)?;
  assert_eq!(b.as_bool(interp)?, true);
  let t = TclObj::from_str("on")?; // (0|1) (false|true) (no|yes) (off|on)
  assert_eq!(t.as_bool(interp)?, true);
  let u = TclObj::from_bytes(b"\x03\x00\xff")?;
  assert_eq!(u.as_bytes()?, vec![3, 0, 255]);
  let v = TclObj::from_bytes(&vec![3u8, 0u8, 255u8])?;
  assert_eq!(v.as_bytes()?, vec![3, 0, 255]);
  let c = to_tcl_bin_string(b"\x03\x00\xff"); // use c(Rust) later
  assert_eq!(interp.eval_to_obj(&c)?.as_bytes()?, vec![3, 0, 255]);
  let o = interp.eval_to_obj(&format!("set b [{}]", c))?; // use $b(Tcl) later
  assert_eq!(o.as_bytes()?, vec![3, 0, 255]);
  let a = interp.eval_to_obj("binary scan $b {cu3} a; set a $a")?;
  assert_eq!(a.as_str()?, "3 0 255");
  let r = "a {b {c d} e f} g";
  let s = TclObj::from_str(r)?;
  assert_eq!(s.as_str()?, r);

  let scheme_w = b"w";
  let parse_w = WObj::parse(w, &mut ParseInfo::new(scheme_w, interp))?;
  assert_eq!(parse_w.scheme().as_bytes(), scheme_w);
  assert_eq!(parse_w, WObj::Wi64(i64::MAX));
  assert_eq!(parse_w.w()?, &i64::MAX);

  let scheme_i = b"i";
  let parse_i = WObj::parse(i, &mut ParseInfo::new(scheme_i, interp))?;
  assert_eq!(parse_i.scheme().as_bytes(), scheme_i);
  assert_eq!(parse_i, WObj::Wi32(i32::MAX));
  assert_eq!(parse_i.i()?, &i32::MAX);

  let scheme_s = b"s";
  let parse_s = WObj::parse(s, &mut ParseInfo::new(scheme_s, interp))?;
  assert_eq!(parse_s.scheme().as_bytes(), scheme_s);
  assert_eq!(parse_s, r.into());
  assert_eq!(parse_s.s()?, r);

  let scheme_el = b"[]";
  let parse_el = WObj::parse(l, &mut ParseInfo::new(scheme_el, interp))?;
  assert_eq!(parse_el.scheme().as_bytes(), scheme_el);
  assert_eq!(parse_el, WObj::from(()));
  assert_eq!(parse_el.l()?, &vec![]);

  let scheme_ed = b"{}";
  let parse_ed = WObj::parse(d, &mut ParseInfo::new(scheme_ed, interp))?;
  assert_eq!(parse_ed.scheme().as_bytes(), scheme_ed);
  assert_eq!(parse_ed, WObj::from(Some(())));
  assert_eq!(parse_ed.d()?, &WOMap::new_boxed());

  let scheme_l = b"[s[s[ss]ss]s]";
  let parse_l = WObj::parse(s, &mut ParseInfo::new(scheme_l, interp))?;
  assert_eq!(parse_l.scheme().as_bytes(), scheme_l);
  assert_eq!(parse_l, format!("{{{}}}", r).into());
  assert_eq!(parse_l.l()?[1].l()?[1].l()?[1].s()?, "d");

  let scheme_d = b"[s{{s}s}s]";
  let parse_d = WObj::parse(s, &mut ParseInfo::new(scheme_d, interp))?;
  assert_eq!(parse_d.scheme().as_bytes(), scheme_d);
  assert_eq!(parse_d, format!("{{{}}}", r).into());
  assert_eq!(parse_d.l()?[1].d()?["b"].d()?["c"].s()?, "d");

  let lst = l.to_list(interp)?;
  let scheme_e = b"[]";
  let parse_e = WObj::parse_list(lst, &mut ParseInfo::new(scheme_e, interp))?;
  assert_eq!(parse_e.scheme().as_bytes(), scheme_e);
  assert_eq!(parse_e, WObj::from(()));
  assert_eq!(parse_e.l()?, &vec![]);

  let pl = s.to_list(interp)?;
  let scheme_pl = b"[s[s[ss]ss]s]";
  let parse_pl = WObj::parse_list(pl, &mut ParseInfo::new(scheme_pl, interp))?;
  assert_eq!(parse_pl.scheme().as_bytes(), scheme_pl);
  assert_eq!(parse_pl, format!("{{{}}}", r).into());
  assert_eq!(parse_pl.l()?[1].l()?[3].s()?, "f");

  let pd = s.to_list(interp)?;
  let scheme_pd = b"[s{{s}s}s]";
  let parse_pd = WObj::parse_list(pd, &mut ParseInfo::new(scheme_pd, interp))?;
  assert_eq!(parse_pd.scheme().as_bytes(), scheme_pd);
  assert_eq!(parse_pd, format!("{{{}}}", r).into());
  assert_eq!(parse_pd.l()?[1].d()?["e"].s()?, "f");

  let mut mpd = WObj::parse_list(pd, &mut ParseInfo::new(scheme_pd, interp))?;
  *mpd.l_mut()?[2].s_mut()? = "h".to_string();
  *mpd.l_mut()?[1].d_mut()?["b"].d_mut()?["c"].s_mut()? = "D".to_string();
  *mpd.l_mut()?[1].d_mut()?["e"].s_mut()? = "G".to_string();
  assert_eq!(mpd.l()?[1].d()?["e"].s()?, "G");
  assert_eq!(mpd, "{a {b {c D} e G} h}".into());

  // defined c(Rust) and $b(Tcl) above (let c = ...; let o = ...;)
  let q = interp.eval_to_obj("dict create f 0.1e-02 w -1 i -2 b 1 u $b")?;
  let scheme_q = b"{fwibu}";
  let mut mq = WObj::parse(q, &mut ParseInfo::new(scheme_q, interp))?;
  assert_eq!(mq.scheme().as_bytes(), scheme_q);
  assert_eq!(mq, format!("{{f 0.001 w -1 i -2 b true u [{}]}}", c).into());
  mq.d_mut()?["u"].u_mut()?[2] = 1;
  assert_eq!(mq.d()?["u"].u()?[2], 1);
  *mq.d_mut()?["b"].b_mut()? = false;
  assert_eq!(*mq.d()?["b"].b()?, false);
  *mq.d_mut()?["f"].f_mut()? *= 1e-1;
  assert_eq!(*mq.d()?["f"].f()?, 1e-4);
  let m = to_tcl_bin_string(b"\x03\x00\x01");
  assert_eq!(mq, format!("{{f 0.0001 w -1 i -2 b false u [{}]}}", m).into());

  assert_eq!(*ref_count_mut(d), 0);
  let v = TclObj::from_str("z")?;
  assert_eq!(*ref_count_mut(v), 0);
  d.put(interp, "x", v)?;
  assert_eq!(*ref_count_mut(v), 1);
  assert_eq!(*ref_count_mut(d), 0);
  assert_eq!(format!("{}", TclDct(&d, interp)), "{x z}");

  assert_eq!(interp.delete(), ());
  Ok(())
}

/// lib_test
pub fn lib_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(tcl_test()?, ());
  assert_eq!(wobj_test()?, ());
  Ok(())
}
