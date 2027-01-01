fn main() {
    println!("cargo:rerun-if-changed=assets/gennium.ico");
    // The lists of the ad blocker are next to Gennium.exe, see src/blocker.rs; so also for `cargo run`.
    println!("cargo:rerun-if-changed=assets/blocker.zip");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::copy("assets/blocker.zip", out.ancestors().nth(3).unwrap().join("blocker.zip")).expect("assets/blocker.zip");
    // Libraries are only taken from the system folder of Windows, never from the folder of the program: next to a file in
    // Downloads anybody could have put one.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc") {
        println!("cargo:rustc-link-arg=/DEPENDENTLOADFLAG:0x800");
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/gennium.ico");
    // Complete PE metadata: antivirus programs misjudge a file with a clear identity (company name, copyright,
    // version) less often than one without.
    res.set("ProductName", "Gennium");
    res.set("FileDescription", "Gennium Browser");
    res.set("CompanyName", "Gennium");
    res.set("LegalCopyright", "Copyright (C) 2026. Apache License 2.0.");
    res.set("OriginalFilename", "Gennium.exe");
    // Application manifest: asInvoker (no admin prompt) plus the list of supported Windows versions. dpiAware is
    // not set here; DPI is still handled in code (main.rs) so that scaling behavior does not change.
    res.set_manifest(&MANIFEST.replace("@VERSION@", env!("CARGO_PKG_VERSION")));
    res.compile().expect("gagal menanam resource ke exe");
}

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="Gennium" version="@VERSION@.0" processorArchitecture="*"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
    <supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>
    <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
    <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
  </application></compatibility>
</assembly>"#;
