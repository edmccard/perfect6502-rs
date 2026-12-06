# perfect6502_rs

[![crates.io version](https://img.shields.io/crates/v/perfect6502_rs.svg)](https://crates.io/crates/perfect6502_rs)
[![crates.io license](https://img.shields.io/crates/l/perfect6502_rs.svg)](https://crates.io/crates/perfect6502_rs)
[![docs.rs documentation](https://img.shields.io/docsrs/perfect6502_rs.svg)](https://docs.rs/perfect6502_rs)

A safe rust wrapper for the [perfect6502](https://github.com/mist64/perfect6502)
library.
## Examples
```
use perfect6502_rs::{node, Chip, Backend};

let mut mem = [0u8; 65536];

// LDA #55
mem[0] = 0xa9;
mem[1] = 0x55;

let mut cpu = Chip::new(Backend::perfect(), &mut mem, None);
cpu.run_instruction(&mut mem);

// to show a basic trace of the signals, buses, and registers
println!("{}", cpu);

assert_eq!(0x55, cpu.a());

// you can use `node_values` with the names from `node`` to create custom
// traces.
//! assert_eq!(
//!     0x55,
//!     cpu.node_values(&[
//!         node::A0,
//!         node::A1,
//!         node::A2,
//!         node::A3,
//!         node::A4,
//!         node::A5,
//!         node::A6,
//!         node::A7
//!     ])
//! );
```

## Building

A snapshot of the perfect6502 library (at commit `037b688e`) is bundled with
this library and built via `build.rs`/`cc`.

## License

This project is licensed under the [MIT License](LICENSE).
