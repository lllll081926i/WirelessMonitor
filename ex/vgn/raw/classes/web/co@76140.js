class co {
  device;
  reportId = 19;
  deviceInfo;
  keyBuffer = [];
  profileBuffer = [];
  customKeyColorsBuffer = [];
  keyboardColorsBuffer = [];
  initKeyDataMatrix = no;
  batteryWaiters = [];
  suspendDeviceInfoSync = !1;
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        version: "",
        battery: -1,
        isWired: !1,
        baseInfo: { appVersion: "1.19" },
        fn1: [],
        fn2: [],
        dongle: !0,
        deviceOpen: !1,
        productName: this.device.productName,
        sleepList: Rn,
        info: { pid: this.device.productId, vid: this.device.vendorId },
        macros: [],
        performance: {},
        profile: 0,
        profileList: [{ value: 0, name: "profileName.default1" }],
        level: 0,
        lightInfo: {
          colors: wn,
          open: !1,
          mode: 0,
          speed: 0,
          luminance: 0,
          direction: !1,
          staticColor: 0,
          dynamicColor: "#FF0000",
        },
        dynamicLight: En,
        customLighting: [],
        keyShakeList: xn,
      }),
      this.getKeyboardMatrix(this.device.productId, this.device.vendorId));
  }
  getKeyboardMatrix(e, t) {
    return (64009 === e && 13652 === t && (this.initKeyDataMatrix = no), !0);
  }
  async getDeviceInfo() {
    try {
      await this.getBatteryInternal();
    } catch (e) {
      this.deviceInfo.battery = -1;
    }
    return { isWired: !1, battery: this.deviceInfo.battery };
  }
  async getDeviceAllData() {
    this.deviceInfo.deviceOpen = !0;
    try {
      await this.getBatteryInternal();
    } catch (e) {
      this.deviceInfo.battery = -1;
    }
    if (-1 == this.deviceInfo.battery) return (await this.deviceClose(), !1);
    (await this.readProfileBuffer(),
      await this.delay(500),
      await this.getKeyboardColors(),
      await this.delay(500),
      await this.defKey());
  }
  async setDeviceAllData(e) {
    const t = e || {},
      A = [],
      i = t.performance || {},
      a = this.hasOwn(t, "lightInfo") || this.hasOwn(t, "performance");
    this.suspendDeviceInfoSync = !0;
    const s = async (e, t, i) => {
      if (t)
        try {
          if (!1 === (await i()))
            return void A.push({
              module: e,
              success: !1,
              error: "module returned false",
            });
          A.push({ module: e, success: !0 });
        } catch (a) {
          A.push({
            module: e,
            success: !1,
            error: this.getConfigErrorMessage(a),
          });
        }
      else A.push({ module: e, success: !0, skipped: !0 });
    };
    try {
      return (
        this.ensureKeyboardMatrix(),
        (this.deviceInfo.profile = 0),
        a && (await this.readProfileBuffer()),
        await s("lightInfo", this.hasOwn(t, "lightInfo"), async () =>
          this.setLightingConfig(t.lightInfo),
        ),
        await s("performance", this.hasOwn(t, "performance"), async () =>
          this.setPerformanceConfig(i),
        ),
        await s(
          "keyMatrix",
          lo.some((e) => this.hasOwn(t, e)),
          async () => this.setKeyMatrixConfig(t),
        ),
        await s("customLighting", this.hasOwn(t, "customLighting"), async () =>
          this.setCustomLightingConfig(t.customLighting || []),
        ),
        await s("macros", this.hasOwn(t, "macros"), async () =>
          this.setMacroConfig(t.macros || []),
        ),
        { success: A.every((e) => e.skipped || e.success), results: A }
      );
    } finally {
      ((this.suspendDeviceInfoSync = !1), this.syncDeviceInfo());
    }
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async deviceOpen() {
    ((this.deviceInfo.deviceOpen = !0), this.syncDeviceInfo());
  }
  syncDeviceInfo() {
    this.suspendDeviceInfoSync ||
      xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  async getBattery() {
    return this.getBatteryInternal();
  }
  removeBatteryWaiter(e) {
    const t = this.batteryWaiters.indexOf(e);
    t >= 0 && this.batteryWaiters.splice(t, 1);
  }
  resolveBatteryWaiters(e) {
    if (74 !== e[0] || e.length <= 4) return;
    const t = [...this.batteryWaiters];
    this.batteryWaiters = [];
    for (const A of t) (clearTimeout(A.timeoutId), A.resolve(e));
  }
  async getBatteryInternal(e = 1e3) {
    const t = new Uint8Array([74, 1, 0, 0, 0]),
      A = await new Promise((A, i) => {
        const a = {
          resolve: A,
          timeoutId: setTimeout(() => {
            (this.removeBatteryWaiter(a), i(new Error("get battery timeout")));
          }, e),
        };
        (this.batteryWaiters.push(a),
          this.sendCmd(t, 1).catch((e) => {
            (clearTimeout(a.timeoutId), this.removeBatteryWaiter(a), i(e));
          }));
      });
    return ((this.deviceInfo.battery = A[4]), this.deviceInfo.battery);
  }
  async defKey() {
    await this.sendCmd(new Uint8Array([65, 1, 0, 0]), 1);
  }
  async setKey(e) {
    const t = e.key,
      A = e.value,
      i = e.layout ?? 0,
      a = { 0: this.deviceInfo.fn1, 1: this.deviceInfo.fn2 },
      s = i;
    A.length;
    const n = a[s],
      o = n.find((e) => e.index === t);
    if (!o) return !1;
    const r = Array.from(A);
    o.value instanceof Uint8Array
      ? o.value.set(new Uint8Array(r))
      : (o.value = r);
    const l = new Uint8Array(512);
    n.forEach((e, t) => {
      const A = 4 * t;
      l.set(new Uint8Array(e.value), A);
    });
    const c = 4 * t,
      d = Array.from(l.slice(c, c + 4));
    (o.value instanceof Uint8Array
      ? o.value.set(new Uint8Array(d))
      : (o.value = d),
      this.syncDeviceInfo());
    const g = [1, 0, 0, 0],
      u = this.deviceInfo.performance.osMode;
    try {
      await this.sendKeyMatrixPackets(l, s, u, g);
    } catch (h) {
      return (console.error("发送数据包失败:", h), !1);
    }
    return !0;
  }
  async sendKeyMatrixPackets(e, t, A, i, a = 14) {
    const s = Math.ceil(e.length / a);
    i[1] = s;
    for (let o = 0; o < s; o++) {
      const s = o * a,
        r = Math.min(s + a, e.length),
        l = e.slice(s, r),
        c = l.length,
        d = 0;
      let g;
      switch (t) {
        case 0:
        default:
          g = (d << 6) | c;
          break;
        case 1:
          g = (d << 6) | 16 | c;
          break;
        case 2:
          g = (d << 6) | 32 | c;
          break;
        case 3:
          g = (d << 6) | 48 | c;
      }
      i[3] = g;
      const u = o;
      i[2] = A ? 128 | u : 0 | u;
      const h = new Uint8Array(i.length + l.length);
      (h.set(i, 0), h.set(l, i.length));
      try {
        (await this.delay(50), await this.sendCmd(h));
      } catch (n) {
        throw (console.error(`发送第 ${o + 1} 个数据包失败:`, n), n);
      }
    }
  }
  async clearAllKey() {
    const e = [
      { level: 0, fnArray: this.deviceInfo.fn1 },
      { level: 1, fnArray: this.deviceInfo.fn2 },
    ];
    e.forEach(({ fnArray: e, level: t }, A) => {
      if (!e || 128 !== e.length)
        throw new Error(`fn${t} 数据不正确，需包含 128 个按键`);
    });
    for (const { level: A, fnArray: i } of e) {
      0 === A
        ? i.forEach((e) => {
            if (4 !== e.key.length)
              throw new Error(`index ${e.index} 的 key 长度应为 4 字节`);
            e.value = [...e.key];
          })
        : i.forEach((e, t) => {
            const A = 4 * t;
            e.value = Wn.slice(A, A + 4);
          });
      const e = new Uint8Array(512);
      i.forEach((t, A) => {
        const i = 4 * A;
        e.set(new Uint8Array(t.value), i);
      });
      const a = [1, 0, 0, 0],
        s = this.deviceInfo.performance.osMode;
      try {
        await this.sendKeyMatrixPackets(e, A, s, a);
      } catch (t) {
        return (console.error("发送数据包失败:", t), !1);
      }
    }
  }
  async setMacro(e) {
    const t = Array.isArray(e) ? ee.cloneDeep(e) : [],
      A = new Uint8Array(4 * t.length),
      i = [];
    let a = 4 * t.length,
      s = 0;
    for (let c = 0; c < t.length; c++) {
      const e = t[c] || {},
        n = e.macrolist || e.Events || e.content || e.actions || [],
        o = Array.isArray(n) ? n : [],
        r = [];
      for (const t of o) {
        const e = vn(t);
        e
          ? r.push({ action: t, macroCode: e })
          : console.warn(
              "Beiying V87 dongle macro action key value not found:",
              t,
            );
      }
      const l = Fn.stringToUint8Array(e.name || `macro${c}`),
        d = l.length,
        g = new Uint8Array(4 * r.length);
      for (let t = 0; t < r.length; t++) {
        const e = r[t],
          A = e.action,
          i = e.macroCode;
        let a = Number(A?.delay ?? A?.timeDifference ?? 0);
        ((!Number.isFinite(a) || a < 0) && (a = 0), (a = Math.floor(a)));
        const s = Fn.createMacroAction({
          actionType: i.actionType,
          pressState: 1 === Number(A?.keyStatus ?? A?.status),
          delay: a,
          keyCode: i.keyCode,
          wheelDirection: i.wheelDirection,
          wheelAmount: i.wheelAmount,
        });
        g.set(s, 4 * t);
      }
      const u = new Uint8Array([d, ...l, ...g]);
      ((s += u.length), i.push(u));
      const h = Fn.numberToLowHighUint8Array(a),
        b = Fn.numberToLowHighUint8Array(u.length);
      (A.set(h, 4 * c), A.set(b, 4 * c + 2), (a += u.length));
    }
    const n = new Uint8Array(s);
    let o = 0;
    for (let c = 0; c < i.length; c++) (n.set(i[c], o), (o += i[c].length));
    const r = new Uint8Array([...A, ...n]),
      l = Math.ceil(r.length / 14);
    for (let c = 0; c < l; c++) {
      const e = 14 * c,
        t = Math.min(e + 14, r.length),
        A = r.slice(e, t),
        i = A.length,
        a = new Uint8Array([3, l, c, i, ...A]);
      (await this.delay(50), await this.sendCmd(a));
    }
    return !0;
  }
  async readMacro() {
    const e = new Uint8Array([133, 0, 0, 0, 0, 252, 1, 0]),
      t = await this.sendCmd(e, 1),
      A = null == t?.getUint8(8) ? 0 : t?.getUint8(8) / 4;
    if (0 == A) return null;
    const i = new Uint8Array(4),
      a = 4 * (A - 1) + 8;
    i.set(new Uint8Array(t?.buffer, a, 4));
    const s =
        Fn.lowHighByteToNumber(i[0], i[1]) + Fn.lowHighByteToNumber(i[2], i[3]),
      n = new Uint8Array(s),
      o = Math.ceil(s / 512);
    let r = s;
    for (let c = 0; c < o; c++) {
      const e = r > 512 ? 512 : r,
        t = Fn.numberToLowHighUint8Array(e),
        A = new Uint8Array([133, 0, 0, o, c, t[0], t[1], 0]),
        i = await this.sendCmd(A, 1);
      (n.set(new Uint8Array(i?.buffer, 8, e)), (r -= e));
    }
    const l = [];
    for (let c = 0; c < A; c++) {
      const e = 4 * c + 8,
        A = t?.getUint8(e),
        i = n[A],
        a = n.slice(A + 1, i + A + 1),
        s = Fn.uint8ArrayToString(a);
      l.push(s);
    }
    return l;
  }
  async readProfileBuffer() {
    await this.sendCmd(new Uint8Array([68, 1, 0, 0, 0, 0, 0]), 1);
  }
  async setReport(e = 1) {}
  async setOsMode(e) {
    const t = 0 == e ? 0 : 1;
    ((this.profileBuffer[4] = t),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.osMode = 0 != e));
  }
  async setLockWin(e) {
    const t = 1 == e ? 1 : 0;
    ((this.profileBuffer[15] = t),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.lockWin = 1 == e));
  }
  async keyboardDelay(e) {
    const t = e ? 0 : 4;
    ((this.profileBuffer[3] = t),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.delayMode = 1 == e));
  }
  async allKeyLock(e) {
    const t = 1 == e ? 1 : 0;
    ((this.profileBuffer[16] = t),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.allKeyLock = 1 == e));
  }
  async setDormancy(e) {
    const t = 0 == e ? 0 : (60 * e) / 30;
    ((this.profileBuffer[24] = new Uint8Array([t])),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.sleepDelay = e));
  }
  async factoryDataReset() {
    (await this.clearAllKey(),
      await this.delay(1e3),
      await this.sendKeyboardLightPackets(Pn),
      await this.delay(1e3),
      await this.sendProfilePackets(Gn));
  }
  async setLightChroma(e) {
    await this.setLight(e);
  }
  async setLighting(e) {
    if (void 0 !== e.color) {
      const t = Fn.hex2rgb(e.color);
      ((this.deviceInfo.lightInfo.dynamicColor = e.color),
        await this.setKeyboardLightColor(t.r, t.g, t.b),
        await this.delay(30),
        !0 === this.deviceInfo.lightInfo.chroma &&
          (await this.setLight({ chroma: !1 })));
    } else await this.setLight(e);
  }
  async setLight(e) {
    let t = e.mode ?? this.deviceInfo.lightInfo.mode,
      A = e.speed ?? this.deviceInfo.lightInfo.speed,
      i = e.luminance ?? this.deviceInfo.lightInfo.luminance,
      a = e.chroma ?? this.deviceInfo.lightInfo.chroma;
    if (void 0 !== e.mode) {
      if (
        ((this.profileBuffer[9] = 0),
        (this.profileBuffer[10] = e.mode),
        (this.deviceInfo.lightInfo.mode = e.mode),
        0 == this.deviceInfo.lightInfo.chroma)
      ) {
        const e = this.deviceInfo.lightInfo.dynamicColor,
          t = Fn.hex2rgb(e);
        (await this.setKeyboardLightColor(t.r, t.g, t.b), await this.delay(50));
      }
      ((e.chroma = this.deviceInfo.lightInfo.chroma),
        (e.luminance = i),
        (e.speed = A));
    }
    const s = 57 + 2 * t;
    if (
      (void 0 !== e.luminance &&
        ((this.profileBuffer[9] = 0),
        (this.profileBuffer[s - 1] = e.luminance)),
      void 0 !== e.chroma || void 0 !== e.speed)
    ) {
      const t = 1 == a ? 7 : 0;
      if (
        ((this.profileBuffer[9] = 0),
        (this.profileBuffer[s] = Fn.createHexData(A, t)),
        void 0 !== e.chroma && !this.deviceInfo.lightInfo.chroma)
      ) {
        const e = Fn.hex2rgb(this.deviceInfo.lightInfo.dynamicColor);
        (await this.setKeyboardLightColor(e.r, e.g, e.b),
          await this.delay(100));
      }
    }
    (void 0 === e.mode &&
      void 0 === e.luminance &&
      void 0 === e.chroma &&
      void 0 === e.speed &&
      void 0 === e.type) ||
      (await this.sendProfilePackets(this.profileBuffer));
  }
  async sendProfilePackets(e, t = 14, A = 0) {
    const i = Math.ceil(e.length / t);
    for (let s = 0; s < i; s++) {
      const n = s * t,
        o = Math.min(n + t, e.length),
        r = e.slice(n, o),
        l = 127 & i,
        c = 127 & s,
        d = (A << 4) | r.length,
        g = new Uint8Array(r),
        u = new Uint8Array([4, l, c, d, ...g]);
      try {
        (await this.delay(100), await this.sendCmd(u));
      } catch (a) {
        throw (console.error(`发送第 ${s + 1} 个数据包失败:`, a), a);
      }
    }
  }
  async closedLighting() {
    (await this.setLighting({ mode: 0 }), this.syncDeviceInfo());
  }
  async setKeyboardLightColor(e, t, A) {
    (this.keyboardColorsBuffer && 0 != this.keyboardColorsBuffer.length) ||
      (await this.sendCmd(new Uint8Array([73, 1, 0, 0]), 1),
      await this.delay(100));
    const i = 7 * this.deviceInfo.lightInfo.mode * 3;
    ((this.keyboardColorsBuffer[i] = e),
      (this.keyboardColorsBuffer[i + 1] = t),
      (this.keyboardColorsBuffer[i + 2] = A),
      await this.sendKeyboardLightPackets(this.keyboardColorsBuffer));
  }
  async sendKeyboardLightPackets(e, t = 14, A = 0) {
    const i = Math.ceil(e.length / t);
    for (let s = 0; s < i; s++) {
      const n = s * t,
        o = Math.min(n + t, e.length),
        r = e.slice(n, o),
        l = 127 & i,
        c = 127 & s,
        d = (A << 4) | r.length,
        g = new Uint8Array(r),
        u = new Uint8Array([9, l, c, d, ...g]);
      try {
        (await this.delay(30), await this.sendCmd(u));
      } catch (a) {
        throw (console.error(`发送第 ${s + 1} 个数据包失败:`, a), a);
      }
    }
  }
  async getCustomKeyColors() {
    await this.sendCmd(new Uint8Array([66, 1, 0, 0]), 1);
  }
  async getKeyboardColors() {
    await this.sendCmd(new Uint8Array([73, 1, 0, 0]), 1);
  }
  async resetCustomLighting() {
    (this.customKeyColorsBuffer && 0 != this.customKeyColorsBuffer.length) ||
      (await this.getCustomKeyColors());
    for (let e = 0; e <= 125; e++) {
      const t = e,
        A = 126 + e,
        i = 252 + e;
      ((this.customKeyColorsBuffer[t] = 0),
        (this.customKeyColorsBuffer[A] = 0),
        (this.customKeyColorsBuffer[i] = 0));
    }
    await this.sendCustomLightingPackets(this.customKeyColorsBuffer);
  }
  async customSetLighting(e) {
    (this.customKeyColorsBuffer && 0 != this.customKeyColorsBuffer.length) ||
      (await this.getCustomKeyColors());
    const t = e.index,
      A = 126 + e.index,
      i = 252 + e.index;
    ((this.customKeyColorsBuffer[t] = e.r),
      (this.customKeyColorsBuffer[A] = e.g),
      (this.customKeyColorsBuffer[i] = e.b),
      await this.sendCustomLightingPackets(this.customKeyColorsBuffer));
  }
  async sendCustomLightingPackets(e, t = 14, A = 0, i = 0) {
    const a = Math.ceil(e.length / t);
    for (let n = 0; n < a; n++) {
      const o = n * t,
        r = Math.min(o + t, e.length),
        l = e.slice(o, r),
        c = 127 & a,
        d = 127 & n,
        g = (A << 6) | (i << 4) | l.length,
        u = new Uint8Array(l),
        h = new Uint8Array([2, c, d, g, ...u]);
      try {
        (await this.delay(30), await this.sendCmd(h));
      } catch (s) {
        throw (console.error(`发送第 ${n + 1} 个数据包失败:`, s), s);
      }
    }
  }
  async getCrc(e) {
    for (var t = this.reportId, A = 0; A < e.length; A++) t += e[A];
    return 255 & t;
  }
  async sendCmd(e, t = 0) {
    let A = new Uint8Array(e.length + 1);
    for (A.set(e, 0); A.length < 19;) A = new Uint8Array([...A, 0]);
    return (
      (A[A.length - 1] = await this.getCrc(A)),
      this.sendHidBuffer(A, t, !1)
    );
  }
  async sendHidBuffer(e, t, A = !0) {
    this.device.opened || (await this.device.open());
    try {
      if (A) {
        if ((await this.device.sendFeatureReport(this.reportId, e), t)) {
          return await this.device.receiveFeatureReport(this.reportId);
        }
      } else await this.device.sendReport(this.reportId, e);
    } catch (i) {
      return (
        console.error("Failed to send feature report1:", i),
        new DataView(new ArrayBuffer(0))
      );
    }
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  updateDeviceInfoFromProfile(e) {
    ((this.deviceInfo.performance.lockWin = 1 === e[15]),
      (this.deviceInfo.performance.allKeyLock = 1 === e[16]),
      (this.deviceInfo.performance.sleepDelay =
        0 == e[24] ? 0 : (30 * e[24]) / 60),
      (this.deviceInfo.performance.delayMode = 0 == e[3]));
    const t = e[10],
      A = 57 + 2 * t,
      i = e[A - 1],
      a = e[A],
      s = (a >> 4) & 15,
      n = 7 === (15 & a);
    ((this.deviceInfo.lightInfo.open = 0 !== t),
      (this.deviceInfo.lightInfo.mode = t),
      (this.deviceInfo.lightInfo.luminance = i),
      (this.deviceInfo.lightInfo.speed = s),
      (this.deviceInfo.lightInfo.chroma = n),
      this.syncDeviceInfo());
  }
  processCustomKeyData(e, t) {
    if (26 == e[2]) {
      const t = e.slice(4, 18);
      (this.customKeyColorsBuffer.push(...t),
        (this.deviceInfo.customLighting = this.initKeyDataMatrix.map((e) =>
          e.index < 0 || e.index > 125
            ? {
                index: e.index,
                name: e.name,
                keyValue: e.value,
                r: 0,
                g: 0,
                b: 0,
              }
            : {
                index: e.index,
                name: e.name,
                keyValue: e.value,
                r: this.customKeyColorsBuffer[e.index],
                g: this.customKeyColorsBuffer[126 + e.index],
                b: this.customKeyColorsBuffer[252 + e.index],
              },
        )),
        this.syncDeviceInfo());
    } else this.customKeyColorsBuffer.push(...t);
  }
  processKeyboardColorsData(e, t) {
    if (34 == e[2]) {
      const t = e.slice(4, e[3]);
      this.keyboardColorsBuffer.push(...t);
      const A = 7 * this.deviceInfo.lightInfo.mode * 3,
        i = this.keyboardColorsBuffer[A],
        a = this.keyboardColorsBuffer[A + 1],
        s = this.keyboardColorsBuffer[A + 2],
        n = `#${i?.toString(16).padStart(2, "0")}${a?.toString(16).padStart(2, "0")}${s?.toString(16).padStart(2, "0")}`;
      ((this.deviceInfo.lightInfo.staticColor =
        this.deviceInfo.lightInfo.colors.findIndex(
          (e) => e.toLowerCase() === n.toLowerCase(),
        )),
        (this.deviceInfo.lightInfo.dynamicColor = n));
    } else this.keyboardColorsBuffer.push(...t);
  }
  processProfileData(e, t) {
    if (9 == e[2]) {
      const t = e.slice(4, 6);
      (this.profileBuffer.push(...t),
        this.updateDeviceInfoFromProfile(this.profileBuffer));
    } else this.profileBuffer.push(...t);
  }
  readBuffer() {
    this.device.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer);
      if (74 == t[0] && t.length > 4) {
        this.resolveBatteryWaiters(t);
        const e = t[4];
        (t[5], (this.deviceInfo.battery = e));
      }
      if (
        ((1 != t[0] && 36 != t[1] && 35 != t[2]) || this.syncDeviceInfo(),
        65 == t[0] && 36 == t[1])
      ) {
        const e = t.slice(4, 18);
        if (35 == t[2]) {
          this.keyBuffer.push(...e);
          const A = this.initKeyDataMatrix.map((e, t) => {
            if (126 == t)
              return {
                index: e.index,
                name: e.name,
                key: e.value,
                value: e.value,
              };
            if (127 == t)
              return {
                index: e.index,
                name: e.name,
                key: e.value,
                value: e.value,
              };
            {
              const A = 4 * t,
                i = Array.from(this.keyBuffer.slice(A, A + 4));
              return { index: e.index, name: e.name, key: e.value, value: i };
            }
          });
          ((this.keyBuffer = []),
            14 == t[3]
              ? ((this.deviceInfo.fn1 = A),
                this.syncDeviceInfo(),
                await this.delay(50),
                await this.sendCmd(new Uint8Array([65, 1, 0, 16]), 1))
              : 30 == t[3] &&
                ((this.deviceInfo.fn2 = A), this.syncDeviceInfo()));
        } else this.keyBuffer.push(...e);
      }
      if (68 == t[0] && 10 == t[1]) {
        const e = t.slice(4, 18);
        this.processProfileData(t, Array.from(e));
      }
      if (66 == t[0]) {
        const e = t.slice(4, 18);
        this.processCustomKeyData(t, Array.from(e));
      }
      if (73 == t[0] && 35 == t[1]) {
        const e = t.slice(4, 18);
        this.processKeyboardColorsData(t, Array.from(e));
      }
      if (2 == t[0]) {
        0 == t[2] && (this.customKeyColorsBuffer = []);
        const e = t.slice(4, 18);
        this.processCustomKeyData(t, Array.from(e));
      }
      if (9 == t[0]) {
        0 == t[2] && (this.keyboardColorsBuffer = []);
        const e = t.slice(4, 18);
        this.processKeyboardColorsData(t, Array.from(e));
      }
      if (4 == t[0]) {
        0 == t[2] && (this.profileBuffer = []);
        const e = t.slice(4, 18);
        if (9 == t[2]) {
          const e = t.slice(4, 6);
          (this.profileBuffer.push(...e),
            await this.updateDeviceInfoFromProfile(this.profileBuffer));
        } else this.profileBuffer.push(...e);
      }
      10 == t[0] &&
        1 == t[1] &&
        0 == t[2] &&
        4 == t[3] &&
        (2 == t[4] && t[5],
        2 == t[4] && 1 == t[5] && (await this.deviceOpen()),
        5 == t[4] &&
          (t[6], (this.deviceInfo.battery = t[5]), this.syncDeviceInfo()));
    };
  }
  async setLightingConfig(e) {
    if (!e) return !1;
    const t =
      "string" == typeof e.dynamicColor
        ? e.dynamicColor
        : "string" == typeof e.color
          ? e.color
          : "string" == typeof e.staticColor
            ? e.staticColor
            : void 0;
    if (
      (this.hasOwn(e, "staticColor") &&
        (this.deviceInfo.lightInfo.staticColor = e.staticColor),
      t && (this.deviceInfo.lightInfo.dynamicColor = t),
      await this.setLight({
        mode: e.mode,
        speed: e.speed,
        luminance: e.luminance,
        direction: e.direction,
        chroma: e.chroma,
      }),
      t && !1 === e.chroma)
    ) {
      const e = Fn.hex2rgb(t);
      await this.setKeyboardLightColor(e.r, e.g, e.b);
    }
    return !0;
  }
  async setPerformanceConfig(e) {
    return (
      !!e &&
      (this.hasOwn(e, "osMode") && (await this.setOsMode(e.osMode ? 1 : 0)),
      this.hasOwn(e, "lockWin") && (await this.setLockWin(e.lockWin ? 1 : 0)),
      this.hasOwn(e, "delayMode")
        ? await this.keyboardDelay(e.delayMode ? 1 : 0)
        : this.hasOwn(e, "keyboardDelay") &&
          (await this.keyboardDelay(e.keyboardDelay ? 1 : 0)),
      this.hasOwn(e, "allKeyLock") &&
        (await this.allKeyLock(e.allKeyLock ? 1 : 0)),
      this.hasOwn(e, "sleepDelay")
        ? await this.setDormancyValue(e.sleepDelay)
        : this.hasOwn(e, "sleepTime") &&
          (await this.setDormancyValue(e.sleepTime)),
      !0)
    );
  }
  async setKeyMatrixConfig(e) {
    this.ensureKeyboardMatrix();
    const t = this.deviceInfo.performance.osMode,
      A = [1, 0, 0, 0];
    for (const [i, a] of lo.entries()) {
      const s = e[a];
      if (!Array.isArray(s)) continue;
      const n = this.ensureByKeyLayer(a, s),
        o = new Uint8Array(512);
      (n.forEach((e, t) => {
        o.set(this.normalizeKeyValueBytes(e.value), 4 * t);
      }),
        await this.sendKeyMatrixPackets(o, i, t, [...A]),
        (this.deviceInfo[a] = n),
        "fn1" === a && (this.keyBuffer = Array.from(o)));
    }
    return !0;
  }
  async setCustomLightingConfig(e) {
    return (
      !!Array.isArray(e) &&
      ((this.customKeyColorsBuffer &&
        0 !== this.customKeyColorsBuffer.length) ||
        (await this.getCustomKeyColors()),
      e.forEach((e) => {
        const t = this.pickNumber(e.index, e.id, e.key);
        void 0 === t ||
          t < 0 ||
          t > 125 ||
          ((this.customKeyColorsBuffer[t] = this.clampByte(e.r ?? e.color?.r)),
          (this.customKeyColorsBuffer[126 + t] = this.clampByte(
            e.g ?? e.color?.g,
          )),
          (this.customKeyColorsBuffer[252 + t] = this.clampByte(
            e.b ?? e.color?.b,
          )));
      }),
      await this.sendCustomLightingPackets(this.customKeyColorsBuffer),
      (this.deviceInfo.customLighting = ee.cloneDeep(e)),
      !0)
    );
  }
  async setMacroConfig(e) {
    if (!Array.isArray(e)) return !1;
    return (
      !1 !== (await this.setMacro(e)) &&
      ((this.deviceInfo.macros = ee.cloneDeep(e)), !0)
    );
  }
  async setDormancyValue(e) {
    const t = 0 == Number(e) ? 0 : 2 * Number(e);
    ((this.profileBuffer[24] = this.clampByte(t)),
      await this.sendProfilePackets(this.profileBuffer),
      (this.deviceInfo.performance.sleepDelay = e));
  }
  hasOwn(e, t) {
    return !!e && Object.prototype.hasOwnProperty.call(e, t);
  }
  getConfigErrorMessage(e) {
    if (!e) return "unknown error";
    if (e instanceof Error) return e.message;
    if ("string" == typeof e) return e;
    try {
      return JSON.stringify(e);
    } catch {
      return String(e);
    }
  }
  ensureKeyboardMatrix() {
    (Array.isArray(this.initKeyDataMatrix) &&
      0 !== this.initKeyDataMatrix.length) ||
      this.getKeyboardMatrix(this.device.productId, this.device.vendorId);
  }
  ensureByKeyLayer(e, t) {
    const A = Array.isArray(this.deviceInfo[e]) ? this.deviceInfo[e] : [];
    return this.initKeyDataMatrix.map((e) => {
      const i = t.find((t) => t && t.index === e.index),
        a = A.find((t) => t && t.index === e.index),
        s = ee.cloneDeep(i || a || {});
      return (
        (s.index = e.index),
        (s.name = s.name ?? e.name),
        (s.key = this.normalizeKeyValueBytes(s.key ?? e.value)),
        (s.value = this.normalizeKeyValueBytes(
          s.value ?? s.keyValue ?? s.key ?? e.value,
        )),
        s
      );
    });
  }
  normalizeKeyValueBytes(e) {
    const t = (
      e instanceof Uint8Array
        ? Array.from(e)
        : Array.isArray(e)
          ? e
          : "number" == typeof e
            ? [0, 0, 0, e]
            : [0, 0, 0, 0]
    )
      .slice(0, 4)
      .map((e) => this.clampByte(e));
    for (; t.length < 4;) t.push(0);
    return t;
  }
  pickNumber(...e) {
    for (const t of e) {
      if ("number" == typeof t && Number.isFinite(t)) return t;
      if ("string" == typeof t && "" !== t.trim()) {
        const e = Number(t);
        if (Number.isFinite(e)) return e;
      }
    }
  }
  clampByte(e) {
    const t = this.pickNumber(e) ?? 0;
    return Math.max(0, Math.min(255, Math.round(t)));
  }
}