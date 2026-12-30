//! 内置型号表，顺序决定同一插件内的通道优先级。

use super::{LogicalSpec, PidEntry};
use crate::proto::{CompxEncoding, ProtoKind};
use wmon_core::{Kind, Link};

const fn p(vid: u16, pid: u16, link: Link) -> PidEntry {
    PidEntry { vid, pid, link }
}

/// 全部支持的厂商逻辑设备表（加新设备只需加一条记录）。
pub const SPECS: &[LogicalSpec<'static>] = &[
    // ---- 单型号深度适配（2.4G + 有线自动合并为同一逻辑设备） ----
    LogicalSpec {
        id: "dareu-a950",
        fallback_name: "达尔优 A950 无线鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Percent,
            check_connect: true,
        },
        pids: &[
            p(0x260D, 0x1074, Link::Receiver24G),
            p(0x260D, 0x1084, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "vgn-weisheng",
        fallback_name: "VGN S99 无线键盘",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x320F, 0x5088, Link::Receiver24G),
            p(0x320F, 0x5055, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "gamesir-nova",
        fallback_name: "GameSir 超新星手柄",
        kind: Kind::Gamepad,
        proto: ProtoKind::GameSir,
        pids: &[p(0x3537, 0x0000, Link::Receiver24G)],
    },
    // ---- ODM 公模家族（同型号有线/无线同样自动合并） ----
    LogicalSpec {
        id: "compx-scyrox-v6",
        fallback_name: "Scyrox V6",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF5F4, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-vxe-r1pm",
        fallback_name: "VXE R1 Pro Max",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF58A, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-pulsar-x2v2",
        fallback_name: "Pulsar X2 V2",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x3554, 0xF508, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-ajazz-aj199",
        fallback_name: "AJAZZ AJ199",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[p(0x25A7, 0xFA7C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-redragon-m801p",
        fallback_name: "红龙 M801P",
        kind: Kind::Mouse,
        proto: ProtoKind::Compx17 {
            encoding: CompxEncoding::Steps,
            check_connect: false,
        },
        pids: &[
            p(0x25A7, 0xFA09, Link::Receiver24G),
            p(0x25A7, 0xFA0A, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-glorious-o",
        fallback_name: "Glorious Model O Wireless",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x258A, 0x2022, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-wlmouse-bxm",
        fallback_name: "WLmouse Beast X Max",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x36A7, 0xA880, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-gwolves-8k",
        fallback_name: "G-Wolves 8K",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x33E4, 0x3854, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-lamzu-mayax",
        fallback_name: "LAMZU Maya X",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x373E, 0x001C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-thunderobot-x7s",
        fallback_name: "雷神 X7s Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x3973, 0x0210, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-chaos-m1",
        fallback_name: "CHAOS M1",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x520B, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-chaos-m1p",
        fallback_name: "CHAOS M1 Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x520C, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-rm-mh01",
        fallback_name: "仁魔 SA-MH01",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x232A, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-darmoshark-m3",
        fallback_name: "达摩鲨 M3",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x248A, 0x5C2F, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "nordic-ogm-8k",
        fallback_name: "唯硕 OGM 8K",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[p(0x1915, 0x0728, Link::Receiver24G)],
    },
];
