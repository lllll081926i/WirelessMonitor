//! 精简设备名特征识别表：从蓝牙/USB 产品名推断类别与图标形态。

use crate::{Form, Kind};

const NOT_HEADSET: &[&str] = &["btr3", "btr5", "btr7", "btr13", "btr15", "btr17", "q5s", "耳放", "解码器"];

const HEADPHONE_FIRST: &[&str] = &[
    "airpods max", "beats studio pro", "beats studio3", "beats solo", "jabra elite 45h",
];

const EARBUDS: &[&str] = &[
    "buds", "earbud", "earbuds", "tws", "true wireless", "in-ear", "earphone", "earphones",
    "真无线", "入耳", "耳夹", "半入耳", "豆",
    "wf-", "wi-", "linkbuds", "freebuds", "freeclip", "freearc", "freelace",
    "airpods", "enco", "neobuds", "lollipods", "evobuds", "joybuds", "comfo", "xclip",
    "tws1", "tws2", "tws3", "w240tn", "1more evo", "1more aero", "1more neo",
    "liberty", "soundcore space a", "soundcore sleep", "life p",
    "bowie", "aequr", "airnora", "qcy", "haylou", "soundpeats", "nank", "南卡",
    "earfree", "openfree", "space travel", "太空漫游", "nekocake", "golden ages",
    "soundsport", "momentum true wireless", "cx plus", "cx true", "ie 100", "ie 200", "ie 300",
    "beoplay ex", "beoplay e8", "beoplay eleven", "pi5", "pi7", "pi8", "jabra elite",
    "ath-sq1tw", "ath-cks", "beats fit", "powerbeats", "rog cetra",
    // 国产/HiFi 入耳品牌
    "moondrop", "水月雨", "roseselsa", "弱水时砂", "tanchjim", "天使吉米", "simgot", "兴戈",
    "shuoer", "铄耳", "dunu", "达音科", "astrotec", "阿思翠", "tfz", "锦瑟香也",
    "nf audio", "宁梵", "soundmagic", "声美", "shanling", "山灵", "fiio", "飞傲",
    "hiby", "海贝", "ikko", "hidizs", "竹林鸟", "原道", "kz", "cca", "trn", "qkz",
    "tangzu", "唐族", "whizzer", "威泽", "qdc", "oriolus", "老人家", "nicehck",
    "etymotic", "westone", "campfire", "final audio", "64 audio",
];

const HEADSETS: &[&str] = &[
    "headset", "耳麦", "游戏耳机", "电竞", "通话", "会议", "麦克风",
    "arctis", "cloud", "cloudx", "stinger", "kraken", "blackshark", "barracuda", "thresher",
    "virtuoso", "void", "hs65", "hs70", "hs80", "g733", "g535", "g435", "g pro", "g325",
    "astro", "a40", "a50", "stealth", "recon", "jbl quantum", "inzone h",
    "rog delta", "rog strix", "maxwell", "penrose", "mmx", "gsp", "game one", "game zero",
    "evolve", "voyager", "blackwire", "encorepro", "lifechat", "xiberia", "西伯利亚",
    "somic", "硕美科", "hecate", "黑鲨", "红魔",
];

const HEADPHONES: &[&str] = &[
    "headphone", "headphones", "over-ear", "on-ear", "头戴", "包耳", "压耳",
    "wh-", "mdr-", "ult wear", "momentum 4", "momentum 3", "accentum",
    "hd 4", "hd 5", "hd 6", "hd 8", "dt 7", "dt 9", "amiron", "aventho", "aonic 50",
    "srh", "k371", "k361", "ath-m", "ath-sr", "studio pro",
    "beoplay h", "beoplay portal", "px7", "px8", "major", "monitor ii", "mid anc",
    "bathys", "elegia", "openrun", "openfit", "opencomm", "openswim", "shokz", "aftershokz",
    "骨传导", "开放式", "w820nb", "w830nb", "wh950nb", "stax spirit", "sonoflow", "hc905",
    "life q", "space q", "space one", "zone 3", "zone vibe", "bose 700", "qc45", "qc35", "quietcomfort",
    "hifiman", "海菲曼", "meze", "fostex", "stax", "grado", "denon",
];

const SPEAKERS: &[&str] = &[
    "speaker", "speakers", "soundbar", "sound bar", "音箱", "音响", "回音壁", "智能音箱",
    "srs-", "ht-a", "ht-s", "ht-b", "ult field",
    "jbl flip", "jbl charge", "jbl go", "jbl xtreme", "jbl boombox", "jbl partybox", "jbl pulse", "jbl bar", "jbl authentics",
    "soundlink", "home speaker", "emberton", "willen", "stanmore", "acton", "kilburn",
    "middleton", "woburn", "stockwell", "onyx", "go+play", "citation", "beosound", "beolit",
    "sonos", "roam", "era 100", "era 300", "homepod", "nest audio", "echo",
    "小爱", "小度", "天猫精灵", "sound joy", "sound x",
    "r1000", "r1700", "r1280", "s3000", "s880", "mr4",
    "soundcore motion", "soundcore boom", "soundcore rave", "soundcore select", "stormbox", "phantom",
];

fn hit(name: &str, tokens: &[&str], key: &str) -> bool {
    if !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return name.contains(key);
    }
    if key.len() <= 4 {
        tokens.contains(&key)
    } else {
        tokens.iter().any(|t| t.contains(key))
    }
}

fn any(name: &str, tokens: &[&str], keys: &[&str]) -> bool {
    keys.iter().any(|k| hit(name, tokens, k))
}

fn tokenize(lower: &str) -> Vec<&str> {
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect()
}

fn classify_audio(n: &str, tokens: &[&str]) -> Option<Form> {
    if any(n, tokens, NOT_HEADSET) {
        return None;
    }
    if any(n, tokens, HEADPHONE_FIRST) {
        return Some(Form::Headphone);
    }
    if any(n, tokens, EARBUDS) {
        return Some(Form::Earbuds);
    }
    if any(n, tokens, HEADSETS) {
        return Some(Form::HeadsetMic);
    }
    if any(n, tokens, HEADPHONES) {
        return Some(Form::Headphone);
    }
    if any(n, tokens, SPEAKERS) {
        return Some(Form::Speaker);
    }
    None
}

pub fn form_from_name(name: &str) -> Option<Form> {
    let n = name.to_lowercase();
    let tokens = tokenize(&n);
    classify_audio(&n, &tokens)
}

pub fn kind_from_name(name: &str) -> Option<Kind> {
    let n = name.to_lowercase();
    let tokens = tokenize(&n);
    if any(&n, &tokens, &["mouse", "mice", "trackball", "鼠标"]) {
        return Some(Kind::Mouse);
    }
    if any(&n, &tokens, &["keyboard", "键盘", "keys"]) {
        return Some(Kind::Keyboard);
    }
    if any(&n, &tokens, &["controller", "gamepad", "xbox", "dualsense", "dualshock", "joy-con", "手柄"]) {
        return Some(Kind::Gamepad);
    }
    classify_audio(&n, &tokens).map(|_| Kind::Headset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_audio_and_avoids_false_positives() {
        assert_eq!(form_from_name("WH-1000XM5"), Some(Form::Headphone));
        assert_eq!(form_from_name("HUAWEI FreeBuds Pro 5"), Some(Form::Earbuds));
        assert_eq!(form_from_name("AirPods Max"), Some(Form::Headphone));
        assert_eq!(form_from_name("Arctis Nova 7"), Some(Form::HeadsetMic));
        assert_eq!(form_from_name("JBL Flip 6"), Some(Form::Speaker));
        assert_eq!(form_from_name("FiiO BTR15"), None);
        assert_eq!(form_from_name("Galaxy Gear S3"), None);
        assert_eq!(kind_from_name("Wireless Controller"), Some(Kind::Gamepad));
    }
}
