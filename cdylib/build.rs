/// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll
/// link ActiveTcl tcl86t.lib or tclstub86.lib or tcl86.lib

use std::{env, path::{Path, PathBuf}};
use std::fs;
use std::io;

fn main() {
  if env::var("DOCS_RS").is_ok() { return; }
/*
  let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_or("".to_string(), |v| v);
  if manifest_dir.contains("target/package")
  || manifest_dir.contains(r"target\package") {
    return; // skip build when cargo publish or cargo package
  }
*/
  // not cfg!(target_os = "windows") nor cfg!(target_env = "msvc")
  let _target_os = env::var("CARGO_CFG_TARGET_OS").map_or("windows".to_string(), |v| v);
  let target_env = env::var("CARGO_CFG_TARGET_ENV").map_or("msvc".to_string(), |v| v);
  // let flg = target_os == "windows";
  let flg = target_env == "msvc";
  // let flg = target_os == "windows" && target_env == "msvc";
  let out_dir = PathBuf::from(env::var("OUT_DIR").map_or("/tmp".to_string(), |p| p));
  let local_lib_dir = Path::new(r"\ActiveTcl\lib");
  let lib_name = "tcl86t";
  let (i, o) = if flg {("", "lib")} else {("lib", "a")};
  let lib_filename = format!("{}{}.{}", i, lib_name, o);
  let link_dir = if local_lib_dir.join(&lib_filename).exists() {
    local_lib_dir.display() // for local real path
  } else {
    let dst = out_dir.join(&lib_filename);
    if !dst.exists() {
/*
      let target = env::var("TARGET").expect("TARGET");
      let url = format!("https://github.com{}-{}", target, lib_filename);
*/
      let url = format!("https://github.com/nomissbowling/wktcl-rs/raw/4c80f876efff44333d6832a194b0cacbc55ffa25/tcltk/ActiveTcl/lib/{}", lib_filename);
      let mut response = ureq::get(&url).call().map_or_else(
        |e| panic!("can not download library ({}): {}", url, e),
        |r| r);
      // let mut reader = response.into_body().into_reader(); // moved
      let mut reader = response.body_mut().as_reader(); // after look header
      let mut file = fs::File::create(&dst).expect("can not create library");
      io::copy(&mut reader, &mut file).expect("can not write to library");
    }
    out_dir.display()
  };
  println!("cargo:rustc-link-search=native={}", link_dir);
  println!("cargo:rustc-link-lib=dylib={}", lib_name); // =dylib= or =static=
/*
  println!(r"cargo:rustc-link-search=native=\ActiveTcl\lib"); // /ActiveTcl/lib
  println!("cargo:rustc-link-lib=dylib=tcl86t"); // tclstub86 tcl86
*/
/*
  println!(r"cargo:rustc-cdylib-link-arg=-Wl,-search, native=\ActiveTcl\lib");
  println!("cargo:rustc-cdylib-link-arg=-Wl,-lib, dylib=tcl86t");
*/
  println!("cargo:rerun-if-changed=build.rs");
}
