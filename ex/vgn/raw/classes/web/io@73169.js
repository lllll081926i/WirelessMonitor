class io {
  device;
  reportId = 9;
  deviceInfo;
  initKeyDataMatrix;
  customLightBuf = new Uint8Array(378);
  suspendDeviceInfoSync = !1;
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        battery: 0,
        baseInfo: { appVersion: "" },
        isWired: !0,
        fn1: [],
        fn2: [],
        fn3: [],
        fn4: [],
        keyMatrix: new Uint8Array(504),
        profileBuf: new Uint8Array(128),
        dongle: !1,
        deviceOpen: !1,
        productName: this.device.productName,
        sleepList: Rn,
        info: { vid: this.device.vendorId, pid: this.device.productId },
        macros: [],
        performance: { osMode: !1 },
        profile: 0,
        profileList: [{ value: 0, name: "profileName.default1" }],
        level: 0,
        lightInfo: {
          colors: wn,
          mode: 0,
          speed: 0,
          luminance: 0,
          direction: !1,
          staticColor: 0,
          dynamicColor: "#FF0000",
        },
        dynamicLight: Bn,
        customLighting: [],
        keyShakeList: xn,
      }));
  }
  getKeyboardMatrix(e, t) {
    ((14621 == e && 8195 == t) || (14621 == e && 8196 == t)) &&
      ((this.initKeyDataMatrix = to),
      (this.deviceInfo.productName = "VGN N75 V2"),
      (this.deviceInfo.dynamicLight = Mn),
      (this.deviceInfo.manualPath =
        "https://cdn.vgnclub.com/guide/vgn-n75v2.pdf"));
  }
  async getDeviceInfo() {
    return (
      await this.getBattery(),
      { isWired: !0, battery: this.deviceInfo.battery }
    );
  }
  async getDeviceAllData() {
    (this.getKeyboardMatrix(this.device.vendorId, this.device.productId),
      await this.getBattery(),
      await this.delay(100));
    if (!(await this.readProfileBuffer())) return !1;
    (await this.delay(250),
      await this.getCustomKeyColors(),
      await this.delay(250));
    return (
      !!(await this.getKeyboardColors()) &&
      (await this.delay(250),
      await this.defKey(),
      (this.deviceInfo.deviceOpen = !0),
      this.syncDeviceInfo(),
      !0)
    );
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
      if ((this.ensureKeyboardMatrix(), (this.deviceInfo.profile = 0), a)) {
        if (!1 === (await this.readProfileBuffer(0)))
          throw new Error("read profile buffer failed");
      }
      return (
        await s("lightInfo", this.hasOwn(t, "lightInfo"), async () =>
          this.setLightingConfig(t.lightInfo),
        ),
        await s("performance", this.hasOwn(t, "performance"), async () =>
          this.setPerformanceConfig(i),
        ),
        await s(
          "keyMatrix",
          Ao.some((e) => this.hasOwn(t, e)),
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
  syncDeviceInfo() {
    this.suspendDeviceInfoSync ||
      xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  async getBattery() {
    const e = await this.sendCmd(new Uint8Array([135, 0, 0, 1, 0, 2, 0]), 1),
      t = new Uint8Array(e.buffer || e);
    (Array.from(t)
      .map((e) => e.toString(16).toUpperCase().padStart(2, "0"))
      .join(" "),
      (this.deviceInfo.battery = e?.getUint8(8) || 0));
  }
  async getVersion() {
    const e = await this.sendCmd(new Uint8Array([130, 1, 0, 1, 0, 6, 0]), 1);
    if (!(e instanceof DataView) || e.byteLength < 18)
      throw new Error("Invalid response: too short or not a DataView");
    const t = e.getUint8(16) / 8;
    this.deviceInfo.baseInfo.appVersion = `V${t}.0.0`;
  }
  parseChargingState(e, t) {
    if (!e) return !1;
    return 1 === ((e.getUint8(t) >> 4) & 15);
  }
  async defKey() {
    const e = [0, 1, 2, 3],
      t = ["fn1", "fn2", "fn3", "fn4"];
    if (128 !== this.initKeyDataMatrix.length)
      return (
        console.error("n75v2 数据长度不正确:", this.initKeyDataMatrix.length),
        !1
      );
    let A = !0;
    for (const [i, a] of e.entries()) {
      if (!e.includes(a)) {
        (console.error("无效的 layer 参数:", a), (A = !1));
        continue;
      }
      let i = !1,
        s = 0;
      for (; !i && s <= 3;) {
        const A = 3 & a,
          n = await this.sendCmd(new Uint8Array([131, A, 0, 1, 0, 248, 1]), 1);
        if (n && n.buffer instanceof ArrayBuffer) {
          if (!(n.buffer.byteLength < 520)) {
            const A = new Uint8Array(n.buffer, 8, 512);
            0 === a && (this.deviceInfo.keyMatrix = A);
            const s = this.initKeyDataMatrix.map((e, t) => {
                const i = 4 * t,
                  a = Array.from(A.slice(i, i + 4));
                return { index: e.index, name: e.name, key: e.value, value: a };
              }),
              o = t[e.indexOf(a)];
            ((this.deviceInfo[o] = s), (i = !0));
            continue;
          }
          console.error(
            `Layer ${a} buffer 长度不足: ${n.buffer.byteLength}（第 ${s + 1} 次尝试）`,
          );
        } else
          console.error(
            `Layer ${a} sendCmd 返回无效数据（第 ${s + 1} 次尝试）`,
          );
        (s++,
          s <= 3 &&
            (console.warn(`Layer ${a} 读取失败，正在第 ${s} 次重试...`),
            await this.delay(500)));
      }
      i || (console.error(`Layer ${a} 在 4 次尝试后仍然失败`), (A = !1));
    }
    return A;
  }
  async readKeyMatrix(e) {
    const t = await this.sendCmd(new Uint8Array([131, e, 0, 1, 0, 248, 1]), 1),
      A = new Uint8Array(t.buffer || t);
    Array.from(A)
      .map((e) => e.toString(16).toUpperCase().padStart(2, "0"))
      .join(" ");
  }
  async setKey(e) {
    const t = e.key;
    let A = e.value;
    const i = e.layout ?? 0;
    e.del;
    const a = {
        0: this.deviceInfo.fn1,
        1: this.deviceInfo.fn2,
        2: this.deviceInfo.fn3,
        3: this.deviceInfo.fn4,
      },
      s = i;
    (!(s in a) || !a[s] || a[s].length, A.length);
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
    const c = (3 & s) | ((this.deviceInfo.performance.osMode ? 1 : 0) << 2),
      d = this.deviceInfo.profile ?? 0;
    if (d < 0 || d > 2) throw new Error("profile 必须是 0, 1 或 2");
    const g = new Uint8Array([3, c, 7 & d, 1, 0, 248, 1]);
    await this.sendCmdWithBuffer(g, l);
    const u = 4 * t,
      h = Array.from(l.slice(u, u + 4));
    return (
      o.value instanceof Uint8Array
        ? o.value.set(new Uint8Array(h))
        : (o.value = h),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setSingleKey(e) {
    const t = 4 * e.key,
      A = Fn.buildKeyBuffer(e);
    this.deviceInfo.keyMatrix.set(A, t);
    const i = new Uint8Array([3, 0, 0, 1, 0, 248, 1]);
    await this.sendCmdWithBuffer(i, this.deviceInfo.keyMatrix);
  }
  async clearAllKey() {
    const e = [
      { level: 0, fnArray: this.deviceInfo.fn1 },
      { level: 1, fnArray: this.deviceInfo.fn2 },
      { level: 2, fnArray: this.deviceInfo.fn3 },
      { level: 3, fnArray: this.deviceInfo.fn4 },
    ];
    e.forEach(({ fnArray: e, level: t }, A) => {
      if (!e || 128 !== e.length)
        throw new Error(`fn${t} 数据不正确，需包含 128 个按键`);
    });
    for (const { level: t, fnArray: A } of e) {
      if (0 === t)
        A.forEach((e) => {
          if (4 !== e.key.length)
            throw new Error(`index ${e.index} 的 key 长度应为 4 字节`);
          e.value = [...e.key];
        });
      else if (1 === t) {
        let e;
        ((e =
          ((14621 == this.device.vendorId && 8195 == this.device.productId) ||
            (14621 == this.device.vendorId && this.device.productId),
          jn)),
          A.forEach((t, A) => {
            const i = 4 * A;
            t.value = e.slice(i, i + 4);
          }));
      } else
        A.forEach((e, t) => {
          const A = 4 * t;
          e.value = On.slice(A, A + 4);
        });
      const e = new Uint8Array(512);
      A.forEach((t, A) => {
        const i = 4 * A;
        e.set(new Uint8Array(t.value), i);
      });
      const i = (3 & t) | ((this.deviceInfo.performance.osMode ? 1 : 0) << 2),
        a = this.deviceInfo.profile ?? 0;
      if (a < 0 || a > 2) throw new Error("profile 必须是 0, 1 或 2");
      const s = new Uint8Array([3, i, 7 & a, 1, 0, 248, 1]);
      await this.sendCmdWithBuffer(s, e);
    }
    this.syncDeviceInfo();
  }
  async disableKey(e) {
    const t = this.deviceInfo.level ?? 0,
      A = {
        0: this.deviceInfo.fn1,
        1: this.deviceInfo.fn2,
        2: this.deviceInfo.fn3,
      }[t],
      i = A.find((t) => t.index === e);
    if (!i) throw new Error(`未找到 index ${e} 的按键`);
    i.value = [0, 0, 0, 0];
    const a = new Uint8Array(512);
    A.forEach((e, t) => {
      const A = 4 * t;
      a.set(new Uint8Array(e.value), A);
    });
    const s = (3 & t) | ((this.deviceInfo.performance.osMode ? 1 : 0) << 2),
      n = this.deviceInfo.profile ?? 0;
    if (n < 0 || n > 2) throw new Error("profile 必须是 0, 1 或 2");
    const o = new Uint8Array([3, s, 7 & n, 1, 0, 248, 1]);
    (await this.sendCmdWithBuffer(o, a), this.syncDeviceInfo());
  }
  async setMacro(e) {
    const t = Array.isArray(e) ? ee.cloneDeep(e) : [],
      A = new Uint8Array(4 * t.length),
      i = [];
    let a = 4 * t.length,
      s = 0;
    for (let g = 0; g < t.length; g++) {
      const e = t[g] || {},
        n = e.macrolist || e.Events || e.content || e.actions || [],
        o = Array.isArray(n) ? n : [],
        r = [];
      for (const t of o) {
        const e = vn(t);
        e
          ? r.push({ action: t, macroCode: e })
          : console.warn("Beiying N75 macro action key value not found:", t);
      }
      const l = Fn.stringToUint8Array(e.name || `macro${g}`),
        c = l.length,
        d = new Uint8Array(4 * r.length);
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
        d.set(s, 4 * t);
      }
      const u = new Uint8Array([c, ...l, ...d]);
      ((s += u.length), i.push(u));
      const h = Fn.numberToLowHighUint8Array(a),
        b = Fn.numberToLowHighUint8Array(u.length);
      (A.set(h, 4 * g), A.set(b, 4 * g + 2), (a += u.length));
    }
    const n = new Uint8Array(s);
    let o = 0;
    for (let g = 0; g < i.length; g++) {
      if (o + i[g].length > s)
        throw new Error(`Offset ${o} + ${i[g].length} exceeds bodyLen ${s}`);
      (n.set(i[g], o), (o += i[g].length));
    }
    const r = new Uint8Array([...A, ...n]);
    let l = r.length;
    const c = Math.ceil(l / 512);
    let d = 0;
    for (let g = 0; g < c; g++) {
      const e = l > 512 ? 512 : l,
        t = Fn.numberToLowHighUint8Array(e),
        A = new Uint8Array([5, 0, 0, c, g, t[0], t[1]]);
      (await this.sendCmdWithBuffer(A, r.slice(d, d + e)), (l -= e), (d += e));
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
  async readProfileBuffer(e = 0) {
    const t = await this.sendCmd(new Uint8Array([132, 0, 0, 1, 0, 128, 0]), 1);
    if (new Uint8Array(t.buffer).length < 136) return !1;
    const A = new Uint8Array(t.buffer, 8, 128);
    (this.deviceInfo.profileBuf.set(A, 0),
      (this.deviceInfo.performance.keyShake = this.deviceInfo.profileBuf[3]),
      (this.deviceInfo.performance.osMode =
        0 != this.deviceInfo.profileBuf[54]),
      (this.deviceInfo.performance.lockWin =
        1 == this.deviceInfo.profileBuf[31]),
      (this.deviceInfo.performance.directionKey =
        1 == this.deviceInfo.profileBuf[33]),
      (this.deviceInfo.performance.sleepDelay =
        0 == this.deviceInfo.profileBuf[24]
          ? 0
          : (30 * this.deviceInfo.profileBuf[24]) / 60),
      (this.deviceInfo.performance.tapDelay = this.deviceInfo.profileBuf[22]));
    const i = this.deviceInfo.profileBuf[10],
      a = 57 + 2 * i,
      s = this.deviceInfo.profileBuf[a - 1] / 5,
      n = this.deviceInfo.profileBuf[a],
      o = (n >> 4) & 15,
      r = 7 === (15 & n);
    return (
      (this.deviceInfo.lightInfo.mode = i),
      (this.deviceInfo.lightInfo.luminance = s),
      (this.deviceInfo.lightInfo.speed = o),
      (this.deviceInfo.lightInfo.chroma = r),
      (this.deviceInfo.lightInfo.direction =
        1 == this.deviceInfo.profileBuf[6]),
      !0
    );
  }
  async getKeyboardColors() {
    for (let t = 1; t <= 3; t++)
      try {
        const e = this.deviceInfo.lightInfo.mode,
          t = await this.sendCmd(new Uint8Array([138, 0, 0, 1, 0, 227, 1]), 1);
        if (!t || !t.buffer || t.byteLength < 491)
          throw new Error(`响应长度不足: ${t?.byteLength || 0}`);
        const A = 7 * e * 3 + 8;
        if (A + 2 >= t.byteLength)
          throw new Error(
            `offset 越界: mode=${e}, offset=${A}, bufferLen=${t.byteLength}`,
          );
        const i = t.getUint8(A),
          a = t.getUint8(A + 1),
          s = t.getUint8(A + 2);
        return (
          (this.deviceInfo.lightInfo.staticColor =
            19 === e
              ? "#FFFFFF"
              : `#${i.toString(16).padStart(2, "0")}${a.toString(16).padStart(2, "0")}${s.toString(16).padStart(2, "0")}`),
          !0
        );
      } catch (e) {
        if (
          (console.warn(`getKeyboardColors 失败，第 ${t}/3:`, e.message),
          3 === t)
        )
          return (
            console.error("getKeyboardColors 重试次数用尽，仍失败"),
            (this.deviceInfo.lightInfo.staticColor = "#000000"),
            !1
          );
        await this.delay(600);
      }
    return !1;
  }
  async setReport(e = 1) {}
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async keyShake(e) {
    const t = e;
    (this.deviceInfo.profileBuf.set([t], 3),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.keyShake = t),
      this.syncDeviceInfo());
  }
  async tapDelay(e) {
    const t = e;
    (this.deviceInfo.profileBuf.set([t], 22),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.tapDelay = e),
      this.syncDeviceInfo());
  }
  async setOsMode(e) {
    const t = 0 == e ? 0 : 1;
    (this.deviceInfo.profileBuf.set([t], 4),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.osMode = 0 != e),
      this.syncDeviceInfo());
  }
  async setLockWin(e) {
    const t = e ? 1 : 0;
    (this.deviceInfo.profileBuf.set([t], 30),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.lockWin = 1 == e),
      this.syncDeviceInfo());
  }
  async setDirectionKey(e) {
    const t = 1 == e ? 1 : 0;
    (this.deviceInfo.profileBuf.set([t], 33),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.directionKey = 1 == e),
      this.syncDeviceInfo());
  }
  async setDormancy(e) {
    const t = new Uint8Array([0 == e ? 0 : (60 * e) / 30]);
    (this.deviceInfo.profileBuf.set(t, 24),
      await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.performance.sleepDelay = e),
      this.syncDeviceInfo());
  }
  async factoryDataReset() {
    (await this.delay(3e3),
      await this.clearAllKey(),
      await this.delay(400),
      await this.resetCustomLighting(),
      await this.delay(100));
    const e = new Uint8Array([10, 0, 0, 1, 0, 0, 2]),
      t = new Uint8Array(Pn);
    await this.sendCmdWithBuffer(e, t);
    const A = new Uint8Array([4, 0, 0, 1, 0, 128, 0]);
    let i;
    (14621 == this.deviceInfo.info.vid && 8195 == this.deviceInfo.info.pid) ||
    (14621 == this.deviceInfo.info.vid && 8196 == this.deviceInfo.info.pid)
      ? ((i = Yn),
        (this.deviceInfo.performance = {
          directionKey: !1,
          lockWin: !1,
          osMode: !1,
          sleepDelay: 2,
          keyShake: 2,
          tapDelay: 0,
        }))
      : ((i = Yn),
        (this.deviceInfo.performance = {
          directionKey: !1,
          lockWin: !1,
          osMode: !1,
          keyShake: 2,
          sleepDelay: 2,
          tapDelay: 0,
        }));
    const a = new Uint8Array(i);
    (await this.sendCmdWithBuffer(A, a),
      (this.deviceInfo.lightInfo.type = "dynamic"),
      (this.deviceInfo.lightInfo.mode = 10),
      (this.deviceInfo.lightInfo.luminance = 2),
      (this.deviceInfo.lightInfo.speed = 1),
      (this.deviceInfo.lightInfo.chroma = !0),
      (this.deviceInfo.lightInfo.open = !0),
      (this.deviceInfo.lightInfo.staticColor = 0),
      this.syncDeviceInfo());
  }
  async setLightChroma(e) {
    0 == (e.lightType ?? 0) && (await this.setLight(e));
  }
  async setLighting(e) {
    if (0 == (e.lightType ?? 0)) {
      if (void 0 !== e.color) {
        const t = Fn.hex2rgb(e.color);
        (await this.setKeyboardLightColor(t.r, t.g, t.b),
          (this.deviceInfo.lightInfo.dynamicColor = e.color),
          await this.delay(30),
          !0 === this.deviceInfo.lightInfo.chroma &&
            (await this.setLight({ chroma: !1 })));
      } else await this.setLight(e);
      this.syncDeviceInfo();
    }
  }
  async setLight(e) {
    let t = e.mode ?? this.deviceInfo.lightInfo.mode,
      A = e.speed ?? this.deviceInfo.lightInfo.speed,
      i = e.luminance ?? this.deviceInfo.lightInfo.luminance,
      a = e.chroma ?? this.deviceInfo.lightInfo.chroma,
      s = e.direction ?? this.deviceInfo.lightInfo.direction;
    if (
      (void 0 !== e.mode &&
        ((this.deviceInfo.lightInfo.mode = t),
        19 == t
          ? this.deviceInfo.profileBuf.set([1], 9)
          : this.deviceInfo.profileBuf.set([0], 9),
        this.deviceInfo.profileBuf.set([e.mode], 10),
        0 == e.mode
          ? (this.deviceInfo.lightInfo.type = 0)
          : 19 == e.mode && (this.deviceInfo.lightInfo.type = 2),
        (e.chroma = this.deviceInfo.lightInfo.chroma),
        (e.luminance = this.deviceInfo.lightInfo.luminance),
        (e.speed = this.deviceInfo.lightInfo.speed)),
      void 0 !== e.direction)
    ) {
      const t = 1 == e.direction ? 1 : 0;
      this.deviceInfo.profileBuf.set([t], 6);
    }
    const n = 57 + 2 * t;
    if (
      (void 0 !== e.luminance &&
        ((e.luminance = 5 * e.luminance),
        this.deviceInfo.profileBuf.set([e.luminance], n - 1)),
      void 0 !== e.chroma || void 0 !== e.speed)
    ) {
      const t = a ? 7 : 0,
        i = Fn.createHexData(A, t);
      if (
        (this.deviceInfo.profileBuf.set([i], n),
        (this.deviceInfo.lightInfo.chroma = 7 == t),
        void 0 !== e.chroma && !this.deviceInfo.lightInfo.chroma)
      ) {
        const e = Fn.hex2rgb(this.deviceInfo.lightInfo.dynamicColor);
        (await this.setKeyboardLightColor(e.r, e.g, e.b), await this.delay(50));
      }
    }
    (await this.sendCmdProfile(this.deviceInfo.profileBuf),
      (this.deviceInfo.lightInfo.mode = t),
      (this.deviceInfo.lightInfo.luminance = i),
      (this.deviceInfo.lightInfo.speed = A),
      (this.deviceInfo.lightInfo.direction = s));
  }
  async closedLighting(e = 0) {
    if (0 == e) {
      const e = 0;
      (this.deviceInfo.profileBuf.set([e], 33),
        await this.sendCmdProfile(this.deviceInfo.profileBuf),
        (this.deviceInfo.lightInfo.open = !1),
        this.syncDeviceInfo());
    }
  }
  async setKeyboardLightColor(e, t, A) {
    const i = this.deviceInfo.lightInfo.mode,
      a = await this.sendCmd(new Uint8Array([138, 0, 0, 1, 0, 227, 1]), 1);
    if (a.buffer.byteLength < 491) return;
    const s = new Uint8Array(483);
    s.set(new Uint8Array(a.buffer, 8, 420), 0);
    const n = 7 * i * 3;
    s.set([e, t, A], n);
    const o = new Uint8Array([10, 0, 0, 1, 0, 227, 1]);
    (await this.sendCmdWithBuffer(o, s),
      (this.deviceInfo.lightInfo.staticColor = `#${e?.toString(16).padStart(2, "0")}${t?.toString(16).padStart(2, "0")}${A?.toString(16).padStart(2, "0")}`));
  }
  async getCustomKeyColors() {
    for (let t = 1; t <= 3; t++)
      try {
        const e = await this.sendCmd(
          new Uint8Array([134, 0, 0, 1, 0, 122, 1]),
          1,
        );
        if (!e || !e.buffer || e.byteLength < 386)
          throw new Error(`响应长度不足: ${e?.byteLength || 0}`);
        const t = new Uint8Array(e.buffer, 8, 378);
        return (
          this.customLightBuf.set(t),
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
                  r: this.customLightBuf[e.index],
                  g: this.customLightBuf[126 + e.index],
                  b: this.customLightBuf[252 + e.index],
                },
          )),
          !0
        );
      } catch (e) {
        if (
          (console.warn(`getCustomKeyColors 失败，第 ${t} 次:`, e.message),
          3 === t)
        )
          return (console.error("getCustomKeyColors 重试次数用尽，仍失败"), !1);
        await this.delay(600);
      }
    return !1;
  }
  async readGameLight(e = 0) {
    const t = await this.sendCmd(new Uint8Array([134, 0, e, 1, 0, 122, 1]), 1),
      A = new Uint8Array(378);
    return (A.set(new Uint8Array(t.buffer, 8, 378), 0), A);
  }
  async resetCustomLighting() {
    for (let t = 0; t <= 125; t++) {
      const e = t,
        A = 126 + t,
        i = 252 + t;
      (this.customLightBuf.set([0], e),
        this.customLightBuf.set([0], A),
        this.customLightBuf.set([0], i));
      const a = this.deviceInfo.customLighting.find((e) => e.index === t);
      a && ((a.r = 0), (a.g = 0), (a.b = 0));
    }
    const e = new Uint8Array([6, 0, 0, 1, 0, 122, 1]);
    (await this.sendCmdWithBuffer(e, this.customLightBuf),
      this.syncDeviceInfo());
  }
  async customSetLighting(e) {
    const t = e.index,
      A = e.r,
      i = e.g,
      a = e.b,
      s = t,
      n = 126 + t,
      o = 252 + t;
    (this.customLightBuf.set([A], s),
      this.customLightBuf.set([i], n),
      this.customLightBuf.set([a], o));
    const r = new Uint8Array([6, 0, 0, 1, 0, 122, 1]);
    await this.sendCmdWithBuffer(r, this.customLightBuf);
    const l = this.deviceInfo.customLighting.find((e) => e.index === t);
    (l && ((l.r = A), (l.g = i), (l.b = a)), this.syncDeviceInfo());
  }
  async sendCmdProfile(e) {
    const t = new Uint8Array([4, 0, 0, 1, 0, 128, 0]);
    let A = new Uint8Array(520);
    return (A.set(t, 0), A.set(e, t.length), this.sendHidBuffer(A, 0, !0));
  }
  async sendCmdWithBuffer(e, t, A = 0) {
    let i = new Uint8Array(520);
    return (i.set(e, 0), i.set(t, e.length), this.sendHidBuffer(i, A));
  }
  async sendCmd(e, t = 0) {
    let A = new Uint8Array(e.length + 1);
    for (A.set(e, 0); A.length < 520;) A = new Uint8Array([...A, 0]);
    return this.sendHidBuffer(A, t);
  }
  async sendHidBuffer(e, t, A = !0) {
    this.device.opened || (await this.device.open());
    try {
      if (A) {
        if ((await this.device.sendFeatureReport(this.reportId, e), t)) {
          await this.delay(20);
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
  async sendRhythm() {
    const e = new Uint8Array([8, 0, 0, 1, 0, 122, 1]),
      t = new Uint8Array(378);
    await this.sendCmdWithBuffer(e, t);
  }
  async setLightingConfig(e) {
    if (!e) return !1;
    const t = e.staticColor || e.dynamicColor || e.color;
    if (
      (t &&
        ((this.deviceInfo.lightInfo.staticColor = t),
        (this.deviceInfo.lightInfo.dynamicColor = t)),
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
      (this.hasOwn(e, "keyShake")
        ? await this.keyShake(e.keyShake)
        : this.hasOwn(e, "debounceTime") &&
          (await this.keyShake(e.debounceTime)),
      this.hasOwn(e, "tapDelay") && (await this.tapDelay(e.tapDelay)),
      this.hasOwn(e, "osMode") && (await this.setOsMode(e.osMode ? 1 : 0)),
      this.hasOwn(e, "lockWin") && (await this.setLockWin(e.lockWin ? 1 : 0)),
      this.hasOwn(e, "directionKey") &&
        (await this.setDirectionKey(e.directionKey ? 1 : 0)),
      this.hasOwn(e, "sleepDelay")
        ? await this.setDormancy(e.sleepDelay)
        : this.hasOwn(e, "sleepTime") && (await this.setDormancy(e.sleepTime)),
      !0)
    );
  }
  async setKeyMatrixConfig(e) {
    this.ensureKeyboardMatrix();
    const t = this.deviceInfo.performance.osMode;
    for (const [A, i] of Ao.entries()) {
      const a = e[i];
      if (!Array.isArray(a)) continue;
      const s = this.ensureByKeyLayer(i, a),
        n = new Uint8Array(512);
      s.forEach((e, t) => {
        n.set(this.normalizeKeyValueBytes(e.value), 4 * t);
      });
      const o = new Uint8Array([
        3,
        (3 & A) | ((t ? 1 : 0) << 2),
        0,
        1,
        0,
        248,
        1,
      ]);
      (await this.sendCmdWithBuffer(o, n),
        (this.deviceInfo[i] = s),
        "fn1" === i && (this.deviceInfo.keyMatrix = n));
    }
    return !0;
  }
  async setCustomLightingConfig(e) {
    if (!Array.isArray(e)) return !1;
    ((this.customLightBuf && 0 !== this.customLightBuf.length) ||
      (this.customLightBuf = new Uint8Array(378)),
      e.forEach((e) => {
        const t = this.pickNumber(e.index, e.id, e.key);
        void 0 === t ||
          t < 0 ||
          t > 125 ||
          (this.customLightBuf.set([this.clampByte(e.r ?? e.color?.r)], t),
          this.customLightBuf.set([this.clampByte(e.g ?? e.color?.g)], 126 + t),
          this.customLightBuf.set(
            [this.clampByte(e.b ?? e.color?.b)],
            252 + t,
          ));
      }));
    const t = new Uint8Array([6, 0, 0, 1, 0, 122, 1]);
    return (
      await this.sendCmdWithBuffer(t, this.customLightBuf),
      (this.deviceInfo.customLighting = ee.cloneDeep(e)),
      !0
    );
  }
  async setMacroConfig(e) {
    if (!Array.isArray(e)) return !1;
    return (
      !1 !== (await this.setMacro(e)) &&
      ((this.deviceInfo.macros = ee.cloneDeep(e)), !0)
    );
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
      this.getKeyboardMatrix(this.device.vendorId, this.device.productId);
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