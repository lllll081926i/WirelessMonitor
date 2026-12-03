// 证据 03 · C3Protocol 类（官方原文）
// 来源: main.js (beautified) 行 26310-26460，模块 r(334)
// 关键方法: getBaseInfo(26449), getLight(26601), setLight(26605), getDongleVersion(26713)

       if (!a(e) || void 0 === e || 0 >= e || 65535 < e) return "";
       const t = e.toString(16).padStart(4, "0");
       return /^\d{4}$/.test(t) ? `${+t.slice(0,2)}.${t.slice(2)}` : ""
      }(t.release)
    }
   }
  })
 })), t.configs = [t.deviceConfig, t.dongleConfig], t.default = t.configs
}, function(e, t, r) {
 "use strict";
 var a = this && this.__importDefault || function(e) {
  return e && e.__esModule ? e : {
   default: e
  }
 };
 Object.defineProperty(t, "__esModule", {
  value: !0
 }), t.C3Protocol = void 0;
 const n = r(4),
  i = r(48),
  o = a(r(202)),
  s = r(203),
  u = r(335),
  l = r(336);
 class d {
  constructor(e, t = {}) {
   this.options = t, this.lastVibrationSendLog = 0, this.lastVibrationChannels = "", this.lastVibrationReplyLog = 0, this.devicePath = e.path, this.channel = new s.HidRequestChannel(e.path, {
    encodeFrame: (t, r, a) => {
     const s = o.default.encodeFrame(t, r, a);
     if (t === i.C3_COMMAND.Calibration || t === i.C3_COMMAND.FineCalibration) {
      const a = t === i.C3_COMMAND.FineCalibration ? "FineCalibration" : "Calibration";
      n.info(`[C3][${a}][Send]`, e.path, {
       action: r,
       length: s[2],
       frame: s.slice(0, s[2]).toString("hex")
      })
     }
     if (t === i.C3_COMMAND.Vibration) {
      const t = Buffer.from(a),
       o = Array.from(t.slice(0, 4), e => 0 < e ? 1 : 0).join(""),
       u = Date.now();
      (r !== i.C3_ACTION.Test || o !== this.lastVibrationChannels || 1e3 <= u - this.lastVibrationSendLog) && (n.info("[C3][Vibration][Send]", e.path, {
       action: r,
       data: t.toString("hex"),
       frame: s.slice(0, s[2]).toString("hex")
      }), this.lastVibrationSendLog = u, this.lastVibrationChannels = o)
     }
     if (t === i.C3_COMMAND.Trigger && n.debug("[C3][HID] trigger write", e.path, {
       action: r,
       length: s[2],
       frame: s.slice(0, s[2]).toString("hex")
      }), t === i.C3_COMMAND.Light && n.debug("[C3][Light][Send]", e.path, {
       action: r,
       length: s[2],
       frame: s.slice(0, s[2]).toString("hex")
      }), t === i.C3_COMMAND.Macro || t === i.C3_COMMAND.ProfileSwitch) {
      const a = t === i.C3_COMMAND.Macro ? "Macro" : "ProfileAccess";
      n.debug(`[C3][${a}][Send]`, e.path, {
       action: r,
       frame: s.slice(0, s[2]).toString("hex")
      })
     }
     return s
    },
    decodeFrame: o.default.decodeFrame,
    hidFactory: t.hidFactory,
    onError: t.onError,
    onFrame: (e, t) => this.handleFrame(e, t)
   }), this.mappings = new l.BatchMappingReader(this.channel, {
    onMappingReport: t.onMappingReport
   }), this.heartbeat = new u.HeartbeatScheduler(() => this.sendHeartbeat(), {
    onError: t.onError
   })
  }
  open() {
   return this.channel.open(), this.heartbeat.start(), this
  }
  handleData(e) {
   this.channel.handleData(e)
  }
  handleFrame(e, t) {
   if ("inputReport" === e.kind && this.options.onInputReport && this.options.onInputReport(e, t), "rgbReport" === e.kind && this.options.onRgbReport && this.options.onRgbReport(e, t), "macroRecordReport" === e.kind && (e.checksumValid && 7 === e.length ? this.options.onMacroRecordReport && this.options.onMacroRecordReport(e, t) : n.warn("[C3][Macro] invalid completion report", this.devicePath, {
     length: e.length,
     checksumValid: e.checksumValid,
     frame: e.raw.toString("hex")
    })), "response" === e.kind && (e.command === i.C3_COMMAND.Macro || e.command === i.C3_COMMAND.ProfileSwitch)) {
    const t = e.command === i.C3_COMMAND.Macro ? "Macro" : "ProfileAccess";
    n.debug(`[C3][${t}][Recv]`, this.devicePath, {
     action: e.action,
     frame: e.raw.toString("hex"),
     checksumValid: e.checksumValid
    })
   }
   if (this.mappings.handleFrame(e), "response" === e.kind && (e.command === i.C3_COMMAND.Calibration || e.command === i.C3_COMMAND.FineCalibration)) {
    const t = e.command === i.C3_COMMAND.FineCalibration ? "FineCalibration" : "Calibration";
    n.info(`[C3][${t}][Recv]`, this.devicePath, {
     action: e.action,
     length: e.length,
     data: e.data.toString("hex"),
     frame: e.raw.toString("hex"),
     checksumValid: e.checksumValid
    })
   }
   if ("response" === e.kind && e.command === i.C3_COMMAND.Vibration) {
    const t = Date.now(),
     r = !e.checksumValid || e.action === i.C3_ACTION.Test && (1 !== e.data.length || 0 !== e.data[0]);
    (e.action !== i.C3_ACTION.Test || r || 1e3 <= t - this.lastVibrationReplyLog) && (n.info("[C3][Vibration][Recv]", this.devicePath, {
     action: e.action,
     data: e.data.toString("hex"),
     frame: e.raw.toString("hex"),
     checksumValid: e.checksumValid
    }), this.lastVibrationReplyLog = t)
   }
   "response" === e.kind && e.checksumValid && e.command === i.C3_COMMAND.Trigger && n.debug("[C3][HID] trigger response", {
    action: e.action,
    data: e.data.toString("hex")
   }), "response" === e.kind && e.command === i.C3_COMMAND.Light && n.debug("[C3][Light][Recv]", this.devicePath, {
    action: e.action,
    length: e.length,
    checksumValid: e.checksumValid,
    data: e.data.toString("hex"),
    frame: e.raw.toString("hex")
   })
  }
  request(e, t = i.C3_ACTION.Query, r = [], a = s.REQUEST_TIMEOUT) {
   return this.channel.request(e, t, r, a)
  }
  withExternalTransport(e) {
   return this.channel.withExternalTransport(e, () => {
    if (this.mappings.isReading) throw new Error("C3 mapping reports are still being read")
   })
  }
  async sendHeartbeat() {
   if (this.channel.isOpen) try {
    this.channel.writeFrame(i.C3_COMMAND.Heartbeat, i.C3_ACTION.Notify, [])
   } catch (e) {
    this.heartbeat.stop(), this.options.onError && this.options.onError(e instanceof Error ? e : new Error(e + ""))
   }
  }
  async getBaseInfo() {
   const e = await this.request(i.C3_COMMAND.BaseInfo, i.C3_ACTION.Query, o.default.encodeBaseInfoRequest());
   return o.default.decodeBaseInfo(e.data)
  }
  async getProfileIndex() {
   const e = await this.request(i.C3_COMMAND.ProfileSwitch, i.C3_ACTION.Query, o.default.encodeProfileSwitch(0));
   return o.default.decodeProfileSwitch(e.data).cfg_idx
  }
  async selectProfileDataAccess(e) {
   const t = await this.request(i.C3_COMMAND.ProfileSwitch, i.C3_ACTION.SelectProfileDataAccess, o.default.encodeProfileSwitch(e)),
    r = o.default.decodeProfileSwitch(t.data).cfg_idx;
   if (r !== e) throw new Error(`C3 profile access selection mismatch: expected ${e}, got ${r}`);
