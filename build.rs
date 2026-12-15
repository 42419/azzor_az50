fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    let out = std::env::var("OUT_DIR").unwrap_or_else(|_| ".".into());
    let target = std::env::var("TARGET").unwrap_or_default();

    // MSVC links the .res file produced by rc.exe directly; the GNU toolchain
    // needs windres to build a COFF object instead.
    let built = if target.contains("msvc") {
        let res = format!("{}\\app.res", out);
        std::process::Command::new("rc")
            .args(["/nologo", "/fo", &res, "app.rc"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
            .then_some(res)
    } else {
        let obj = format!("{}/app.res.o", out);
        std::process::Command::new("x86_64-w64-mingw32-windres")
            .args(["app.rc", "-O", "coff", "-o", &obj])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
            .then_some(obj)
    };

    match built {
        Some(path) => println!("cargo:rustc-link-arg={}", path),
        None => println!("cargo:warning=resource step skipped; icon and version info will be missing"),
    }
}