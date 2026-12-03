#!/usr/bin/env node
/**
 * refvec.js —— 生成"官方会发什么"的黄金向量
 *
 * 把 GameSir Connect 1.17.5 里的 C3 编解码逻辑（encodeFrame / decodeBaseInfo）
 * 一比一移植到 Node，输出标准报文。Python 侧 tests/test_protocol.py::test_known_vectors
 * 逐条比对，确保两种实现字节一致。
 *
 * 用法：
 *     node refvec.js > ../evidence/10_reference_frames.txt
 *
 * 依赖：只要 node（不需要 npm install，也不用 electron）
 */

const FRAME_LEN = 64;

// ---- 官方 encodeFrame 的一比一移植 ----
function encodeFrame(cmd, action, data = []) {
  const d = Buffer.from(data);
  const len = d.length + 4;
  if (len > FRAME_LEN) throw new RangeError('C3 frame too large: ' + len);
  const f = Buffer.alloc(FRAME_LEN);        // 其余字节为 0
  f[0] = cmd & 0xFF;
  f[1] = action & 0xFF;
  f[2] = len & 0xFF;
  d.copy(f, 3);
  let sum = 0;
  for (let i = 0; i < len - 1; i++) sum = (sum + f[i]) & 0xFF;
  f[len - 1] = sum;
  return f;
}

// ---- 官方 decodeFrame 的简化移植（够用于本脚本） ----
function decodeFrame(input) {
  let t = Buffer.from(input);
  if (t[0] === 0x00 && t.length > 1) t = t.subarray(1);   // 剥 report id
  const len = t[2];
  let sum = 0;
  for (let i = 0; i < len - 1; i++) sum = (sum + t[i]) & 0xFF;
  return {
    command: t[0], action: t[1], length: len,
    data: t.subarray(3, len - 1),
    checksum: t[len - 1],
    checksumValid: sum === t[len - 1],
    raw: t.subarray(0, len),
  };
}

// ---- 官方 encodeLight（payload 9 字节） ----
function encodeLight(s) {
  const b = Buffer.alloc(9);
  b[0] = s.type & 0xFF;
  b[1] = (s.index === undefined ? 255 : s.index) & 0xFF;
  b[2] = s.mode & 0xFF;
  b.writeUInt16LE(s.hue & 0xFFFF, 3);
  b[5] = s.saturation & 0xFF;
  b[6] = s.value & 0xFF;
  b[7] = s.brightness & 0xFF;
  b[8] = s.speed & 0xFF;
  return b;
}

const cases = {
  'BaseInfo query':            encodeFrame(0x20, 0x00, []),
  'Heartbeat notify':          encodeFrame(0x21, 0x00, []),
  'DongleVersion query':       encodeFrame(0x36, 0x00, []),
  'Light query':               encodeFrame(0x27, 0x00, []),
  'Light reset':               encodeFrame(0x27, 0x02, []),
  'Light write single left':   encodeFrame(0x27, 0x01,
                                 encodeLight({type:2, index:0, mode:1, hue:0x5A,
                                              saturation:100, value:100, brightness:4, speed:128})),
  'RawReport enable 1':        encodeFrame(0x23, 0x01, [0x01]),
  'RawReport enable 0':        encodeFrame(0x23, 0x01, [0x00]),
  'ChargeSleep query':         encodeFrame(0x24, 0x00, []),
  'ReportRate query':          encodeFrame(0x26, 0x00, []),
  'ProfileSwitch query':       encodeFrame(0x32, 0x00, [0x00]),
  'Profile select 2':          encodeFrame(0x32, 0x02, [0x02]),
};

console.log('=== C3 标准报文（官方 JS 编码器输出，黄金向量）===');
console.log('格式：HID 写入字节 = report_id(0x00) + 64 字节帧；下面只显示到校验位为止\n');
for (const [name, frame] of Object.entries(cases)) {
  const body = Buffer.concat([Buffer.from([0x00]), frame.subarray(0, frame[2])]);
  console.log(name.padEnd(26), body.toString('hex'));
}

// ---- BaseInfo 响应样例（虚构设备，但布局与固件一致） ----
const payload = Buffer.alloc(31);
Buffer.from([0x11, 0x22, 0x33, 0x44, 0x55, 0x66]).copy(payload, 0);  // MAC
payload.writeUInt16LE(0x0100, 6);    // 硬件版本
payload.writeUInt16LE(0x0005, 8);    // 蓝牙协议栈版本
payload.writeUInt16LE(0x0110, 10);   // 固件版本 BCD → 1.10
payload.writeUInt16LE(2026, 12);     // 年
payload[14] = 10;                    // 月
payload[15] = 14;                    // 日
payload.writeUInt16LE(0x0002, 16);   // 协议版本
payload[18] = 87;                    // ★ 电量
payload[19] = 1;                     // ★ USB/充电在位
payload[20] = 1;                     // 设备 ID
payload[21] = 0;                     // 联名标志
payload[22] = 0;                     // 系统布局

const resp = encodeFrame(0x20, 0x00, payload);
const decoded = decodeFrame(Buffer.concat([Buffer.from([0x00]), resp]));

console.log('\n=== BaseInfo 响应样例 ===');
console.log('帧        :', resp.subarray(0, resp[2]).toString('hex'));
console.log('校验通过  :', decoded.checksumValid);
console.log('载荷      :', decoded.data.toString('hex'));
console.log('battery   :', decoded.data[18]);
console.log('usb       :', decoded.data[19]);
console.log('frame[21] :', decoded.raw[21], '  ← 与 payload[18] 相同');
console.log('frame[22] :', decoded.raw[22], '  ← 与 payload[19] 相同');
