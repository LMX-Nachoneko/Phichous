#[path = "../build_support/version.rs"]
mod version;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = std::path::Path::new(&manifest_dir).parent().unwrap();
    let versions = version::Version::read(root);
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        versions.check_xcode(root);
    }







    let target = std::env::var("TARGET").unwrap_or_default();
    let is_ios_device = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") && !target.ends_with("-sim");
    if is_ios_device {
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,UniformTypeIdentifiers");
        println!("cargo:rustc-link-arg=-miphoneos-version-min=12.0");
    }
}
