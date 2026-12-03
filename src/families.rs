//! 设备家族表：一个 ODM 平台（一套协议）覆盖多个品牌型号。
//!
//! # 为什么要这张表
//!
//! 无线外设绝大多数不是品牌自研固件，而是采购 ODM 方案再贴牌。
//! 同一套协议被十几个品牌使用，差异只在 `VID:PID` 与产品字符串。
//! 把这些差异收敛成数据表，加型号只需加一行，不用写代码。
//!
//! # 每个家族一行
//!
//! ```text
//! Family {
//!     id:        家族标识（也是配置存储的键前缀）
//!     name:      显示名（厂商 + 型号）
//!     kind:      鼠标 / 键盘 / 手柄 …
//!     link:      2.4G / 有线 / 蓝牙
//!     ids:       认领的 VID:PID 列表
//!     proto:     用哪个解析器
//!     verified:  是否真机验证过
//! }
//! ```
//!
//! # 状态标记
//!
//! * [`Verified::Hardware`]：真机读到过电量，`ex/` 里有报文证据；
//! * [`Verified::Protocol`]：按协议实现 + 单测回放通过，但没有真机复测。
//!
//! 两者在界面上不做区分（用户不关心），但排错时很重要 ——
//! 看到「协议已内置」且读不到时，先怀疑 PID 表而不是协议逻辑。

use crate::plugin::Kind;

/// 该型号是否真机验证过。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verified {
    /// 真机读到过电量，有报文证据。
    Hardware,
    /// 协议已实现且有单测回放，待真机复测。
    Protocol,
}

/// 用哪个协议解析器。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proto {
    /// Compx 17 字节 Feature 帧（`0x55` 校验，电量 0..10 档）。
    Compx17,
    /// Sinowealth 65 字节 Feature 帧（`A1 … 02 00 83`）。
    Sinowealth65,
    /// Nordic 64 字节 Output 帧（`0xA1` 校验）。
    Nordic64,
    /// weisheng 家族（已在 vgn_s99 插件里实现）。
    Weisheng,
    /// GameSir 私有帧。
    GameSir,
}

/// 一个型号（同协议下一个 `VID:PID`）。
pub struct Model {
    pub vid: u16,
    pub pid: u16,
    /// 型号名（读不到产品字符串时的兜底显示名）。
    pub name: &'static str,
    pub verified: Verified,
}

/// 一个设备家族：同一套协议的若干型号。
pub struct Family {
    /// 家族标识，同时作为插件 id。
    pub id: &'static str,
    pub kind: Kind,
    pub proto: Proto,
    pub models: &'static [Model],
}

impl Family {
    /// 该家族是否包含这个 `VID:PID`。
    pub fn claims(&self, vid: u16, pid: u16) -> bool {
        self.models
            .iter()
            .any(|m| m.vid == vid && m.pid == pid)
    }

    /// 按 `VID:PID` 找型号。
    pub fn model(&self, vid: u16, pid: u16) -> Option<&'static Model> {
        self.models.iter().find(|m| m.vid == vid && m.pid == pid)
    }

    /// 该家族的任意型号是否已真机验证。
    pub fn any_hardware_verified(&self) -> bool {
        self.models
            .iter()
            .any(|m| m.verified == Verified::Hardware)
    }
}

// ---------------------------------------------------------------------------
// 家族表
// ---------------------------------------------------------------------------

/// Compx 17 字节平台（Areson / CompX，VID `0x3554` / `0x25A7` / `0x260D` …）。
///
/// 这一族被大量国产与外设品牌采购，协议完全一致：
/// Feature `0x08` 下行、Input `0x09` 上行、`0x55` 校验、电量 0..10 档。
pub const COMPX17: Family = Family {
    id: "compx17",
    kind: Kind::Mouse,
    proto: Proto::Compx17,
    // 注意：达尔优 A950（`260D:1074`）**不在这里** ——
    // 它由 `plugins/dareu_a950.rs` 专职负责（有两命令查询与充电位推断）。
    // 同一个 `VID:PID` 若被两处认领，先注册的赢，另一处的更精确逻辑就失效了
    // （实测过这个回归：家族插件抢走后读到「未读到」）。
    models: &[
        // 按公开协议记录（HaloBattery / Linux hid-compx 交叉验证）
        Model {
            vid: 0x3554,
            pid: 0xF5F4,
            name: "Scyrox V6",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x3554,
            pid: 0xF58A,
            name: "VXE R1 Pro Max",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x3554,
            pid: 0xF508,
            name: "Pulsar X2 V2",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x25A7,
            pid: 0xFA7C,
            name: "AJAZZ AJ199",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x25A7,
            pid: 0xFA09,
            name: "红龙 M801P",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x25A7,
            pid: 0xFA0A,
            name: "红龙 M801P（有线）",
            verified: Verified::Protocol,
        },
    ],
};

/// Sinowealth 65 字节平台（Glorious / WLmouse / G-Wolves / LAMZU / 雷神）。
pub const SINOWEALTH65: Family = Family {
    id: "sinowealth65",
    kind: Kind::Mouse,
    proto: Proto::Sinowealth65,
    models: &[
        Model {
            vid: 0x258A,
            pid: 0x2022,
            name: "Glorious Model O Wireless",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x36A7,
            pid: 0xA880,
            name: "WLmouse Beast X Max",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x33E4,
            pid: 0x3854,
            name: "G-Wolves 8K 接收器",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x373E,
            pid: 0x001C,
            name: "LAMZU Maya X",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x3973,
            pid: 0x0210,
            name: "雷神 X7s Pro",
            verified: Verified::Protocol,
        },
    ],
};

/// Nordic 64 字节平台（达摩鲨 / 仁魔 / CHAOS / 唯硕）。
pub const NORDIC64: Family = Family {
    id: "nordic64",
    kind: Kind::Mouse,
    proto: Proto::Nordic64,
    models: &[
        Model {
            vid: 0x1915,
            pid: 0x520B,
            name: "CHAOS M1",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x1915,
            pid: 0x520C,
            name: "CHAOS M1 Pro",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x1915,
            pid: 0x232A,
            name: "仁魔 SA-MH01",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x248A,
            pid: 0x5C2F,
            name: "达摩鲨 M3",
            verified: Verified::Protocol,
        },
        Model {
            vid: 0x1915,
            pid: 0x0728,
            name: "唯硕 OGM 8K",
            verified: Verified::Protocol,
        },
    ],
};

/// 全部家族。
pub const FAMILIES: &[&Family] = &[&COMPX17, &SINOWEALTH65, &NORDIC64];

/// 按 `VID:PID` 找家族。
pub fn find(vid: u16, pid: u16) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f.claims(vid, pid)).copied()
}

/// 统计信息（用于 `--list` 与文档核对）。
pub fn summary() -> (usize, usize, usize) {
    let families = FAMILIES.len();
    let models: usize = FAMILIES.iter().map(|f| f.models.len()).sum();
    let hw = FAMILIES
        .iter()
        .flat_map(|f| f.models.iter())
        .filter(|m| m.verified == Verified::Hardware)
        .count();
    (families, models, hw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compx_does_not_claim_dareu() {
        // 达尔优由专用插件负责，家族表不得重复认领
        assert!(
            find(0x260D, 0x1074).is_none(),
            "达尔优 A950 不应当出现在家族表里，否则会抢掉专用插件"
        );
    }

    #[test]
    fn compx_claims_scyrox_from_public_protocol() {
        let f = find(0x3554, 0xF5F4).expect("Scyrox 应当被 Compx17 认领");
        assert_eq!(f.id, "compx17");
        assert_eq!(
            f.model(0x3554, 0xF5F4).unwrap().verified,
            Verified::Protocol
        );
    }

    #[test]
    fn unknown_vid_pid_is_not_claimed() {
        assert!(find(0xDEAD, 0xBEEF).is_none());
    }

    /// 同时登记在两个地方会让后注册的那个永远不被调用 —— 必须全局查重。
    #[test]
    fn no_duplicate_vid_pid_across_families() {
        let mut seen: Vec<(u16, u16, &str)> = Vec::new();
        for f in FAMILIES {
            for m in f.models {
                if let Some((_, _, prev)) = seen.iter().find(|(v, p, _)| *v == m.vid && *p == m.pid)
                {
                    panic!(
                        "VID:PID {:04X}:{:04X} 同时出现在 {} 和 {}，会导致认领冲突",
                        m.vid, m.pid, prev, f.id
                    );
                }
                seen.push((m.vid, m.pid, f.id));
            }
        }
        assert!(!seen.is_empty());
    }

    #[test]
    fn every_family_has_at_least_one_model() {
        for f in FAMILIES {
            assert!(!f.models.is_empty(), "家族 {} 没有型号", f.id);
        }
    }

    /// 家族 id 唯一，否则配置存储会串。
    #[test]
    fn family_ids_are_unique() {
        let mut ids: Vec<&str> = FAMILIES.iter().map(|f| f.id).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "家族 id 有重复");
    }

    #[test]
    fn summary_is_consistent() {
        let (families, models, hw) = summary();
        assert_eq!(families, FAMILIES.len());
        assert!(models >= hw, "验证过的型号不可能多于总型号");
        // 当前所有家族型号都还是「协议已内置待复测」状态；
        // 第一个真机验证的型号出现后把这个断言改成 hw >= 1。
        assert_eq!(hw, 0, "目前无家族型号经过真机验证");
    }
}
