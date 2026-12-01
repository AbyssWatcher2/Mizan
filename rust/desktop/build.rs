#[cfg(windows)]
fn main() {
    use std::{env, path::PathBuf};

    println!("cargo:rerun-if-changed=../../packaging/mizan.ico");
    println!("cargo:rerun-if-changed=../../packaging/mizan.rc");
    let target = env::var("TARGET").unwrap();
    if !target.ends_with("windows-msvc") {
        return;
    }
    #[allow(deprecated)]
    let compiler = cc::windows_registry::find_tool(&target, "rc.exe")
        .expect("The Windows SDK resource compiler is required to embed the Mizan icon");
    let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mizan.res");
    let success = compiler
        .to_command()
        .current_dir("../../packaging")
        .arg("/nologo")
        .arg("/fo")
        .arg(&resource)
        .arg("mizan.rc")
        .status()
        .expect("Could not run the Windows SDK resource compiler");
    assert!(success.success(), "Could not embed the Mizan icon");
    println!("cargo:rustc-link-arg-bin=mizan={}", resource.display());
}

#[cfg(not(windows))]
fn main() {}
