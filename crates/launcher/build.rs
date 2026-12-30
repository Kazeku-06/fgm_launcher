use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    // ── Find and copy fake_process.exe to OUT_DIR ─────────────────────────────
    //
    // OUT_DIR is something like:
    //   .../target/x86_64-pc-windows-gnu/release/build/fgm-launcher-xxx/out
    //
    // The fake_process binary lives at:
    //   .../target/x86_64-pc-windows-gnu/release/fake_process.exe
    //
    // So we walk up from OUT_DIR until we find a dir that contains it.

    let helper_name = "fake_process.exe";
    let dest = out_dir.join(helper_name);

    let mut search = out_dir.clone();
    let mut found = false;

    for _ in 0..8 {
        let candidate = search.join(helper_name);
        if candidate.exists() {
            std::fs::copy(&candidate, &dest).expect("Failed to copy fake_process.exe to OUT_DIR");
            println!("cargo:warning=Embedded fake_process.exe from {}", candidate.display());
            println!("cargo:rerun-if-changed={}", candidate.display());
            found = true;
            break;
        }
        if !search.pop() {
            break;
        }
    }

    if !found {
        // Create a 1-byte dummy so include_bytes! doesn't fail on clean builds.
        // The actual binary must be built first (see README).
        std::fs::write(&dest, b"\x00").unwrap();
        println!(
            "cargo:warning=fake_process.exe not found — \
             build fake-process first, then rebuild launcher. \
             Using dummy placeholder."
        );
    }

    println!("cargo:rerun-if-changed=build.rs");

    // ── Windows manifest ──────────────────────────────────────────────────────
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
