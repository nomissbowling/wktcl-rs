/// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll
/// link ActiveTcl tcl86t.lib or tclstub86.lib or tcl86.lib
fn main() {
  println!(r"cargo:rustc-link-search=native=\ActiveTcl\lib"); // /ActiveTcl/lib
  println!("cargo:rustc-link-lib=dylib=tcl86t"); // tclstub86 tcl86
/*
  println!(r"cargo:rustc-cdylib-link-arg=-Wl,-search, native=\ActiveTcl\lib");
  println!("cargo:rustc-cdylib-link-arg=-Wl,-lib, dylib=tcl86t");
*/
  println!("cargo:rerun-if-changed=build.rs");
}
