//! 设备插件注册表。
//!
//! # 加一台设备
//!
//! 1. 复制 `_template.rs` 为 `src/plugins/<你的设备>.rs`，照注释填空；
//! 2. 在下面 `all()` 里加一行 `Box::new(YourDevice)`。
//!
//! 这里没有配置文件、没有动态加载 —— 编译期注册，加插件就是加模块。
//!
//! # 编写规范
//!
//! * `id()` 全局唯一，只用小写字母/数字/连字符；它同时是本地配置的键，
//!   改名会让用户已有的「显示/隐藏」开关失效。
//! * `matches()` 必须同时校验 `usage_page` 与 `usage`，只比 VID/PID 会认领错集合。
//! * `poll()` 只发查询命令，单次不超过 2 秒，句柄用完即关。
//! * 应答解析只认自己的帧，很多设备空闲时会持续推送噪声帧。
//! * 协议没有充电位时，在 `charging()` 里按连接方式推断。

pub mod dareu_a950;
pub mod gamesir_nova;
pub mod vgn_s99;

// 模板不参与编译，留作参考：`mod _template;` 解开注释即可启用。
// mod _template;

use crate::plugin::BatteryPlugin;

pub use dareu_a950::DareuA950;
pub use gamesir_nova::GameSirNova;
pub use vgn_s99::VgnS99;

/// 全部插件的工厂表（编译期注册）。
///
/// 顺序不影响任务栏排序 —— 排序由设备的 `kind()` 决定。
pub fn all() -> Vec<Box<dyn BatteryPlugin>> {
    vec![Box::new(DareuA950), Box::new(VgnS99), Box::new(GameSirNova)]
}
