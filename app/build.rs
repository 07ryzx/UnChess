use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut best: Option<PathBuf> = None;
    if let Ok(entries) = std::fs::read_dir(kits) {
        for e in entries.flatten() {
            let p = e.path().join("x64").join("rc.exe");
            if p.exists() {
                best = Some(p);
            }
        }
    }
    best
}

fn main() {
    println!("cargo:rerun-if-changed=res/unchess.rc");
    println!("cargo:rerun-if-changed=../assets/unchess.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_file = out_dir.join("unchess.res");
    let rc_src = Path::new("res/unchess.rc");
    if !rc_src.exists() || !Path::new("../assets/unchess.ico").exists() {
        return;
    }
    let rc_bin = find_rc_exe().unwrap_or_else(|| PathBuf::from("rc.exe"));
    let status = Command::new(rc_bin)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(rc_src)
        .status();
    if let Ok(st) = status {
        if st.success() && res_file.exists() {
            println!("cargo:rustc-link-arg-bins={}", res_file.display());
        }
    }
}
