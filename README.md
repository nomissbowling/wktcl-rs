wktcl-rs
========

Rust worker package for tcl/tk


Links
-----

- [https://crates.io/crates/wktcl](https://crates.io/crates/wktcl)
- [https://github.com/nomissbowling/wktcl-rs](https://github.com/nomissbowling/wktcl-rs)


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

### bin (wk_tcl_test)
- cargo run --package wk_tcl --bin wk_tcl_test --release

### build all
- cargo build --release


License
-------

MIT License
