//! 设备插件清单。加一台设备 = 建一个 `plugins/xxx.rs` + 这里登记一行。

pub mod dareu_a950;
pub mod gamesir_nova;
pub mod vgn_s99;

/// 插件模板。
///
/// **故意不写进 `all()`**，所以永远不会被运行；
/// 但它在这里声明，因此每次 `cargo build` 都会被编译检查 ——
/// 公共 API 改了之后模板静默腐烂的问题不会再发生。
pub mod _template;

use crate::plugin::{BatteryPlugin, PluginOption};

pub use dareu_a950::DareuA950;
pub use gamesir_nova::GameSirNova;
pub use vgn_s99::VgnS99;

/// 全部插件的工厂表（编译期注册）。
///
/// 顺序有意义：单型号插件排在前面，它们有更精确的认领条件；
/// 家族插件在后，用 `VID:PID` 表兜底。
pub fn all() -> Vec<Box<dyn BatteryPlugin>> {
    let mut v: Vec<Box<dyn BatteryPlugin>> = vec![
        // 单型号插件（设备有特有逻辑）
        Box::new(DareuA950),
        Box::new(VgnS99),
        Box::new(GameSirNova),
    ];
    // 家族插件（表驱动，一份代码覆盖多个 ODM 平台）
    v.extend(crate::family_plugin::FamilyPlugin::all());
    v
}

/// 全系统「刷新间隔」，单位分钟。0 表示只在此刻刷新一次（不轮询）。
pub const INTERVAL_OPTION: PluginOption =
    PluginOption::checkbox("IntervalMinutes", "刷新间隔（分钟）", false);
