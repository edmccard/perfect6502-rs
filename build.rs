fn main() {
    println!("cargo::rerun-if-changed=src/c");
    cc::Build::new()
        .opt_level(3)
        .file("src/c/netlist_sim.c")
        .file("src/c/perfect6502.c")
        .compile("perfect6502");
    println!("cargo:rustc-link-lib=static=perfect6502");
}
