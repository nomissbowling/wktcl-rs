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
