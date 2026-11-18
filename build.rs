//! 构建脚本：把 `res/app.ico` 编进 exe 作为程序图标，并写入版本信息。

fn main() {
    println!("cargo:rerun-if-changed=res/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if cfg!(target_os = "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("res/app.ico");
        res.set("FileDescription", "无线设备电量");
        res.set("ProductName", "无线设备电量");
        res.set("OriginalFilename", "WirelessMonitor.exe");
        res.set("InternalName", "WirelessMonitor");
        res.set("LegalCopyright", "");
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
