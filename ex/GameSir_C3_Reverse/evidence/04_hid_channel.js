// 证据 04 · HidRequestChannel（官方原文）
// 来源: main.js (beautified) 行 17280-17400，模块 r(203)
// 关键: writeFrame 写 [0, ...frame] 共 65 字节；request 串行队列；超时 1800ms

  decodePrivateInputReport: _e,
  decodeRgbReport: me,
  decodeMacroRecordReport: S,
  decodeDongleVersion: w
 }
}, function(e, t, r) {
 "use strict";

 function a(e) {
  return e instanceof Error ? e : new Error(e + "")
 }
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.HidRequestChannel = t.REQUEST_TIMEOUT = void 0;
 const n = r(34),
  i = r(4);
 t.REQUEST_TIMEOUT = 1800;
 class o {
  constructor(e, t) {
   this.path = e, this.options = t, this.hid = null, this.destroyed = !1, this.queue = Promise.resolve(), this.pending = [], this.hidFactory = t.hidFactory || (e => new n.HID(e)), this.dataHandler = e => this.handleData(e), this.errorHandler = e => {
    const t = a(e);
    i.warn("[C3][HID] error", this.path, t.message), this.options.onError && this.options.onError(t)
   }
  }
  get isOpen() {
   return !!this.hid && !this.destroyed
  }
  open() {
   return this.hid || (this.destroyed = !1, this.hid = this.hidFactory(this.path), this.hid.on("data", this.dataHandler), this.hid.on("error", this.errorHandler)), this
  }
  handleData(e) {
   const t = this.options.decodeFrame(e);
   if (!t) return;
   if (this.options.onFrame && this.options.onFrame(t, Buffer.from(e)), "response" !== t.kind) return;
   if (!t.checksumValid) return void i.warn("[C3][HID] invalid checksum", this.path, t.command, t.raw && t.raw.toString("hex"));
   const r = this.pending.find(e => e.command === t.command && e.action === t.action);
   r && (this.pending = this.pending.filter(e => e !== r), clearTimeout(r.timer), r.resolve(t))
  }
  enqueue(e) {
   const t = this.queue.then(e, e);
   return this.queue = t.catch(() => {}), t
  }
  withExternalTransport(e, t) {
   return this.enqueue(async () => {
    if (!this.hid || this.destroyed) throw new Error("C3 HID is not open");
    t && t();
    const r = this.hid;
    this.hid = null;
    try {
     return r.removeListener("data", this.dataHandler), r.removeListener("error", this.errorHandler), r.close(), await e()
    } finally {
     this.destroyed || this.open()
    }
   })
  }
  writeFrame(e, t, r = []) {
   if (!this.hid || this.destroyed) throw new Error("C3 HID is not open");
   const a = this.options.encodeFrame(e, t, r);
   this.hid.write([0, ...Array.from(a)])
  }
  request(e, r = 0, n = [], i = t.REQUEST_TIMEOUT) {
   return this.enqueue(() => new Promise((t, o) => {
    if (this.destroyed || !this.hid) return void o(new Error("C3 HID is not open"));
    const s = {
     command: e,
     action: r,
     resolve: t,
     reject: o,
     timer: setTimeout(() => {
      this.pending = this.pending.filter(e => e !== s), o(new Error(`C3 command 0x${e.toString(16)} timeout`))
     }, i)
    };
    this.pending.push(s);
    try {
     this.writeFrame(e, r, n)
    } catch (e) {
     clearTimeout(s.timer), this.pending = this.pending.filter(e => e !== s), o(a(e))
    }
   }))
  }
  close() {
   if (this.destroyed = !0, this.pending.forEach(e => {
     clearTimeout(e.timer), e.reject(new Error("C3 HID closed"))
    }), this.pending = [], this.hid) {
    try {
     this.hid.removeListener("data", this.dataHandler), this.hid.removeListener("error", this.errorHandler), this.hid.close()
    } catch (e) {
     i.debug("[C3][HID] close failed", this.path, a(e).message)
    }
    this.hid = null
   }
  }
 }
 t.HidRequestChannel = o, t.default = o
}, function(e, t, r) {
 "use strict";

 function a(e) {
  return -1 !== d.C3_MACRO_KEYS.indexOf(e)
 }

 function n(e, t, r) {
  const a = (0, f.clamp)(t && t.mapping_id, 0, 3, 0),
   n = t && Array.isArray(t.map) ? t.map : [],
   i = n[0] && 4 === n[0].map_mode,
   o = [];
  for (let e = 0; e < a; e++) {
   const t = (0, p.decodeMap)(n[e], !1);
   t && "NC" !== t && o.push(t)
  }
  const s = function(e, t, r) {
    return r && r.steps && 0 < r.steps.length ? "Macro" : t && 0 !== t.length ? 1 < t.length ? "More" : t[0] === e ? "Self" : -1 < t[0].indexOf("_") ? "Keyboard" : "Mapped" : "Self"
   }(e, i ? ["Shift"] : o, r),
   u = {
    key: {
     keyName: "Macro" === s ? "Macro" : i ? "Shift" : 1 === o.length ? o[0] : 1 < o.length ? "More" : "",
     keyType: s,
     turbo: (0, f.clamp)(t && t.turbo_times, 0, 30, 0),
     key: e,
     mappingType: "Joystick",
     mapKeys: i ? ["Shift"] : o,
