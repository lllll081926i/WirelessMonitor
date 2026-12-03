//! 表驱动的家族插件：一份代码服务多个 ODM 平台。
//!
//! # 设计
//!
//! [`crate::families`] 描述「哪个 `VID:PID` 属于哪个家族、用哪个解析器」，
//! 本文件负责「怎么收发」——
//! 对每个协议只写一次交互流程，型号表变长不需要改代码。
//!
//! # 与单个型号插件的区别
//!
//! `plugins/dareu_a950.rs` 这类单型号插件保留原有写法（它们有设备特有的
//! 双命令查询、充电位推断等逻辑）；本文件覆盖的是**协议一致、差异只在
//! `VID:PID`** 的家族。

use crate::families::{Family, Proto, Verified, FAMILIES};
use crate::hid::HidCollection;
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};
use crate::probe::{self, Exchange, Outcome};
use crate::proto::{compx17, nordic64, sinowealth, CompxBattery, Reply};

/// Compx 平台的报告号。
const COMPX_REQ_RID: u8 = 0x08;
const COMPX_RESP_RID: u8 = 0x09;

/// 一个家族插件实例。
pub struct FamilyPlugin {
    family: &'static Family,
}

impl FamilyPlugin {
    pub fn new(family: &'static Family) -> Self {
        FamilyPlugin { family }
    }

    /// 该家族的全部可运行插件（跳过尚无解析器的家族）。
    pub fn all() -> Vec<Box<dyn BatteryPlugin>> {
        FAMILIES
            .iter()
            .copied()
            .filter(|f| matches!(f.proto, Proto::Compx17 | Proto::Sinowealth65 | Proto::Nordic64))
            .map(|f| Box::new(FamilyPlugin::new(f)) as Box<dyn BatteryPlugin>)
            .collect()
    }

    /// 找出本家族里能在该批集合上工作的通道。
    fn channel<'a>(&self, collections: &'a [HidCollection]) -> Option<&'a HidCollection> {
        match self.family.proto {
            Proto::Compx17 => collections
                .iter()
                .find(|c| c.usage_page == 0xFF02)
                .or_else(|| collections.iter().find(|c| c.usage_page == 0xFF01)),
            Proto::Sinowealth65 => collections
                .iter()
                .find(|c| c.feat_len >= 65)
                .or_else(|| collections.iter().find(|c| c.is_vendor())),
            Proto::Nordic64 => collections
                .iter()
                .find(|c| c.out_len >= 64)
                .or_else(|| collections.iter().find(|c| c.is_vendor())),
            _ => None,
        }
    }

    /// Compx 需要读写分离的两个集合。
    fn compx_channels<'a>(
        &self,
        collections: &'a [HidCollection],
    ) -> Option<(&'a HidCollection, &'a HidCollection)> {
        let tx = collections.iter().find(|c| c.usage_page == 0xFF02)?;
        let rx = collections
            .iter()
            .find(|c| c.usage_page == 0xFF01)
            .or(Some(tx))?;
        Some((tx, rx))
    }

    fn ask(&self, probe: &Probe<'_>, timeout_ms: u64) -> Option<probe::Response> {
        match self.family.proto {
            Proto::Compx17 => {
                let (tx, rx) = self.compx_channels(probe.collections)?;
                let ex = Exchange::feature_then_input(tx, rx, timeout_ms);
                // 该家族表里登记的都是档位编码的固件（达尔优走专用插件）；
                // 如果某个型号实测是百分比，把它单独拆成专用插件，
                // 而不是把这个 switch 改成猜测。
                let encoding = CompxBattery::Steps;
                Some(probe::transact(
                    &ex,
                    || compx17::build(COMPX_REQ_RID, &[compx17::CMD_BATTERY]).to_vec(),
                    |raw| match compx17::parse_frame(raw, COMPX_RESP_RID) {
                        Some(body) if body.first() == Some(&compx17::CMD_BATTERY) => {
                            compx17::parse_battery(&body, encoding)
                        }
                        _ => Reply::Foreign,
                    },
                ))
            }
            Proto::Sinowealth65 => {
                let coll = self.channel(probe.collections)?;
                let mut ex = Exchange::feature(coll, 0x00, timeout_ms);
                ex.rounds = 2;
                Some(probe::transact(
                    &ex,
                    || sinowealth::build(0x00, sinowealth::CMD_BATTERY).to_vec(),
                    sinowealth::parse,
                ))
            }
            Proto::Nordic64 => {
                let coll = self.channel(probe.collections)?;
                // 有线通道用 0x01 报告号，2.4G 用 0x41。
                // 判据：表里同一家族若同时登记了有线/无线 PID，按 PID 区分；
                // 否则默认按无线，因为绝大多数用户插的是接收器。
                let wireless = self.nordic_wireless(probe.collections);
                let mut ex = Exchange::output(coll, timeout_ms);
                ex.rounds = 2;
                Some(probe::transact(
                    &ex,
                    || nordic64::build(wireless).to_vec(),
                    nordic64::parse,
                ))
            }
            _ => None,
        }
    }

    /// Nordic 帧的报告号：2.4G 用 `0x41`，有线用 `0x01`。
    ///
    /// 表里目前只登记了无线 PID，所以默认无线；
    /// 将来加了有线型号时在这里按 PID 判断。
    fn nordic_wireless(&self, _collections: &[HidCollection]) -> bool {
        true
    }
}

impl BatteryPlugin for FamilyPlugin {
    fn id(&self) -> &'static str {
        self.family.id
    }

    fn display_name(&self) -> &'static str {
        match self.family.models.first() {
            Some(m) => m.name,
            None => self.family.id,
        }
    }

    fn kind(&self) -> Kind {
        self.family.kind
    }

    fn matches(&self, collections: &[HidCollection]) -> bool {
        // 必须同时满足：VID:PID 在表里，且存在能收发厂商命令的集合。
        // 只比 VID:PID 会认领到同一接收器的普通键鼠集合上，读写必然失败。
        collections.iter().any(|c| {
            self.family.claims(c.vid, c.pid) && (c.is_vendor() || c.feat_len >= 65)
        })
    }

    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        let resp = self.ask(probe, 600)?;
        match resp.outcome {
            Outcome::Data(r) => Some(r.online(Some(true))),
            Outcome::Asleep => Some(
                Reading::default()
                    .online(Some(false))
                    .note("设备休眠，按一下键后自动重读"),
            ),
            Outcome::Silence | Outcome::Unavailable => None,
        }
    }

    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        self.ask(probe, 800).and_then(|r| r.raw)
    }
}

/// 给界面的家族说明（`--list` 与 README 共用）。
pub fn describe(family: &Family) -> String {
    let hw = family
        .models
        .iter()
        .filter(|m| m.verified == Verified::Hardware)
        .count();
    format!(
        "{}：{} 个型号（{} 个真机验证）",
        family.id,
        family.models.len(),
        hw
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::{COMPX17, NORDIC64, SINOWEALTH65};

    /// 家族表与单型号插件的 `VID:PID` 不得重叠。
    ///
    /// 重叠时先注册的插件赢，另一份更精确的逻辑就永远不执行。
    /// 这是实际踩过的回归：达尔优同时登记在两处，家族插件抢走后读不到电量。
    #[test]
    fn family_table_does_not_shadow_single_model_plugins() {
        // 单型号插件（plugins/ 目录下）已认领的 VID:PID
        const SINGLE_MODEL: [(u16, u16, &str); 3] = [
            (0x260D, 0x1074, "达尔优 A950"),
            (0x260D, 0x1084, "达尔优 A950 有线"),
            (0x320F, 0x5088, "VGN S99"),
        ];
        for (vid, pid, name) in SINGLE_MODEL {
            if let Some(f) = crate::families::find(vid, pid) {
                panic!("{name}（{vid:04X}:{pid:04X}）被家族 {} 重复认领，会抢掉专用插件", f.id);
            }
        }
    }

    #[test]
    fn family_plugins_cover_the_three_platforms() {
        let list = FamilyPlugin::all();
        let ids: Vec<&str> = list.iter().map(|p| p.id()).collect();
        assert!(ids.contains(&"compx17"));
        assert!(ids.contains(&"sinowealth65"));
        assert!(ids.contains(&"nordic64"));
    }

    #[test]
    fn ids_are_unique_across_plugins() {
        let list = FamilyPlugin::all();
        let mut ids: Vec<&str> = list.iter().map(|p| p.id()).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "插件 id 重复");
    }

    #[test]
    fn describe_mentions_counts() {
        let s = describe(&COMPX17);
        assert!(s.contains("compx17"));
        assert!(s.contains("型号"));
    }

    /// 家族表里的型号数量统计应当与 `describe` 一致。
    #[test]
    fn describe_count_matches_table() {
        for f in [&COMPX17, &SINOWEALTH65, &NORDIC64] {
            let s = describe(f);
            assert!(s.contains(&format!("{} 个型号", f.models.len())));
        }
    }
}
