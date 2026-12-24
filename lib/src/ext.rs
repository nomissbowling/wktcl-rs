//! ext
//!

pub mod interp;
pub use interp::*;
pub mod obj;
pub use obj::*;
pub mod lst;
pub use lst::*;
pub mod dct;
pub use dct::*;

use std::{result::Result, error::Error};

use indexmap::IndexMap;

/// apply_type macro
#[macro_export]
macro_rules! apply_type {
  ($self: ident, $e: ident :: $t: ident) => {
    match $self {
    $e::$t(o) => Ok(o),
    _ => Err($self.err(stringify!($t)))
    }
  };
}
// pub apply_type;

/// to_tcl_bin_string
pub fn to_tcl_bin_string(u: &[u8]) -> String {
  format!("binary format {{cu{}}} {{{}}}", u.len(),
    u.iter().map(|b| format!("0x{:02x}", b)).collect::<Vec<_>>().join(" "))
}

/// trait Constructor
pub trait Constructor {
  /// new
  fn new() -> Self;
  /// new_boxed
  fn new_boxed() -> Box<Self> where Self: Sized {
    Box::new(Self::new())
  }
}

/// type WOMap
pub type WOMap = IndexMap<String, WObj>;

/// impl Constructor for WOMap
impl Constructor for WOMap {
  /// new
  fn new() -> Self {
    IndexMap::<String, WObj>::new()
  }
}

/// ParseInfo
pub struct ParseInfo<'a> {
  /// scheme
  pub scheme: &'a [u8],
  /// pos
  pub pos: usize,
  /// interp
  pub interp: TclI
}

/// impl ParseInfo
impl<'a> ParseInfo<'a> {
  /// new
  pub fn new(scheme: &'a [u8], interp: TclI) -> Self {
    ParseInfo{scheme, pos: 0, interp}
  }

  /// pop
  pub fn pop(&mut self) -> Option<u8> {
    if self.pos >= self.scheme.len() { None }
    else { let p = self.pos; self.pos += 1; Some(self.scheme[p]) }
  }
}

/// WObj
pub enum WObj {
  /// Dict scheme: {..}
  WDct(Box<WOMap>),
  /// List scheme: [..]
  WLst(Vec<WObj>),
  /// f64 scheme: f
  Wf64(f64),
  /// i64 scheme: w
  Wi64(i64),
  /// i32 scheme: i
  Wi32(i32),
  /// boolean scheme: b
  Wbool(bool),
  /// ByteArray scheme: u
  WVu8(Vec<u8>),
  /// String scheme: s
  WStr(String)
}

/// impl Debug for WObj
impl std::fmt::Debug for WObj {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "{}", match self {
      WObj::WDct(dct) => {
        let s = dct.iter().map(|(k, w)|
          format!("{{{}}} {:?}", k, w)).collect::<Vec<_>>().join(" ");
        format!("[dict create{}{}]", if s.len() > 0 {" "} else {""}, s)},
      WObj::WLst(lst) => {
        let s = lst.iter().map(|w|
          format!("{:?}", w)).collect::<Vec<_>>().join(" ");
        format!("[list{}{}]", if s.len() > 0 {" "} else {""}, s)},
      WObj::Wf64(f) => format!("{{{}}}", f),
      WObj::Wi64(w) => format!("{{{}}}", w),
      WObj::Wi32(i) => format!("{{{}}}", i),
      WObj::Wbool(b) => format!("{{{}}}", b),
      WObj::WVu8(u) => format!("[{}]", to_tcl_bin_string(u)),
      WObj::WStr(s) => format!("{{{}}}", s)})
  }
}

/// impl Display for WObj
impl std::fmt::Display for WObj {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "{}", match self {
      WObj::WDct(dct) => format!("{{{}}}", dct.iter().map(|(k, w)|
        format!("{} {}", k, w)).collect::<Vec<_>>().join(" ")),
      WObj::WLst(lst) => format!("{{{}}}", lst.iter().map(|w|
        w.to_string()).collect::<Vec<_>>().join(" ")),
      WObj::Wf64(f) => format!("{}", f),
      WObj::Wi64(w) => format!("{}", w),
      WObj::Wi32(i) => format!("{}", i),
      WObj::Wbool(b) => format!("{}", b),
      WObj::WVu8(u) => format!("[{}]", to_tcl_bin_string(u)),
      WObj::WStr(s) => format!("{}", s)})
  }
}

/// impl From<WObj> for String
impl From<WObj> for String {
  fn from(w: WObj) -> Self {
    w.to_string()
  }
}

/// impl PartialEq for WObj
impl PartialEq for WObj {
  fn eq(&self, other: &Self) -> bool {
    self.to_string() == other.to_string()
  }
}

/// impl WObj
impl WObj {
  /// fetch: must not call 'fetch' directly
  /// (called from 'fetch_list' or 'parse')
  pub fn fetch(o: TclObj, pi: &mut ParseInfo) -> Result<Self, Box<dyn Error>> {
    match pi.pop() {
    None => Err(Self::parse_none_err()),
    Some(b'{') => {
      o.is_dict(pi.interp).map_or_else(
      |e| Err(format!("expect dict: {}", e).into()), // not suppress failure
      |(isd, sz)| {
        if isd {
          o.to_list(pi.interp).map_or_else(
          |e| Err(format!("to_dict: {}", e).into()), // not suppress failure
          |lst| { // lst as dct
            let mut v = Vec::<(String, WObj)>::new();
            for i in 0..sz {
              let (k, s) = match lst.as_str(i * 2) { // not suppress failure
                Err(e) => { return Err(format!("{}: k{{{}}}", e, i).into()); },
                Ok(k) => (k.to_string(), lst[i * 2 + 1])};
              match Self::fetch(s, pi) { // not suppress failure
              Err(e) => { return Err(format!("{}: {{{}}}", e, i).into()); },
              Ok(p) => v.push((k, p))
              }
            }
            if Some(b'}') == pi.pop() { Ok(v.into()) }
            else { Err("invalid length (or not found b'}')".into()) }
          })
        } else {
          Err("expect dict".into())
        }
      })
    },
    Some(b'[') => {
      o.is_list(pi.interp).map_or_else(
      |e| Err(format!("expect list: {}", e).into()), // not suppress failure
      |(isl, _sz)| {
        if isl {
          o.to_list(pi.interp).map_or_else(
          |e| Err(format!("to_list: {}", e).into()), // not suppress failure
          |lst| {
            let v = Self::fetch_list(lst, pi)?; // avoid side effects (care pi)
            if Some(b']') == pi.pop() { Ok(v) }
            else { Err("invalid length (or not found b']')".into()) }
          })
        } else {
          Err("expect list".into())
        }
      })
    },
    Some(b'f') => Ok(Self::Wf64(o.as_f64(pi.interp)?)),
    Some(b'w') => Ok(Self::Wi64(o.as_i64(pi.interp)?)),
    Some(b'i') => Ok(Self::Wi32(o.as_i32(pi.interp)?)),
    Some(b'b') => Ok(Self::Wbool(o.as_bool(pi.interp)?)),
    Some(b'u') => Ok(Self::from(o.as_bytes()?)),
    Some(b's') => Ok(Self::from(o)),
    Some(b) if b == b']' || b == b'}' =>
      Err(format!("unexpected b'{}'", b as char).into()),
    Some(b) => Err(format!("unknown kind of b'{}'", b as char).into())
    }
  }

  /// fetch_list: must not call 'fetch_list' directly
  /// (called from 'fetch' or 'parse_lst')
  pub fn fetch_list(lst: &TclList, pi: &mut ParseInfo) ->
    Result<Self, Box<dyn Error>> {
    let mut v = Vec::<WObj>::new();
    let sz = lst.len();
    for i in 0..sz {
      match Self::fetch(lst[i], pi) { // not suppress failure
      Err(e) => { return Err(format!("{}: [{}]", e, i).into()); },
      Ok(p) => v.push(p)
      }
    }
    Ok(v.into())
  }

  /// parse_none_err
  pub fn parse_none_err() -> Box<dyn Error> {
    "unexpected end of scheme".into()
  }

  /// parse_check_len
  pub fn parse_check_len(r: Self, pi: &mut ParseInfo) ->
    Result<Self, Box<dyn Error>> {
    if pi.pos == pi.scheme.len() { Ok(r) }
    else { Err(format!("too much/few scheme: pos {} in '{}'",
      pi.pos, String::from_utf8(pi.scheme.to_vec())?).into()) }
  }

  /// parse_list
  pub fn parse_list(lst: &TclList, pi: &mut ParseInfo) ->
    Result<Self, Box<dyn Error>> {
    match pi.pop() {
    None => Err(Self::parse_none_err()),
    Some(b'[') => {
      let r = Self::fetch_list(lst, pi)?; // avoid side effects (care pi)
      match pi.pop() {
      None => Err(Self::parse_none_err()),
      Some(b']') => Self::parse_check_len(r, pi),
      Some(b) => Err(format!("must end with b']' not b'{}'", b as char).into())
      }
    },
    Some(b) => Err(format!("must start with b'[' not b'{}'", b as char).into())
    }
  }

  /// parse
  ///
  /// - d: tcl(Dict) WObj::WDct(Box&lt;WOMap&gt;)
  /// - l: tcl(List) WObj::WLst(Vec&lt;WObj&gt;)
  /// - f: tcl(Double) WObj::Wf64(f64) (c_double)
  /// - w: tcl(WideInt) WObj::Wi64(i64) (c_longlong)
  /// - i: tcl(Int) WObj::Wi32(i32) (c_int)
  /// - b: tcl(Boolean) WObj::Wbool(bool) (0|1) (false|true) (no|yes) (off|on)
  /// - (not yet) n: tcl(Bignum) WObj::WNum(mpz_s) (mp_int *) (crate mpir etc)
  /// - u: tcl(ByteArray) WObj::WVu8(Vec&lt;u8&gt;) (c_uchar *, usize)
  /// - s: tcl(String) WObj::WStr(String)
  pub fn parse(o: TclObj, pi: &mut ParseInfo) -> Result<Self, Box<dyn Error>> {
    let r = Self::fetch(o, pi)?; // to fix: avoid side effects (care pi)
    Self::parse_check_len(r, pi)
  }

  /// scheme
  pub fn scheme(&self) -> String {
    match self {
    WObj::WDct(dct) => {
      let s = dct.iter().map(|(_k, w)| w.scheme()).collect::<String>();
      format!("{{{}}}", s)},
    WObj::WLst(lst) => {
      let s = lst.iter().map(|w| w.scheme()).collect::<String>();
      format!("[{}]", s)},
    WObj::Wf64(_f) => "f".into(),
    WObj::Wi64(_w) => "w".into(),
    WObj::Wi32(_i) => "i".into(),
    WObj::Wbool(_b) => "b".into(),
    WObj::WVu8(_u) => "u".into(),
    WObj::WStr(_s) => "s".into()
    }
  }

  /// d
  pub fn d<'a>(&'a self) -> Result<&'a Box<WOMap>, Box<dyn Error>> {
    apply_type!(self, WObj::WDct)
  }

  /// l
  pub fn l<'a>(&'a self) -> Result<&'a Vec<WObj>, Box<dyn Error>> {
    apply_type!(self, WObj::WLst)
  }

  /// f
  pub fn f<'a>(&'a self) -> Result<&'a f64, Box<dyn Error>> {
    apply_type!(self, WObj::Wf64)
  }

  /// w
  pub fn w<'a>(&'a self) -> Result<&'a i64, Box<dyn Error>> {
    apply_type!(self, WObj::Wi64)
  }

  /// i
  pub fn i<'a>(&'a self) -> Result<&'a i32, Box<dyn Error>> {
    apply_type!(self, WObj::Wi32)
  }

  /// b
  pub fn b<'a>(&'a self) -> Result<&'a bool, Box<dyn Error>> {
    apply_type!(self, WObj::Wbool)
  }

  /// u
  pub fn u<'a>(&'a self) -> Result<&'a Vec<u8>, Box<dyn Error>> {
    apply_type!(self, WObj::WVu8)
  }

  /// s
  pub fn s<'a>(&'a self) -> Result<&'a String, Box<dyn Error>> {
    apply_type!(self, WObj::WStr)
  }

  /// d_mut
  pub fn d_mut<'a>(&'a mut self) -> Result<&'a mut Box<WOMap>, Box<dyn Error>> {
    apply_type!(self, WObj::WDct)
  }

  /// l_mut
  pub fn l_mut<'a>(&'a mut self) -> Result<&'a mut Vec<WObj>, Box<dyn Error>> {
    apply_type!(self, WObj::WLst)
  }

  /// f_mut
  pub fn f_mut<'a>(&'a mut self) -> Result<&'a mut f64, Box<dyn Error>> {
    apply_type!(self, WObj::Wf64)
  }

  /// w_mut
  pub fn w_mut<'a>(&'a mut self) -> Result<&'a mut i64, Box<dyn Error>> {
    apply_type!(self, WObj::Wi64)
  }

  /// i_mut
  pub fn i_mut<'a>(&'a mut self) -> Result<&'a mut i32, Box<dyn Error>> {
    apply_type!(self, WObj::Wi32)
  }

  /// b_mut
  pub fn b_mut<'a>(&'a mut self) -> Result<&'a mut bool, Box<dyn Error>> {
    apply_type!(self, WObj::Wbool)
  }

  /// u_mut
  pub fn u_mut<'a>(&'a mut self) -> Result<&'a mut Vec<u8>, Box<dyn Error>> {
    apply_type!(self, WObj::WVu8)
  }

  /// s_mut
  pub fn s_mut<'a>(&'a mut self) -> Result<&'a mut String, Box<dyn Error>> {
    apply_type!(self, WObj::WStr)
  }

  /// err
  pub fn err(&self, t: &str) -> Box<dyn Error> {
    format!("not {}: {}", t, self).into()
  }
}

/// trait From WOMap for WObj WDct (care nest)
impl From<WOMap> for WObj {
  /// from
  fn from(md: WOMap) -> Self {
    WObj::WDct(Box::new(md))
  }
}

/// trait From Option<()> for WObj WDct (as empty) to avoid ambiguity
impl From<Option<()>> for WObj {
  /// from
  fn from(_ed: Option<()>) -> Self {
    WObj::WDct(WOMap::new_boxed())
  }
}

/// trait From Vec<(String, WObj)> for WObj WDct (care nest)
impl From<Vec<(String, WObj)>> for WObj {
  /// from
  fn from(vd: Vec<(String, WObj)>) -> Self {
    WObj::WDct({
      let mut im = WOMap::new();
      vd.into_iter().for_each(|(k, v)| { im.entry(k).or_insert(v); });
      Box::new(im)
    })
  }
}

/// trait From Vec<(&str, WObj)> for WObj WDct (care nest)
impl From<Vec<(&str, WObj)>> for WObj {
  /// from
  fn from(vd: Vec<(&str, WObj)>) -> Self {
    Self::from(vd.into_iter().map(|(k, v)|
      (k.to_string(), v)).collect::<Vec<_>>())
  }
}

/// trait From TclDct for WObj WLst (care nest) // ** returns WStr when failure
/// better to use WObj::parse for lst in dct (or pre-known structure)
impl From<TclDct<'_>> for WObj {
  /// from
  fn from(dct: TclDct) -> Self {
    let mut i: usize = 0;
    match dct.0.search_first(dct.1) {
    Err(e) => Self::from(format!("{{{}}}", e)), // not suppress failure (WObj::WStr)
    Ok((mut ss, mut k, mut o)) => {
      let mut r = WOMap::new();
      while !ss.is_done() {
        let (key, obj) = match o.is_dict(dct.1) {
        Err(e) => { // not suppress failure (insert <"_", WObj::WStr>),
          (format!("_IS_DICT_{}", i), Self::from(e.to_string()))
        },
        Ok((isd, _len)) => {
          if isd { (k.clone(), Self::from(TclDct(&o, dct.1))) }
          else { (k.clone(), Self::from(o)) }
        }};
        r.entry(key).or_insert(obj);
        match dct.0.search_next(&mut ss) {
        Err(e) => { // not suppress failure (insert <"_", WObj::WStr>)
          r.entry(format!("_NEXT_{}", i)).or_insert(Self::from(e.to_string()));
        },
        Ok(next) => { (k, o) = next; }
        };
        i += 1;
      }
      let _ = dct.0.search_done(&mut ss);
      Self::from(r) // WObj::WDct
    }}
  }
}

/// trait From TclD for WObj WDct (care nest)
/// better to use WObj::parse for lst in dct (or pre-known structure)
impl From<TclD> for WObj {
  /// from
  fn from(dct: TclD) -> Self {
    WObj::from(TclDct(&dct.0, dct.1))
  }
}

/// trait From Vec<WObj> for WObj WLst (care nest)
impl From<Vec<WObj>> for WObj {
  /// from
  fn from(vl: Vec<WObj>) -> Self {
    WObj::WLst(vl)
  }
}

/// trait From () for WObj WLst (as empty) to avoid ambiguity
impl From<()> for WObj {
  /// from
  fn from(_el: ()) -> Self {
    WObj::WLst(vec![])
  }
}

/// trait From TclLst for WObj WLst (care nest)
/// better to use WObj::parse_list for dct in lst (or pre-known structure)
impl From<TclLst<'_>> for WObj {
  /// from
  fn from(lst: TclLst) -> Self {
    WObj::WLst((0..lst.0.len()).into_iter().map(|i|
      match lst.0.is_list(lst.1, i) {
      Err(e) => WObj::from(format!("{{{} {}}}", e, i)), // not arrive here
      Ok((isl, _len)) => {
        if isl {
          match lst.0.as_list(lst.1, i) {
          Err(e) => WObj::from(format!("{{{} {}}}", e, i)), // not suppress failure
          Ok(l) => WObj::from(TclLst(l, lst.1))
          }
        } else {
          WObj::from(lst.0[i])
        }
      }}).collect::<Vec<WObj>>())
  }
}

/// trait From TclL for WObj WLst (care nest)
/// better to use WObj::parse for dct in lst (or pre-known structure)
impl From<TclL> for WObj {
  /// from
  fn from(lst: TclL) -> Self {
    match lst.0.to_list(lst.1) {
    Err(e) => WObj::from(format!("{{{}}}", e)), // not suppress failure
    Ok(l) => WObj::from(TclLst(l, lst.1))
    }
  }
}

/// trait From Vec&lt;u8&gt; for WObj WVu8
impl From<Vec<u8>> for WObj {
  /// from
  fn from(u: Vec<u8>) -> Self {
    WObj::WVu8(u)
  }
}

/// trait From &amp;[u8] for WObj WVu8
impl From<&[u8]> for WObj {
  /// from
  fn from(u: &[u8]) -> Self {
    WObj::WVu8(u.into())
  }
}

/// trait From String for WObj WStr
impl From<String> for WObj {
  /// from
  fn from(s: String) -> Self {
    WObj::WStr(s)
  }
}

/// trait From &amp;str for WObj WStr
impl From<&str> for WObj {
  /// from
  fn from(s: &str) -> Self {
    WObj::WStr(s.into())
  }
}

/// trait From TclObj for WObj WStr
impl From<TclObj> for WObj {
  /// from
  fn from(o: TclObj) -> Self {
    WObj::WStr(TclStr(&o).into())
  }
}

/// trait From TclS for WObj WStr
impl From<TclS> for WObj {
  /// from
  fn from(o: TclS) -> Self {
    WObj::from(o.0)
  }
}
