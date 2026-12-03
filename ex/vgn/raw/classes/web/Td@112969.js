class Td {
  device;
  reportId = 240;
  deviceInfo;
  keyboardFunctionBuffer = null;
  keyboardLightingBuffer = null;
  initKeyDataMatrix = [];
  ioQueue = Promise.resolve();
  reportWaiters = [];
  suspendDeviceInfoSync = !1;
  constructor(e, t = {}) {
    ((this.device = e),
      (this.suspendDeviceInfoSync = !!t.probeOnly),
      (this.deviceInfo = {
        version: "",
        battery: 0,
        charging: !1,
        isWired: !0,
        linkType: 1,
        serveProvider: "yjxkeyboard",
        baseInfo: { appVersion: "" },
        fn1: [],
        fn2: [],
        fn3: [],
        fn4: [],
        dongle: !1,
        deviceOpen: !1,
        productName: "",
        sleepList: xd,
        info: { pid: this.device.productId, vid: this.device.vendorId },
        macros: [],
        performance: { lockWin: !1, sleepDelay: 0 },
        profileList: [{ value: 0, name: "profileName.default1" }],
        level: 0,
        lightInfo: {
          colors: Id,
          colorList: Ed,
          open: !1,
          mode: 0,
          speed: 0,
          luminance: 0,
          direction: !1,
          staticColor: "#FF0000",
        },
        dynamicLight: Sd,
      }),
      this.getKeyboardMatrix(this.device.vendorId, this.device.productId),
      this.readBuffer());
  }
  async getDeviceInfo() {
    return this.runExclusive(async () => {
      try {
        await this.getBatteryInternal();
      } catch (e) {
        ((this.deviceInfo.battery = 0), (this.deviceInfo.charging = !1));
      }
      return {
        isWired: this.deviceInfo.isWired,
        linkType: this.deviceInfo.isWired ? 1 : 2,
        battery: this.deviceInfo.battery,
      };
    });
  }
  stopRead() {
    this.device && (this.device.oninputreport = null);
    for (const e of this.reportWaiters) clearTimeout(e.timeoutId);
    this.reportWaiters = [];
  }
  getKeyboardMatrix(e, t) {
    const A = Md.map((e) => ({ ...e, value: [...e.value] }));
    43172 === e && 9045 === t
      ? ((this.initKeyDataMatrix = A),
        (this.deviceInfo.productName = "VGN N87"),
        (this.deviceInfo.isWired = !0),
        (this.deviceInfo.dongle = !1),
        (this.deviceInfo.linkType = 1),
        (this.deviceInfo.groupsImage =
          "https://cdn.vgnclub.com/guide/vgn-qq.png"),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-n87.pdf"))
      : 43173 === e &&
        8789 === t &&
        ((this.initKeyDataMatrix = A),
        (this.deviceInfo.productName = "VGN N87"),
        (this.deviceInfo.isWired = !1),
        (this.deviceInfo.dongle = !0),
        (this.deviceInfo.linkType = 2),
        (this.deviceInfo.groupsImage =
          "https://cdn.vgnclub.com/guide/vgn-qq.png"),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-n87.pdf"));
  }
  async getDeviceAllData() {
    return this.runExclusive(async () => {
      this.deviceInfo.deviceOpen = !0;
      try {
        return (
          await this.getBatteryInternal(),
          await this.readAllKeyLayers(),
          await this.getLightingInternal(),
          await this.readProfileBufferInternal(),
          await this.getVersionInternal(),
          !0
        );
      } catch (e) {
        return (
          console.warn("Failed to initialize YJX keyboard:", e),
          await this.deviceClose(),
          !1
        );
      }
    });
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
  async runExclusive(e) {
    const t = this.ioQueue.catch(() => {});
    let A;
    ((this.ioQueue = new Promise((e) => {
      A = e;
    })),
      await t);
    try {
      return await e();
    } finally {
      A();
    }
  }
  removeReportWaiter(e) {
    const t = this.reportWaiters.indexOf(e);
    t >= 0 && this.reportWaiters.splice(t, 1);
  }
  resolveReportWaiters(e) {
    for (let A = this.reportWaiters.length - 1; A >= 0; A--) {
      const i = this.reportWaiters[A];
      let a = !1;
      try {
        a = i.predicate(e);
      } catch (t) {
        a = !1;
      }
      a &&
        (clearTimeout(i.timeoutId),
        this.reportWaiters.splice(A, 1),
        i.resolve(e));
    }
  }
  async sendCmdAndWait(e, t, A = 1200, i = 2, a) {
    let s;
    for (let o = 0; o <= i; o++) {
      a?.();
      try {
        return await new Promise((i, a) => {
          const s = {
            predicate: t,
            resolve: i,
            reject: a,
            timeoutId: setTimeout(() => {
              (this.removeReportWaiter(s),
                a(
                  new Error(
                    `report timeout: ${Array.from(e)
                      .map((e) => e.toString(16).padStart(2, "0"))
                      .join(" ")}`,
                  ),
                ));
            }, A),
          };
          (this.reportWaiters.push(s),
            this.sendCmd(e, 1).catch((e) => {
              (clearTimeout(s.timeoutId), this.removeReportWaiter(s), a(e));
            }));
        });
      } catch (n) {
        s = n;
      }
    }
    throw s;
  }
  buildProtocolPayload(e, t = 0, A = 0, i = 0, a = new Uint8Array(0)) {
    if (!Number.isInteger(A) || A < 0 || A > 65535)
      throw new RangeError(`protocol address out of range: ${A}`);
    if (!Number.isInteger(t) || t < 0 || t > rd)
      throw new RangeError(`protocol data length out of range: ${t}`);
    if (a.length > rd || a.length > t)
      throw new RangeError(
        `protocol payload length mismatch: ${a.length}/${t}`,
      );
    const s = new Uint8Array(63);
    return (
      (s[0] = 255 & e),
      (s[1] = 2),
      (s[3] = t),
      (s[4] = 255 & A),
      (s[5] = (A >>> 8) & 255),
      (s[6] = 255 & i),
      s.set(a, 7),
      s
    );
  }
  calculateProtocolChecksum(e) {
    let t = 0;
    for (let A = 3; A < e.length; A++) t = (t + e[A]) & 255;
    return t;
  }
  isProtocolResponse(e, t, A) {
    return (
      !(e.length < 7) &&
      e[0] === t &&
      2 === e[1] &&
      !(e[3] > 0 && e[2] !== this.calculateProtocolChecksum(e)) &&
      (void 0 === A || (e[4] === (255 & A) && e[5] === ((A >>> 8) & 255)))
    );
  }
  getProtocolFrameData(e, t) {
    const A = e[3],
      i = A > 0 ? A : t,
      a = Math.max(0, e.length - 7);
    return e.slice(7, 7 + Math.min(i, t, a));
  }
  async sendProtocolCommandAndWait(e, t, A = 50, i = 3) {
    let a;
    for (let n = 0; n <= i; n++)
      try {
        return await new Promise((i, a) => {
          const s = {
            predicate: t,
            resolve: i,
            reject: a,
            timeoutId: setTimeout(() => {
              (this.removeReportWaiter(s),
                a(
                  new Error(
                    `protocol response timeout: cmd=0x${e[0].toString(16).padStart(2, "0")}`,
                  ),
                ));
            }, A),
          };
          (this.reportWaiters.push(s),
            this.sendHidBuffer(e, 0, !1).catch((e) => {
              (clearTimeout(s.timeoutId), this.removeReportWaiter(s), a(e));
            }));
        });
      } catch (s) {
        a = s;
      }
    throw a;
  }
  async readProtocolRange(e, t) {
    if (!Number.isInteger(t) || t < 0 || e + t > 65536)
      throw new RangeError(`protocol read range out of bounds: ${e}+${t}`);
    const A = new Uint8Array(t);
    let i = 0;
    for (; i < t;) {
      const a = Math.min(rd, t - i),
        s = e + i,
        n = this.buildProtocolPayload(gd, a, s),
        o = await this.sendProtocolCommandAndWait(n, (e) =>
          this.isProtocolResponse(e, gd, s),
        ),
        r = o[3];
      if (0 === r || r > a)
        throw new Error(`invalid key matrix response length: ${r}/${a}`);
      const l = this.getProtocolFrameData(o, r);
      if (l.length !== r)
        throw new Error(`truncated key matrix response: ${l.length}/${r}`);
      (A.set(l, i), (i += r));
    }
    return A;
  }
  normalizeLayer(e) {
    if (0 === e || 0 === e) return 0;
    if (1 === e || 16 === e) return 1;
    throw new RangeError(`2012c only defines normal and Fn layers: ${e}`);
  }
  mapKeyLayer(e) {
    if (e.length !== ld)
      throw new RangeError(`invalid key layer size: ${e.length}/512`);
    return this.initKeyDataMatrix.map((t) => {
      const A = [...t.value],
        i = 4 * t.index,
        a = Array.from(e.slice(i, i + 4)),
        s = a.every((e) => 0 === e) ? [...A] : a;
      return { index: t.index, name: t.name, key: A, value: s };
    });
  }
  isWritePacketAck(e, t, A) {
    return e[0] == t && (127 & e[2]) == (127 & A);
  }
  async sendPacketAndWaitAck(e, t, A, i = 1e3, a = 2) {
    await this.sendCmdAndWait(e, (e) => this.isWritePacketAck(e, t, A), i, a);
  }
  async readAllKeyLayers() {
    this.suspendDeviceInfoSync = !0;
    try {
      for (const e of [0, 1]) await this.readLayer(e);
    } finally {
      this.suspendDeviceInfoSync = !1;
    }
    this.syncDeviceInfo();
  }
  async getBattery() {
    return this.runExclusive(async () => this.getBatteryInternal());
  }
  async getBatteryInternal() {
    const e = this.buildProtocolPayload(vd, 2),
      t = await this.sendProtocolCommandAndWait(e, (e) =>
        this.isProtocolResponse(e, vd),
      ),
      A = this.getProtocolFrameData(t, 2);
    if (A.length < 2 || A[0] > 100)
      throw new Error(
        `invalid battery response: ${Array.from(t)
          .map((e) => e.toString(16).padStart(2, "0"))
          .join(" ")}`,
      );
    return (
      this.applyBatteryData(A),
      this.syncDeviceInfo(),
      this.deviceInfo.battery
    );
  }
  applyBatteryData(e) {
    ((this.deviceInfo.battery = e[0]), (this.deviceInfo.charging = 1 === e[1]));
  }
  async getVersion() {
    return this.runExclusive(async () => this.getVersionInternal());
  }
  async getVersionInternal() {
    const e = this.buildProtocolPayload(dd, 56),
      t = await this.sendProtocolCommandAndWait(e, (e) =>
        this.isProtocolResponse(e, dd, 0),
      ),
      A = this.getProtocolFrameData(t, 56);
    if (56 !== A.length)
      throw new Error(`invalid device info response length: ${A.length}/56`);
    const i = A.subarray(15, 18);
    if (!i.every((e) => e >= 48 && e <= 57)) {
      const e = Array.from(i)
        .map((e) => e.toString(16).padStart(2, "0"))
        .join(" ");
      throw new Error(`invalid software version bytes: ${e}`);
    }
    const a = Array.from(i, (e) => String.fromCharCode(e)).join(".");
    return (
      (this.deviceInfo.version = a),
      (this.deviceInfo.baseInfo.appVersion = a),
      this.syncDeviceInfo(),
      a
    );
  }
  async defKey() {
    await this.runExclusive(async () => {
      await this.readAllKeyLayers();
    });
  }
  async readLayer(e) {
    const t = this.normalizeLayer(e),
      A = await this.readProtocolRange(t * ld, ld);
    0 === t
      ? ((this.deviceInfo.fn1 = this.mapKeyLayer(A)),
        (this.deviceInfo.keyMatrix = A))
      : (this.deviceInfo.fn2 = this.mapKeyLayer(A));
  }
  async readKeyMatrix(e) {
    return this.runExclusive(async () => this.readKeyMatrixInternal(e));
  }
  async readKeyMatrixInternal(e) {
    if (void 0 !== e && 0 !== e && 0 !== e) {
      const t = this.normalizeLayer(e),
        A = await this.readProtocolRange(t * ld, ld);
      return (
        (this.deviceInfo.fn2 = this.mapKeyLayer(A)),
        this.syncDeviceInfo(),
        A
      );
    }
    const t = await this.readProtocolRange(0, ld),
      A = await this.readProtocolRange(ld, ld),
      i = new Uint8Array(1024);
    return (
      i.set(t),
      i.set(A, ld),
      (this.deviceInfo.fn1 = this.mapKeyLayer(t)),
      (this.deviceInfo.fn2 = this.mapKeyLayer(A)),
      (this.deviceInfo.keyMatrix = t),
      this.syncDeviceInfo(),
      i
    );
  }
  async setKey(e) {
    return this.runExclusive(async () => {
      if (!e || "object" != typeof e) throw new TypeError("invalid key params");
      const t = e.key;
      if (!Number.isInteger(t) || t < 0 || t >= 128)
        throw new RangeError(`key index out of range: ${t}`);
      const A = this.normalizeLayer(e.layout ?? 0);
      let i = e.value;
      if (
        !(Array.isArray(i) || i instanceof Uint8Array) ||
        4 !== i.length ||
        !Array.from(i).every((e) => this.isByte(e))
      )
        throw new RangeError("key value must contain exactly 4 bytes");
      const a = Uint8Array.from(i),
        s = 0 === A ? this.deviceInfo.fn1 : this.deviceInfo.fn2;
      if (!Array.isArray(s)) throw new Error(`key layer is not loaded: ${A}`);
      const n = s.find((e) => e.index === t);
      if (!n)
        throw new RangeError(
          `key index is not defined in current layout: ${t}`,
        );
      const o = A * ld + 4 * t,
        r = this.buildProtocolPayload(ud, a.length, o, 0, a),
        l = await this.sendProtocolCommandAndWait(r, (e) =>
          this.isProtocolResponse(e, ud, o),
        ),
        c = this.getProtocolFrameData(l, a.length);
      if (c.length !== a.length || c.some((e, t) => e !== a[t]))
        throw new Error(`invalid key write ack: address=${o}`);
      if (
        ((n.value = Array.from(a)),
        0 === A && this.deviceInfo.keyMatrix instanceof Uint8Array)
      ) {
        const e = new Uint8Array(this.deviceInfo.keyMatrix);
        (e.set(a, 4 * t), (this.deviceInfo.keyMatrix = e));
      }
      return (this.syncDeviceInfo(), !0);
    });
  }
  async sendKeyMatrixPackets(e, t, A = 56) {
    const i = this.normalizeLayer(t);
    if (e.length !== ld)
      throw new RangeError(`invalid key layer size: ${e.length}/512`);
    const a = Math.min(Math.max(1, A), rd),
      s = i * ld;
    for (let n = 0; n < e.length; n += a) {
      const t = e.slice(n, n + a),
        A = s + n,
        i = this.buildProtocolPayload(ud, t.length, A, 0, t);
      await this.sendProtocolCommandAndWait(i, (e) =>
        this.isProtocolResponse(e, ud, A),
      );
    }
  }
  async clearAllKey() {
    return this.runExclusive(async () => this.clearAllKeyInternal());
  }
  async clearAllKeyInternal() {
    const e = new Uint8Array(ld);
    return (
      await this.sendKeyMatrixPackets(e, 0),
      await this.sendKeyMatrixPackets(e, 1),
      (this.deviceInfo.fn1 = this.mapKeyLayer(e)),
      (this.deviceInfo.fn2 = this.mapKeyLayer(e)),
      (this.deviceInfo.keyMatrix = new Uint8Array(e)),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setMacro(e) {
    return (
      console.log("setMacro", e),
      this.runExclusive(async () => this.setMacroInternal(e))
    );
  }
  async setMacroInternal(e) {
    const t = this.buildMacroStorage(e);
    if (!t)
      return (console.error("Invalid Yongjiaxin keyboard macro data"), !1);
    return await this.writeMacroStorage(t);
  }
  async writeMacroStorage(e) {
    try {
      await this.delay(50);
      for (let A = 0; A < e.length; A += rd) {
        const t = e.slice(A, A + rd),
          i = this.buildProtocolPayload(hd, t.length, A, 0, t);
        ((i[2] = this.calculateProtocolChecksum(i)),
          await this.sendProtocolCommandAndWait(i, (e) =>
            this.isProtocolResponse(e, hd, A),
          ));
      }
      const t = this.buildProtocolPayload(bd, 0, 0, 0);
      return (
        (t[2] = this.calculateProtocolChecksum(t)),
        await this.sendProtocolCommandAndWait(t, (e) =>
          this.isProtocolResponse(e, bd, 0),
        ),
        !0
      );
    } catch (t) {
      return (
        console.error("Failed to write Yongjiaxin keyboard macro data:", t),
        !1
      );
    }
  }
  buildMacroStorage(e) {
    const t = Array.isArray(e) ? e : [e];
    if (t.length > 32) return null;
    const A = [];
    let i = 0;
    for (const l of t) {
      const e = Array.isArray(l?.content) ? l.content : l?.Events;
      if (!Array.isArray(e)) return null;
      const t = e.map((t, A) => this.createMacroAction(t, A === e.length - 1));
      if (t.some((e) => !e)) return null;
      const a = new Uint8Array(4 * t.length);
      (t.forEach((e, t) => {
        a.set(e, 4 * t);
      }),
        A.push(a),
        (i += a.length));
    }
    if (64 + i > 1564) return null;
    const a = new Uint8Array(64),
      s = new Uint8Array(i);
    let n = 64,
      o = 0;
    A.forEach((e, t) => {
      0 !== e.length &&
        (a.set(Rd.numberToLowHightUint8Array(n), 2 * t),
        s.set(e, o),
        (n += e.length),
        (o += e.length));
    });
    const r = new Uint8Array(64 + i);
    return (r.set(a), r.set(s, 64), r);
  }
  createMacroAction(e, t) {
    const A = Number(e?.keyStatus),
      i = Number(e?.delay);
    if (![0, 1].includes(A) || !Number.isInteger(i) || i < 0 || i > 65535)
      return null;
    const a = Number.isInteger(Number(e?.deviceType)),
      s = Number(a ? e.deviceType : e?.type),
      n = this.resolveMacroAction(e, s, a);
    if (!n) return null;
    const o = a ? 1 === A : 0 === A,
      r = (63 & n.type) | (o ? 64 : 0) | (t ? 128 : 0);
    return new Uint8Array([255 & i, (i >>> 8) & 255, r, n.code]);
  }
  resolveMacroAction(e, t, A) {
    return A
      ? 1 === t
        ? this.resolveKeyboardMacroAction(e)
        : 2 === t
          ? this.resolveMouseMacroAction(e?.value)
          : null
      : 0 === t
        ? this.resolveKeyboardMacroAction(e)
        : 1 === t
          ? this.resolveModifierMacroAction(e?.value)
          : 2 === t
            ? this.resolveMouseMacroAction(e?.value)
            : 5 === t
              ? this.resolveWheelMacroAction(e?.value)
              : null;
  }
  resolveKeyboardMacroAction(e) {
    const t = Number(e?.winValue),
      A = Number(e?.value),
      i = Number.isInteger(t) ? t : (Dd.get(A) ?? -1);
    if (i < 1 || i > 255) return null;
    const a = kd[i];
    return void 0 === a
      ? { type: Bd.Keyboard, code: i }
      : { type: Bd.ModifyKey, code: a };
  }
  resolveModifierMacroAction(e) {
    const t = Number(e),
      A = kd[t] ?? t;
    return this.isByte(A) && 0 !== A ? { type: Bd.ModifyKey, code: A } : null;
  }
  resolveMouseMacroAction(e) {
    const t = Cd[Number(e)];
    return [1, 2, 4, 8, 16].includes(t)
      ? { type: Bd.MouseButton, code: t }
      : null;
  }
  resolveWheelMacroAction(e) {
    const t = Number(e);
    return !Number.isInteger(t) || t < -127 || t > 127 || 0 === t
      ? null
      : { type: Bd.Wheel, code: 255 & t };
  }
  isByte(e) {
    return Number.isInteger(e) && e >= 0 && e <= 255;
  }
  async readProfileBuffer() {
    return this.runExclusive(async () => this.readProfileBufferInternal());
  }
  async readProfileBufferInternal() {
    const e = this.buildProtocolPayload(md, 9),
      t = await this.sendProtocolCommandAndWait(e, (e) =>
        this.isProtocolResponse(e, md, 0),
      ),
      A = this.getProtocolFrameData(t, 9);
    if (9 !== A.length)
      throw new Error(
        `invalid keyboard function response length: ${A.length}/9`,
      );
    return (
      (this.keyboardFunctionBuffer = new Uint8Array(A)),
      (this.deviceInfo.performance.lockWin = 1 === A[5]),
      (this.deviceInfo.performance.sleepDelay = A[8]),
      this.syncDeviceInfo(),
      new Uint8Array(A)
    );
  }
  async writeKeyboardFunctionBuffer(e) {
    if (9 !== e.length)
      throw new RangeError(
        `invalid keyboard function data length: ${e.length}/9`,
      );
    const t = this.buildProtocolPayload(fd, 9, 0, 0, e),
      A = await this.sendProtocolCommandAndWait(t, (e) =>
        this.isProtocolResponse(e, fd, 0),
      ),
      i = this.getProtocolFrameData(A, 9);
    if (9 !== i.length)
      throw new Error(`invalid keyboard function ack length: ${i.length}/9`);
    this.keyboardFunctionBuffer = new Uint8Array(i);
  }
  async setLockWin(e) {
    return this.runExclusive(async () => this.setLockWinInternal(e));
  }
  async setLockWinInternal(e) {
    const t = !0 === e || 1 === e,
      A = t ? 1 : 0,
      i =
        this.keyboardFunctionBuffer ?? (await this.readProfileBufferInternal()),
      a = new Uint8Array(i);
    ((a[5] = A),
      await this.writeKeyboardFunctionBuffer(a),
      (this.deviceInfo.performance.lockWin = t),
      this.syncDeviceInfo());
  }
  async setDormancy(e) {
    return this.runExclusive(async () => this.setDormancyInternal(e));
  }
  async setDormancyInternal(e) {
    if (!Number.isInteger(e) || e < 0 || e > 255)
      throw new RangeError(`dormancy time out of range: ${e}`);
    const t =
        this.keyboardFunctionBuffer ?? (await this.readProfileBufferInternal()),
      A = new Uint8Array(t);
    ((A[8] = e),
      await this.writeKeyboardFunctionBuffer(A),
      (this.deviceInfo.performance.sleepDelay = e),
      this.syncDeviceInfo());
  }
  async getlighting() {
    return this.runExclusive(async () => this.getLightingInternal());
  }
  async getLightingInternal() {
    const e = this.buildProtocolPayload(pd, cd),
      t = await this.sendProtocolCommandAndWait(e, (e) =>
        this.isProtocolResponse(e, pd, 0),
      ),
      A = this.getProtocolFrameData(t, cd);
    if (A.length < 8)
      throw new Error(`invalid backlight response length: ${A.length}/8`);
    const i = new Uint8Array(cd);
    return (
      i.set(A.subarray(0, cd)),
      (this.keyboardLightingBuffer = i),
      this.applyKeyboardLightingData(i),
      new Uint8Array(i)
    );
  }
  applyKeyboardLightingData(e) {
    const t = 1 === e[0];
    ((this.deviceInfo.lightInfo.open = t),
      (this.deviceInfo.lightInfo.mode = t ? e[2] : -1));
    const A = e[3];
    Number.isInteger(A) &&
      A >= 0 &&
      A <= 4 &&
      (this.deviceInfo.lightInfo.luminance = this.invertBacklightLevel(A, 4));
    const i = e[4];
    Number.isInteger(i) &&
      i >= 0 &&
      i <= 4 &&
      (this.deviceInfo.lightInfo.speed = this.invertBacklightLevel(i, 4));
    const a = e[7];
    (a < Id.length && (this.deviceInfo.lightInfo.staticColor = Id[a]),
      (this.deviceInfo.lightInfo.chroma = a === Id.length),
      this.syncDeviceInfo());
  }
  async writeKeyboardLightingBuffer(e) {
    if (e.length !== cd)
      throw new RangeError(`invalid backlight data length: ${e.length}/10`);
    const t = this.buildProtocolPayload(yd, cd, 0, 0, e);
    ((t[2] = this.calculateProtocolChecksum(t)),
      await this.sendProtocolCommandAndWait(t, (e) =>
        this.isProtocolResponse(e, yd),
      ),
      (this.keyboardLightingBuffer = new Uint8Array(e)),
      this.applyKeyboardLightingData(e));
  }
  invertBacklightLevel(e, t) {
    return t - e;
  }
  requireIntegerInRange(e, t, A, i) {
    if (!Number.isInteger(e) || e < A || e > i)
      throw new RangeError(`${t} out of range: ${e}`);
    return e;
  }
  resolveKeyboardLightingColor(e) {
    const t = this.hasOwn(e, "colorNumber")
      ? e.colorNumber
      : this.hasOwn(e, "color")
        ? e.color
        : e.staticColor;
    if ("number" == typeof t)
      return Number.isInteger(t) && t >= 0 && t <= 8 ? t : null;
    if ("string" == typeof t) {
      const e = Id.findIndex((e) => e.toLowerCase() === t.toLowerCase());
      if (e >= 0) return e;
    }
    return null;
  }
  async factoryDataReset() {
    return this.runExclusive(async () => this.factoryDataResetInternal());
  }
  async factoryDataResetInternal() {
    const e = this.buildProtocolPayload(wd);
    let t;
    (await this.sendProtocolCommandAndWait(
      e,
      (e) => this.isProtocolResponse(e, wd, 0),
      1e3,
      0,
    ),
      (this.keyboardFunctionBuffer = null),
      (this.keyboardLightingBuffer = null),
      (this.suspendDeviceInfoSync = !0));
    try {
      for (let e = 0; e <= 5; e++) {
        e > 0 && (await this.delay(300));
        try {
          (await this.readProfileBufferInternal(),
            await this.getLightingInternal(),
            await this.readKeyMatrixInternal());
          try {
            await this.getBatteryInternal();
          } catch {
            ((this.deviceInfo.battery = 0), (this.deviceInfo.charging = !1));
          }
          return ((this.deviceInfo.deviceOpen = !0), !0);
        } catch (A) {
          t = A;
        }
      }
      throw t instanceof Error
        ? t
        : new Error("factory reset succeeded but keyboard data reload failed");
    } finally {
      ((this.suspendDeviceInfoSync = !1), this.syncDeviceInfo());
    }
  }
  async setLighting(e) {
    return this.runExclusive(async () => this.setLightingInternal(e));
  }
  async setLightingInternal(e) {
    if (!e || "object" != typeof e)
      throw new TypeError("invalid backlight params");
    if (0 !== (e.lightType ?? 0)) return;
    const t = this.keyboardLightingBuffer ?? (await this.getLightingInternal()),
      A = new Uint8Array(t),
      i =
        (this.hasOwn(e, "mode") && -1 === e.mode) ||
        (this.hasOwn(e, "isClose") && e.isClose) ||
        (this.hasOwn(e, "open") && !e.open);
    if (i) A[0] = 0;
    else if (this.hasOwn(e, "mode")) {
      const t = this.requireIntegerInRange(e.mode, "backlight mode", 0, 9);
      if (1 === t) throw new RangeError("backlight mode 1 is reserved");
      ((A[0] = 1), (A[2] = t));
    } else
      this.hasOwn(e, "open")
        ? (A[0] = e.open ? 1 : 0)
        : this.hasOwn(e, "isClose") && (A[0] = e.isClose ? 0 : 1);
    if (this.hasOwn(e, "luminance")) {
      const t = this.requireIntegerInRange(
        e.luminance,
        "backlight luminance",
        0,
        4,
      );
      A[3] = this.invertBacklightLevel(t, 4);
    }
    if (this.hasOwn(e, "speed")) {
      const t = this.requireIntegerInRange(e.speed, "backlight speed", 0, 4);
      A[4] = this.invertBacklightLevel(t, 4);
    }
    const a =
        this.hasOwn(e, "colorNumber") ||
        this.hasOwn(e, "color") ||
        this.hasOwn(e, "staticColor"),
      s = a ? this.resolveKeyboardLightingColor(e) : null;
    null !== s && (A[7] = s);
    const n =
      i ||
      this.hasOwn(e, "mode") ||
      this.hasOwn(e, "open") ||
      this.hasOwn(e, "isClose") ||
      this.hasOwn(e, "luminance") ||
      this.hasOwn(e, "speed") ||
      this.hasOwn(e, "chroma") ||
      this.hasOwn(e, "direction");
    (a && null === s && !n) ||
      (this.hasOwn(e, "chroma") &&
        (e.chroma ? (A[7] = 8) : a || 8 !== A[7] || (A[7] = 0)),
      await this.writeKeyboardLightingBuffer(A),
      this.hasOwn(e, "mode") &&
        ((this.deviceInfo.lightInfo.mode = e.mode),
        (this.deviceInfo.lightInfo.open = -1 !== e.mode)),
      this.hasOwn(e, "luminance") &&
        (this.deviceInfo.lightInfo.luminance = e.luminance),
      this.hasOwn(e, "speed") && (this.deviceInfo.lightInfo.speed = e.speed),
      this.hasOwn(e, "direction") &&
        (this.deviceInfo.lightInfo.direction = !!e.direction),
      this.hasOwn(e, "open")
        ? ((this.deviceInfo.lightInfo.open = !!e.open),
          e.open || (this.deviceInfo.lightInfo.mode = -1))
        : this.hasOwn(e, "isClose") &&
          ((this.deviceInfo.lightInfo.open = !e.isClose),
          e.isClose && (this.deviceInfo.lightInfo.mode = -1)),
      null !== s &&
        s < Id.length &&
        (this.deviceInfo.lightInfo.staticColor = Id[s]),
      this.hasOwn(e, "chroma") &&
        (this.deviceInfo.lightInfo.chroma = !!e.chroma),
      this.syncDeviceInfo());
  }
  async setLightChroma(e) {
    return this.setLighting({
      lightType: e?.lightType ?? 0,
      chroma: e?.chroma,
    });
  }
  async getCrc(e) {
    for (var t = this.reportId, A = 0; A < e.length; A++) t += e[A];
    return 255 & t;
  }
  async sendCmd(e, t = 0) {
    const A = new Uint8Array(Math.max(19, e.length + 1));
    return (
      A.set(e, 0),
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
      } else {
        if (e.length > 63)
          throw new RangeError(
            `output report payload too large: ${e.length}/63`,
          );
        const t = 63 === e.length ? e : new Uint8Array(63);
        (t !== e && t.set(e), await this.device.sendReport(this.reportId, t));
      }
    } catch (i) {
      throw (console.error("Failed to send feature report1:", i), i);
    }
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  readBuffer() {
    this.device.oninputreport = (e) => {
      const t = new Uint8Array(
        e.data.buffer,
        e.data.byteOffset,
        e.data.byteLength,
      );
      if (
        void 0 !== e.reportId &&
        e.reportId !== this.reportId &&
        t[0] !== this.reportId
      )
        return;
      const A = t[0] === this.reportId ? t.slice(1) : t;
      if ((this.resolveReportWaiters(A), this.isProtocolResponse(A, vd))) {
        const e = this.getProtocolFrameData(A, 2);
        e.length >= 2 &&
          e[0] <= 100 &&
          (this.applyBatteryData(e), this.syncDeviceInfo());
      }
    };
  }
  hasOwn(e, t) {
    return !!e && Object.prototype.hasOwnProperty.call(e, t);
  }
}