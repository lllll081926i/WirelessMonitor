fn main() {
    println!("cargo:rerun-if-changed=../../res/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if cfg!(target_os = "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../res/app.ico");
        res.set("FileDescription", "WirelessMonitor Settings");
        res.set("ProductName", "WirelessMonitor");
        res.set("OriginalFilename", "WirelessMonitorSettings.exe");
        let _ = res.compile();
    }
}
