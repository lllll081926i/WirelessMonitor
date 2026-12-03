// 证据 05 · lightingFeature：UI 灯效模式 ↔ 协议灯效模式 映射（官方原文）
// 来源: main.js (beautified) 行 12999-13110，模块 r(150)
// 关键: encodeLight(界面→协议), decodeLight(协议→界面), lightingFeature.write 的左右分写逻辑

 }), t.createC3ProfileFeatures = void 0;
 const a = r(204),
  n = r(205),
  i = r(206),
  o = r(207),
  s = r(150),
  u = r(338);
 t.createC3ProfileFeatures = function(e = 16) {
  const t = ["ProfileName", "KeyProfiles", "Sticks", "Motion", "Triggers", "Light", "BasicInfo", "GamepadInfo", "GlobalSetting", "DPad"];
  return [(0, a.createKeysFeature)(e), n.sticksFeature, i.motionFeature, o.triggersFeature, u.vibrationFeature, u.sleepFeature, u.reportRateFeature, s.lightingFeature, u.dpadFeature, u.nameFeature].map(e => Object.assign(Object.assign({}, e), {
   readOrder: t.indexOf(e.property)
  }))
 }
}, function(e, t, r) {
 "use strict";

 function a(e) {
  const t = f[+e];
  return void 0 === t ? u.C3_LIGHT_MODE.Disabled : t
 }

 function n(e) {
  const t = p[+e];
  return void 0 === t ? c.Disabled : t
 }

 function i(e, t) {
  if (!e || 2 !== e.type) return t;
  const r = {
    h: (0, d.clamp)(e.hue, 0, 359, t.color.h),
    s: (0, d.clamp)(e.saturation, 0, 100, t.color.s),
    b: (0, d.clamp)(e.value, 0, 100, t.color.b)
   },
   a = {
    h: t.color.h,
    s: t.color.s,
    b: t.color.b
   },
   i = Object.assign(Object.assign({}, r), {
    left: Object.assign({}, t.color.left || a),
    right: Object.assign({}, t.color.right || a)
   });
  return (0 === e.index || 255 === e.index) && (i.left = Object.assign({}, r)), (1 === e.index || 255 === e.index) && (i.right = Object.assign({}, r)), {
   light: {
    brightness: (0, d.clamp)(25 * e.brightness, 0, 100, t.light.brightness),
    speed: (0, d.clamp)(e.speed, 0, 255, t.light.speed),
    mode: n(e.mode)
   },
   color: i
  }
 }

 function o(e, t = 255) {
  const r = e || l.default.getCopiedDefaultProfile().Light,
   n = r.light,
   i = 0 === t ? "left" : 1 === t ? "right" : void 0,
   o = i && r.color[i] || r.color;
  return {
   type: 2,
   index: t,
   mode: a(n.mode),
   hue: (0, d.clamp)(o.h, 0, 359, 0),
   saturation: (0, d.clamp)(o.s, 0, 100, 100),
   value: (0, d.clamp)(o.b, 0, 100, 100),
   brightness: Math.round((0, d.clamp)(n.brightness, 0, 100, 100) / 25),
   speed: (0, d.clamp)(n.speed, 0, 255, 128)
  }
 }
 var s = this && this.__importDefault || function(e) {
  return e && e.__esModule ? e : {
   default: e
  }
 };
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.lightingFeature = t.encodeLight = t.decodeLight = t.rendererLightMode = t.protocolLightMode = void 0;
 const u = r(48),
  l = s(r(80)),
  d = r(60),
  c = {
   Disabled: 0,
   FollowBattery: 1,
   SingleColor: 2,
   Breathing: 3,
   Rainbow: 4
  },
  f = {
   [c.Disabled]: u.C3_LIGHT_MODE.Disabled,
   [c.FollowBattery]: u.C3_LIGHT_MODE.FollowBattery,
   [c.SingleColor]: u.C3_LIGHT_MODE.SingleColor,
   [c.Breathing]: u.C3_LIGHT_MODE.Breathing,
   [c.Rainbow]: u.C3_LIGHT_MODE.Rainbow
  },
  p = {
   [u.C3_LIGHT_MODE.Disabled]: c.Disabled,
   [u.C3_LIGHT_MODE.SingleColor]: c.SingleColor,
   [u.C3_LIGHT_MODE.Breathing]: c.Breathing,
   [u.C3_LIGHT_MODE.Rainbow]: c.Rainbow,
   [u.C3_LIGHT_MODE.Colorful]: c.Rainbow,
   [u.C3_LIGHT_MODE.FollowBattery]: c.FollowBattery
  };
 t.protocolLightMode = a, t.rendererLightMode = n, t.decodeLight = i, t.encodeLight = o, t.lightingFeature = {
  property: "Light",
  async read({
   protocol: e,
   profile: t
  }) {
   t.Light = i(await e.getLight(), t.Light)
  },
  write: async ({
   protocol: e,
   profile: t,
