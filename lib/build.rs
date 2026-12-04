/// link ActiveTcl tcl86t.dll or tclstub86.dll or tcl86.dll
/// link ActiveTcl tcl86t.lib or tclstub86.lib or tcl86.lib

use std::{result::Result, error::Error};
use std::{env, path::{Path, PathBuf}};
use std::fs;
use std::io::{copy, Read};

fn pickup<P: AsRef<Path>>(u: &str, flg: bool, dst: P) ->
  Result<String, Box<dyn Error>> {
  let mut response = match ureq::get(u).call() {
  Err(e) => {
    return Err(format!("can not pickup library ({}): {}", u, e).into());
  },
  Ok(r) => r
  };
  // let mut reader = response.into_body().into_reader(); // moved
  let mut reader = response.body_mut().as_reader(); // after look header
  if flg {
    let mut file = fs::File::create(dst)?; //.expect("can not create library");
    copy(&mut reader, &mut file)?; //.expect("can not write to library");
    Ok("".to_string())
  } else {
    let mut o = String::new();
    reader.read_to_string(&mut o)?;
    Ok(o)
  }
}

fn pre_fetch(u: &str, b: &str, f: &str, v: &str, d: &str) -> Vec<String> {
  let mut r = Vec::new();
  let s = pickup(u, false, "").map_or("".to_string(), |r| r); // suppress failure
  s.lines().for_each(|l| {
    let a = l.split('=').collect::<Vec<_>>();
    if a.len() > 1 {
      let (lhs, rhs) = (a[0], a[1]);
      if rhs.starts_with(b) && rhs.contains(f) && rhs.ends_with(v) {
        r.push(lhs.to_string());
      }
    }
  });
  r.push(d.to_string()); // always to exist default
  r
}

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
  let url_base = "https://github.com/nomissbowling/wktcl-rs/raw";
  let lib_base = "ActiveTcl";
  let lib_name = "tcl86t";
  let lib_ver = "8.6.14";
  let local_lib_dir_holder = format!(r"\{}\lib", lib_base);
  let local_lib_dir = Path::new(&local_lib_dir_holder);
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
      let m = "refs/heads/master";
      let d = "refs/heads/tcltk";
      let id = pre_fetch(
        &format!("{}/{}/resource/{}", url_base, m, "pickup.txt"),
        lib_base, &lib_filename, lib_ver, d);
      let url = format!("{}/{}/tcltk/{}/lib/{}",
        url_base, id[0], lib_base, lib_filename);
      pickup(&url, true, &dst).expect("pickup");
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
