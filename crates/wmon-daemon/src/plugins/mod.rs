//! 外设注册表。外部描述文件只选择内置查询协议，不包含可执行代码或原始报文。

mod builtin;

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use crate::proto::{CompxEncoding, ProtoKind};
use wmon_core::{Kind, Link};

/// 某台逻辑设备的一个物理通道（2.4G / USB 有线）。
#[derive(Clone, Copy)]
pub struct PidEntry {
    pub vid: u16,
    /// `0` 表示匹配该 VID 下所有符合 usage_page/usage 的 PID（如 GameSir 系列）。
    pub pid: u16,
    pub link: Link,
}

/// 一台逻辑设备（多通道聚合规则 + 协议定义）。
#[derive(Clone, Copy)]
pub struct LogicalSpec<'a> {
    /// 稳定逻辑键，同时作为插件 ID。
    pub id: &'a str,
    pub fallback_name: &'a str,
    pub kind: Kind,
    pub proto: ProtoKind,
    pub pids: &'a [PidEntry],
}

struct External {
    id: String,
    name: String,
    kind: Kind,
    proto: ProtoKind,
    pids: Vec<PidEntry>,
}

impl External {
    fn spec(&self) -> LogicalSpec<'_> {
        LogicalSpec {
            id: &self.id,
            fallback_name: &self.name,
            kind: self.kind,
            proto: self.proto,
            pids: &self.pids,
        }
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut fields = BTreeMap::new();
        for (n, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("第 {} 行缺少等号", n + 1))?;
            let (key, value) = (key.trim(), value.trim());
            if value.is_empty() || value.chars().any(char::is_control) {
                return Err(format!("第 {} 行的值为空或含控制字符", n + 1));
            }
            if fields.insert(key, value).is_some() {
                return Err(format!("字段 {key} 重复"));
            }
        }
        let id = fields.remove("id").ok_or("缺少 id")?;
        if id.len() > 64
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || !id.as_bytes()[0].is_ascii_lowercase()
            || wmon_core::config::is_fallback(id)
        {
            return Err(
                "id 需以小写字母开头，限 64 位小写字母、数字和短横线，禁止使用系统保留名".into(),
            );
        }
        let name = fields.remove("name").ok_or("缺少 name")?;
        if name.chars().count() > 100 {
            return Err("name 超过 100 个字符".into());
        }
        let kind = match fields.remove("kind").ok_or("缺少 kind")? {
            "mouse" => Kind::Mouse,
            "keyboard" => Kind::Keyboard,
            "gamepad" => Kind::Gamepad,
            "headset" => Kind::Headset,
            "other" => Kind::Other,
            k => return Err(format!("不支持的设备类别 {k}")),
        };
        let proto = match fields.remove("protocol").ok_or("缺少 protocol")? {
            "compx17-percent" => ProtoKind::Compx17 {
                encoding: CompxEncoding::Percent,
                check_connect: true,
            },
            "compx17-steps" => ProtoKind::Compx17 {
                encoding: CompxEncoding::Steps,
                check_connect: false,
            },
            "weisheng" => ProtoKind::Weisheng,
            "gamesir" => ProtoKind::GameSir,
            "nordic64" => ProtoKind::Nordic64,
            "sinowealth65" => ProtoKind::Sinowealth65,
            "atk-bitmouse" => ProtoKind::AtkBitmouse,
            "atk-holtek" => ProtoKind::AtkHoltek,
            "nearlink" => ProtoKind::NearLink,
            "icarus" => ProtoKind::Icarus,
            "blk-headset" => ProtoKind::BlkHeadset,
            "airoha-race" => ProtoKind::AirohaRace,
            "semico" => ProtoKind::Semico,
            "sonix-fefc" => ProtoKind::SonixFefc,
            "mchose-g3" => ProtoKind::MchoseG3,
            "raigor" => ProtoKind::Raigor,
            p => return Err(format!("不支持的协议 {p}")),
        };
        let mut pids = Vec::new();
        for (key, link) in [("wired", Link::Wired), ("receiver", Link::Receiver24G)] {
            let Some(pair) = fields.remove(key) else {
                continue;
            };
            let hex = |v: &str| {
                if v.len() != 4 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                u16::from_str_radix(v, 16).ok().filter(|&v| v != 0)
            };
            let (vid, pid) = pair
                .split_once(':')
                .and_then(|(v, p)| Some((hex(v)?, hex(p)?)))
                .ok_or_else(|| format!("{key} 需为非零四位十六进制 VID:PID"))?;
            if pids.iter().any(|p: &PidEntry| p.vid == vid && p.pid == pid) {
                return Err("两个通道不能使用相同的 VID:PID".into());
            }
            pids.push(PidEntry { vid, pid, link });
        }
        if let Some(k) = fields.keys().next() {
            return Err(format!("未知字段 {k}"));
        }
        if pids.is_empty() {
            return Err("至少填写 wired 或 receiver".into());
        }
        Ok(Self {
            id: id.into(),
            name: name.into(),
            kind,
            proto,
            pids,
        })
    }
}

#[derive(Default)]
pub struct Registry {
    external: Vec<External>,
    pub errors: Vec<String>,
}

impl Registry {
    pub fn specs(&self) -> impl Iterator<Item = LogicalSpec<'_>> {
        builtin::SPECS
            .iter()
            .copied()
            .chain(self.external.iter().map(External::spec))
    }

    fn register(&mut self, text: &str) -> Result<(), String> {
        let plugin = External::parse(text)?;
        for spec in self.specs() {
            if spec.id == plugin.id {
                return Err(format!("重复 id {}", spec.id));
            }
            for p in &plugin.pids {
                if spec
                    .pids
                    .iter()
                    .any(|e| e.vid == p.vid && (e.pid == 0 || e.pid == p.pid))
                {
                    return Err(format!("{:04X}:{:04X} 已由 {} 注册", p.vid, p.pid, spec.id));
                }
            }
        }
        self.external.push(plugin);
        Ok(())
    }

    pub fn load() -> Self {
        let mut registry = Self::default();
        let result = std::env::current_exe()
            .and_then(|exe| registry.load_dir(&exe.with_file_name("plugins")));
        if let Err(e) = result {
            registry.errors.push(format!("读取插件目录失败，{e}"));
        }
        registry
    }

    fn load_dir(&mut self, dir: &Path) -> std::io::Result<()> {
        let entries = match fs::read_dir(dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            other => other?,
        };
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("wmon"))
                && entry.file_type()?.is_file()
            {
                paths.push(path);
            }
        }
        paths.sort();
        for path in paths {
            let mut text = String::new();
            let result = fs::File::open(&path)
                .and_then(|f| f.take(4097).read_to_string(&mut text))
                .map_err(|e| e.to_string())
                .and_then(|n| {
                    if n > 4096 {
                        Err("文件超过 4 KiB".into())
                    } else {
                        self.register(&text)
                    }
                });
            if let Err(e) = result {
                self.errors.push(format!("{}  {e}", path.display()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_spec_ids_and_no_vid_pid_collision() {
        let mut ids = Vec::new();
        let mut vidpids = Vec::new();
        for s in builtin::SPECS {
            assert!(!ids.contains(&s.id), "重复逻辑设备 id: {}", s.id);
            ids.push(s.id);
            for p in s.pids {
                if p.pid != 0 {
                    assert!(
                        !vidpids.contains(&(p.vid, p.pid)),
                        "VID:PID {:04X}:{:04X} 重复注册",
                        p.vid,
                        p.pid
                    );
                    vidpids.push((p.vid, p.pid));
                }
            }
        }
    }

    const VALID: &str = "id=test-board\nname=测试键盘\nkind=keyboard\nprotocol=weisheng\nreceiver=1234:abcd\nwired=1234:abce";
    #[test]
    fn rejects_conflicts_without_partial_registration() {
        let mut registry = Registry::default();
        let valid = VALID;
        for bad in [
            valid.replace("abce", "abcd"),
            valid.replace("abcd", "0000"),
            valid.replace("1234:abcd", "3537:9999"),
            valid.replace("1234:abcd", "260D:1074"),
            valid.replace("test-board", "hid-battery"),
            valid.replace("test-board", "dareu-a950"),
            valid.replace("weisheng", "unknown"),
            format!("{valid}\nkind=mouse"),
            format!("{valid}\ncommand=1"),
        ] {
            assert!(registry.register(&bad).is_err(), "{bad}");
        }
        assert!(registry.external.is_empty());
        registry
            .register(&format!("\u{feff}# 键盘\n{valid}"))
            .unwrap();
        assert!(registry
            .register(&valid.replace("test-board", "board-two"))
            .is_err());
        let spec = registry.specs().last().unwrap();
        assert_eq!(spec.kind, Kind::Keyboard);
        assert_eq!(spec.pids.len(), 2);
        assert_eq!(spec.pids[0].link, Link::Wired);
    }
}
