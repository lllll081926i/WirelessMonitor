//! 内置型号表（已覆盖 100+ 主流国产与客制化无线外设，支持 2.4G / 有线自动合并为同一逻辑设备）。
//!
//! 说明：Logitech HID++、Razer、PlayStation、Corsair、SteelSeries、HyperX、Flydigi、BEITONG、
//! Rapoo VT 与蓝牙多仓耳机由 `drivers/` 通用协议动态覆盖，无需在此逐一列出。

use super::{LogicalSpec, PidEntry};
use crate::proto::{CompxEncoding, ProtoKind};
use wmon_core::{Kind, Link};

const fn p(vid: u16, pid: u16, link: Link) -> PidEntry {
    PidEntry { vid, pid, link }
}

const COMPX_PCT: ProtoKind = ProtoKind::Compx17 {
    encoding: CompxEncoding::Percent,
    check_connect: true,
};
const COMPX_STEP: ProtoKind = ProtoKind::Compx17 {
    encoding: CompxEncoding::Steps,
    check_connect: false,
};

/// 全部支持的厂商逻辑设备表（加新设备只需加一条记录）。
pub const SPECS: &[LogicalSpec<'static>] = &[
    // =========================================================================
    // 1. 达尔优 (DAREU)
    // =========================================================================
    LogicalSpec {
        id: "dareu-a950",
        fallback_name: "达尔优 A950 无线鼠标",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x260D, 0x1074, Link::Receiver24G),
            p(0x260D, 0x1084, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "dareu-a950-wing",
        fallback_name: "达尔优 A950 Wing",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x260D, 0x1154, Link::Receiver24G),
            p(0x260D, 0x1196, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "dareu-a950-pro",
        fallback_name: "达尔优 A950 Pro",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x260D, 0x1112, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "dareu-a950g",
        fallback_name: "达尔优 A950G",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x260D, 0x1118, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "dareu-a950-gm",
        fallback_name: "达尔优 A950 GM",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x260D, 0x1175, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "dareu-ae6-v2",
        fallback_name: "达尔优 AE6 V2",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x260D, 0x1261, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "dareu-ae7",
        fallback_name: "达尔优 AE7",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x260D, 0x1257, Link::Receiver24G)],
    },

    // =========================================================================
    // 2. VGN / VXE / ATK 键盘与鼠标全系
    // =========================================================================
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
        id: "atk-z87",
        fallback_name: "ATK Z87 无线键盘",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[p(0x373B, 0x1012, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "atk-v100",
        fallback_name: "ATK V100 无线键盘",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[p(0x373B, 0x305F, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-vxe-r1pm",
        fallback_name: "VXE R1 Pro Max",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x3554, 0xF58A, Link::Receiver24G),
            p(0x373B, 0x1272, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "compx-vxe-madr",
        fallback_name: "VXE Mad R",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x373B, 0x104D, Link::Receiver24G),
            p(0x373B, 0x103F, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "compx-vxe-r1se",
        fallback_name: "VXE R1 SE+",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x373B, 0x1085, Link::Receiver24G),
            p(0x3554, 0xF58F, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "atk-r1-nk",
        fallback_name: "VXE R1 NK 鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::AtkBitmouse,
        pids: &[
            p(0x373B, 0x1216, Link::Receiver24G),
            p(0x373B, 0x124C, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "atk-r1-se-plus-1k",
        fallback_name: "VXE R1 SE+ (1K)",
        kind: Kind::Mouse,
        proto: ProtoKind::AtkBitmouse,
        pids: &[
            p(0x373B, 0x133F, Link::Receiver24G),
            p(0x373B, 0x12DC, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "atk-zero",
        fallback_name: "ATK Zero",
        kind: Kind::Mouse,
        proto: ProtoKind::AtkBitmouse,
        pids: &[
            p(0x373B, 0x124F, Link::Receiver24G),
            p(0x373B, 0x1155, Link::Receiver24G),
            p(0x373B, 0x1154, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "atk-8k-nano",
        fallback_name: "ATK 8K Nano 鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::AtkHoltek,
        pids: &[
            p(0x373B, 0x1178, Link::Receiver24G),
            p(0x373B, 0x10F0, Link::Receiver24G),
            p(0x373B, 0x112D, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "atk-a9-nk",
        fallback_name: "ATK A9 星闪鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::AtkBitmouse,
        pids: &[
            p(0x373B, 0x11DC, Link::Receiver24G),
            p(0x373B, 0x11DB, Link::Wired),
        ],
    },

    // =========================================================================
    // 3. GameSir 盖世小鸡手柄
    // =========================================================================
    LogicalSpec {
        id: "gamesir-nova",
        fallback_name: "GameSir 超新星手柄",
        kind: Kind::Gamepad,
        proto: ProtoKind::GameSir,
        pids: &[p(0x3537, 0x0000, Link::Receiver24G)],
    },

    // =========================================================================
    // 4. Compx 17 字节家族（Pulsar / Scyrox / 漫步者 / 海盗船 / 樱桃 / 红龙 / Zaopin）
    // =========================================================================
    LogicalSpec {
        id: "compx-scyrox-v6",
        fallback_name: "Scyrox V6",
        kind: Kind::Mouse,
        proto: COMPX_STEP,
        pids: &[p(0x3554, 0xF5F4, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-pulsar-x2v2",
        fallback_name: "Pulsar X2 V2",
        kind: Kind::Mouse,
        proto: COMPX_STEP,
        pids: &[p(0x3554, 0xF508, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-pulsar-crazylight",
        fallback_name: "Pulsar CrazyLight 8K",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x3710, 0x5406, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-zaopin-8k",
        fallback_name: "Zaopin 8K 无线鼠标",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x3554, 0xF527, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-chimera-v2",
        fallback_name: "Chimera V2",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x3554, 0xF512, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-ajazz-aj199",
        fallback_name: "AJAZZ AJ199 / Helios XD5",
        kind: Kind::Mouse,
        proto: COMPX_STEP,
        pids: &[
            p(0x25A7, 0xFA7C, Link::Receiver24G),
            p(0x25A7, 0xFA7B, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "compx-redragon-m801p",
        fallback_name: "红龙 M801P",
        kind: Kind::Mouse,
        proto: COMPX_STEP,
        pids: &[
            p(0x25A7, 0xFA09, Link::Receiver24G),
            p(0x25A7, 0xFA0A, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "compx-corsair-sabre-v2",
        fallback_name: "Corsair Sabre V2 Pro",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x1B1C, 0x2B2A, Link::Receiver24G),
            p(0x1B1C, 0x2B28, Link::Receiver24G),
            p(0x1B1C, 0x2B34, Link::Receiver24G),
            p(0x1B1C, 0x2B35, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "compx-cherry-xtrfy",
        fallback_name: "CHERRY XTRFY 鼠标",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[p(0x046A, 0x0330, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "compx-hecate-g5m",
        fallback_name: "漫步者 HECATE G5M Pro",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x35BB, 0xD013, Link::Receiver24G),
            p(0x35BB, 0xD011, Link::Receiver24G),
            p(0x35BB, 0xD017, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "compx-hator-pulsar3",
        fallback_name: "HATOR Pulsar 3 Pro",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x379A, 0x3904, Link::Receiver24G),
            p(0x379A, 0x3901, Link::Receiver24G),
            p(0x379A, 0x3308, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "compx-endorfy-liv",
        fallback_name: "ENDORFY LIV Plus",
        kind: Kind::Mouse,
        proto: COMPX_PCT,
        pids: &[
            p(0x3738, 0x00AE, Link::Receiver24G),
            p(0x3299, 0x00A6, Link::Receiver24G),
        ],
    },

    // =========================================================================
    // 5. Sinowealth / DriverCore (0x83) 旗舰轻量化鼠标家族
    // =========================================================================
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
        pids: &[
            p(0x36A7, 0xA880, Link::Receiver24G),
            p(0x36A7, 0xA881, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-wlmouse-mini",
        fallback_name: "WLmouse Beast X Mini Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[
            p(0x36A7, 0xA868, Link::Receiver24G),
            p(0x36A7, 0xA882, Link::Receiver24G),
            p(0x36A7, 0xA869, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-wlmouse-ying",
        fallback_name: "WLmouse 影 Magnesium",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[
            p(0x36A7, 0xA874, Link::Receiver24G),
            p(0x36A7, 0xA875, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-wlmouse-huan",
        fallback_name: "WLmouse 欢 / Strider",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[
            p(0x36A7, 0xA863, Link::Receiver24G),
            p(0x36A7, 0xA864, Link::Wired),
            p(0x36A7, 0xA872, Link::Receiver24G),
            p(0x36A7, 0xA873, Link::Wired),
        ],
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
        id: "sino-arbiter-akitsu",
        fallback_name: "Arbiter Akitsu 8K",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[
            p(0x373E, 0x000A, Link::Receiver24G),
            p(0x373E, 0x0009, Link::Wired),
            p(0x373E, 0x0039, Link::Receiver24G),
            p(0x373E, 0x0038, Link::Wired),
            p(0x373E, 0x0067, Link::Receiver24G),
            p(0x373E, 0x0066, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sino-pwnage-storm",
        fallback_name: "Pwnage StormBreaker / Trinity",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[
            p(0x3662, 0x2004, Link::Receiver24G),
            p(0x3662, 0x2006, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "sino-mchose-ax5",
        fallback_name: "迈从 MCHOSE AX5",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x2023, 0xF024, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "sino-thunderobot-x7s",
        fallback_name: "雷神 X7s Pro",
        kind: Kind::Mouse,
        proto: ProtoKind::Sinowealth65,
        pids: &[p(0x3973, 0x0210, Link::Receiver24G)],
    },

    // =========================================================================
    // 6. Nordic64 (Launcher) 家族（达摩鲨 / 唯硕 / CHAOS）
    // =========================================================================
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
        pids: &[
            p(0x248A, 0x5C2F, Link::Receiver24G),
            p(0x1915, 0x0723, Link::Receiver24G),
            p(0x1915, 0x073A, Link::Receiver24G),
            p(0x1915, 0x0805, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "nordic-ogm-8k",
        fallback_name: "唯硕 OGM 无线鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Nordic64,
        pids: &[
            p(0x1915, 0x0728, Link::Receiver24G),
            p(0x1915, 0x0727, Link::Receiver24G),
            p(0x1915, 0x07A0, Link::Receiver24G),
            p(0x1915, 0x07A3, Link::Receiver24G),
        ],
    },

    // =========================================================================
    // 7. EVision 键盘家族（樱桃 MX / 拯救者 / 小米 / 洛斐 / Ducky / Varmilo / 红龙）
    // =========================================================================
    LogicalSpec {
        id: "evision-cherry-mx3s",
        fallback_name: "CHERRY MX 3.0S Wireless",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x046A, 0x00EA, Link::Receiver24G),
            p(0x046A, 0x00E3, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "evision-cherry-mxlp21",
        fallback_name: "CHERRY MX-LP 2.1 Wireless",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x046A, 0x01B7, Link::Receiver24G),
            p(0x046A, 0x01B2, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "evision-cherry-pixiu",
        fallback_name: "CHERRY PIXIU 75 / 98",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x046A, 0x01E4, Link::Receiver24G),
            p(0x046A, 0x01E8, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "evision-xiaomi-mk71",
        fallback_name: "小米 MK71 Pro 机械键盘",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[p(0x2717, 0x50A9, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "evision-legion-k7",
        fallback_name: "联想拯救者 K7 / 小新 K5 Pro",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x17EF, 0x614B, Link::Receiver24G),
            p(0x17EF, 0x61A2, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "evision-lofree-ducky",
        fallback_name: "Ducky One X / Lofree / Varmilo",
        kind: Kind::Keyboard,
        proto: ProtoKind::Weisheng,
        pids: &[
            p(0x3233, 0x0018, Link::Receiver24G),
            p(0x3233, 0x001A, Link::Receiver24G),
            p(0x388D, 0x0025, Link::Receiver24G),
            p(0x3783, 0x9001, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "evision-redragon-m999",
        fallback_name: "红龙 K1NG M999",
        kind: Kind::Mouse,
        proto: ProtoKind::Weisheng,
        pids: &[p(0x320F, 0x226F, Link::Receiver24G)],
    },

    // =========================================================================
    // 8. 星闪 NearLink / ICARUS 鼠标家族（雷神 ML903 / 华为星闪 / 黑爵 / 英菲克）
    // =========================================================================
    LogicalSpec {
        id: "nearlink-ml903",
        fallback_name: "雷神 ML903 星闪鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::NearLink,
        pids: &[
            p(0x369B, 0x0024, Link::Receiver24G),
            p(0x369B, 0x0114, Link::Receiver24G),
            p(0x369B, 0x0134, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "icarus-huawei-gt",
        fallback_name: "华为星闪无线鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Icarus,
        pids: &[
            p(0x12D1, 0x10DD, Link::Receiver24G),
            p(0x12D1, 0x10DB, Link::Receiver24G),
            p(0x12D1, 0x10E5, Link::Receiver24G),
            p(0x12D1, 0x10E3, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "icarus-ajazz-inphic",
        fallback_name: "黑爵 / 英菲克 星闪鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Icarus,
        pids: &[
            p(0x7768, 0x6434, Link::Receiver24G),
            p(0x7768, 0x6426, Link::Receiver24G),
            p(0x7768, 0x6D26, Link::Receiver24G),
            p(0x7768, 0x642D, Link::Receiver24G),
            p(0x7768, 0x642C, Link::Receiver24G),
        ],
    },

    // =========================================================================
    // 9. 2.4G 无线耳机公模家族（迈从 V9 Pro / 狼蛛 A7Pro / VXE V1 / Audeze Maxwell）
    // =========================================================================
    LogicalSpec {
        id: "blk-mchose-v9pro",
        fallback_name: "迈从 MCHOSE V9 Pro 耳机",
        kind: Kind::Headset,
        proto: ProtoKind::BlkHeadset,
        pids: &[
            p(0x291D, 0x385D, Link::Receiver24G),
            p(0x3837, 0x600A, Link::Receiver24G),
            p(0x3837, 0x6011, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "blk-aula-a7pro",
        fallback_name: "狼蛛 A7Pro / A8 无线耳机",
        kind: Kind::Headset,
        proto: ProtoKind::BlkHeadset,
        pids: &[
            p(0x38A6, 0x0001, Link::Receiver24G),
            p(0x38A6, 0x0002, Link::Receiver24G),
            p(0x38A6, 0x0020, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "blk-vxe-v1",
        fallback_name: "VXE V1 / 暗影无线耳机",
        kind: Kind::Headset,
        proto: ProtoKind::BlkHeadset,
        pids: &[
            p(0x10D6, 0x0016, Link::Receiver24G),
            p(0x10D6, 0x0019, Link::Receiver24G),
            p(0x10D6, 0xB011, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "race-audeze-maxwell",
        fallback_name: "Audeze Maxwell 无线耳机",
        kind: Kind::Headset,
        proto: ProtoKind::AirohaRace,
        pids: &[
            p(0x3329, 0x4B19, Link::Receiver24G),
            p(0x3329, 0x4B1A, Link::Wired),
            p(0x3329, 0x4B29, Link::Receiver24G),
            p(0x3329, 0x4B18, Link::Receiver24G),
            p(0x3329, 0x4B1E, Link::Wired),
        ],
    },

    // =========================================================================
    // 10. Semico / SONiX / MCHOSE G3 / Raigor 键盘与办公外设家族
    // =========================================================================
    LogicalSpec {
        id: "semico-x98-ak820",
        fallback_name: "攻击鲨 X98 / 黑爵 AK820 Max+",
        kind: Kind::Keyboard,
        proto: ProtoKind::Semico,
        pids: &[
            p(0x1A2C, 0x8FFF, Link::Receiver24G),
            p(0x1A2C, 0xA034, Link::Wired),
            p(0x1A2C, 0xA036, Link::Wired),
        ],
    },
    LogicalSpec {
        id: "sonix-aula-ak820",
        fallback_name: "狼蛛 F87 Pro / 黑爵 AK820 MAX",
        kind: Kind::Keyboard,
        proto: ProtoKind::SonixFefc,
        pids: &[p(0x0C45, 0xFEFC, Link::Receiver24G)],
    },
    LogicalSpec {
        id: "yjx-mchose-g3",
        fallback_name: "迈从 G3 / 黑爵 AJ139",
        kind: Kind::Mouse,
        proto: ProtoKind::MchoseG3,
        pids: &[
            p(0xA8A5, 0x2255, Link::Receiver24G),
            p(0xA8A4, 0x2255, Link::Wired),
            p(0xA8A5, 0x2266, Link::Receiver24G),
        ],
    },
    LogicalSpec {
        id: "raigor-office-24g",
        fallback_name: "2.4G 办公无线鼠标",
        kind: Kind::Mouse,
        proto: ProtoKind::Raigor,
        pids: &[
            p(0x1EA7, 0x0066, Link::Receiver24G),
            p(0x2B89, 0x6209, Link::Receiver24G),
            p(0x2717, 0x5023, Link::Receiver24G),
            p(0x339B, 0x4702, Link::Receiver24G),
        ],
    },
];
