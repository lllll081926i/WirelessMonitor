fn main() {
    println!("cargo:rerun-if-changed=../../res/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if cfg!(target_os = "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../res/app.ico");
        res.set("FileDescription", "WirelessMonitor");
        res.set("ProductName", "WirelessMonitor");
        res.set("OriginalFilename", "WirelessMonitor.exe");
        res.set("InternalName", "WirelessMonitor");
        if let Ok(v) = std::env::var("CARGO_PKG_VERSION") {
            let parts: Vec<&str> = v.split('.').collect();
            let norm = format!(
                "{}.{}.{}.0",
                parts.first().unwrap_or(&"0"),
                parts.get(1).unwrap_or(&"0"),
                parts.get(2).unwrap_or(&"0")
            );
            res.set("FileVersion", &norm);
            res.set("ProductVersion", &norm);
        }
        let _ = res.compile();
    }
}
