fn main() {
    // Embed fake_process.exe
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("fake_process.exe");
    let mut search = out_dir.clone();
    let mut found = false;
    for _ in 0..8 {
        let candidate = search.join("fake_process.exe");
        if candidate.exists() {
            std::fs::copy(&candidate, &dest).ok();
            println!("cargo:rerun-if-changed={}", candidate.display());
            found = true;
            break;
        }
        if !search.pop() { break; }
    }
    if !found {
        std::fs::write(&dest, b"\x00").ok();
        println!("cargo:warning=fake_process.exe not found — build fake-process first");
    }

    // Embed PE version info and manifest (Windows only)
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set("FileDescription",  "FGM Launcher");
        res.set("ProductName",      "FGM Launcher");
        res.set("CompanyName",      "FGM Launcher");
        res.set("LegalCopyright",   "GPL-3.0");
        res.set("FileVersion",      "0.4.0.0");
        res.set("ProductVersion",   "0.4.0.0");
        res.set("InternalName",     "fgm-launcher.exe");
        res.set("OriginalFilename", "fgm-launcher.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres failed: {e}");
        }
    }

    tauri_build::build();
}
