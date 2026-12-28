fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let prismc_root = std::path::Path::new(&manifest_dir).join("../..");
    let lib_dir = prismc_root.join("lib");
    let lean_lib_dir = "/home/citizen/.elan/toolchains/leanprover--lean4---v4.32.1/lib/lean";

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-search=native={}", lean_lib_dir);
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lean_lib_dir);
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=prismc");
    println!("cargo:rustc-link-lib=dylib=leanshared");
    println!("cargo:rerun-if-changed={}/lib/libprismc.a", prismc_root.display());
}
