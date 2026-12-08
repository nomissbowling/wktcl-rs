wktcl
=====

Rust worker package for tcl/tk

- [crate wk_tcl](https://crates.io/crates/wk_tcl) sample cdylib module use from tcl/tk
- [crate wktcl](https://crates.io/crates/wktcl) tools to create cdylib module use from tcl/tk
- [crate wktcl](https://crates.io/crates/wktcl) tools to create application use tcl/tk


Samples
-------

- for cdylib

```rust
// You can add your custom command created by Rust
// see also cdylib/src/lib.rs
```


- for app

```rust
use std::{result::Result, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
  // see also lib/src/bin/wktcl_test.rs
  let argv0 = &std::env::args().next().map_or("".to_string(), |a| a); // force
/* // to use fixed version and tcl_library path
  let tcl_ver: &str = env!("CARGO_CUSTOM_TCL_VER"); // at compile
  let lib_base: &str = env!("CARGO_CUSTOM_LIB_BASE"); // at compile
  let vp = &Some((tcl_ver, lib_base));
  // *must set same vp to init when set vp to create*
  let interp = TclI::create(argv0, vp)?.init(true, vp)?; // with Tk set vp
*/
  let interp = TclI::create(argv0, &None)?.init(true, &None)?; // with Tk
  let p = interp.eval_to_str("file nativename [info nameofexecutable]")?;
  println!("{}", p);
/* // You can add your custom command created by Rust
  interp.create_obj_command("cmd1", cmd1, null_mut(), None); // if need
  interp.create_obj_command("cmd2", cmd2, null_mut(), None); // if need
*/

  let lst = interp.eval_to_list("list Hello, Tcl")?;
  assert_eq!(lst.as_str(0)?, "Hello,");
  assert_eq!(lst.as_str(1)?, "Tcl");
  assert_eq!(lst.to_string_list(interp), "{Hello, Tcl}");

  let s = interp.eval_to_str("set s {Hello, Tcl}")?;
  assert_eq!(s, "Hello, Tcl");
  assert_eq!(interp.get_result_str()?, "Hello, Tcl");
  assert_eq!(interp.get_result_obj()?.as_str()?, "Hello, Tcl");
  let rl = interp.get_result_list()?;
  assert_eq!(rl.as_str(0)?, "Hello,");
  assert_eq!(rl.as_str(1)?, "Tcl");
  let tl = TclLst(rl, interp).to_string();
  let sl = TclList::from(interp, TclObj::from_str("Hello, Tcl")?)?;
  assert_eq!(tl, TclLst(sl, interp).to_string());
  assert_eq!(TclObj::from_result(interp)?.as_str()?, "Hello, Tcl");

  // with Tk: must call interp.init(true)? before
  let s_tk = "wm title . {Hello, Rust}\nwm geometry . 800x600+200+150";
  assert_eq!(interp.eval_to_str(s_tk)?, "");
  assert_eq!(interp.tk_mainloop(), ());

/*
  interp.delete_command("cmd1"); // if need
  interp.delete_command("cmd2"); // if need
*/
  assert_eq!(interp.delete(), ());
  Ok(())
}
```


Links
-----

- [https://crates.io/crates/wktcl](https://crates.io/crates/wktcl)
- [https://crates.io/crates/wk_tcl](https://crates.io/crates/wk_tcl)
- [https://github.com/nomissbowling/wktcl-rs](https://github.com/nomissbowling/wktcl-rs)


Requirements
------------

now check with tcl/tk 8.6.14
(edit Cargo.toml and build.rs of both wktcl and wk_tcl when use other version)

- [tcl/tk](https://www.tcl-lang.org/)
- optional: [Magicsplat binaries for windows](https://www.magicsplat.com/)


Build
-----

### lib (wktcl)
- cargo test --package wktcl --release -- --nocapture
- cargo test --package wktcl --release -- --show-output
- cargo build --package wktcl --release

### cdylib (wk_tcl)
- cargo test --package wk_tcl --release -- --nocapture
- cargo test --package wk_tcl --release -- --show-output
- cargo build --package wk_tcl --release

### bin (wktcl_test)

- cargo test --package wktcl --bin wktcl_test --release -- --nocapture
- cargo test --package wktcl --bin wktcl_test --release -- --show-output
- cargo run --package wktcl --bin wktcl_test --release
- cargo build --package wktcl --bin wktcl_test --release

### build all
- cargo build --release


License
-------

MIT License
