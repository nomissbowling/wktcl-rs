#![doc(html_root_url = "https://docs.rs/wktcl/0.0.18")]
//! wktcl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! # build rlib
//! - cargo test --package wktcl --release -- --nocapture
//! - cargo test --package wktcl --release -- --show-output
//! - cargo build --package wktcl --release
//! - cargo build --release
//!
//! # build cdylib
//! - cargo test --package wk_tcl --release -- --nocapture
//! - cargo test --package wk_tcl --release -- --show-output
//! - cargo build --package wk_tcl --release
//! - cargo build --release
//!

pub mod core;
pub mod logs;
pub use logs::*;
pub mod tcl;
pub use tcl::*;
pub mod ext;
pub use ext::*;

// use utl::i8zp; // used as string in command_result! macro

/// macro command_result_error!
/// - returns c_int
/// - $bdy: block returns Result&lt;c_int, Box&lt;dyn Error&gt;&gt;
/// - $err: fn(e: impl error::Error) returns c_int
#[macro_export]
macro_rules! command_result_error {
  ($bdy: block, $err: expr) => {
    (move || -> Result<c_int, Box<dyn Error>> {
unsafe {$bdy}
    })().map_or_else($err, |r| r)
  };
}
// pub use command_result_error;

/// macro command_result!
/// - returns c_int
/// - $interp: *mut Tcl_Interp
/// - $n: c_int (number of objv to display prefix Tcl_WrongNumArgs)
/// - $objc: c_int (number of all objv)
/// - $objv: *const TclObjMut
/// - $wna: wrong num args: &str
/// - $bdy: block returns Result&lt;c_int, Box&lt;dyn Error&gt;&gt;
#[macro_export]
macro_rules! command_result {
  ($interp: expr, $n: expr, $objc: expr, $objv: expr, $wna: expr,
    $bdy: block) => {
    command_result_error!($bdy, |e| {
unsafe {
      Tcl_WrongNumArgs($interp, $n, $objv, i8zp!(&format!("{}: {}", e, $wna)));
      TCL_ERROR
}
    })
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
