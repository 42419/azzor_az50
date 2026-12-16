use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-env-changed=RC");

    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_else(|| ".".into()));
    let manifest =
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| ".".into()));
    let target = std::env::var("TARGET").unwrap_or_default();

    // MSVC links the .res file produced by rc.exe directly; the GNU toolchain
    // needs windres to build a COFF object instead.
    let built = if target.contains("msvc") {
        build_msvc(&out, &manifest)
    } else {
        build_gnu(&out)
    };

    match built {
        Some(path) => println!("cargo:rustc-link-arg={}", path.display()),
        None if target.contains("windows") => {
            println!("cargo:warning=resource step skipped; icon and version info will be missing")
        }
        None => {}
    }
}

fn build_msvc(out: &Path, manifest: &Path) -> Option<PathBuf> {
    let rc = find_rc()?;
    let res = out.join("app.res");
    let src = std::fs::read_to_string(manifest.join("app.rc")).ok()?;

    // rc.exe interprets the script in the ANSI code page unless told otherwise,
    // which garbles the Chinese FileDescription on non-CJK build machines, and
    // a full icon path keeps the lookup independent of the working directory.
    // rc.exe treats backslashes inside quoted strings as escapes, so double them.
    let icon = manifest.join("icon.ico");
    let icon_escaped = icon.to_string_lossy().replace('\\', "\\\\");
    let patched = src.replace("\"icon.ico\"", &format!("\"{icon_escaped}\""));
    let rc_file = out.join("app_msvc.rc");
    std::fs::write(&rc_file, format!("#pragma code_page(65001)\n{}", patched)).ok()?;

    match Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg(&rc_file)
        .output()
    {
        Ok(out) if out.status.success() && res.is_file() => Some(res),
        Ok(out) => {
            println!(
                "cargo:warning=rc.exe ({}) exited {}: {} {}",
                rc.display(),
                out.status,
                String::from_utf8_lossy(&out.stdout).trim(),
                String::from_utf8_lossy(&out.stderr).trim()
            );
            None
        }
        Err(e) => {
            println!("cargo:warning=failed to run rc.exe ({}): {e}", rc.display());
            None
        }
    }
}

fn build_gnu(out: &Path) -> Option<PathBuf> {
    let obj = out.join("app.res.o");
    let tool = ["x86_64-w64-mingw32-windres", "windres"]
        .into_iter()
        .find(|name| {
            Command::new(name)
                .arg("--version")
                .stdout(Stdio::null())
                .status()
                .is_ok()
        })?;
    Command::new(tool)
        .args(["app.rc", "-O", "coff", "-o"])
        .arg(&obj)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        .then_some(obj)
}

/// Locate the MSVC resource compiler: env override, PATH, then the usual
/// Visual Studio / Windows SDK install locations (GitHub runners only expose
/// `link.exe` via rustc's own VS probing, not `rc.exe` on PATH).
fn find_rc() -> Option<PathBuf> {
    if let Some(rc) = std::env::var_os("RC") {
        let p = PathBuf::from(rc);
        if p.is_file() {
            return Some(p);
        }
    }
    let exe = if cfg!(windows) { "rc.exe" } else { "rc" };
    if Command::new(exe)
        .arg("/?")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
    {
        return Some(PathBuf::from(exe));
    }
    if cfg!(windows) {
        find_rc_windows()
    } else {
        None
    }
}

fn find_rc_windows() -> Option<PathBuf> {
    let pf86 = std::env::var_os("ProgramFiles(x86)")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));

    // 1) Visual Studio (any edition) via vswhere: Hostx64\x64\rc.exe under VC\Tools\MSVC.
    let vswhere = pf86.join(r"Microsoft Visual Studio\Installer\vswhere.exe");
    if vswhere.is_file() {
        if let Ok(output) = Command::new(&vswhere)
            .args([
                "-latest",
                "-products",
                "*",
                "-find",
                r"VC\Tools\MSVC\**\bin\Hostx64\x64\rc.exe",
            ])
            .stderr(Stdio::null())
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(p) = stdout
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(PathBuf::from)
                .find(|p| p.is_file())
            {
                return Some(p);
            }
        }
    }

    // 2) Windows SDK: Windows Kits\10\bin\<version>\x64\rc.exe, newest first.
    let kits = pf86.join(r"Windows Kits\10\bin");
    let entries = std::fs::read_dir(kits).ok()?;
    let mut candidates: Vec<(Vec<u32>, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let ver: Vec<u32> = name
                .split('.')
                .map(|s| s.parse().ok())
                .collect::<Option<Vec<_>>>()?;
            let p = e.path().join("x64").join("rc.exe");
            p.is_file().then_some((ver, p))
        })
        .collect();
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    candidates.pop().map(|(_, p)| p)
}
