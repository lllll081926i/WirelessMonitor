//! 按设备名识别电台/音箱的类型与形状。
//!
//! 蓝牙设备上报的名字往往就是型号（`WH-1000XM5`、`FreeBuds Pro 5`、`JBL Flip 6`），
//! 型号命名有很强的规律，比 Class of Device 准得多——尤其是入耳 / 头戴这种
//! CoD 根本区分不了的差别。
//!
//! 表里的特征来自各家官网的产品线命名：
//! * 索尼 `WH-`（头戴）/ `WF-`（真无线）/ `WI-`（颈挂）/ `LinkBuds`（开放式）/
//!   `INZONE`（游戏）/ `SRS-`、`HT-`（音箱、回音壁）
//! * 华为 `FreeBuds` / `FreeClip` / `FreeArc` / `FreeLace`，`Sound Joy` 音箱
//! * 漫步者 `NeoBuds` / `LolliPods` / `EvoBuds` / `JoyBuds`（TWS）、`W820NB` 等 `W` 系头戴、
//!   `G` 系电竞、`ComfoClip` 耳夹、`R/S/MR` 桌面音箱
//! * 万魔 `ComfoBuds` / `PistonBuds` / `ColorBuds` / `EVO` / `Aero`（TWS）、`SonoFlow`（头戴）
//! * 手机厂：三星 `Galaxy Buds`、小米/红米 `Buds`、OPPO `Enco`、vivo `TWS`、
//!   荣耀 `Earbuds`、realme `Buds`、一加 `Buds`、谷歌 `Pixel Buds`、苹果 `AirPods`
//! * 游戏：`Arctis`、`Cloud`、`Kraken`、`BlackShark`、`Barracuda`、`Virtuoso`、`Void`、
//!   `HS80`、`G733/G Pro`、`Astro`、`Quantum`、`ROG Delta`、`Stealth`、`MMX`、`Maxwell`
//! * 音箱：`SoundLink`、`Flip/Charge/Go/Xtreme/Boombox/PartyBox`、`Emberton/Willen/Stanmore`、
//!   `Beosound`、`HomePod`、`小爱`、`天猫精灵`
//!
//! 匹配规则见 [`hit`]：短词按整词比，长词按子串比，含空格/连字符/中文的按子串比，
//! 这样 `buds` 不会命中 `freebuds` 之外的噪音，`ear` 也不会命中 `gear`。

use crate::plugin::{Form, Kind};

/// 头戴式里需要抢在「入耳」判断之前排除的例外（名字里同时带 TWS 词的型号）。
const HEADPHONE_FIRST: &[&str] = &[
    "airpods max",
    "beats studio pro",
    "beats studio3",
    "beats solo",
    "jabra elite 45h",
];

/// 入耳 / 真无线 / 耳夹 / 颈挂。
const EARBUDS: &[&str] = &[
    // 通用词
    "buds",
    "earbud",
    "earbuds",
    "tws",
    "true wireless",
    "in-ear",
    "earphone",
    "earphones",
    "真无线",
    "入耳",
    "耳夹",
    "半入耳",
    "豆",
    // 索尼
    "wf-",
    "wi-",
    "linkbuds",
    // 华为 / 荣耀
    "freebuds",
    "freeclip",
    "freearc",
    "freelace",
    "earbuds x",
    // 三星 / 谷歌 / 苹果 / 一加 / realme / 小米 / OPPO / vivo
    "galaxy buds",
    "pixel buds",
    "airpods",
    "oneplus buds",
    "nord buds",
    "realme buds",
    "redmi buds",
    "xiaomi buds",
    "小米 buds",
    "enco",
    "vivo tws",
    "iqoo tws",
    // 漫步者 / 万魔 / 声阔 / 倍思 / QCY / 南卡 / 黑鲨
    "neobuds",
    "lollipods",
    "evobuds",
    "joybuds",
    "comfo",
    "xclip",
    "tws1",
    "tws2",
    "tws3",
    "w240tn",
    "comfobuds",
    "pistonbuds",
    "colorbuds",
    "1more evo",
    "1more aero",
    "1more neo",
    "liberty",
    "soundcore space a",
    "soundcore sleep",
    "life p",
    "bowie",
    "aequr",
    "airnora",
    "qcy",
    "haylou",
    "soundpeats",
    "nank",
    "南卡",
    // 国产 HiFi（弱水时砂 / 水月雨 / 兴戈 / 天使吉米 …）
    "earfree",
    "openfree",
    "space travel",
    "太空漫游",
    "nekocake",
    "golden ages",
    "moondrop",
    "水月雨",
    "roseselsa",
    "弱水时砂",
    "tanchjim",
    "天使吉米",
    "simgot",
    "兴戈",
    // 日美欧
    "quietcomfort earbuds",
    "qc earbuds",
    "qc ultra earbuds",
    "soundsport",
    "momentum true wireless",
    "cx plus",
    "cx true",
    "ie 100",
    "ie 200",
    "ie 300",
    "beoplay ex",
    "beoplay e8",
    "beoplay eleven",
    "pi5",
    "pi7",
    "pi8",
    "jabra elite",
    "ath-sq1tw",
    "ath-cks",
    "beats fit",
    "beats studio buds",
    "powerbeats",
    "gamebuds",
    "inzone buds",
    "rog cetra",
    "stealth 600 gen", // Turtle Beach 的入耳款少见，主要还是头戴，留作提醒
];

/// 带麦克风的耳麦：游戏、办公、通话。
const HEADSETS: &[&str] = &[
    "headset",
    "耳麦",
    "游戏耳机",
    "电竞",
    "通话",
    "会议",
    "麦克风",
    "gaming headset",
    // 游戏品牌产品线
    "arctis",
    "cloud",
    "cloudx",
    "stinger",
    "kraken",
    "blackshark",
    "barracuda",
    "thresher",
    "virtuoso",
    "void",
    "hs65",
    "hs70",
    "hs80",
    "g733",
    "g535",
    "g435",
    "g pro",
    "g325",
    "astro",
    "a40",
    "a50",
    "stealth",
    "recon",
    "jbl quantum",
    "inzone h",
    "rog delta",
    "rog strix",
    "maxwell",
    "penrose",
    "mmx",
    "gsp",
    "game one",
    "game zero",
    "evolve",
    "voyager",
    "blackwire",
    "encorepro",
    "lifechat",
    "xiberia",
    "西伯利亚",
    "somic",
    "硕美科",
    "hecate",
    "黑鲨",
    "红魔",
];

/// 头戴式（包耳 / 压耳 / 开放式 / 骨传导）。
const HEADPHONES: &[&str] = &[
    "headphone",
    "headphones",
    "over-ear",
    "on-ear",
    "头戴",
    "包耳",
    "压耳",
    // 索尼
    "wh-",
    "mdr-",
    "ult wear",
    // 森海 / 拜雅 / 舒尔 / AKG / 铁三角
    "momentum 4",
    "momentum 3",
    "accentum",
    "hd 4",
    "hd 5",
    "hd 6",
    "hd 8",
    "dt 7",
    "dt 9",
    "amiron",
    "aventho",
    "aonic 50",
    "srh",
    "k371",
    "k361",
    "ath-m",
    "ath-sr",
    // 苹果 / Beats
    "airpods max",
    "studio pro",
    "beats solo",
    // B&O / B&W / Marshall / Focal / Audeze
    "beoplay h",
    "beoplay portal",
    "px7",
    "px8",
    "major",
    "monitor ii",
    "mid anc",
    "bathys",
    "elegia",
    // 韶音 / 开放式
    "openrun",
    "openfit",
    "opencomm",
    "openswim",
    "shokz",
    "aftershokz",
    "骨传导",
    "开放式",
    // 漫步者 / 万魔 / 声阔
    "w820nb",
    "w830nb",
    "wh950nb",
    "stax spirit",
    "sonoflow",
    "hc905",
    "life q",
    "space q",
    "space one",
    // 办公 / 通用
    "zone 3",
    "zone vibe",
    "surface headphone",
    "bose 700",
    "qc45",
    "qc35",
    "quietcomfort",
];

/// 音箱、回音壁、智能音箱。
const SPEAKERS: &[&str] = &[
    "speaker",
    "speakers",
    "soundbar",
    "sound bar",
    "音箱",
    "音响",
    "回音壁",
    "智能音箱",
    // 索尼
    "srs-",
    "ht-a",
    "ht-s",
    "ht-b",
    "ult field",
    // JBL
    "jbl flip",
    "jbl charge",
    "jbl go",
    "jbl xtreme",
    "jbl boombox",
    "jbl partybox",
    "jbl pulse",
    "jbl bar",
    "jbl authentics",
    // Bose / Marshall / Harman Kardon / B&O / Sonos
    "soundlink",
    "home speaker",
    "emberton",
    "willen",
    "stanmore",
    "acton",
    "kilburn",
    "middleton",
    "woburn",
    "stockwell",
    "onyx",
    "go+play",
    "citation",
    "beosound",
    "beolit",
    "sonos",
    "roam",
    "era 100",
    "era 300",
    // 智能音箱
    "homepod",
    "nest audio",
    "echo",
    "小爱",
    "小度",
    "天猫精灵",
    "sound joy",
    "sound x",
    // 桌面音箱
    "r1000",
    "r1700",
    "r1280",
    "s3000",
    "s880",
    "mr4",
    "soundcore motion",
    "soundcore boom",
    "soundcore rave",
    "soundcore select",
    "stormbox",
    "phantom",
];

/// 蓝牙解码耳放、小尾巴这类「有电量但不是耳机」的设备，别硬套耳机图标。
const NOT_HEADSET: &[&str] = &[
    "btr3", "btr5", "btr7", "btr13", "btr15", "btr17", "q5s", "耳放", "解码器",
];

/// 品牌兜底：型号看不出佩戴形态时，按这家最主流的产品给默认形状。
///
/// 只放「蓝牙产品基本就是耳机」的品牌；像飞利浦、雅马哈这种既做音箱又做耳机的
/// 不放在这里，否则一个蓝牙音箱会被画成耳机。
const AUDIO_BRANDS: &[(&str, Form)] = &[
    // 国产 HiFi：TWS / 入耳为主
    ("moondrop", Form::Earbuds),
    ("水月雨", Form::Earbuds),
    ("roseselsa", Form::Earbuds),
    ("弱水时砂", Form::Earbuds),
    ("tanchjim", Form::Earbuds),
    ("天使吉米", Form::Earbuds),
    ("simgot", Form::Earbuds),
    ("兴戈", Form::Earbuds),
    ("shuoer", Form::Earbuds),
    ("铄耳", Form::Earbuds),
    ("dunu", Form::Earbuds),
    ("达音科", Form::Earbuds),
    ("astrotec", Form::Earbuds),
    ("阿思翠", Form::Earbuds),
    ("tfz", Form::Earbuds),
    ("锦瑟香也", Form::Earbuds),
    ("nf audio", Form::Earbuds),
    ("宁梵", Form::Earbuds),
    ("soundmagic", Form::Earbuds),
    ("声美", Form::Earbuds),
    ("shanling", Form::Earbuds),
    ("山灵", Form::Earbuds),
    ("fiio", Form::Earbuds),
    ("飞傲", Form::Earbuds),
    ("hiby", Form::Earbuds),
    ("海贝", Form::Earbuds),
    ("ikko", Form::Earbuds),
    ("hidizs", Form::Earbuds),
    ("竹林鸟", Form::Earbuds),
    ("原道", Form::Earbuds),
    ("kz", Form::Earbuds),
    ("cca", Form::Earbuds),
    ("trn", Form::Earbuds),
    ("qkz", Form::Earbuds),
    ("tangzu", Form::Earbuds),
    ("唐族", Form::Earbuds),
    ("whizzer", Form::Earbuds),
    ("威泽", Form::Earbuds),
    ("qdc", Form::Earbuds),
    ("oriolus", Form::Earbuds),
    ("老人家", Form::Earbuds),
    ("nicehck", Form::Earbuds),
    ("etymotic", Form::Earbuds),
    ("westone", Form::Earbuds),
    ("campfire", Form::Earbuds),
    ("final audio", Form::Earbuds),
    ("64 audio", Form::Earbuds),
    // 头戴为主的品牌
    ("hifiman", Form::Headphone),
    ("海菲曼", Form::Headphone),
    ("meze", Form::Headphone),
    ("fostex", Form::Headphone),
    ("stax", Form::Headphone),
    ("grado", Form::Headphone),
    ("denon", Form::Headphone),
];

/// 单个特征是否命中。
///
/// * 含空格、连字符、中文的特征 → 直接子串匹配（`wh-`、`jbl flip`、`头戴`）；
/// * 4 个字符以内的英文特征 → 整词匹配，避免 `ear` 命中 `gear`、`go` 命中 `logos`；
/// * 更长的英文特征 → 词内子串匹配，能命中 `FreeBuds`、`NeoBuds` 这类连写词。
fn hit(name: &str, key: &str) -> bool {
    if key.chars().any(|c| !c.is_ascii_alphanumeric()) {
        return name.contains(key);
    }
    let mut tokens = name.split(|c: char| !c.is_ascii_alphanumeric());
    if key.len() <= 4 {
        tokens.any(|t| t == key)
    } else {
        tokens.any(|t| t.contains(key))
    }
}

fn any(name: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| hit(name, k))
}

/// 名字给出的形状；判断不出来返回 `None`（交给类别和连接方式兜底）。
pub fn form_from_name(name: &str) -> Option<Form> {
    let n = name.to_lowercase();
    if any(&n, NOT_HEADSET) {
        return None;
    }
    if any(&n, HEADPHONE_FIRST) {
        return Some(Form::Headphone);
    }
    if any(&n, EARBUDS) {
        return Some(Form::Earbuds);
    }
    if any(&n, HEADSETS) {
        return Some(Form::HeadsetMic);
    }
    if any(&n, HEADPHONES) {
        return Some(Form::Headphone);
    }
    if any(&n, SPEAKERS) {
        return Some(Form::Speaker);
    }
    for (brand, form) in AUDIO_BRANDS {
        if hit(&n, brand) {
            return Some(*form);
        }
    }
    None
}

/// 名字给出的设备类别（蓝牙 / HID 兜底用；厂商插件自己知道类别时不需要）。
pub fn kind_from_name(name: &str) -> Option<Kind> {
    let n = name.to_lowercase();
    if any(&n, &["mouse", "mice", "trackball", "鼠标"]) {
        return Some(Kind::Mouse);
    }
    if any(&n, &["keyboard", "键盘", "keys"]) {
        return Some(Kind::Keyboard);
    }
    if any(
        &n,
        &[
            "controller",
            "gamepad",
            "xbox",
            "dualsense",
            "dualshock",
            "joy-con",
            "手柄",
        ],
    ) {
        return Some(Kind::Gamepad);
    }
    // 音频类的都归到 Headset，具体画什么由 form_from_name 决定
    form_from_name(name).map(|_| Kind::Headset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sony_and_sennheiser() {
        assert_eq!(form_from_name("WH-1000XM5"), Some(Form::Headphone));
        assert_eq!(form_from_name("Sony WF-1000XM5"), Some(Form::Earbuds));
        assert_eq!(form_from_name("WI-C100"), Some(Form::Earbuds));
        assert_eq!(form_from_name("LinkBuds S"), Some(Form::Earbuds));
        assert_eq!(form_from_name("INZONE H9"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("SRS-XB100"), Some(Form::Speaker));
        assert_eq!(form_from_name("Momentum 4"), Some(Form::Headphone));
    }

    #[test]
    fn phone_brands() {
        assert_eq!(form_from_name("Galaxy Buds3 Pro"), Some(Form::Earbuds));
        assert_eq!(form_from_name("HUAWEI FreeBuds Pro 5"), Some(Form::Earbuds));
        assert_eq!(form_from_name("FreeClip 2"), Some(Form::Earbuds));
        assert_eq!(form_from_name("Redmi Buds 6 Pro"), Some(Form::Earbuds));
        assert_eq!(form_from_name("OPPO Enco X3"), Some(Form::Earbuds));
        assert_eq!(form_from_name("realme Buds T310"), Some(Form::Earbuds));
        assert_eq!(form_from_name("AirPods Pro 2"), Some(Form::Earbuds));
        assert_eq!(form_from_name("AirPods Max"), Some(Form::Headphone));
    }

    #[test]
    fn chinese_brands() {
        assert_eq!(form_from_name("EDIFIER NeoBuds Pro 3"), Some(Form::Earbuds));
        assert_eq!(form_from_name("漫步者 W820NB"), Some(Form::Headphone));
        assert_eq!(form_from_name("1MORE ComfoBuds Mini"), Some(Form::Earbuds));
        assert_eq!(form_from_name("1MORE SonoFlow"), Some(Form::Headphone));
        assert_eq!(form_from_name("QCY-T13"), Some(Form::Earbuds));
        assert_eq!(form_from_name("Baseus Bowie E8"), Some(Form::Earbuds));
        assert_eq!(form_from_name("SHOKZ OpenRun Pro"), Some(Form::Headphone));
    }

    #[test]
    fn gaming_and_speakers() {
        assert_eq!(form_from_name("Arctis Nova 7"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("HyperX Cloud III"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("Razer BlackShark V3"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("Corsair Virtuoso Max"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("Logitech G733"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("JBL Quantum 610"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("JBL Flip 6"), Some(Form::Speaker));
        assert_eq!(form_from_name("Bose SoundLink Flex"), Some(Form::Speaker));
        assert_eq!(form_from_name("Marshall Emberton II"), Some(Form::Speaker));
    }

    #[test]
    fn chifi_brands() {
        // 弱水时砂：蓝牙名是 "rose earfree" / "rose openfree"
        assert_eq!(form_from_name("ROSE OpenFree"), Some(Form::Earbuds));
        assert_eq!(form_from_name("rose earfree"), Some(Form::Earbuds));
        assert_eq!(form_from_name("弱水时砂 EarFree i5"), Some(Form::Earbuds));
        // 水月雨
        assert_eq!(form_from_name("Moondrop Space Travel"), Some(Form::Earbuds));
        assert_eq!(form_from_name("水月雨 太空漫游"), Some(Form::Earbuds));
        assert_eq!(form_from_name("Moondrop Golden Ages"), Some(Form::Earbuds));
        // 其它国产 HiFi
        assert_eq!(form_from_name("TANGZU Waner"), Some(Form::Earbuds));
        assert_eq!(form_from_name("KZ Z1 Pro"), Some(Form::Earbuds));
        assert_eq!(form_from_name("ACME X1"), None); // 没收录的品牌不瞎猜
        assert_eq!(form_from_name("HiFiMan Sundara"), Some(Form::Headphone));
        // 蓝牙解码耳放不是耳机
        assert_eq!(form_from_name("FiiO BTR15"), None);
    }

    #[test]
    fn no_false_positive() {
        // gear 里含 ear，但不能当成耳机
        assert_eq!(form_from_name("Galaxy Gear S3"), None);
        assert_eq!(form_from_name("2.4G Wireless Receiver"), None);
        assert_eq!(form_from_name("VGN S99 2.4G Dongle"), None);
        assert_eq!(kind_from_name("Galaxy Gear S3"), None);
        assert_eq!(kind_from_name("Wireless Controller"), Some(Kind::Gamepad));
    }
}
