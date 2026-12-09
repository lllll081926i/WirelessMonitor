//! WirelessMonitor 原生 GPUI 设置中心入口。
//!
//! 按需由后台守护进程拉起；关闭设置窗口后立即退出整个进程，
//! 操作系统 100% 回收全部 RAM / VRAM / DirectX 上下文，实现平时 0 占用。

#![windows_subsystem = "windows"]

mod app;
mod ipc_client;
mod theme;
mod vectors;

use gpui::{
    px, size, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};

fn main() {
    Application::new().run(|cx| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(920.0), px(716.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Wireless Monitor".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(780.0), px(540.0))),
            ..Default::default()
        };

        if let Err(e) = cx.open_window(options, |_, cx| cx.new(app::SettingsApp::new)) {
            eprintln!("无法打开 GPUI 设置窗口: {e:?}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}
