/// link tcl86t.dll (or tcl86.dll)
/// link tcl86t.lib or tclstub86.lib (or tcl86.lib)

/// link tk86t.dll (or tk86.dll)
/// link tk86t.lib or tkstub86.lib (or tk86.lib)

/// link zlib1.dll libpng16.dll libssh2.dll libcurl.dll

/// link zlib1.dll
/// link pngtcl1635.lib pngtclstub1635.lib / pngtcl1635.dll in lib
/// link tkimgpng1410.lib / tkimgpng1410.dll in lib
/// link tifftcl397.lib tifftclstub397.lib / tifftcl397.dll in lib
/// link tkimgtiff1410.lib / tkimgtiff1410.dll in lib

use std::{result::Result, error::Error};
use std::{env, path::{Path, PathBuf}};
use std::fs;
use std::io::{copy, Read};
use std::collections::HashMap;

fn pickup<P: AsRef<Path> + std::fmt::Debug>(u: &str, flg: bool, dst: P) ->
  Result<String, Box<dyn Error>> {
//println!("cargo::warning=pickup={} [{:?}] [{}]", flg, dst, u);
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
//println!("cargo:warning=fetch=[{}:{}:{}] on [{}] or [{}]", b, f, v, u, d);
  let mut r = Vec::new();
  let s = pickup(u, false, "").map_or("".to_string(), |r| r); // suppress failure
  s.lines().for_each(|l| {
    let a = l.split('=').collect::<Vec<_>>();
    if a.len() > 1 {
      let (lhs, rhs) = (a[0], a[1]);
      if rhs.starts_with(b) && rhs.contains(f) && rhs.ends_with(v) {
//println!("cargo::warning=id=[{}]", lhs);
        r.push(lhs.to_string());
      }
    }
  });
  r.push(d.to_string()); // always to exist default
  r
}

fn get_pkg_meta_env(customs: Vec<&str>) -> HashMap::<String, String> {
  println!("cargo:rerun-if-changed=Cargo.toml"); // for update pkg_meta_env
  let mut pkg_meta_env = HashMap::<String, String>::new();
  let cargo_toml = fs::read_to_string("Cargo.toml").expect("Cargo.toml");
  let pcargo: toml::Value = toml::from_str(&cargo_toml).expect("parse Cargo");
  customs.iter().for_each(|&k| {
    let custom = format!("custom_{}", k);
    let ucustom = custom.to_uppercase();
    if let Some(v) = pcargo.get("package").and_then(|p| p.get("metadata"))
      .and_then(|m| m.get(&custom)).and_then(|v| v.as_str()) {
      pkg_meta_env.entry(custom).or_insert(v.to_string());
      println!("cargo:rustc-env=CARGO_{}={}", ucustom, v);
    }
  });
//pkg_meta_env.iter().for_each(|(k, v)| println!("cargo:warning={}={}", k, v));
  pkg_meta_env
}

fn get_target_flag() -> bool {
  // not cfg!(target_os = "windows") nor cfg!(target_env = "msvc")
  let _target_os = env::var("CARGO_CFG_TARGET_OS").map_or("windows".to_string(), |v| v);
  let target_env = env::var("CARGO_CFG_TARGET_ENV").map_or("msvc".to_string(), |v| v);
  // let flg = target_os == "windows";
  let flg = target_env == "msvc";
  // let flg = target_os == "windows" && target_env == "msvc";
  flg
}

struct LibsInfo<'a> {
  url_base: &'a str,
  lib_ver: &'a str,
  lib_base: String,
  lib_names: Vec<String>,
  fio: (&'a str, &'a str),
  local_lib_dir_holder: String
}

impl<'a> LibsInfo<'a> {
  fn new(flg: bool, pkg_meta_env: &'a HashMap::<String, String>) ->
    LibsInfo<'a> {
    let url_base = "https://github.com/nomissbowling/wktcl-rs/raw";
    let lib_ver = pkg_meta_env.get("custom_lib_ver").map_or("8.6.14", |v| v);
//println!("cargo:warning=lib_ver={}", lib_ver);
    let ver_nums = lib_ver.split('.').collect::<Vec<_>>();
    let vn = format!("{}{}", ver_nums[0], ver_nums[1]);
    let lib_base = format!("tcltk{}", vn); // "ActiveTcl";
//println!("cargo:warning=lib_base={}", lib_base);
    println!("cargo:rustc-env=CARGO_{}={}", "CUSTOM_LIB_BASE", lib_base); // **
    let lib_names = [("tcl", "t"), ("tk", "t")].into_iter().map(|(a, b)|
      format!("{}{}{}", a, vn, b)).collect::<Vec<_>>();
    let fio = if flg {("", "lib")} else {("lib", "a")};
    let local_lib_dir_holder = format!(r"\{}\lib", lib_base);
    LibsInfo{url_base, lib_ver, lib_base, lib_names, fio, local_lib_dir_holder}
  }
  fn mk_lib_filename(&self, n: &str) -> String {
    format!("{}{}.{}", self.fio.0, n, self.fio.1)
  }
}

fn main() {
  println!("cargo:rerun-if-changed=build.rs"); // call this at first
  let pkg_meta_env = get_pkg_meta_env(vec!["tcl_ver", "lib_ver"]); // at second
  let li = LibsInfo::new(get_target_flag(), &pkg_meta_env); // at third
  let out_dir = PathBuf::from(env::var("OUT_DIR").map_or("/tmp".to_string(), |p| p));
  if env::var("DOCS_RS").is_ok() { return; }
/*
  let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_or("".to_string(), |v| v);
  if manifest_dir.contains("target/package")
  || manifest_dir.contains(r"target\package") {
    return; // skip build when cargo publish or cargo package
  }
*/
  let local_lib_dir = Path::new(&li.local_lib_dir_holder);
  let lib_filename = li.mk_lib_filename(&li.lib_names[0]);
  let link_dir = if local_lib_dir.join(&lib_filename).exists() {
//println!("cargo:warning=found=[{}] in [{:?}]", lib_filename, local_lib_dir);
    local_lib_dir.display() // for local real path
  } else {
    li.lib_names.iter().for_each(|libn| {
      let lib_filename = li.mk_lib_filename(libn);
      let dst = out_dir.join(&lib_filename);
//println!("cargo:warning=search=[{}] in [{:?}]", lib_filename, out_dir);
      if !dst.exists() {
/*
        let target = env::var("TARGET").expect("TARGET");
        let url = format!("https://github.com{}-{}", target, lib_filename);
*/
        let d = "refs/heads/master";
        let id = pre_fetch(
          &format!("{}/{}/resource/{}", li.url_base, d, "pickup.txt"),
          &li.lib_base, &lib_filename, li.lib_ver, d);
        let url = format!("{}/{}/tcltk/{}/lib/{}",
          li.url_base, id[0], li.lib_base, lib_filename);
        pickup(&url, true, &dst).expect("pickup");
      }
    });
    out_dir.display()
  };
//println!("cargo:warning=link_dir={}", link_dir);
  println!("cargo:rustc-link-search=native={}", link_dir);
  li.lib_names.iter().for_each(|libn| {
//println!("cargo:warning=libn={}", libn);
    println!("cargo:rustc-link-lib=dylib={}", libn); // =dylib= or =static=
  });
/*
  println!(r"cargo:rustc-link-search=native=\tcltk86\lib"); // /tcltk86/lib
  println!("cargo:rustc-link-lib=dylib=tcl86t"); // tclstub86 tcl86
*/
/*
  println!(r"cargo:rustc-cdylib-link-arg=-Wl,-search, native=\tcltk86\lib");
  println!("cargo:rustc-cdylib-link-arg=-Wl,-lib, dylib=tcl86t");
*/
}
