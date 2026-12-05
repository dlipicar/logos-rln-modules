use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // A phone's library is linked as its desktop twin's (mobile plan M2.3): iOS with the `.exports`
    // list as macOS, Android with the `.map` version script and `-z defs` as Linux.
    if target_os == "macos" || target_os == "ios" {
        let exports = manifest_dir.join("src/generated/rln_module.exports");
        println!("cargo:rerun-if-changed={}", exports.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,-exported_symbols_list,{}", exports.display());
    } else if target_os == "linux" || target_os == "android" {
        let map = manifest_dir.join("src/generated/rln_module.map");
        println!("cargo:rerun-if-changed={}", map.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,--version-script={}", map.display());
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,defs");
    }
}
