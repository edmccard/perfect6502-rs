//! A safe rust wrapper for the [perfect6502](https://github.com/mist64/perfect6502)
//! and [timed6502](https://github.com/Roxxik/timed6502) libraries.
//!
//! # Examples
//! ```
//! use perfect6502_rs::{node, Chip, Backend};
//!
//! let mut mem = [0u8; 65536];
//!
//! // LDA #55
//! mem[0] = 0xa9;
//! mem[1] = 0x55;
//!
//! let mut cpu = Chip::new(Backend::perfect(), &mut mem, None);
//! cpu.run_instruction(&mut mem);
//!
//! // to show a basic trace of the signals, buses, and registers
//! println!("{}", cpu);
//!
//! assert_eq!(0x55, cpu.a());
//!
//! // you can use `node_values` with the names from `node`` to create custom
//! // traces.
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
//! ```
//!
//! # Building
//!
//! A snapshot of the perfect6502 library (at commit `037b688e`) is bundled with
//! this library and built via `build.rs`/`cc`.

use std::{
    ffi::{c_int, c_uchar, c_void},
    fmt::Display,
};

// BAD 14983af3 (heap corruption)
// OK  037b688e

unsafe extern "C" {
    fn initAndResetChip() -> *mut c_void;
    fn destroyChip(state: *mut c_void);
    fn readAddressBus(state: *mut c_void) -> u16;
    fn readDataBus(state: *mut c_void) -> u8;
    fn writeDataBus(state: *mut c_void, d: u8);
    fn readRW(state: *mut c_void) -> c_uchar;
    fn readA(state: *mut c_void) -> u8;
    fn readX(state: *mut c_void) -> u8;
    fn readY(state: *mut c_void) -> u8;
    fn readP(state: *mut c_void) -> u8;
    fn readIR(state: *mut c_void) -> u8;
    fn readSP(state: *mut c_void) -> u8;
    fn readPC(state: *mut c_void) -> u16;
    fn isNodeHigh(state: *mut c_void, nn: u16) -> c_uchar;
    fn readNodes(state: *mut c_void, count: c_int, nodelist: *const u16) -> c_int;
    fn setNode(state: *mut c_void, nn: u16, s: c_uchar);
    fn step(state: *mut c_void) -> c_uchar;
    fn t_initAndResetChip() -> *mut c_void;
    fn t_destroyChip(state: *mut c_void);
    fn t_readAddressBus(state: *mut c_void) -> u16;
    fn t_readDataBus(state: *mut c_void) -> u8;
    fn t_writeDataBus(state: *mut c_void, d: u8);
    fn t_readRW(state: *mut c_void) -> c_uchar;
    fn t_readA(state: *mut c_void) -> u8;
    fn t_readX(state: *mut c_void) -> u8;
    fn t_readY(state: *mut c_void) -> u8;
    fn t_readP(state: *mut c_void) -> u8;
    fn t_readIR(state: *mut c_void) -> u8;
    fn t_readSP(state: *mut c_void) -> u8;
    fn t_readPC(state: *mut c_void) -> u16;
    fn t_isNodeHigh(state: *mut c_void, nn: u16) -> c_uchar;
    fn t_readNodes(state: *mut c_void, count: c_int, nodelist: *const u16) -> c_int;
    fn t_setNode(state: *mut c_void, nn: u16, s: c_uchar);
    fn t_step(state: *mut c_void) -> c_uchar;
}

/// An opaque interface to the C backends.
#[allow(non_snake_case)]
#[derive(Clone, Copy)]
pub struct Backend {
    initAndResetChip: unsafe extern "C" fn() -> *mut c_void,
    destroyChip: unsafe extern "C" fn(*mut c_void),
    readAddressBus: unsafe extern "C" fn(*mut c_void) -> u16,
    readDataBus: unsafe extern "C" fn(*mut c_void) -> u8,
    writeDataBus: unsafe extern "C" fn(*mut c_void, d: u8),
    readRW: unsafe extern "C" fn(*mut c_void) -> u8,
    readA: unsafe extern "C" fn(*mut c_void) -> u8,
    readX: unsafe extern "C" fn(*mut c_void) -> u8,
    readY: unsafe extern "C" fn(*mut c_void) -> u8,
    readP: unsafe extern "C" fn(*mut c_void) -> u8,
    readSP: unsafe extern "C" fn(*mut c_void) -> u8,
    readIR: unsafe extern "C" fn(*mut c_void) -> u8,
    readPC: unsafe extern "C" fn(*mut c_void) -> u16,
    isNodeHigh: unsafe extern "C" fn(*mut c_void, u16) -> c_uchar,
    readNodes: unsafe extern "C" fn(*mut c_void, c_int, *const u16) -> c_int,
    setNode: unsafe extern "C" fn(*mut c_void, u16, c_uchar),
    step: unsafe extern "C" fn(*mut c_void) -> c_uchar,
}

impl Backend {
    /// Perfect6502
    pub fn perfect() -> Self {
        Self {
            destroyChip: destroyChip,
            initAndResetChip: initAndResetChip,
            isNodeHigh: isNodeHigh,
            readA: readA,
            readAddressBus: readAddressBus,
            readDataBus: readDataBus,
            readIR: readIR,
            readNodes: readNodes,
            readP: readP,
            readPC: readPC,
            readRW: readRW,
            readSP: readSP,
            readX: readX,
            readY: readY,
            setNode: setNode,
            step: step,
            writeDataBus: writeDataBus,
        }
    }

    // Timed6502
    pub fn timed() -> Self {
        Self {
            destroyChip: t_destroyChip,
            initAndResetChip: t_initAndResetChip,
            isNodeHigh: t_isNodeHigh,
            readA: t_readA,
            readAddressBus: t_readAddressBus,
            readDataBus: t_readDataBus,
            readIR: t_readIR,
            readNodes: t_readNodes,
            readP: t_readP,
            readPC: t_readPC,
            readRW: t_readRW,
            readSP: t_readSP,
            readX: t_readX,
            readY: t_readY,
            setNode: t_setNode,
            step: t_step,
            writeDataBus: t_writeDataBus,
        }
    }
}

/// The memory bus.
pub trait Mem {
    /// Called when the CPU performs a read access.
    ///
    /// The return value is placed on the CPU's data bus.
    fn read(&self, addr: u16) -> u8;
    /// Called when the CPU performs a write access.
    fn write(&mut self, addr: u16, data: u8);
}

impl Mem for [u8; 65536] {
    /// Returns `self[addr]`
    fn read(&self, addr: u16) -> u8 {
        self[addr as usize]
    }

    /// Writes `data` to `self[addr]`
    fn write(&mut self, addr: u16, data: u8) {
        self[addr as usize] = data;
    }
}

/// Initial values for the CPU's registers.
#[derive(Clone, Copy)]
pub struct Regs {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub p: u8,
}

/// A 6502, simulated by the perfect6502 or timed6502 library.
///
/// # Testing other emulators against the simulation
///
/// ## Comparing bus access
///
/// For emulators which run one cycle at a time, and which perform only one
/// bus access per cycle, remember to call [Chip::step] twice for each cycle of
/// the emulator under test before comparing the values on the address and data
/// buses.
///
/// ## Comparing registers
///
/// When the 6502 performs a calculation that updates a register, the new value
/// is transferred from the ALU output register back to the original register
/// during the (first half-cycle of the) next full cycle.
///
/// Instead of expecting a full-cycle emulator to perform the cross-cycle
/// accounting needed to handle this (which would practically turn it into a
/// half-cycle emulator), it is best to only compare the register values at
/// instruction boundaries[^real], [^runahead].
///
/// [^real]: <small>As long as the correct values are placed
/// on the buses in each cycle, the actual mid-instruction register values
/// would have no other observable effects on real hardware.</small>
/// [^runahead]: <small>It may be possible (but complicated) to compare bus access,
/// then run perfect6502 ahead by one half-cycle step, and then compare the registers;
/// I have not tried this.</small>
pub struct Chip(*mut c_void, Regs, Backend);

impl Chip {
    /// Initializes the 6502 and runs the reset sequence.
    ///
    /// `backend` selects the C library; use either `Backend::perfect()` or
    /// `Backend::timed()`.
    ///
    /// If `regs` is `None`, the 6502's registers will have the values the
    /// perfect6502 simulation settled on[^init], with the program counter
    /// equal to the value of the reset vector (as returned from
    /// `mem.read[0xfffc]` and `mem.read[0xfffd]`).
    ///
    /// The 6502 will be ready to run phase 1 of the first cycle of the
    /// instruction as fetched by `mem.read[chip.pc]`.
    ///
    /// [^init]: These can be accessed with [Chip::initial_regs].
    pub fn new(backend: Backend, mem: &mut impl Mem, regs: Option<Regs>) -> Self {
        let mut chip = unsafe {
            let p6502 = (backend.initAndResetChip)();
            if p6502.is_null() {
                panic!("initAndResetChip returned null");
            }
            let regs = Regs {
                pc: (backend.readPC)(p6502),
                a: (backend.readA)(p6502),
                x: (backend.readX)(p6502),
                y: (backend.readY)(p6502),
                sp: (backend.readSP)(p6502),
                p: (backend.readP)(p6502),
            };
            Self(p6502, regs, backend)
        };

        if let Some(regs) = regs {
            assert!(regs.pc < 0xff00);
            let mut init_mem = [0u8; 65536];
            #[rustfmt::skip]
            init_mem[0xff00..0xff10].copy_from_slice(&[
                /* LDY #y  */ 0xa0, regs.y,
                /* LDX #sp */ 0xa2, regs.sp,
                /* TXS     */ 0x9a,
                /* LDX #x  */ 0xa2, regs.x,
                /* LDA #p  */ 0xa9, regs.p,
                /* PHA     */ 0x48,
                /* LDA #a  */ 0xa9, regs.a,
                /* PLP     */ 0x28,
                /* JMP #pc */ 0x4c, regs.pc as u8, (regs.pc >> 8) as u8
            ]);
            init_mem[0xfffd] = 0xff;
            init_mem[regs.pc as usize] = mem.read(regs.pc);
            for _ in 0..62 {
                chip.step(&mut init_mem);
            }
        } else {
            for _ in 0..18 {
                chip.step(mem);
            }
        }
        chip
    }

    /// The initial registers values, before the reset sequence.
    pub fn initial_regs(&self) -> Regs {
        self.1
    }

    /// Runs the 6502 for a single half-cycle.
    ///
    /// Returns `true` if the half-cycle was in phase 2.
    pub fn step(&mut self, mem: &mut impl Mem) -> bool {
        unsafe {
            let phase_2 = (self.2.step)(self.0) != 0;
            if phase_2 {
                let addr = (self.2.readAddressBus)(self.0);
                if self.write() {
                    mem.write(addr, (self.2.readDataBus)(self.0));
                } else {
                    (self.2.writeDataBus)(self.0, mem.read(addr));
                }
            }
            phase_2
        }
    }

    /// Runs a complete instruction.
    ///
    /// That is, runs the 6502 from SYNC active to SYNC active.
    pub fn run_instruction(&mut self, mem: &mut impl Mem) {
        debug_assert!(self.sync());
        loop {
            self.step(mem);
            self.step(mem);
            if self.sync() {
                break;
            }
        }
    }

    /// The address on the address bus.
    pub fn addr(&self) -> u16 {
        unsafe { (self.2.readAddressBus)(self.0) }
    }

    /// The data on the data bus.
    pub fn data(&self) -> u8 {
        unsafe { (self.2.readDataBus)(self.0) }
    }

    /// True during a write cycle.
    pub fn write(&self) -> bool {
        unsafe { (self.2.readRW)(self.0) == 0 }
    }

    /// True if the interrupt sequence will run after the current instruction.
    pub fn intg(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 1350) != 0 }
    }

    /// The accumulator.
    pub fn a(&self) -> u8 {
        unsafe { (self.2.readA)(self.0) }
    }

    /// The X register.
    pub fn x(&self) -> u8 {
        unsafe { (self.2.readX)(self.0) }
    }

    /// The Y register.
    pub fn y(&self) -> u8 {
        unsafe { (self.2.readY)(self.0) }
    }

    /// The status register.
    pub fn p(&self) -> u8 {
        unsafe { (self.2.readP)(self.0) }
    }

    /// The instruction register.
    pub fn ir(&self) -> u8 {
        unsafe { (self.2.readIR)(self.0) }
    }

    /// The stack pointer.
    pub fn sp(&self) -> u8 {
        unsafe { (self.2.readSP)(self.0) }
    }

    /// The program counter.
    pub fn pc(&self) -> u16 {
        unsafe { (self.2.readPC)(self.0) }
    }

    /// SYNC active.
    pub fn sync(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 539) != 0 }
    }

    /// RES active.
    pub fn res(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 159) == 0 }
    }

    /// Sets RES.
    pub fn set_res(&mut self, s: bool) {
        unsafe {
            (self.2.setNode)(self.0, 159, !s as c_uchar);
        }
    }

    /// SO active.
    pub fn so(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 1672) == 0 }
    }

    /// Sets SO.
    pub fn set_so(&mut self, s: bool) {
        unsafe {
            (self.2.setNode)(self.0, 1672, !s as c_uchar);
        }
    }

    /// NMI active.
    pub fn nmi(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 1297) == 0 }
    }

    /// Sets NMI.
    pub fn set_nmi(&mut self, s: bool) {
        unsafe {
            (self.2.setNode)(self.0, 1297, !s as c_uchar);
        }
    }

    /// IRQ active.
    pub fn irq(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 103) == 0 }
    }

    /// Sets IRQ.
    pub fn set_irq(&mut self, s: bool) {
        unsafe {
            (self.2.setNode)(self.0, 103, !s as c_uchar);
        }
    }

    /// RDY active.
    pub fn rdy(&self) -> bool {
        unsafe { (self.2.isNodeHigh)(self.0, 89) != 0 }
    }

    /// Sets RDY.
    pub fn set_rdy(&mut self, s: bool) {
        unsafe {
            (self.2.setNode)(self.0, 89, s as c_uchar);
        }
    }

    /// The state of multiple nodes grouped into a single value.
    ///
    /// The return value has one bit per node, with `nodes[0]` contributing the
    /// least-significant bit.
    pub fn node_values(&self, nodes: &[u16]) -> u16 {
        assert!(nodes.len() <= 16);
        unsafe { (self.2.readNodes)(self.0, nodes.len() as c_int, nodes.as_ptr()) as u16 }
    }

    /// A string representation of the status register in visual6502 format.
    ///
    /// E.g., `"nv--dizc"` or `"NV--DIZC"` for all flags clear or set.
    pub fn display_p(&self) -> String {
        let flags = self.p();
        format!(
            "{}{}--{}{}{}{}",
            if flags & 0b10000000 != 0 { "N" } else { "n" },
            if flags & 0b01000000 != 0 { "V" } else { "v" },
            if flags & 0b00001000 != 0 { "D" } else { "d" },
            if flags & 0b00000100 != 0 { "I" } else { "i" },
            if flags & 0b00000010 != 0 { "Z" } else { "z" },
            if flags & 0b00000001 != 0 { "C" } else { "c" },
        )
    }

    /// A string corresponding to the "State" column of a visual6502 trace.
    pub fn display_state(&self) -> String {
        let active_states = unsafe {
            [
                (self.2.isNodeHigh)(self.0, 1536) == 0, // clock1
                (self.2.isNodeHigh)(self.0, 156) == 0,  // clock2
                (self.2.isNodeHigh)(self.0, 971) == 0,  // t2
                (self.2.isNodeHigh)(self.0, 1567) == 0, // t3
                (self.2.isNodeHigh)(self.0, 690) == 0,  // t4
                (self.2.isNodeHigh)(self.0, 909) == 0,  // t5
            ]
        };
        ["T0", "T1", "T2", "T3", "T4", "T5"]
            .iter()
            .zip(active_states)
            .filter(|&(_, active)| active)
            .map(|(&s, _)| s)
            .collect::<Vec<_>>()
            .join("+")
    }
}

impl Drop for Chip {
    fn drop(&mut self) {
        unsafe {
            (self.2.destroyChip)(self.0);
        }
    }
}

/// | SYNC | RES | NMI | IRQ | RDY | R/W | ADDR | DATA | INTG | IR | PC | A | X | Y | SP | P | state |
/// | ---- | --- | --- | --- | --- | --- | ---- | ---- | ---- | -- | -- | - | - | - | -- | - | ----- |
/// | `S`/`s`  | `R`/`r` | `N`/`n` | `I`/`i` | `*`/`,` | `R`/`W` | xxxx | xx   | `!`/`.`  | xx | xxxx| xx | xx| xx| xx| [^p] | [^state] |
///
/// [^p]: see [Chip::display_p].
/// [^state]: see [Chip::display_state].
impl Display for Chip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}{}{}{} {} {:04x} {:02x} {} {:02x} {:04x} {:02x} {:02x} {:02x} {:02x} {} {}",
            if self.sync() { "S" } else { "s" },
            if self.res() { "R" } else { "r" },
            if self.nmi() { "N" } else { "n" },
            if self.irq() { "I" } else { "i" },
            if !self.rdy() { "*" } else { "," },
            if self.write() { "W" } else { "R" },
            self.addr(),
            self.data(),
            if self.intg() { "!" } else { "." },
            self.ir(),
            self.pc(),
            self.a(),
            self.x(),
            self.y(),
            self.sp(),
            self.display_p(),
            self.display_state()
        )
    }
}

/// The node names used by visual6502.
pub mod node;

#[test]
fn test_chip() {
    let mut mem = [0u8; 65536];
    mem[0] = 0xa9;
    mem[1] = 0x55;
    let mut cpu = Chip::new(Backend::perfect(), &mut mem, None);
    cpu.run_instruction(&mut mem);
    assert_eq!(0x55, cpu.a());
    assert_eq!(
        0x55,
        cpu.node_values(&[
            node::A0,
            node::A1,
            node::A2,
            node::A3,
            node::A4,
            node::A5,
            node::A6,
            node::A7
        ])
    );
}
