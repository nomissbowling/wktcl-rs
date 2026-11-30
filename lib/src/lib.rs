#![doc(html_root_url = "https://docs.rs/wktcl/0.0.6")]
//! wktcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --package wktcl --release -- --nocapture
//! - cargo test --package wktcl --release -- --show-output
//! - cargo build --package wktcl --release
//! - cargo build --release
//!

pub mod core;
pub mod logs;
pub use logs::*;
pub mod tcl;
pub use tcl::*;
pub mod ext;
pub use ext::*;

/// macro command_result!
/// - returns c_int
/// - $interp: interp: *mut Tcl_Interp
/// - $n: objc: c_int (number of objv to display prefix Tcl_WrongNumArgs)
/// - $objv: objv: *const *mut Tcl_Obj
/// - $wna: wrong num args: &str
/// - $bdy: block returns Result&lt;c_int, Box&lt;dyn Error&gt;&gt;
#[macro_export]
macro_rules! command_result {
  ($interp: expr, $n: expr, $objv: expr, $wna: expr, $bdy: block) => {
    (move || -> Result<c_int, Box<dyn Error>> {
unsafe {$bdy}
    })().map_or_else(|e| {
unsafe {
      Tcl_WrongNumArgs($interp, $n, $objv, i8zp!(&format!("{}: {}", e, $wna)));
      TCL_ERROR
}
    }, |r| r)
  };
}
// pub use command_result;

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use super::core::*;

  /// test lib
  #[test]
  fn test_lib() -> Result<(), Box<dyn Error>> {
    assert_eq!(lib_test()?, ());
    Ok(())
  }
}
