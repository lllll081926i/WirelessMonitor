//! 轻量本地电量历史记录与保守续航估算（纯标准库，零外部依赖）。
//!
//! - 存储路径：`%LOCALAPPDATA%\WirelessMonitor\battery_history.tsv`
//! - 写入节流：常规每设备至少间隔 30 分钟；充放电状态切换至少间隔 60 秒；
//! - 自动裁剪：仅保留最近 30 天且文件体积控制在 ~1.5 MB 内。

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{escape_field, unescape_field};

const RETENTION_SECS: u64 = 30 * 24 * 3600;
const MAX_FILE_BYTES: u64 = 1_500_000;
const NORMAL_SAMPLE_GAP_SECS: u64 = 30 * 60;
const TRANSITION_SAMPLE_GAP_SECS: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub ts: u64,
    pub percent: u8,
    pub charging: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HistorySummary {
    pub points: Vec<Sample>,
    pub min_pct: Option<u8>,
    pub max_pct: Option<u8>,
    /// 保守估算的掉电速率（%/小时，仅基于近期稳定放电段）。
    pub drain_per_hour: Option<f32>,
    /// 保守估算的剩余续航小时数（数据不足或正在充电时为 `None`）。
    pub est_hours_left: Option<f32>,
}

pub fn default_history_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("WirelessMonitor").join("battery_history.tsv"))
}

/// 后台守护进程持有的轻量写入器（内存中记住每台设备上次落盘时间与充电态）。
#[derive(Default)]
pub struct HistoryRecorder {
    last: HashMap<String, Sample>,
    writes_since_prune: u32,
}

impl HistoryRecorder {
    pub fn record(&mut self, key: &str, ts: u64, percent: u8, charging: bool) {
        let Some(path) = default_history_path() else { return };
        self.record_to(&path, key, ts, percent, charging);
    }

    pub fn record_to(&mut self, path: &Path, key: &str, ts: u64, percent: u8, charging: bool) {
        let pct = percent.min(100);
        if let Some(prev) = self.last.get(key) {
            let dt = ts.saturating_sub(prev.ts);
            let state_changed = prev.charging != charging;
            let min_gap = if state_changed {
                TRANSITION_SAMPLE_GAP_SECS
            } else {
                NORMAL_SAMPLE_GAP_SECS
            };
            if dt < min_gap {
                return;
            }
            if !state_changed && prev.percent == pct && dt < NORMAL_SAMPLE_GAP_SECS * 2 {
                return;
            }
        }
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let line = format!(
                "{ts}\t{}\t{pct}\t{}\n",
                escape_field(key),
                if charging { 1 } else { 0 }
            );
            if f.write_all(line.as_bytes()).is_ok() {
                self.last.insert(
                    key.to_string(),
                    Sample { ts, percent: pct, charging },
                );
                self.writes_since_prune += 1;
                if self.writes_since_prune >= 48 {
                    self.writes_since_prune = 0;
                    prune_file(path, ts);
                }
            }
        }
    }

    pub fn clear(&mut self) {
        self.last.clear();
        if let Some(path) = default_history_path() {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn prune_file(path: &Path, now_unix: u64) {
    let Ok(meta) = fs::metadata(path) else { return };
    if meta.len() < MAX_FILE_BYTES / 2 {
        return;
    }
    let Ok(text) = fs::read_to_string(path) else { return };
    let cutoff = now_unix.saturating_sub(RETENTION_SECS);
    let mut kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            line.split('\t')
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .is_some_and(|ts| ts >= cutoff)
        })
        .collect();
    if kept.len() > 24_000 {
        kept.drain(0..(kept.len() - 24_000));
    }
    let mut out = String::with_capacity(kept.len() * 32);
    for l in kept {
        out.push_str(l);
        out.push('\n');
    }
    let tmp = path.with_extension("tsv.tmp");
    if fs::write(&tmp, &out).is_ok() && fs::rename(&tmp, path).is_err() {
        let _ = fs::write(path, &out);
        let _ = fs::remove_file(&tmp);
    }
}

/// 读取全部设备的历史采样（供设置中心按设备快速切片绘图）。
pub fn load_all() -> HashMap<String, Vec<Sample>> {
    let Some(path) = default_history_path() else {
        return HashMap::new();
    };
    load_from(&path)
}

pub fn load_from(path: &Path) -> HashMap<String, Vec<Sample>> {
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let mut map: HashMap<String, Vec<Sample>> = HashMap::new();
    for line in text.lines() {
        let mut it = line.split('\t');
        let (Some(ts), Some(key), Some(pct), Some(chg)) =
            (it.next(), it.next(), it.next(), it.next())
        else {
            continue;
        };
        let (Ok(ts), Ok(pct)) = (ts.parse::<u64>(), pct.parse::<u8>()) else {
            continue;
        };
        map.entry(unescape_field(key)).or_default().push(Sample {
            ts,
            percent: pct.min(100),
            charging: chg == "1",
        });
    }
    for v in map.values_mut() {
        v.sort_by_key(|s| s.ts);
    }
    map
}

/// 对单台设备的历史采样做窗口筛选与保守续航估算。
///
/// 仅在满足以下严格条件时输出续航估算（否则为 `None`，绝不瞎猜）：
/// - 当前处于非充电状态且最新点距今 <= 2 小时；
/// - 末尾连续非充电放电段包含 >= 4 个采样点、时长 >= 2 小时且净掉电 >= 3%。
pub fn summarize(all: &[Sample], now_unix: u64, window_secs: u64, current_charging: bool) -> HistorySummary {
    let cutoff = now_unix.saturating_sub(window_secs);
    let points: Vec<Sample> = all.iter().copied().filter(|s| s.ts >= cutoff).collect();
    let min_pct = points.iter().map(|s| s.percent).min();
    let max_pct = points.iter().map(|s| s.percent).max();

    let (mut drain_per_hour, mut est_hours_left) = (None, None);
    if !current_charging {
        if let Some(last) = all.last() {
            if !last.charging && now_unix.saturating_sub(last.ts) <= 2 * 3600 {
                // 从末尾向前收集最近一段连续放电样本（遇到充电或明显回升则截断）
                let mut seg = Vec::new();
                for s in all.iter().rev() {
                    if s.charging {
                        break;
                    }
                    if let Some(prev_newer) = seg.last() {
                        let prev_newer: &Sample = prev_newer;
                        // 若时间倒推后电量反而更低 >2%，说明中间经历过充电/跳变，截断
                        if s.percent + 2 < prev_newer.percent {
                            break;
                        }
                        // 超过 24 小时断档不跨段平均
                        if prev_newer.ts.saturating_sub(s.ts) > 24 * 3600 {
                            break;
                        }
                    }
                    seg.push(*s);
                    if seg.len() >= 96 {
                        break;
                    }
                }
                if seg.len() >= 4 {
                    let newest = seg[0];
                    let oldest = *seg.last().unwrap();
                    let span_secs = newest.ts.saturating_sub(oldest.ts);
                    let drop = oldest.percent.saturating_sub(newest.percent);
                    if span_secs >= 2 * 3600 && drop >= 3 {
                        let hours = span_secs as f32 / 3600.0;
                        let rate = drop as f32 / hours;
                        if (0.05..=60.0).contains(&rate) {
                            drain_per_hour = Some(rate);
                            est_hours_left = Some((newest.percent as f32 / rate).clamp(0.1, 999.0));
                        }
                    }
                }
            }
        }
    }

    HistorySummary {
        points,
        min_pct,
        max_pct,
        drain_per_hour,
        est_hours_left,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conservative_runtime_estimate_requires_stable_discharge() {
        let base = 1_700_000_000u64;
        let samples = vec![
            Sample { ts: base, percent: 80, charging: false },
            Sample { ts: base + 3600, percent: 75, charging: false },
            Sample { ts: base + 7200, percent: 70, charging: false },
            Sample { ts: base + 10800, percent: 65, charging: false },
        ];
        let sum = summarize(&samples, base + 10900, 24 * 3600, false);
        assert_eq!(sum.points.len(), 4);
        assert_eq!(sum.min_pct, Some(65));
        assert_eq!(sum.max_pct, Some(80));
        let rate = sum.drain_per_hour.expect("should estimate drain rate");
        assert!((rate - 5.0).abs() < 0.05);
        let left = sum.est_hours_left.expect("should estimate hours left");
        assert!((left - 13.0).abs() < 0.2);

        // 正在充电时不估算剩余放电续航
        let chg_sum = summarize(&samples, base + 10900, 24 * 3600, true);
        assert!(chg_sum.est_hours_left.is_none());
    }
}
