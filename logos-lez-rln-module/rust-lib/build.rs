use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" {
        let exports = manifest_dir.join("src/generated/lez_rln_module.exports");
        println!("cargo:rerun-if-changed={}", exports.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,-exported_symbols_list,{}", exports.display());
    } else if target_os == "linux" {
        let map = manifest_dir.join("src/generated/lez_rln_module.map");
        println!("cargo:rerun-if-changed={}", map.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,--version-script={}", map.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,defs");
    }
    println!("cargo:rerun-if-env-changed=WALLET_FFI_LIB_DIR");
    if let Ok(dir) = env::var("WALLET_FFI_LIB_DIR") {
        if !dir.is_empty() {
            println!("cargo:rustc-cdylib-link-arg=-L{dir}");
            println!("cargo:rustc-cdylib-link-arg=-lwallet_ffi");
            println!("cargo:rustc-cdylib-link-arg=-Wl,-rpath,{dir}");
        }
    }
}
