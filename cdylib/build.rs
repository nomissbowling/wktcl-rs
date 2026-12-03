/// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll
/// link ActiveTcl tcl86t.lib or tclstub86.lib or tcl86.lib

use std::env;

fn main() {
  if env::var("DOCS_RS").is_ok() { return; }
/*
  let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_or("".to_string(), |v| v);
  if manifest_dir.contains("target/package")
  || manifest_dir.contains(r"target\package") {
    return; // skip build when cargo publish or cargo package
  }
*/

  println!(r"cargo:rustc-link-search=native=\ActiveTcl\lib"); // /ActiveTcl/lib
  println!("cargo:rustc-link-lib=dylib=tcl86t"); // tclstub86 tcl86
/*
  println!(r"cargo:rustc-cdylib-link-arg=-Wl,-search, native=\ActiveTcl\lib");
  println!("cargo:rustc-cdylib-link-arg=-Wl,-lib, dylib=tcl86t");
*/
  println!("cargo:rerun-if-changed=build.rs");
}
