//! 通用 HID 交互运行器：把"下发请求 → 等一下 → 筛应答"这套流程收敛到一处。
//!
//! # 为什么需要它
//!
//! 三台设备原先各自在 `poll()` 里写了同样的十几行：开句柄、清队列、写帧、
//! 循环读直到超时、判应答、判超时。相似但每处细节不同 —— 有的没清队列，
//! 有的把噪声帧当数据，有的超时后返回 `None` 有的返回 `online(false)`。
//!
//! 现在协议差异只剩两个纯函数（[`crate::proto`] 里的 `build` / `parse`），
//! 传输差异只剩一个枚举（[`TxKind`]），流程统一由 [`transact`] 驱动。
//!
//! # 三条实测结论固化为默认行为
//!
//! 1. **发包前清队列**：陈旧的 input 报文会被误当成本次应答。多数设备空闲时
//!    持续推噪声帧，不清理必踩。
//! 2. **只认自己的应答**：解析器返回 [`Reply::Foreign`] 就继续等，不当数据。
//! 3. **休眠不重试**：设备明确回“我在休眠”时立刻返回，重发既唤不醒它
//!    又拖慢轮询 —— 交给「用户一动就重读」（见 `input_watch`）。

use std::time::{Duration, Instant};

use crate::hid::{self, HidCollection};
use crate::plugin::Reading;
use crate::proto::Reply;

/// 传输方式。对应 Octans 的 `TX_*` 枚举，但只保留本项目用得到的三种。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TxKind {
    /// `WriteFile` 写 Output Report，`ReadFile` 读 Input Report（同一句柄）。
    OutputIntr,
    /// `HidD_SetFeature` 下发，`ReadFile` 收 Input 应答（读写通道分离）。
    FeatureThenInput,
    /// `HidD_SetFeature` 下发，`HidD_GetFeature` 收（单通道特征报表）。
    Feature,
}

/// 一次查询的参数。
pub struct Exchange<'a> {
    /// 往哪个集合下发。
    pub tx: &'a HidCollection,
    /// 从哪个集合收。`None` 表示与 `tx` 同一个。
    pub rx: Option<&'a HidCollection>,
    pub tx_kind: TxKind,
    /// Feature 通道的 report id。属于协议知识，由插件给 ——
    /// 不能从集合里猜，同一设备的不同命令可能用不同 id。
    pub feature_report_id: u8,
    /// 每轮等应答的时间。
    pub timeout: Duration,
    /// 最多几轮。> 1 时只在**下发失败**时重发（睡眠/超时不会重发）。
    /// `debug_raw` 用 2 以便对丢包的 dongle 多试一次。
    pub rounds: u32,
}

impl<'a> Exchange<'a> {
    /// 单通道 Output Report 交互（GameSir / weisheng 这类）。
    pub fn output(tx: &'a HidCollection, timeout_ms: u64) -> Self {
        Exchange {
            tx,
            rx: None,
            tx_kind: TxKind::OutputIntr,
            feature_report_id: 0,
            timeout: Duration::from_millis(timeout_ms),
            rounds: 1,
        }
    }

    /// 特征报表下发 + Input 报表收（读写分离，如达尔优 A950）。
    pub fn feature_then_input(
        tx: &'a HidCollection,
        rx: &'a HidCollection,
        timeout_ms: u64,
    ) -> Self {
        Exchange {
            tx,
            rx: Some(rx),
            tx_kind: TxKind::FeatureThenInput,
            feature_report_id: 0,
            timeout: Duration::from_millis(timeout_ms),
            rounds: 1,
        }
    }

    /// 单通道特征报表：`HidD_SetFeature` 下发，`HidD_GetFeature` 收。
    ///
    /// `report_id` 必须由协议层给 —— 同一设备的不同命令可能用不同 id，
    /// 不能从集合里猜。
    pub fn feature(tx: &'a HidCollection, report_id: u8, timeout_ms: u64) -> Self {
        Exchange {
            tx,
            rx: None,
            tx_kind: TxKind::Feature,
            feature_report_id: report_id,
            timeout: Duration::from_millis(timeout_ms),
            rounds: 1,
        }
    }
}

/// 一次查询的结果。
pub enum Outcome {
    /// 读到有效读数。
    Data(Reading),
    /// 设备明确回了休眠。
    Asleep,
    /// 超时且没有任何可解释的应答。
    Silence,
    /// 通道打不开，或写不进去。
    Unavailable,
}

/// 一次交互的完整结果。
pub struct Response {
    pub outcome: Outcome,
    /// 第一个通过解析器「不是外来帧」的原始报文（含包壳、未剥 report id）。
    ///
    /// `--raw` 命令用它打印真机报文；正常运行时不关心。
    pub raw: Option<Vec<u8>>,
}

impl Response {
    /// 转成对外读数；休眠时返回 `online(false)` 以保留上次电量。
    pub fn into_reading(self) -> Option<Reading> {
        match self.outcome {
            Outcome::Data(r) => Some(r),
            Outcome::Asleep => Some(Reading::default().online(Some(false))),
            _ => None,
        }
    }
}

/// 跑一次完整交互。
///
/// `build` 每轮都会重新调用（有些协议带递增序号）。
/// `parse` 拿到一帧原始应答，返回三态判定。
pub fn transact(
    ex: &Exchange<'_>,
    build: impl Fn() -> Vec<u8>,
    parse: impl Fn(&[u8]) -> Reply,
) -> Response {
    let rx_coll = ex.rx.unwrap_or(ex.tx);

    let tx = match ex.tx_kind {
        TxKind::Feature | TxKind::FeatureThenInput => hid::HidDev::open_feature_only(ex.tx),
        TxKind::OutputIntr => hid::HidDev::open(ex.tx),
    };
    let Some(mut tx) = tx else {
        return Response {
            outcome: Outcome::Unavailable,
            raw: None,
        };
    };

    // 读写分离时开第二个句柄：Windows HID 在同一句柄上重叠读写会让驱动出问题
    let rx = if ex.tx_kind == TxKind::FeatureThenInput {
        match hid::HidDev::open(rx_coll) {
            Some(d) => Some(d),
            None => {
                return Response {
                    outcome: Outcome::Unavailable,
                    raw: None,
                }
            }
        }
    } else {
        None
    };
    // 读写分离时用 `rx` 收，否则用 `tx` 自己收。
    // 两者都持有可变借用，所以分两条路径调用，不能合成一个 `&mut HidDev`。
    let mut rx = rx;

    for round in 0..ex.rounds.max(1) {
        // 清掉积压的旧应答，否则会被当成这一帧的响应
        match rx.as_mut() {
            Some(r) => drain(r),
            None => drain(&mut tx),
        }

        let payload = build();
        let sent = match ex.tx_kind {
            TxKind::Feature | TxKind::FeatureThenInput => tx.set_feature(&payload),
            TxKind::OutputIntr => tx.write(&payload, 200),
        };
        if !sent {
            if round + 1 < ex.rounds.max(1) {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            return Response {
                outcome: Outcome::Unavailable,
                raw: None,
            };
        }

        let deadline = Instant::now() + ex.timeout;
        while Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(Instant::now());
            let ms = remain.as_millis().max(1) as u32;
            let raw = match rx.as_mut() {
                Some(r) => read_frame(ex, r, ms),
                None => read_frame(ex, &mut tx, ms),
            };
            let Some(raw) = raw else {
                break;
            };
            match parse(&raw) {
                Reply::Data(r) => {
                    return Response {
                        outcome: Outcome::Data(r),
                        raw: Some(raw),
                    }
                }
                // 休眠立刻返回：重发唤不醒设备，只会拖慢轮询
                Reply::Asleep => {
                    return Response {
                        outcome: Outcome::Asleep,
                        raw: Some(raw),
                    }
                }
                // 不是本协议的应答（空闲噪声 / 别的设备串进来），继续等
                Reply::Foreign => {}
            }
        }
    }

    Response {
        outcome: Outcome::Silence,
        raw: None,
    }
}

/// 读一帧。Feature 通道走 `HidD_GetFeature`，其余走 `ReadFile`。
fn read_frame(ex: &Exchange<'_>, dev: &mut hid::HidDev, timeout_ms: u32) -> Option<Vec<u8>> {
    match ex.tx_kind {
        // Feature 应答本身就是一次同步读，不需要短轮询
        TxKind::Feature => dev.get_feature(ex.feature_report_id, 0),
        TxKind::OutputIntr | TxKind::FeatureThenInput => dev.read(timeout_ms),
    }
}

/// 把队列里积压的报文丢掉。
///
/// 最多丢 8 帧：再多说明设备在狂推噪声，继续读没有意义。
fn drain(dev: &mut hid::HidDev) {
    for _ in 0..8 {
        if dev.read(0).is_none() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_mapping() {
        assert_eq!(
            Response {
                outcome: Outcome::Data(Reading::new(50).charging(true)),
                raw: None,
            }
            .into_reading()
            .unwrap()
            .percent,
            Some(50)
        );

        let asleep = Response {
            outcome: Outcome::Asleep,
            raw: None,
        }
        .into_reading()
        .unwrap();
        assert_eq!(asleep.online, Some(false));
        assert_eq!(asleep.percent, None);

        assert!(Response {
            outcome: Outcome::Silence,
            raw: None,
        }
        .into_reading()
        .is_none());
    }

    /// 三个构造函数必须各自给出正确的传输方式与默认值。
    #[test]
    fn exchange_constructors() {
        let coll = crate::hid::HidCollection {
            path: vec![0u16],
            vid: 1,
            pid: 2,
            version: 0,
            usage_page: 0xFF00,
            usage: 1,
            in_len: 64,
            out_len: 64,
            feat_len: 64,
            iface: -1,
        };

        let out = Exchange::output(&coll, 500);
        assert_eq!(out.tx_kind, TxKind::OutputIntr);
        assert!(out.rx.is_none());
        assert_eq!(out.rounds, 1);

        let f = Exchange::feature(&coll, 0x08, 400);
        assert_eq!(f.tx_kind, TxKind::Feature);
        assert_eq!(f.feature_report_id, 0x08);
        assert!(f.rx.is_none());

        let fi = Exchange::feature_then_input(&coll, &coll, 350);
        assert_eq!(fi.tx_kind, TxKind::FeatureThenInput);
        assert!(fi.rx.is_some());
    }
}
