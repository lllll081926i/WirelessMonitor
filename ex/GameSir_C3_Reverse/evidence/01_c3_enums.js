// 证据 01 · C3 指令号/动作号/灯效模式/按键 ID 枚举
// 来源: GameSir Connect 1.17.5 dist/electron/main.js (beautified) 行 5205-5330
// 模块: r(48)  —— 这是官方原文，未做任何改写

}, function(e) {
 e.exports = require("ffi-napi")
}, function(e, t) {
 "use strict";
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.C3_FRAME_LENGTH = t.C3_MACRO_KEYS = t.C3_PROFILE_KEYS = t.C3_KEY_ID = t.C3_LIGHT_MODE = t.C3_PROFILE_INDEX = t.C3_ACTION = t.C3_COMMAND = void 0, t.C3_COMMAND = {
  BaseInfo: 32,
  Heartbeat: 33,
  EnterUpgrade: 34,
  RawReport: 35,
  ChargeSleep: 36,
  Calibration: 37,
  ReportRate: 38,
  Light: 39,
  Vibration: 40,
  DpadDiagonalLock: 41,
  FineCalibration: 42,
  KeyMapping: 43,
  Motion: 44,
  Stick: 45,
  StickCenter: 46,
  Macro: 47,
  Trigger: 48,
  DpadStickSwap: 49,
  ProfileSwitch: 50,
  ProfileName: 51,
  ComboKeyTurbo: 52,
  KeyMappingBatch: 53,
  DongleVersion: 54,
  PrivateInputReport: 244,
  KeyMappingBatchReport: 245,
  RgbColorReport: 246
 }, t.C3_ACTION = {
  Query: 0,
  Notify: 0,
  Write: 1,
  Reset: 2,
  Test: 3,
  StartRecording: 3,
  StopRecording: 4,
  RecordingCompleted: 5,
  SelectProfileDataAccess: 2
 }, t.C3_PROFILE_INDEX = {
  Profile1: 0,
  Profile2: 1,
  Profile3: 2,
  Profile4: 3,
  Shift: 4
 }, t.C3_LIGHT_MODE = {
  Disabled: 0,
  SingleColor: 1,
  Breathing: 2,
  Rainbow: 3,
  Colorful: 4,
  FollowBattery: 5
 }, t.C3_KEY_ID = {
  CIR: 0,
  CRO: 1,
  TRI: 2,
  SQU: 3,
  L1: 4,
  L2: 5,
  L3: 6,
  R1: 7,
  R2: 8,
  R3: 9,
  Sel: 10,
  Sta: 11,
  Left: 12,
  Right: 13,
  Up: 14,
  Under: 15,
  FL1: 36,
  FR1: 37,
  FL2: 38,
  FR2: 39,
  FL3: 40,
  FR3: 41,
  Camera: 45,
  NC: 255
 }, t.C3_PROFILE_KEYS = ["CIR", "CRO", "TRI", "SQU", "L1", "L2", "L3", "R1", "R2", "R3", "Sel", "Sta", "Camera", "Left", "Right", "Up", "Under", "FL1", "FR1", "FL2", "FR2", "FL3", "FR3"], t.C3_MACRO_KEYS = ["FL1", "FR1", "FL2", "FR2", "FL3", "FR3"], t.C3_FRAME_LENGTH = 64, t.default = {
  C3_COMMAND: t.C3_COMMAND,
  C3_ACTION: t.C3_ACTION,
  C3_PROFILE_INDEX: t.C3_PROFILE_INDEX,
  C3_LIGHT_MODE: t.C3_LIGHT_MODE,
  C3_KEY_ID: t.C3_KEY_ID,
  C3_PROFILE_KEYS: t.C3_PROFILE_KEYS,
  C3_MACRO_KEYS: t.C3_MACRO_KEYS,
  C3_FRAME_LENGTH: t.C3_FRAME_LENGTH
 }
}, function(e, t, r) {
 "use strict";

 function a(e) {
  if ("string" != typeof e) return "";
  var t = e.replace(/^\uFEFF/, "").trim();
  return 2 < t.length && '"' === t[0] && '"' === t[t.length - 1] && (t = t.slice(1, -1).trim()), t
 }

 function n(e) {
  return null !== e && "object" === (void 0 === e ? "undefined" : b()(e)) && !Array.isArray(e)
 }

 function i(e) {
  return void 0 === e ? void 0 : JSON.parse(g()(e))
 }

 function o(e) {
  var t = 1 < arguments.length && void 0 !== arguments[1] ? arguments[1] : "DecodeFailed";
  return e && e.message && k.has(e.message) ? e.message : t
 }

 function s(e) {
  try {
   return {
    keyCount: O.isPlainObject(e) ? m()(e).length : 0,
    jsonLength: g()(e || {}).length
   }
  } catch (e) {
   return {
    keyCount: 0,
    jsonLength: 0
   }
  }
 }
