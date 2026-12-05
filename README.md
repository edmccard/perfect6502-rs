# perfect6502_rs

A safe rust wrapper for the [perfect6502](https://github.com/mist64/perfect6502)
library.
## Examples
```
use perfect6502::Chip;

let mut mem = [0u8; 65536];

// LDA #55
mem[0] = 0xa9;
mem[1] = 0x55;

let mut cpu = Chip::new(&mut mem, None);
cpu.run_instruction(&mut mem);
assert_eq!(0x55, cpu.a());
```

## Building

A snapshot of the perfect6502 library (at commit `037b688e`) is bundled with
this library and built via `build.rs`/`cc`.

## License

This project is licensed under the [MIT License](LICENSE).
