//! The sandbox test starts itself in the sandbox. Unlike the worker it contains
//! OpenSSL, which names `user32.dll`, and that cannot load without a window
//! system. Nothing calls it, so it only loads when needed.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let is = |name: &str, value: &str| std::env::var(name).is_ok_and(|it| it == value);
    if is("CARGO_CFG_TARGET_OS", "windows") && is("CARGO_CFG_TARGET_ENV", "msvc") {
        println!("cargo::rustc-link-arg-tests=/DELAYLOAD:user32.dll");
        println!("cargo::rustc-link-arg-tests=delayimp.lib");
        // The other tests do not name it at all.
        println!("cargo::rustc-link-arg-tests=/IGNORE:4199");
    }
}
