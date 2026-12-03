// 证据 02 · C3 帧编解码 + 全部载荷编解码（官方原文）
// 来源: main.js (beautified) 行 16640-17240，模块 r(202)
// 关键函数: m=encodeFrame, v=decodeFrame, I=decodeBaseInfo, A=encodeLight, N=decodeLight

   }]
  }
 }
}, function(e, t, r) {
 "use strict";

 function a(e, t, r, a) {
  const n = +e;
  return Number.isFinite(n) ? ve(t, ye(r, Math.round(n))) : void 0 === a ? t : a
 }

 function n(e, t, r) {
  e.writeUInt8(a(r, 0, 255, 0), t)
 }

 function i(e, t, r) {
  e.writeUInt16LE(a(r, 0, 65535, 0), t)
 }

 function o(e, t, r) {
  e.writeInt8(a(r, -128, 127, 0), t)
 }

 function s(e, t, r) {
  e.writeInt16LE(a(r, -32768, 32767, 0), t)
 }

 function u(e, t, r = 0) {
  return t < e.length ? e.readUInt8(t) : r
 }

 function l(e, t, r = 0) {
  return t + 2 <= e.length ? e.readUInt16LE(t) : r
 }

 function d(e, t, r = 0) {
  return t < e.length ? e.readInt8(t) : r
 }

 function c(e, t, r = 0) {
  return t + 2 <= e.length ? e.readInt16LE(t) : r
 }

 function f(e, t, r = 0) {
  return t + 4 <= e.length ? e.readUInt32LE(t) : r
 }

 function p(e) {
  const t = Buffer.alloc(2);
  return n(t, 0, e && e.map_mode), n(t, 1, e && e.map_key_id), t
 }

 function h(e, t) {
  return {
   map_mode: u(e, t),
   map_key_id: u(e, t + 1)
  }
 }

 function g(e) {
  const t = Buffer.alloc(4);
  return s(t, 0, e && e.x), s(t, 2, e && e.y), t
 }

 function _(e, t) {
  return {
   x: c(e, t),
   y: c(e, t + 2)
  }
 }

 function m(e, t, r = []) {
  const a = Buffer.from(r),
   n = a.length + 4;
  if (n > Se.C3_FRAME_LENGTH) throw new RangeError("C3 frame is too large: " + n);
  const i = Buffer.alloc(Se.C3_FRAME_LENGTH);
  i[0] = 255 & e, i[1] = 255 & t, i[2] = 255 & n, a.copy(i, 3);
  let o = 0;
  for (let e = 0; e < n - 1; e++) o = 255 & o + i[e];
  return i[n - 1] = o, i
 }

 function y(e) {
  const t = Buffer.from(e),
   r = 1 < t.length && (t[1] === Se.C3_COMMAND.BaseInfo || t[1] === Se.C3_COMMAND.Heartbeat || t[1] === Se.C3_COMMAND.EnterUpgrade || t[1] === Se.C3_COMMAND.RawReport || t[1] === Se.C3_COMMAND.ChargeSleep || t[1] === Se.C3_COMMAND.Calibration || t[1] === Se.C3_COMMAND.ReportRate || t[1] === Se.C3_COMMAND.Light || t[1] === Se.C3_COMMAND.Vibration || t[1] === Se.C3_COMMAND.DpadDiagonalLock || t[1] === Se.C3_COMMAND.FineCalibration || t[1] === Se.C3_COMMAND.KeyMapping || t[1] === Se.C3_COMMAND.Motion || t[1] === Se.C3_COMMAND.Stick || t[1] === Se.C3_COMMAND.StickCenter || t[1] === Se.C3_COMMAND.Macro || t[1] === Se.C3_COMMAND.Trigger || t[1] === Se.C3_COMMAND.DpadStickSwap || t[1] === Se.C3_COMMAND.ProfileSwitch || t[1] === Se.C3_COMMAND.ProfileName || t[1] === Se.C3_COMMAND.ComboKeyTurbo || t[1] === Se.C3_COMMAND.KeyMappingBatch || t[1] === Se.C3_COMMAND.DongleVersion || t[1] === Se.C3_COMMAND.PrivateInputReport || t[1] === Se.C3_COMMAND.KeyMappingBatchReport || t[1] === Se.C3_COMMAND.RgbColorReport);
  return 0 === t[0] && r ? t.slice(1) : t
 }

 function v(e) {
  const t = y(e);
  if (0 === t.length) return null;
  if (t[0] === Se.C3_COMMAND.RgbColorReport) return me(t);
  if (t[0] === Se.C3_COMMAND.PrivateInputReport) {
   if (38 > t.length || 0 !== t[1] || 38 !== t[2]) return null;
   let e = 0;
   for (let r = 0; 37 > r; r++) e = 255 & e + t[r];
   return e === t[37] ? _e(t) : null
  }
  if (t[0] === Se.C3_COMMAND.KeyMappingBatchReport) return ge(t);
  const r = u(t, 2);
  if (4 > r || r > t.length || r > Se.C3_FRAME_LENGTH) return null;
  let a = 0;
  for (let e = 0; e < r - 1; e++) a = 255 & a + t[e];
  const n = {
   kind: "response",
   command: t[0],
   action: t[1],
   length: r,
   data: t.slice(3, r - 1),
   checksum: t[r - 1],
   checksumValid: a === t[r - 1],
   raw: t.slice(0, r)
  };
  return n.command === Se.C3_COMMAND.Macro && n.action === Se.C3_ACTION.RecordingCompleted ? S(n) : n
 }

 function S(e) {
  return {
   kind: "macroRecordReport",
   command: Se.C3_COMMAND.Macro,
   action: e.action,
   length: e.length,
   macroId: u(e.data, 0),
   result: u(e.data, 1),
   stepCount: u(e.data, 2),
   checksum: e.checksum,
   checksumValid: e.checksumValid,
   raw: e.raw
  }
 }

 function P() {
  return Buffer.alloc(0)
 }

 function I(e) {
  const t = Buffer.from(e);
  return {
   mac: Array.from(t.slice(0, 6)),
   hardwareVersion: l(t, 6),
   bluetoothVersion: l(t, 8),
   firmwareVersion: l(t, 10),
   dateYear: l(t, 12),
   dateMonth: u(t, 14),
   dateDay: u(t, 15),
   protocolVersion: l(t, 16),
   battery: u(t, 18),
   usbConnected: u(t, 19),
   deviceId: u(t, 20),
   jointlyFlag: u(t, 21),
   systemLayout: u(t, 22),
   uuid: Array.from(t.slice(23, 31))
  }
 }

 function E(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, "number" == typeof e ? e : e && e.enable), t
 }

 function R(e) {
  return {
   enable: u(Buffer.from(e), 0)
  }
 }

 function D(e) {
  const t = Buffer.alloc(2);
  return n(t, 0, e && e.sleep_time_min), n(t, 1, e && e.charge_base_enable), t
 }

 function L(e) {
  const t = Buffer.from(e);
  return {
   sleep_time_min: u(t, 0),
   charge_base_enable: u(t, 1)
  }
 }

 function b(e) {
  const t = Buffer.alloc(2);
  return n(t, 0, e && e.cal_type), n(t, 1, e && e.cal_action), t
 }

 function O(e) {
  const t = Buffer.from(e);
  return {
   cal_type: u(t, 0),
   cal_state: u(t, 1),
   result: u(t, 2)
  }
 }

 function T(e) {
  const t = Buffer.alloc(2);
  return i(t, 0, "number" == typeof e ? e : e && e.rate_hz), t
 }

 function C(e) {
  return {
   rate_hz: l(Buffer.from(e), 0)
  }
 }

 function A(e) {
  const t = Buffer.alloc(9);
  return n(t, 0, e && e.type), n(t, 1, e && void 0 !== e.index ? e.index : 255), n(t, 2, e && e.mode), i(t, 3, e && e.hue), n(t, 5, e && e.saturation), n(t, 6, e && e.value), n(t, 7, e && e.brightness), n(t, 8, e && e.speed), t
 }

 function N(e) {
  const t = Buffer.from(e);
  return {
   type: u(t, 0),
   index: u(t, 1, 255),
   mode: u(t, 2),
   hue: l(t, 3),
   saturation: u(t, 5),
   value: u(t, 6),
   brightness: u(t, 7),
   speed: u(t, 8)
  }
 }

 function k(e) {
  const t = Buffer.alloc(6);
  return n(t, 0, a(e.left_grip_level, 0, 4)), n(t, 1, a(e.right_grip_level, 0, 4)), n(t, 2, a(e.left_trigger_level, 0, 4)), n(t, 3, a(e.right_trigger_level, 0, 4)), n(t, 4, a(e.left_trigger_mode, 0, 2)), n(t, 5, a(e.right_trigger_mode, 0, 2)), t
 }

 function B(e) {
  const t = Buffer.from(e);
  if (6 > t.length) throw new Error("Invalid C3 vibration config length: " + t.length);
  return {
   left_grip_level: u(t, 0),
   right_grip_level: u(t, 1),
   left_trigger_level: u(t, 2),
   right_trigger_level: u(t, 3),
   left_trigger_mode: u(t, 4),
   right_trigger_mode: u(t, 5)
  }
 }

 function M(e) {
  const t = Buffer.alloc(6);
  return n(t, 0, e && e.left_grip_strength), n(t, 1, e && e.right_grip_strength), n(t, 2, e && e.left_trigger_strength), n(t, 3, e && e.right_trigger_strength), i(t, 4, e && e.duration_ms), t
 }

 function K(e) {
  return {
   result: u(Buffer.from(e), 0)
  }
 }

 function w(e) {
  return l(Buffer.from(e), 0)
 }

 function x(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, "number" == typeof e ? e : e && e.enable), t
 }

 function F(e) {
  return {
   enable: u(Buffer.from(e), 0)
  }
 }

 function U(e) {
  const t = Buffer.alloc(3);
  return n(t, 0, e && e.fine_action), n(t, 1, e && e.cal_port), n(t, 2, e && e.target_step), t
 }

 function X(e) {
  const t = Buffer.from(e);
  return {
   cal_state: u(t, 0),
   left_step_state: u(t, 1),
   right_step_state: u(t, 2)
  }
 }

 function G(e) {
  const t = Buffer.alloc(10);
  n(t, 0, e && e.key_id), n(t, 1, e && e.mapping_id);
  const r = e && e.map || [];
  for (let e = 0; 3 > e; e++) p(r[e]).copy(t, 2 + 2 * e);
  return n(t, 8, e && e.turbo_times), n(t, 9, e && e.toggle), t
 }

 function Y(e) {
  const t = Buffer.from(e);
  return {
   key_id: u(t, 0),
   mapping_id: u(t, 1),
   map: [h(t, 2), h(t, 4), h(t, 6)],
   turbo_times: u(t, 8),
   toggle: u(t, 9)
  }
 }

 function V(e, t) {
  const r = Buffer.alloc(2 * t);
  for (let a = 0; a < t; a++) p(e && e[a]).copy(r, 2 * a);
  return r
 }

 function z(e, t, r) {
  const a = [];
  for (let n = 0; n < r; n++) a.push(h(e, t + 2 * n));
  return a
 }

 function H(e) {
  const t = Buffer.alloc(20);
  for (let r = 0; 5 > r; r++) g(e && e[r]).copy(t, 4 * r);
  return t
 }

 function J(e, t) {
  const r = [];
  for (let a = 0; 5 > a; a++) r.push(_(e, t + 4 * a));
  return r
 }

 function W(e) {
  const t = Buffer.alloc(52);
  let r = 0;
  n(t, r++, e && e.imu_type), n(t, r++, e && e.open_way);
  const a = e && e.bind_key || [];
  for (let e = 0; 3 > e; e++) n(t, r++, void 0 === a[e] ? 255 : a[e]);
  return n(t, r++, e && e.axis), n(t, r++, e && e.rocker), V(e && e.Dpad_inner_map, 4).copy(t, r), r += 8, n(t, r++, e && e.joy_sens), n(t, r++, e && e.mouse_sens), n(t, r++, e && e.overlay_region), n(t, r++, e && e.y_div_x), i(t, r, e && e.deadzone), r += 2, i(t, r, e && e.side_deadzone), r += 2, i(t, r, e && e.anti_deadzone), r += 2, i(t, r, e && e.anti_side_deadzone), r += 2, n(t, r++, e && e.curve_type), n(t, r++, e && e.curve_rate), H(e && e.curve_point).copy(t, r), r += 20, n(t, r++, e && e.roll_axis_rev), n(t, r++, e && e.yaw_axis_rev), n(t, r++, e && e.vertical_rev), t
 }

 function j(e) {
  const t = Buffer.from(e);
  let r = 0;
  const a = {
   imu_type: u(t, r++),
   open_way: u(t, r++),
   bind_key: [],
   axis: 0,
   rocker: 0,
   Dpad_inner_map: [],
   joy_sens: 0,
   mouse_sens: 0,
   overlay_region: 0,
   y_div_x: 0,
   deadzone: 0,
   side_deadzone: 0,
   anti_deadzone: 0,
   anti_side_deadzone: 0,
   curve_type: 0,
   curve_rate: 0,
   curve_point: [],
   roll_axis_rev: 0,
   yaw_axis_rev: 0,
   vertical_rev: 0
  };
  return a.bind_key = [u(t, r++), u(t, r++), u(t, r++)], a.axis = u(t, r++), a.rocker = u(t, r++), a.Dpad_inner_map = z(t, r, 4), r += 8, a.joy_sens = u(t, r++), a.mouse_sens = u(t, r++), a.overlay_region = u(t, r++), a.y_div_x = u(t, r++), a.deadzone = l(t, r), r += 2, a.side_deadzone = l(t, r), r += 2, a.anti_deadzone = l(t, r), r += 2, a.anti_side_deadzone = l(t, r), r += 2, a.curve_type = u(t, r++), a.curve_rate = u(t, r++), a.curve_point = J(t, r), r += 20, a.roll_axis_rev = u(t, r++), a.yaw_axis_rev = u(t, r++), a.vertical_rev = u(t, r++), a
 }

 function q(e) {
  const t = Buffer.alloc(55);
  let r = 0;
  return n(t, r++, e && e.type), n(t, r++, e && e.resolution), n(t, r++, e && e.map_type), n(t, r++, e && e.overlay_region), V(e && e.Dpad_outer_map, 4).copy(t, r), r += 8, V(e && e.Dpad_inner_map, 4).copy(t, r), r += 8, n(t, r++, e && e.sensitivity), n(t, r++, e && e.y_div_x), i(t, r, e && e.deadzone), r += 2, i(t, r, e && e.side_deadzone), r += 2, i(t, r, e && e.anti_deadzone), r += 2, i(t, r, e && e.anti_side_deadzone), r += 2, n(t, r++, e && e.curve_type), n(t, r++, e && e.curve_rate), H(e && e.curve_point).copy(t, r), r += 20, n(t, r++, e && e.x_axis_rev), n(t, r++, e && e.y_axis_rev), n(t, r++, e && e.outerring), t
 }

 function $(e) {
  const t = Buffer.from(e);
  let r = 0;
  const a = {
   type: u(t, r++),
   resolution: u(t, r++),
   map_type: u(t, r++),
   overlay_region: u(t, r++),
   Dpad_outer_map: [],
   Dpad_inner_map: [],
   sensitivity: 0,
   y_div_x: 0,
   deadzone: 0,
   side_deadzone: 0,
   anti_deadzone: 0,
   anti_side_deadzone: 0,
   curve_type: 0,
   curve_rate: 0,
   curve_point: [],
   x_axis_rev: 0,
   y_axis_rev: 0,
   outerring: 0
  };
  return a.Dpad_outer_map = z(t, r, 4), r += 8, a.Dpad_inner_map = z(t, r, 4), r += 8, a.sensitivity = u(t, r++), a.y_div_x = u(t, r++), a.deadzone = l(t, r), r += 2, a.side_deadzone = l(t, r), r += 2, a.anti_deadzone = l(t, r), r += 2, a.anti_side_deadzone = l(t, r), r += 2, a.curve_type = u(t, r++), a.curve_rate = u(t, r++), a.curve_point = J(t, r), r += 20, a.x_axis_rev = u(t, r++), a.y_axis_rev = u(t, r++), a.outerring = u(t, r++), a
 }

 function Q(e) {
  const t = Buffer.alloc(3);
  return n(t, 0, e && e.joystick_id), o(t, 1, e && e.offset_x), o(t, 2, e && e.offset_y), t
 }

 function Z(e) {
  const t = Buffer.from(e);
  return {
   joystick_id: u(t, 0),
   offset_x: d(t, 1),
   offset_y: d(t, 2)
  }
 }

 function ee(e) {
  const t = Buffer.alloc(2);
  return n(t, 0, e && e.macro_id), n(t, 1, e && e.step_index), t
 }

 function te(e) {
  const t = Buffer.alloc(12);
  let r = 0;
  return n(t, r++, e && e.macro_id), n(t, r++, e && e.step_index), n(t, r++, e && e.step_count), n(t, r++, e && e.trigger_mode), n(t, r++, e && e.loop_enable), i(t, r, e && e.loop_interval_ms), r += 2, n(t, r++, e && e.key_code), i(t, r, e && e.interval_time_ms), r += 2, i(t, r, e && e.duration_time_ms), t
 }

 function re(e) {
  const t = Buffer.from(e);
  return {
   macro_id: u(t, 0),
   step_index: u(t, 1),
   step_count: u(t, 2),
   trigger_mode: u(t, 3),
   loop_enable: u(t, 4),
   loop_interval_ms: l(t, 5),
   key_code: u(t, 7),
   interval_time_ms: l(t, 8),
   duration_time_ms: l(t, 10)
  }
 }

 function ae(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, e && e.macro_id), t
 }

 function ne(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, e && e.trigger_id), t
 }

 function ie(e) {
  const t = Buffer.alloc(16);
  let r = 0;
  n(t, r++, e && e.trigger_id);
  const a = e && e.curve_point || [];
  for (let e = 0; 5 > e; e++) n(t, r++, a[e] && a[e].x), n(t, r++, a[e] && a[e].y);
  return n(t, r++, e && e.curve_type), n(t, r++, e && e.curve_rate), n(t, r++, e && e.quick_mode), n(t, r++, e && e.press_point), n(t, r++, e && e.release_point), t
 }

 function oe(e) {
  const t = Buffer.from(e);
  let r = 0;
  const a = {
   trigger_id: u(t, r++),
   curve_point: [],
   curve_type: 0,
   curve_rate: 0,
   quick_mode: 0,
   press_point: 0,
   release_point: 0
  };
  for (let e = 0; 5 > e; e++) a.curve_point.push({
   x: u(t, r++),
   y: u(t, r++)
  });
  return a.curve_type = u(t, r++), a.curve_rate = u(t, r++), a.quick_mode = u(t, r++), a.press_point = u(t, r++), a.release_point = u(t, r++), a
 }

 function se(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, "number" == typeof e ? e : e && e.cfg_idx), t
 }

 function ue(e) {
  const t = Buffer.from(e);
  if (1 !== t.length || 4 < t[0]) throw new Error("Invalid C3 profile switch response: " + t.toString("hex"));
  return {
   cfg_idx: t[0]
  }
 }

 function le(e) {
  const t = Buffer.alloc(33);
  n(t, 0, e && e.cfg_idx);
  const r = e && void 0 !== e.cfg_str ? e.cfg_str : e && e.profileName;
  return "string" == typeof r ? Buffer.from(r, "utf8").slice(0, 32).copy(t, 1) : r && Buffer.from(r).slice(0, 32).copy(t, 1), t
 }

 function de(e) {
  const t = Buffer.from(e);
  let r = t.slice(1, 33).toString("utf8").replace(/\0/g, "").trim();
  return {
   cfg_idx: u(t, 0),
   cfg_str: r,
   profileName: r
  }
 }

 function ce(e) {
  const t = Buffer.alloc(1);
  return n(t, 0, e && ("number" == typeof e ? e : e.turbo)), t
 }

 function fe(e) {
  return {
   turbo: u(Buffer.from(e), 0)
  }
 }

 function pe(e) {
  return Buffer.from(e.map(e => a(e, 0, 255, 0)))
 }

 function he(e) {
  return {
   ack: u(Buffer.from(e), 0)
  }
 }

 function ge(e) {
  const t = y(e),
   r = t.slice(1, 11);
  return {
   kind: "keyMappingReport",
   command: Se.C3_COMMAND.KeyMappingBatchReport,
   mapping: Y(r),
   raw: t.slice(0, 11)
  }
 }

 function _e(e) {
  const t = y(e);
  let r = 4;
  const a = {
   kind: "inputReport",
   command: Se.C3_COMMAND.PrivateInputReport,
   action: u(t, 1),
   length: u(t, 2),
   reserved: u(t, 3),
   key: 0,
   lx: 0,
   ly: 0,
   rx: 0,
   ry: 0,
   lt: 0,
   rt: 0,
   profileNum: 0,
   recordKey: 0,
   softwareVersion: 0,
   lxRaw: 0,
   lyRaw: 0,
   rxRaw: 0,
   ryRaw: 0,
   ltRaw: 0,
   rtRaw: 0,
   keyRaw: 0,
   changeSum: 0,
   checksum: 0
  };
  return a.key = f(t, r), r += 4, a.lx = c(t, r), r += 2, a.ly = c(t, r), r += 2, a.rx = c(t, r), r += 2, a.ry = c(t, r), r += 2, a.lt = u(t, r++), a.rt = u(t, r++), a.profileNum = u(t, r++), a.recordKey = u(t, r++), a.softwareVersion = l(t, r), r += 2, a.lxRaw = c(t, r), r += 2, a.lyRaw = c(t, r), r += 2, a.rxRaw = c(t, r), r += 2, a.ryRaw = c(t, r), r += 2, a.ltRaw = u(t, r++), a.rtRaw = u(t, r++), a.keyRaw = f(t, r), r += 4, a.changeSum = u(t, r), a.checksum = u(t, r + 1), a
 }

 function me(e) {
  const t = y(e),
   r = u(t, 1),
   a = [],
   n = Math.floor(ve(0, t.length - 2) / 3),
   i = ye(r, n);
  for (let e = 0; e < i; e++) {
   const r = 2 + 3 * e;
   a.push({
    r: u(t, r),
    g: u(t, r + 1),
    b: u(t, r + 2)
   })
  }
  return {
   kind: "rgbReport",
   command: Se.C3_COMMAND.RgbColorReport,
   rgbNum: r,
   rgb: a,
   raw: t
  }
 }
 var ye = Math.min,
  ve = Math.max;
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.decodeRgbReport = t.decodePrivateInputReport = t.decodeKeyMappingBatchReport = t.decodeBatchAck = t.encodeBatchRequest = t.decodeComboTurbo = t.encodeComboTurbo = t.decodeProfileName = t.encodeProfileName = t.decodeProfileSwitch = t.encodeProfileSwitch = t.decodeTrigger = t.encodeTrigger = t.encodeTriggerQuery = t.encodeMacroOperate = t.decodeMacroStep = t.encodeMacroStep = t.encodeMacroQuery = t.decodeStickCenter = t.encodeStickCenter = t.decodeStick = t.encodeStick = t.decodeMotion = t.encodeMotion = t.decodeKeyMapping = t.encodeKeyMapping = t.decodeFineCalibrationState = t.encodeFineCalibration = t.decodeEnable = t.encodeEnable = t.decodeDongleVersion = t.decodeResult = t.encodeVibrationTest = t.decodeVibrationConfig = t.encodeVibrationConfig = t.decodeLight = t.encodeLight = t.decodeReportRate = t.encodeReportRate = t.decodeCalibrationState = t.encodeCalibrationCommand = t.decodeChargeSleep = t.encodeChargeSleep = t.decodeRawReportEnable = t.encodeRawReportEnable = t.decodeBaseInfo = t.encodeBaseInfoRequest = t.decodeMacroRecordReport = t.decodeFrame = t.encodeFrame = void 0;
 const Se = r(48);
 t.encodeFrame = m, t.decodeFrame = v, t.decodeMacroRecordReport = S, t.encodeBaseInfoRequest = P, t.decodeBaseInfo = I, t.encodeRawReportEnable = E, t.decodeRawReportEnable = R, t.encodeChargeSleep = D, t.decodeChargeSleep = L, t.encodeCalibrationCommand = b, t.decodeCalibrationState = O, t.encodeReportRate = T, t.decodeReportRate = C, t.encodeLight = A, t.decodeLight = N, t.encodeVibrationConfig = k, t.decodeVibrationConfig = B, t.encodeVibrationTest = M, t.decodeResult = K, t.decodeDongleVersion = w, t.encodeEnable = x, t.decodeEnable = F, t.encodeFineCalibration = U, t.decodeFineCalibrationState = X, t.encodeKeyMapping = G, t.decodeKeyMapping = Y, t.encodeMotion = W, t.decodeMotion = j, t.encodeStick = q, t.decodeStick = $, t.encodeStickCenter = Q, t.decodeStickCenter = Z, t.encodeMacroQuery = ee, t.encodeMacroStep = te, t.decodeMacroStep = re, t.encodeMacroOperate = ae, t.encodeTriggerQuery = ne, t.encodeTrigger = ie, t.decodeTrigger = oe, t.encodeProfileSwitch = se, t.decodeProfileSwitch = ue, t.encodeProfileName = le, t.decodeProfileName = de, t.encodeComboTurbo = ce, t.decodeComboTurbo = fe, t.encodeBatchRequest = pe, t.decodeBatchAck = he, t.decodeKeyMappingBatchReport = ge, t.decodePrivateInputReport = _e, t.decodeRgbReport = me, t.default = {
  encodeFrame: m,
  decodeFrame: v,
  encodeBaseInfoRequest: P,
  decodeBaseInfo: I,
  encodeRawReportEnable: E,
  decodeRawReportEnable: R,
  encodeChargeSleep: D,
