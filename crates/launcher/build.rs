use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("fake_process.exe");

    // Walk up from OUT_DIR to find fake_process.exe
    let mut search = out_dir.clone();
    let mut found = false;

    for _ in 0..8 {
        let candidate = search.join("fake_process.exe");
        if candidate.exists() {
            std::fs::copy(&candidate, &dest)
                .expect("Failed to copy fake_process.exe to OUT_DIR");
            println!("cargo:warning=Embedded fake_process.exe from {}", candidate.display());
            println!("cargo:rerun-if-changed={}", candidate.display());
            found = true;
            break;
        }
        if !search.pop() { break; }
    }

    if !found {
        // Dummy 1-byte placeholder agar include_bytes! tidak gagal
        std::fs::write(&dest, b"\x00").unwrap();
        println!("cargo:warning=fake_process.exe not found — build fake-process first");
    }

    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_manifest(r#"
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application>
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/PM</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#);
        let _ = res.compile();
    }
}
