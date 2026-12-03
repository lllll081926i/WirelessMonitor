// 证据 07 · C3 宏录制走 DLL 的桥接（官方原文）
// 来源: main.js (beautified) 行 16333-16367，模块 r(195)
// 关键: isC3DllMacroDevice 判 (13623, 4333|4335)；C3_Execute 需要 0xFF7A 接口唯一匹配

}, function(e, t, r) {
 "use strict";

 function a(e, t) {
  return 13623 === e && (4333 === t || 4335 === t)
 }
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.recordC3DllMacro = t.isC3DllMacroDevice = void 0;
 const n = r(4),
  i = r(48);
 t.isC3DllMacroDevice = a, t.recordC3DllMacro = async function(e, t, o, s) {
  async function u(e, t, r) {
   const a = await c.executeC3Async(e, t, r, r.length);
   if (!a || 0 !== a.status) throw new Error(`C3 DLL command 0x${e.toString(16)} failed`);
   return a.responseBuf
  }
  const l = i.C3_MACRO_KEYS.indexOf(o);
  if (-1 === l) throw new Error("Invalid C3 macro key: " + o);
  const d = r(34).devices().filter(e => a(e.vendorId, e.productId) && 65402 === e.usagePage && 1 === e.usage);
  if (1 !== d.length || d[0].path.toLowerCase() !== t.path.toLowerCase()) throw new Error("C3_Execute requires one matching C3 configuration device");
  const c = r(19).default;
  await e.withExternalTransport(async () => {
   const e = (await u(i.C3_COMMAND.BaseInfo, i.C3_ACTION.Query, Buffer.alloc(0))).subarray(0, 6);
   if (6 !== t.mac.length || !e.equals(Buffer.from(t.mac))) throw new Error("C3 DLL base-info MAC does not match the selected HID device");
   if ((await u(i.C3_COMMAND.ProfileSwitch, i.C3_ACTION.SelectProfileDataAccess, Buffer.from([t.profileIndex])))[0] !== t.profileIndex) throw new Error("C3 DLL profile selection was not confirmed");
   const r = s ? i.C3_ACTION.StartRecording : i.C3_ACTION.StopRecording,
    a = await u(i.C3_COMMAND.Macro, r, Buffer.from([l]));
   if (n.info("[C3][MacroDLL] record result", {
     keyName: o,
     macroId: l,
     action: r,
     result: a[0]
    }), 0 !== a[0]) throw new Error("C3 macro recording rejected by firmware: " + a[0])
  })
