// 证据 06 · createC3DeviceConfig：C3/N3S 设备描述（官方原文）
// 来源: main.js (beautified) 行 16524-16645，模块 r(201)
// 关键: ConfigModeVid=13623, UsagePage=65402(0xFF7A), HandleByDll=false

 }), t.createC3DeviceConfig = void 0;
 const a = r(148),
  n = r(48),
  i = r(340).default,
  o = {
   DPad: "DPad",
   LS: "LS",
   RS: "RS",
   Up: "Up",
   Left: "Left",
   Under: "Under",
   Right: "Right",
   LSLeft: "LSLeft",
   LSRight: "LSRight",
   LSUp: "LSUp",
   LSUnder: "LSUnder",
   RSLeft: "RSLeft",
   RSRight: "RSRight",
   RSUp: "RSUp",
   RSUnder: "RSUnder",
   L1: "LB",
   L2: "LT",
   L3: "LSB",
   FL1: "L4",
   FL2: "L5",
   FL3: "L6",
   R1: "RB",
   R2: "RT",
   R3: "RSB",
   FR1: "R4",
   FR2: "R5",
   FR3: "R6",
   TRI: "Y",
   CIR: "B",
   CRO: "A",
   SQU: "X",
   PS: "Home",
   Sel: "View",
   Sta: "Menu",
   Camera: "Screenshot",
   InnerLStickUp: "LSUp",
   InnerLStickDown: "LSUnder",
   InnerLStickLeft: "LSLeft",
   InnerLStickRight: "LSRight",
   InnerLStickUpLeft: "LSUpLeft",
   InnerLStickUpRight: "LSUpRight",
   InnerLStickDownLeft: "LSUnderLeft",
   InnerLStickDownRight: "LSUnderRight",
   InnerRStickUp: "RSUp",
   InnerRStickDown: "RSUnder",
   InnerRStickLeft: "RSLeft",
   InnerRStickRight: "RSRight",
   InnerRStickUpLeft: "RSUpLeft",
   InnerRStickUpRight: "RSUpRight",
   InnerRStickDownLeft: "RSUnderLeft",
   InnerRStickDownRight: "RSUnderRight",
   Fake: "Macro",
   Keyboard: "Keyboard",
   Mute: "Mute",
   Shift: "Shift",
   NC: "NC"
  },
  s = ["CRO", "CIR", "SQU", "TRI", "Up", "Under", "Left", "Right", "L1", "R1", "L2", "R2", "L3", "R3", "Sel", "Sta", "Camera", "Shift", "NC"],
  u = ["CRO", "CIR", "SQU", "TRI", "L1", "L2", "L3", "R1", "R2", "R3", "Up", "Under", "Left", "Right", "FL1", "FR1", "FL2", "FR2", "FL3", "FR3", "Sel", "Sta", "Camera"],
  l = {
   FL1: s,
   FR1: s,
   FL2: s,
   FR2: s,
   FL3: s,
   FR3: s
  };
 t.createC3DeviceConfig = function(e, t = a.createC3Composition) {
  const {
   model: r,
   productName: d,
   productType: c,
   pid: f,
   mode: p,
   cover: h
  } = e;
  return {
   Model: r,
   ProductName: d,
   Cover: h,
   ProductType: c,
   Mapping: Object.assign({}, o),
   MappingList: s.slice(),
   CanMappingKeys: u.slice(),
   Special: {
    SelectBtn: ["CRO"],
    CancelBtn: ["CIR"],
    NavigationKeys: ["LS", "DPad"]
   },
   SpecialMapping: JSON.parse(JSON.stringify(l)),
   GamepadInputDispatch: {
    mode: "mixedDualState",
    originalFirstKeys: ["CRO", "CIR", "Directional", "DPad_Up", "DPad_Down", "DPad_Left", "DPad_Right", "LS_Up", "LS_Down", "LS_Left", "LS_Right", "L1", "R1"]
   },
   Proxy: (e, r, a) => new i(e, r, a, t()),
   features: {
    ManualFirmwarePackageUpdate: "hidden",
    ProfileRename: "enabled",
    ProfileNameLength: 32,
    KeyboardAndMouse: "enabled",
    MacroKeys: n.C3_MACRO_KEYS.slice()
   },
   ConfigMethods: [],
   Modes: [{
    Mode: p,
    AssetsFolder: e.assetsFolder || "C3/gray",
    ConfigModeVid: void 0 === e.vid ? 13623 : e.vid,
    ConfigModePid: f,
    UsagePage: 65402,
    GamepadUsagePage: -1,
    HandleByDll: !1
   }]
  }
 }
}, function(e, t, r) {
 "use strict";

