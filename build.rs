fn main() {
    println!("cargo::rerun-if-changed=src/c");
    cc::Build::new()
        .opt_level(3)
        .file("src/c/perfect/netlist_sim.c")
        .file("src/c/perfect/perfect6502.c")
        .compile("perfect6502");
    cc::Build::new()
        .opt_level(3)
        .file("src/c/timed/netlist_sim.c")
        .file("src/c/timed/perfect6502.c")
        .compile("timed6502");
}
