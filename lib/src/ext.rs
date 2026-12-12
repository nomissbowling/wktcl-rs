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

use indexmap::IndexMap;

/// WObj
pub enum WObj {
  /// Dict
  WDct(IndexMap<String, WObj>),
  /// List
  WLst(Vec<WObj>),
  /// String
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
      WObj::WStr(s) => s.clone()})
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

/// trait From TclLst for WObj WLst (care nest)
impl From<TclLst<'_>> for WObj {
  /// from
  fn from(lst: TclLst) -> Self {
    WObj::WLst((0..lst.0.len()).into_iter().map(|i|
      match lst.0.is_list(lst.1, i) {
      Err(e) => WObj::from(e.to_string().as_str()), // not arrive here
      Ok((isl, _len)) => {
        if isl {
          match lst.0.as_list(lst.1, i) {
          Err(e) => WObj::from(e.to_string().as_str()), // not suppress failure
          Ok(l) => WObj::from(TclLst(l, lst.1))
          }
        } else {
          WObj::from(lst.0[i])
        }
      }}).collect::<Vec<WObj>>())
  }
}

/// trait From TclList for WObj WLst (no care nest)
impl From<&TclList> for WObj {
  /// from
  fn from(lst: &TclList) -> Self {
    WObj::WLst((0..lst.len()).into_iter().map(|i|
      lst.as_str(i).map_or_else(|e| e.to_string(), |s| s.into())).map(|s|
        WObj::WStr(s)).collect::<Vec<WObj>>())
  }
}

/// trait From TclObj for WObj WStr
impl From<TclObj> for WObj {
  /// from
  fn from(o: TclObj) -> Self {
    WObj::WStr(TclStr(&o).into())
  }
}

/// trait From &amp;str for WObj WStr
impl From<&str> for WObj {
  /// from
  fn from(s: &str) -> Self {
    WObj::WStr(s.into())
  }
}
