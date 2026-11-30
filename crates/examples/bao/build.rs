fn main() {
    let target = std::env::var("TARGET").unwrap();
    if target == "riscv32imac-unknown-none-elf" {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-search={dir}/baochip");
        println!("cargo:rustc-link-arg-bins=-Tlink.x");
    }
    println!("cargo:rerun-if-changed=baochip/link.x");
}
