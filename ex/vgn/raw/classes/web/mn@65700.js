class mn {
  device;
  reportId = 0;
  reportBuffer = new Uint8Array(64);
  deviceInfo;
  triggerTravelBuff = new Uint8Array();
  initKeyDataMatrix = [];
  kbProfileBaseIndex = 2048;
  dksBuff = new Uint8Array();
  rsSocdMtBuff = new Uint8Array();
  tglBuff = new Uint8Array();
  macroCache = new Array(32).fill(null);
  calibrationTimer = null;
  isPollingPaused = !1;
  pausePollingTimer = null;
  customLightBuff = new Uint8Array();
  responseResolver = null;
  currentCmd = null;
  funcBuf = new Uint8Array(112);
  joystickBuff = null;
  suspendDeviceInfoSync = !1;
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        baseInfo: { appVersion: "" },
        battery: null,
        fn1: [],
        fn2: [],
        fn3: [],
        fn4: [],
        keyMatrix: new Uint8Array(504),
        profileBuf: new Uint8Array(128),
        dongle: !1,
        deviceOpen: !1,
        productName: this.device.productName,
        info: { pid: this.device.productId, vid: this.device.vendorId },
        macros: [],
        performance: { osMode: !1 },
        bottomOptimization: !1,
        performanceModes: [],
        profile: 0,
        profileList: [
          { value: 0, name: "profileName.default1" },
          { value: 1, name: "profileName.default2" },
          { value: 2, name: "profileName.default3" },
          { value: 3, name: "profileName.default4" },
        ],
        maxProfiles: 4,
        level: 0,
        lightInfo: {
          open: !1,
          mode: 0,
          speed: 0,
          luminance: 0,
          direction: !1,
          staticColor: 0,
        },
        decorateLight: {
          open: !1,
          mode: 1,
          direction: 0,
          speed: 0,
          luminance: 0,
          chroma: !1,
          dynamicColor: "",
        },
        rateList: Os,
        keyShakeList: Js,
        dynamicLight: Xs,
        decorateDynamicLight: qs,
        customLighting: [],
        calibrations: [],
        advancedKey: [],
        axisList: _s,
        precisionList: Ys,
        presetList: [],
        isWired: !0,
        linkType: 1,
        groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
        manualPath: "https://cdn.vgnclub.com/guide/vgn-flash68.pdf",
        handleList: js,
        isSleep: !1,
        joystick: [],
      }),
      this.initInputReportListener());
  }
  async getDeviceInfo() {
    return { isWired: !0 };
  }
  async getKeyboardInfo(e) {
    8199 == e.pid || 8209 == e.pid
      ? ((this.deviceInfo.profileList = [
          { value: 0, name: "profileName.flash68Mode0" },
          { value: 1, name: "profileName.flash68Mode1" },
          { value: 2, name: "profileName.flash68Mode2" },
          { value: 3, name: "profileName.flash68Mode3" },
        ]),
        (this.deviceInfo.groupsImage =
          "https://cdn.vgnclub.com/guide/vgn-qq.png"),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-flash68.pdf"),
        (this.deviceInfo.precisionList = Ys))
      : 8201 === e.pid &&
        ((this.deviceInfo.profileList = [
          { value: 0, name: "profileName.flash68+Mode0" },
          { value: 1, name: "profileName.flash68+Mode1" },
          { value: 2, name: "profileName.flash68+Mode2" },
        ]),
        (this.deviceInfo.groupsImage =
          "https://cdn.vgnclub.com/guide/vgn-qq.png"),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-flash68.pdf"),
        (this.deviceInfo.precisionList = Zs));
  }
  async getDeviceAllData() {
    (await this.getKeyboardInfo(this.deviceInfo.info),
      (this.deviceInfo.presetList = await hn.rtParams(this.deviceInfo.info)),
      (this.deviceInfo.advancedKey = []),
      await this.getVersion(),
      await this.GetBase(),
      await this.GetFunc(),
      await this.GetUseKeyMatrix(),
      await this.delay(50),
      await this.getKeyTriggerTravel(),
      await this.delay(50),
      await this.getAllMtKeyInfo(),
      await this.getDksInfo(),
      await this.getTGLKeyInfo(),
      await this.getJoystick(),
      (this.deviceInfo.deviceOpen = !0),
      this.refreshAllAdvancedKeys(),
      await this.delay(200),
      this.syncDeviceInfo());
  }
  syncDeviceInfo() {
    this.suspendDeviceInfoSync ||
      xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async setLevel(e) {
    this.deviceInfo.level = e;
  }
  async setDeviceAllData(e) {
    const t = e || {},
      A = [],
      i = t.performance,
      a = !!i && this.hasOwn(i, "reportingRate"),
      s = this.hasOwn(t, "bottomOptimization"),
      n = bn.some((e) => Array.isArray(t[e])),
      o = Array.isArray(t.advancedKey),
      r = Array.isArray(t.performanceModes),
      l = Array.isArray(t.macros),
      c = this.hasConfigTargetProfile(t),
      d = this.getConfigTargetProfile(t),
      g = this.deviceInfo.profile || 0,
      u = c && d !== g ? this.snapshotProfileRuntimeState() : null,
      h =
        !!i &&
        [
          "lockWin",
          "lockAltTab",
          "lockAltF4",
          "keyShake",
          "sleepTime",
          "sleepDelay",
          "tick",
        ].some((e) => this.hasOwn(i, e));
    this.suspendDeviceInfoSync = !0;
    const b = async (e, t, i) => {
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
      ((this.deviceInfo.profile = d),
        await this.prepareDeviceAllDataTargetProfile({
          hasFunctionConfig: !!t.lightInfo || !!t.decorateLight || h || a || s,
          hasPerformanceModesConfig: r,
          hasKeyMatrixConfig: n,
          hasAdvancedKeyConfig: o,
        }),
        await b("lightInfo", !!t.lightInfo, async () =>
          this.setLightingConfig(t.lightInfo, 0),
        ),
        await b("decorateLight", !!t.decorateLight, async () =>
          this.setLightingConfig(t.decorateLight, 1),
        ),
        await b("performance", h, async () => this.setPerformanceConfig(i)),
        await b("bottomOptimization", s, async () =>
          this.setBottomOptimization(t.bottomOptimization),
        ),
        await b("performanceModes", r, async () =>
          this.setPerformanceModesConfig(t.performanceModes),
        ),
        await b("keyMatrix", n, async () => this.setKeyMatrixConfig(t)),
        await b("advancedKey", o, async () =>
          this.setAdvancedKeysConfig(t.advancedKey),
        ),
        await b("customLighting", Array.isArray(t.customLighting), async () =>
          this.setCustomLightingConfig(t.customLighting),
        ),
        await b("macros", l, async () => this.setMacroConfig(t.macros)),
        await b(
          "joystick",
          !!t.joystick && !Array.isArray(t.joystick),
          async () => this.setJoystick(t.joystick),
        ),
        await b("reportingRate", a, async () =>
          this.setReportingRate(Number(i.reportingRate)),
        ));
      try {
        ((t.lightInfo || t.decorateLight || h || a || s) &&
          this.refreshFuncInfo(),
          r && this.refreshPerformanceModes(),
          (n || o) && this.refreshAllAdvancedKeys());
      } catch (m) {
        console.warn("刷新导入后的本地数据失败:", m);
      }
      return !0;
    } catch (m) {
      return (console.error("setDeviceAllData error:", m), !1);
    } finally {
      (u ? this.restoreProfileRuntimeState(u) : (this.deviceInfo.profile = d),
        (this.suspendDeviceInfoSync = !1),
        u || this.syncDeviceInfo());
    }
  }
  async setLightingConfig(e, t = 0) {
    if (!e) return !1;
    const A = { lightType: t };
    (void 0 !== e.mode && (A.mode = e.mode),
      !1 === e.open && void 0 === A.mode && (A.mode = 1 === t ? 5 : 21),
      void 0 !== e.luminance && (A.luminance = e.luminance),
      void 0 !== e.speed && (A.speed = e.speed),
      void 0 !== e.direction &&
        (A.direction =
          !0 === e.direction ? 1 : !1 === e.direction ? 0 : e.direction),
      void 0 !== e.chroma && (A.chroma = e.chroma),
      void 0 !== e.colorNumber
        ? (A.colorNumber = e.colorNumber)
        : void 0 !== e.staticColor &&
          "number" == typeof e.staticColor &&
          (A.colorNumber = e.staticColor));
    const i = e.color ?? e.dynamicColor;
    return (
      !0 !== e.chroma && "string" == typeof i && i && (A.color = i),
      await this.setLighting(A),
      !0
    );
  }
  async setPerformanceConfig(e) {
    if (!e) return !1;
    if (!(await this.ensureFuncBuffer())) return !1;
    let t = !1;
    const A = (e, A, i) => {
      if (void 0 === i) return;
      const a = this.funcBuf[e] ?? 0;
      ((this.funcBuf[e] = !0 === i || 1 === i ? a | (1 << A) : a & ~(1 << A)),
        (t = t || a !== this.funcBuf[e]));
    };
    if (
      (A(6, 0, e.lockWin),
      A(6, 1, e.lockAltTab),
      A(6, 2, e.lockAltF4),
      void 0 !== e.tick)
    ) {
      const A = this.funcBuf[4] ?? 0;
      ((this.funcBuf[4] = (143 & A) | ((7 & Number(e.tick)) << 4)),
        (t = t || A !== this.funcBuf[4]));
    }
    if (void 0 !== e.keyShake) {
      const A = this.funcBuf[7] ?? 0;
      ((this.funcBuf[7] = (31 & A) | ((7 & Number(e.keyShake)) << 5)),
        (t = t || A !== this.funcBuf[7]));
    }
    const i = e.sleepTime ?? e.sleepDelay;
    if (void 0 !== i) {
      const e = this.funcBuf[35] ?? 0;
      ((this.funcBuf[35] = this.clampByte(i)),
        (t = t || e !== this.funcBuf[35]));
    }
    return (
      t &&
        (await this.saveFuncToDevice(),
        this.refreshFuncInfo(),
        this.syncDeviceInfo()),
      !0
    );
  }
  async setPerformanceModesConfig(e) {
    if (!Array.isArray(e)) return !1;
    if (
      ((!this.triggerTravelBuff || this.triggerTravelBuff.length < 1024) &&
        (await this.getKeyTriggerTravel()),
      !this.triggerTravelBuff || this.triggerTravelBuff.length < 1024)
    )
      return !1;
    const t = this.triggerTravelBuff,
      A = (e) =>
        2 === e
          ? { label: 0.001, div: 1e3 }
          : 1 === e
            ? { label: 0.005, div: 200 }
            : { label: 0.01, div: 100 },
      i = (e) => {
        const t = Number(e);
        return 0.001 === t ? 2 : 0.005 === t ? 1 : 0;
      },
      a = (e) => (2 === e ? 1e3 : 1 === e ? 200 : 100),
      s = (e, t) => this.clampNumber(Math.round(e * t) - 1, 0, 511);
    let n = 0;
    for (const o of e) {
      const e = this.normalizeKeyIndex(o?.keyIndex ?? o?.index);
      if (e < 0) continue;
      const r = 8 * e;
      if (r + 8 > t.length) continue;
      const l = t[r] ?? 0,
        c = t[r + 1] ?? 0,
        d = t[r + 3] ?? 0,
        g = 15 & c,
        u = (c >> 4) & 15,
        h = (t[r + 2] ?? 0) | ((1 & d) << 8),
        b = (d >> 3) & 3,
        m = A((d >> 1) & 3),
        f = A(b),
        p = (t[r + 4] ?? 0) | ((1 & (t[r + 5] ?? 0)) << 8),
        y = (t[r + 6] ?? 0) | ((1 & (t[r + 7] ?? 0)) << 8),
        v = this.pickNumber(o.axis, 31 & l),
        w = o.touchMode ?? (0 === g ? "single" : "rt"),
        B = o.fastRt ?? (2 === g ? 1 : 0),
        k = "rt" === w ? (!0 === B || 1 === B ? 2 : 1) : 0,
        C = this.pickNumber(o.socdMode, u),
        D = this.pickNumber(o.singleTravel ?? o.rtFirstTouch, (h + 1) / 100),
        I = i(o.pressPrecision ?? m.label),
        E = i(o.releasePrecision ?? f.label),
        x = this.pickNumber(o.pressTravel, (p + 1) / m.div),
        S = this.pickNumber(o.releaseTravel, (y + 1) / f.div),
        R = this.pickNumber(o.pressDead, (((t[r + 5] ?? 0) >> 1) & 127) / 100),
        M = this.pickNumber(
          o.releaseDead,
          (((t[r + 7] ?? 0) >> 1) & 127) / 100,
        ),
        T = s(D, 100),
        Q = s(x, a(I)),
        F = s(S, a(E)),
        U = this.clampNumber(Math.round(100 * R), 0, 127),
        V = this.clampNumber(Math.round(100 * M), 0, 127);
      ((t[r] = (224 & l) | (31 & v)),
        (t[r + 1] = ((15 & C) << 4) | (15 & k)),
        (t[r + 2] = 255 & T),
        (t[r + 3] = (224 & d) | (E << 3) | (I << 1) | ((T >> 8) & 1)),
        (t[r + 4] = 255 & Q),
        (t[r + 5] = ((127 & U) << 1) | ((Q >> 8) & 1)),
        (t[r + 6] = 255 & F),
        (t[r + 7] = ((127 & V) << 1) | ((F >> 8) & 1)),
        n++);
    }
    return (
      n > 0 &&
        (await this.writeTriggerTravelToDevice(),
        this.refreshPerformanceModes(),
        this.syncDeviceInfo()),
      !0
    );
  }
  async setKeyMatrixConfig(e) {
    if (!bn.some((t) => Array.isArray(e[t]))) return !1;
    const t = (this.deviceInfo.profile || 0) * this.kbProfileBaseIndex;
    for (let A = 0; A < bn.length; A++) {
      const i = bn[A];
      if (!i) continue;
      const a = e[i];
      if (!Array.isArray(a)) continue;
      const s = this.ensureKeyLayer(i),
        n = new Map();
      a.forEach((e) => {
        const t = this.normalizeKeyIndex(e?.index);
        t >= 0 && n.set(t, e);
      });
      const o = new Uint8Array(384),
        r = [];
      for (let e = 0; e < 128; e++) {
        const t = s.find((t) => t.index === e),
          A = n.get(e) || t;
        if (!A) continue;
        const i = this.getKeyMatrixBaseValue(A, t),
          a = this.getHardwareKeyValue(i);
        (o.set(a, 3 * e),
          r.push({
            ...(t || {}),
            ...(ee.cloneDeep(A) || {}),
            index: e,
            value: [...i],
            advancedValue: [0, 0, 0],
          }));
      }
      this.deviceInfo[i] = r;
      for (let e = 0; e < 384; e += 56) {
        const i = t + 512 * A + e,
          a = o.slice(e, e + 56);
        await this.sendCmdWithWait(zs.SetUseKeyMatrix, i, a);
      }
    }
    return ((this.deviceInfo.advancedKey = []), this.syncDeviceInfo(), !0);
  }
  async setAdvancedKeysConfig(e) {
    if (!Array.isArray(e)) return !1;
    const t = this.deviceInfo.level || 0,
      A = Array.isArray(this.deviceInfo.advancedKey)
        ? ee.cloneDeep(this.deviceInfo.advancedKey)
        : [];
    (await this.resetAdvancedKeyBindings(A),
      await this.clearAdvancedKeyStorage(),
      this.clearLocalAdvancedKeyState());
    const i = new Set(),
      a = [...e].sort((e, t) => {
        const A = this.getAdvancedKeyLevel(e),
          i = this.getAdvancedKeyLevel(t);
        return A !== i
          ? A - i
          : this.getAdvancedKeyIndex(e) - this.getAdvancedKeyIndex(t);
      });
    try {
      for (const e of a) {
        const t = e?.keyType,
          A = this.getAdvancedKeyIndex(e),
          a = this.getAdvancedKeyLevel(e);
        if (t && !(A < 0))
          if (((this.deviceInfo.level = a), "COMB" === t))
            await this.setComb({
              keyIndex: A,
              modifiers: e.modifiers || [],
              dks: this.normalizeKeyValue(e.dks || e.keyValue || e.value),
            });
          else if ("DKS" === t) await this.setDKs({ ...e, keyIndex: A });
          else if ("TGL" === t) {
            const t = this.normalizeKeyValue(e.dks || e.keyValue || e.value);
            t && (await this.setTGL({ ...e, keyIndex: A, dks: t }));
          } else if ("MT" === t)
            await this.setMt({
              ...e,
              keyIndex: A,
              dks1: this.normalizeKeyValue(e.dks1 || e.key1),
              dks2: this.normalizeKeyValue(e.dks2 || e.key2),
              delay: e.delay ?? 0,
            });
          else if ("RS" === t || "SOCD" === t) {
            const A = this.normalizeKeyValue(e.key1 || e.keyValue1 || e.pos1),
              s = this.normalizeKeyValue(e.key2 || e.keyValue2 || e.pos2);
            if (!A || !s) continue;
            const n = this.getAdvancedPairKey(t, a, A, s);
            if (i.has(n)) continue;
            (i.add(n),
              "RS" === t
                ? await this.setRs({ key1: A, key2: s })
                : await this.setSocd({ mode: e.mode ?? 0, key1: A, key2: s }));
          }
      }
    } finally {
      this.deviceInfo.level = t;
    }
    return (this.refreshAllAdvancedKeys(), this.syncDeviceInfo(), !0);
  }
  async setCustomLightingConfig(e) {
    if (!Array.isArray(e)) return !1;
    const t = new Uint8Array(512);
    for (const i of e) {
      const e = this.normalizeKeyIndex(i?.index ?? i?.key);
      if (e < 0) continue;
      const A = 3 * e;
      if (A + 2 >= 512) continue;
      let a = i.r,
        s = i.g,
        n = i.b;
      if (
        (void 0 === a || void 0 === s || void 0 === n) &&
        "string" == typeof i.color
      ) {
        const e = hn.hex2rgb(i.color);
        ((a = e.r), (s = e.g), (n = e.b));
      }
      ((t[A] = this.clampByte(a)),
        (t[A + 1] = this.clampByte(s)),
        (t[A + 2] = this.clampByte(n)));
    }
    this.customLightBuff = t;
    const A = 512 * (this.deviceInfo.profile || 0);
    return (
      await this.writeBufferByChunks(zs.SetLedDefine, A, this.customLightBuff),
      this.refreshCustomLighting(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setMacroConfig(e) {
    if (!Array.isArray(e)) return !1;
    return (
      !1 !== (await this.setMacro(e)) &&
      ((this.deviceInfo.macros = ee.cloneDeep(e)), this.syncDeviceInfo(), !0)
    );
  }
  initInputReportListener() {
    this.device.oninputreport = (e) => {
      const t = new Uint8Array(e.data.buffer),
        A = t[0];
      if (
        (162 === t[0] &&
          setTimeout(async () => {
            await this.getDeviceAllData();
          }, 1e3),
        161 === t[0] &&
          setTimeout(async () => {
            await this.getDeviceAllData();
          }, 1e3),
        163 === t[0])
      ) {
        if (!this.funcBuf || this.funcBuf.length < 64) return null;
        ((this.funcBuf[6] = t[6]),
          (this.funcBuf[8] = t[8]),
          (this.funcBuf[9] = t[9]),
          (this.funcBuf[10] = t[10]),
          (this.funcBuf[12] = t[12]),
          (this.funcBuf[13] = t[13]),
          (this.funcBuf[14] = t[14]),
          (this.funcBuf[15] = t[15]),
          (this.funcBuf[16] = t[16]),
          (this.funcBuf[24] = t[24]),
          (this.funcBuf[25] = t[25]),
          (this.funcBuf[26] = t[26]),
          3 == this.funcBuf[24]
            ? (this.funcBuf[27] = 0)
            : (this.funcBuf[27] = t[27]),
          (this.funcBuf[28] = t[28]),
          (this.funcBuf[29] = t[29]),
          (this.funcBuf[30] = t[30]),
          (this.funcBuf[31] = t[31]),
          this.refreshFuncInfo(),
          this.syncDeviceInfo());
      }
      (170 !== t[0] && 160 !== A) ||
        (160 !== A
          ? (null !== this.currentCmd && t[1] !== this.currentCmd) ||
            (this.responseResolver &&
              (this.responseResolver(t),
              (this.responseResolver = null),
              (this.currentCmd = null)))
          : this.parseCalibrationData(t));
    };
  }
  async getVersion() {
    const e = new Uint8Array(32);
    try {
      const t = await this.sendCmdWithWait(zs.GetInfo, 0, e);
      if (t && 170 === t[0] && t[1] === zs.GetInfo) {
        const e = t.subarray(8, 40);
        if (e.length < 4) throw new Error("响应数据太短，无法解析版本");
        const A = e[0],
          i = e[1],
          a = (e[2], e[3], i.toString(16)),
          s = A.toString(16).padStart(2, "0");
        this.deviceInfo.baseInfo.appVersion = `${a}${s}`;
      }
    } catch (t) {
      console.error("获取版本失败:", t);
    }
  }
  async startFastComm() {
    try {
      const e = await this.sendCmdWithWait(1);
      return (e[4], e);
    } catch (e) {
      console.error("0x01失败:", e);
    }
  }
  async endFastComm() {
    try {
      return await this.sendCmdWithWait(2);
    } catch (e) {
      console.error("0x02失败:", e);
    }
  }
  async GetBase() {
    const e = new Uint8Array(32);
    try {
      const t = await this.sendCmdWithWait(zs.GetBase, 0, e);
      if (t && 170 === t[0] && t[1] === zs.GetBase) {
        const e = t[4],
          A = t.subarray(8, 8 + e);
        ((this.deviceInfo.profile = A[0]),
          (this.deviceInfo.maxProfiles = A[1]),
          (this.deviceInfo.profileSort = [A[2], A[3], A[4], A[5]]));
      }
    } catch (t) {
      console.error("获取板载控制区失败:", t);
    }
  }
  async GetFunc() {
    const e = 64 * this.deviceInfo.profile;
    this.funcBuf = new Uint8Array(64);
    try {
      for (let t = 0; t < 64; t += 56) {
        const A = e + t,
          i = 64 - t,
          a = new Uint8Array(i > 56 ? 56 : i),
          s = await this.sendCmdWithWait(5, A, a);
        if (s && 170 === s[0] && 5 === s[1]) {
          const e = s[4],
            A = s.subarray(8, 8 + e);
          this.funcBuf.set(A, t);
        }
      }
      this.refreshFuncInfo();
    } catch (t) {
      console.error("获取功能变量失败:", t);
    }
  }
  refreshFuncInfo() {
    const e = this.parseFuncBufferToObject();
    if (!e) return;
    (Object.assign(this.deviceInfo.performance, e.performance),
      (this.deviceInfo.bottomOptimization = e.bottomOptimization),
      Object.assign(this.deviceInfo.lightInfo, e.lightInfo),
      Object.assign(this.deviceInfo.decorateLight, e.decorateLight));
    const t = !1 !== e.battery?.isWired;
    ((this.deviceInfo.isWired = t),
      (this.deviceInfo.linkType = t ? 1 : 2),
      (this.deviceInfo.battery = t ? null : (e.battery?.level ?? 0)));
  }
  parseFuncBufferToObject() {
    if (!this.funcBuf || this.funcBuf.length < 64) return null;
    const e = this.funcBuf,
      t = {
        performance: {},
        bottomOptimization: !1,
        lightInfo: {},
        decorateLight: {},
        battery: {},
      },
      A = e[4];
    ((t.performance.reportingRate = 15 & A),
      (t.performance.tick = (A >> 4) & 7));
    const i = e[6];
    (t.keyLocks || (t.keyLocks = {}),
      (t.performance.lockWin = !!(1 & i)),
      (t.performance.lockAltTab = !!((i >> 1) & 1)),
      (t.performance.lockAltF4 = !!((i >> 2) & 1)));
    const a = e[7];
    ((t.bottomOptimization = !!((a >> 1) & 1)),
      (t.performance.keyShake = (a >> 5) & 7),
      (t.lightInfo.mode = e[8]),
      (t.lightInfo.luminance = Math.round(e[9] / 25)),
      (t.lightInfo.speed = 4 - e[10]),
      (t.lightInfo.direction = 1 === e[11]),
      (t.lightInfo.chroma = 1 === e[12]),
      (t.lightInfo.staticColor = e[13]));
    const s = e[14].toString(16).padStart(2, "0"),
      n = e[15].toString(16).padStart(2, "0"),
      o = e[16].toString(16).padStart(2, "0");
    ((t.lightInfo.dynamicColor = `#${s}${n}${o}`.toUpperCase()),
      (t.decorateLight.mode = e[24]),
      3 == t.decorateLight.mode
        ? (t.decorateLight.chroma = !1)
        : (t.decorateLight.chroma = 1 === e[27]),
      (t.decorateLight.luminance = Math.round(e[25] / 25)),
      (t.decorateLight.speed = 4 - e[26]),
      (t.decorateLight.staticColor = e[28]));
    const r = e[29].toString(16).padStart(2, "0"),
      l = e[30].toString(16).padStart(2, "0"),
      c = e[31].toString(16).padStart(2, "0");
    t.decorateLight.dynamicColor = `#${r}${l}${c}`.toUpperCase();
    const d = e[32];
    t.battery.level = 127 & d;
    let g = e[35];
    (1 === e[36] && (g = 1), (t.performance.sleepTime = g));
    const u = e[37];
    return ((t.battery.isWired = 15 === u), (t.battery.charging = 0 !== u), t);
  }
  async GetDefaultKeyMatrix(e = 0) {
    const t = 512;
    let A = new Uint8Array(t),
      i = e * t;
    try {
      for (let e = 0; e < t; e += 56) {
        const a = i + e,
          s = t - e,
          n = new Uint8Array(s > 56 ? 56 : s),
          o = await this.sendCmdWithWait(7, a, n);
        if (170 !== o[0] || 7 !== o[1])
          throw new Error("设备响应格式错误或超时");
        const r = o[4],
          l = o.subarray(8, 8 + r);
        A.set(l, e);
      }
      return this.parseKeyMatrix(A);
    } catch (a) {
      return (console.error("获取按键矩阵失败:", a), null);
    }
  }
  parseKeyMatrix(e) {
    const t = [];
    for (let A = 0; A < e.length; A += 4)
      t.push({ index: A / 4, type: e[A], code0: e[A + 1], code1: e[A + 2] });
    return t;
  }
  async GetUseKeyMatrix() {
    const e = 512,
      t = this.kbProfileBaseIndex,
      A = this.deviceInfo.profile,
      i = A * t,
      a = ["fn1", "fn2", "fn3", "fn4"];
    a.forEach((e) => {
      (this.deviceInfo[e] && 0 !== this.deviceInfo[e].length) ||
        (this.deviceInfo[e] = Hs.map((e) => ({
          index: e.index,
          name: e.name,
          key: [...(null === e.value ? [0, 0, 0] : e.value)],
          value: [0, 0, 0],
          advancedValue: [0, 0, 0],
        })));
    });
    try {
      for (let t = 0; t < 4; t++) {
        const s = a[t];
        let n = new Uint8Array(e);
        const o = t * e;
        for (let a = 0; a < e; a += 56) {
          const s = i + o + a,
            r = e - a,
            l = new Uint8Array(r > 56 ? 56 : r),
            c = await this.sendCmdWithWait(8, s, l);
          if (c && 170 === c[0] && 8 === c[1]) {
            const e = c[4],
              t = c.subarray(8, 8 + e);
            n.set(t, a);
          } else console.error(`读取失败: P${A}-L${t}-Offset${a}`);
          await this.delay(5);
        }
        const r = this.deviceInfo[s];
        for (let i = 0; i < 128; i++) {
          const s = 3 * i;
          if (s + 2 < e) {
            const e = [n[s], n[s + 1], n[s + 2]];
            let o = [...e];
            if (240 === e[0] && 255 === e[1] && A > 0) {
              const t = e[2];
              let i = t;
              (1 === A
                ? 5 === t
                  ? (i = 1)
                  : 6 === t
                    ? (i = 2)
                    : 7 === t && (i = 3)
                : 2 === A
                  ? 9 === t
                    ? (i = 1)
                    : 10 === t
                      ? (i = 2)
                      : 11 === t && (i = 3)
                  : 3 === A &&
                    (13 === t
                      ? (i = 1)
                      : 14 === t
                        ? (i = 2)
                        : 15 === t && (i = 3)),
                i !== t && (o = [240, 255, i]));
            }
            r[i] && (r[i].value = o);
            const l = n[s];
            if ([144, 145, 146, 147, 148, 149, 150].includes(l))
              ((r[i].advancedValue = e), (r[i].value = r[i].key));
            else if (16 === l && 0 !== e[1] && 0 !== e[2]) {
              if (r[i]) {
                ((r[i].advancedValue = e), (r[i].value = r[i].key));
                const A = e[1],
                  s = hn.getModifiersList(A),
                  n = {
                    keyIndex: r[i].index,
                    name: r[i].name,
                    level: t,
                    layerName: a[t],
                    keyType: "COMB",
                    keyValue: r[i].key,
                    modifiers: s,
                    dks: [l, 0, e[2]],
                  },
                  o = this.deviceInfo.advancedKey.findIndex(
                    (e) =>
                      e.keyIndex === n.keyIndex &&
                      e.level === t &&
                      "COMB" === e.keyType,
                  );
                o > -1
                  ? (this.deviceInfo.advancedKey[o] = n)
                  : this.deviceInfo.advancedKey.push(n);
              }
            } else r[i] && ((r[i].value = o), (r[i].advancedValue = [0, 0, 0]));
          }
        }
      }
    } catch (s) {}
  }
  async setKey(e, t = !1) {
    const { key: A, layout: i, value: a } = e,
      s = this.deviceInfo.profile;
    if (!t && this.deviceInfo.advancedKey) {
      const e = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === A && e.level === i,
      );
      if (e) {
        let t = 0;
        if (
          (["MT", "RS", "SOCD"].includes(e.keyType)
            ? (t = 1)
            : "TGL" === e.keyType
              ? (t = 145)
              : "DKS" === e.keyType && (t = 144),
          0 !== t)
        )
          return (await this.deleteHighLevelKey(A, a), !0);
      }
    }
    if (i < 0 || i >= 4) throw new Error("层无效 (0-3)");
    if (A < 0 || A >= 128) throw new Error("键无效 (0-127)");
    if (!a || 3 !== a.length) throw new Error("值格式错: [Type, Code0, Code1]");
    const n = [...a];
    let o = [...a];
    if (
      112 === a[0] &&
      (Number.isNaN(a[1]) || void 0 === a[1] || null === a[1])
    )
      return !1;
    if (240 === a[0] && 255 === a[1] && s > 0) {
      const e = a[2];
      let t = e;
      (1 === s
        ? 1 === e
          ? (t = 5)
          : 2 === e
            ? (t = 6)
            : 3 === e && (t = 7)
        : 2 === s
          ? 1 === e
            ? (t = 9)
            : 2 === e
              ? (t = 10)
              : 3 === e && (t = 11)
          : 3 === s &&
            (1 === e ? (t = 13) : 2 === e ? (t = 14) : 3 === e && (t = 15)),
        t !== e && (o = [240, 255, t]));
    }
    const r = s * this.kbProfileBaseIndex + 512 * i + 3 * A;
    try {
      const e = await this.sendCmdWithWait(9, r, new Uint8Array(o));
      if (!e || 170 !== e[0] || 9 !== e[1])
        throw new Error("设备响应异常 (非 AA 09)");
      {
        const e = ["fn1", "fn2", "fn3", "fn4"],
          t = e[i],
          a = this.deviceInfo[t];
        if (a && a.length > 0) {
          const t = a.find((e) => e.index === A);
          if (t) {
            t.value = n;
            const a = n[0];
            if ([144, 145, 146, 147, 148, 149, 150].includes(a))
              ((t.advancedValue = n), (t.value = t.key));
            else if (16 === a && 0 !== n[1] && 0 !== n[2]) {
              ((t.value = t.key), (t.advancedValue = n));
              const s = hn.getModifiersList(n[1]),
                o = {
                  keyIndex: A,
                  index: A,
                  name: t.name,
                  level: i,
                  layerName: e[i],
                  keyType: "COMB",
                  keyValue: t.key,
                  modifiers: s,
                  dks: [a, 0, n[2]],
                },
                r = this.deviceInfo.advancedKey.findIndex(
                  (e) =>
                    e.keyIndex === A && e.level === i && "COMB" === e.keyType,
                );
              r > -1
                ? (this.deviceInfo.advancedKey[r] = o)
                : this.deviceInfo.advancedKey.push(o);
            } else {
              ((t.value = n), (t.advancedValue = [0, 0, 0]));
              const e = this.deviceInfo.advancedKey.findIndex(
                (e) =>
                  e.keyIndex === A && e.level === i && "COMB" === e.keyType,
              );
              e > -1 && this.deviceInfo.advancedKey.splice(e, 1);
            }
          } else console.warn(`本地未找到 Index 为 ${A} 的按键，UI 可能未刷新`);
        }
      }
      return (this.syncDeviceInfo(), !0);
    } catch (l) {
      return (console.error("改键失败:", l), !1);
    }
  }
  async setComb(e) {
    const { keyIndex: t, modifiers: A, dks: i } = e;
    if (!A || !Array.isArray(A) || 0 === A.length)
      return (console.warn("未选择修饰键，取消组合键设置"), !1);
    const a = this.deviceInfo.level,
      s = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === t && e.level === a,
      );
    if (s && "COMB" !== s.keyType) {
      const e = hn.getValueByIndexFast(t) || void 0;
      (await this.deleteHighLevelKey(t, e), await this.delay(100));
    }
    const n = {
      224: 1,
      225: 2,
      226: 4,
      227: 8,
      228: 16,
      229: 32,
      230: 64,
      231: 128,
    };
    let o = 0;
    Array.isArray(A) &&
      A.forEach((e) => {
        n[e] && (o |= n[e]);
      });
    let r = 0;
    Array.isArray(i) && 3 === i.length && (r = i[2]);
    const l = { key: t, layout: this.deviceInfo.level, value: [16, o, r] };
    await this.setKey(l, !0);
  }
  async presetKey(e = 0) {
    const t = hn.presetKeyJsonData.keyData[e];
    if (!t || 0 === t.length) return (console.warn("预设数据为空"), !1);
    const A = this.deviceInfo.profile,
      i = (e) => {
        let t = [...e];
        if (240 === t[0] && 255 === t[1] && A > 0) {
          const e = t[2];
          let i = e;
          (1 === A
            ? 1 === e
              ? (i = 5)
              : 2 === e
                ? (i = 6)
                : 3 === e && (i = 7)
            : 2 === A
              ? 1 === e
                ? (i = 9)
                : 2 === e
                  ? (i = 10)
                  : 3 === e && (i = 11)
              : 3 === A &&
                (1 === e ? (i = 13) : 2 === e ? (i = 14) : 3 === e && (i = 15)),
            (t = [240, 255, i]));
        }
        return t;
      };
    try {
      const e = new Uint8Array(384),
        a = "fn1",
        s = this.deviceInfo[a];
      s &&
        Array.isArray(s) &&
        s.forEach((t) => {
          const A = 3 * t.index;
          if (A + 2 < 384) {
            let a =
              t.advancedValue && 0 !== t.advancedValue[0]
                ? [...t.advancedValue]
                : i(t.value);
            e.set(a, A);
          }
        });
      for (const A of t) {
        const t = An[A.keyValue],
          a = void 0 !== A.index ? A.index : t ? t.index : void 0;
        if (void 0 === a || a >= 128) continue;
        this.deviceInfo.advancedKey.find(
          (e) => e.keyIndex === a && 0 === e.level,
        ) && (await this.deleteHighLevelKey(a));
        const n = An[A.value];
        let o = [0, 0, 0];
        n && n.value
          ? (o = [...n.value])
          : 61441 === A.value && (o = [240, 255, 1]);
        const r = 3 * a;
        if ((e.set(i(o), r), s)) {
          const e = s.find((e) => e.index === a);
          e && ((e.value = [...o]), (e.advancedValue = [0, 0, 0]));
        }
      }
      const n = A * this.kbProfileBaseIndex,
        o = 0;
      for (let t = 0; t < 384; t += 56) {
        const A = e.slice(t, t + 56),
          i = n + o + t;
        await this.sendCmdWithWait(9, i, A);
      }
      return (this.syncDeviceInfo(), !0);
    } catch (a) {
      return (console.error("预设按键批量写入失败:", a), !1);
    }
  }
  async clearAllKey() {
    const e = this.deviceInfo.profile,
      t = 384,
      A = [
        { id: 0, source: Hs, infoKey: "fn1" },
        { id: 1, source: Ws, infoKey: "fn2" },
        { id: 2, source: Hs, infoKey: "fn3" },
        { id: 3, source: Ws, infoKey: "fn4" },
      ],
      i = 4 * e + 1;
    try {
      for (const s of A) {
        const A = new Uint8Array(t),
          a = this.deviceInfo[s.infoKey];
        s.source.forEach((e) => {
          if (62 === e.index) return;
          if (68 === e.index) {
            let e = [240, 33, 0];
            if (a && Array.isArray(a)) {
              const t = a.find((e) => 68 === e.index);
              t && (e = [...t.value]);
            }
            const i = 204;
            return void (i + 3 <= t && A.set(e, i));
          }
          let n = e.value ? [...e.value] : [0, 0, 0];
          if (
            ((2 !== s.id && 3 !== s.id) ||
              (3 === e.index
                ? (n = [16, 8, 0])
                : 5 === e.index
                  ? (n = [16, 4, 0])
                  : 45 === e.index && (n = [16, 128, 0])),
            43 === e.index)
          ) {
            n = [240, 255, s.id < 2 ? i : i + 2];
          }
          let o = [...n];
          if (43 === e.index) {
            o = [240, 255, s.id < 2 ? 1 : 3];
          }
          if (a && Array.isArray(a)) {
            const t = a.find((t) => t.index === e.index);
            t && ((t.value = o), (t.advancedValue = [0, 0, 0]));
          }
          const r = 3 * e.index;
          r + 3 <= t && A.set(n, r);
        });
        for (let i = 0; i < t; i += 56) {
          const t = A.slice(i, i + 56),
            a = e * this.kbProfileBaseIndex,
            n = a + 512 * s.id + i;
          await this.sendCmdWithWait(9, n, t);
        }
      }
      const a = A.map((e) => e.id);
      (this.deviceInfo.advancedKey &&
        Array.isArray(this.deviceInfo.advancedKey) &&
        (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
          (e) => !a.includes(e.level),
        )),
        this.syncDeviceInfo());
    } catch (a) {
      console.error("恢复默认失败:", a);
    }
  }
  async setLighting(e) {
    ((this.isPollingPaused = !0),
      this.pausePollingTimer && clearTimeout(this.pausePollingTimer));
    try {
      if ((this.funcBuf || (await this.GetFunc()), !this.funcBuf))
        return void console.error("无法设置灯效，funcBuf 为空");
      const t = e.lightType ?? 0;
      if (0 === t) {
        if (
          (void 0 !== e.mode && (this.funcBuf[8] = e.mode),
          void 0 !== e.luminance &&
            (this.funcBuf[9] = Math.min(100, 25 * e.luminance)),
          void 0 !== e.speed && (this.funcBuf[10] = 4 - e.speed),
          void 0 !== e.direction && (this.funcBuf[11] = e.direction),
          void 0 !== e.chroma && (this.funcBuf[12] = e.chroma ? 1 : 0),
          void 0 !== e.colorNumber && (this.funcBuf[13] = e.colorNumber),
          e.color)
        ) {
          const t = hn.hex2rgb(e.color);
          ((this.funcBuf[14] = t.r),
            (this.funcBuf[15] = t.g),
            (this.funcBuf[16] = t.b),
            (this.funcBuf[12] = 0));
        }
        [1, 2, 3, 4, 6, 12, 16, 19].includes(this.funcBuf[8]) &&
          (this.funcBuf[12] = 0);
      } else {
        if (1 !== t) return void console.warn("未知的灯光类型 lightType:", t);
        if (
          (void 0 !== e.mode &&
            (3 == e.mode && (this.funcBuf[27] = 0),
            (this.funcBuf[24] = e.mode)),
          void 0 !== e.luminance &&
            (this.funcBuf[25] = Math.min(100, 25 * e.luminance)),
          void 0 !== e.speed && (this.funcBuf[26] = 4 - e.speed),
          void 0 !== e.chroma && (this.funcBuf[27] = e.chroma ? 1 : 0),
          void 0 !== e.colorNumber && (this.funcBuf[28] = e.colorNumber),
          e.color)
        ) {
          const t = hn.hex2rgb(e.color);
          ((this.funcBuf[29] = t.r),
            (this.funcBuf[30] = t.g),
            (this.funcBuf[31] = t.b));
        }
      }
      (await this.saveLightToDevice(),
        this.refreshFuncInfo(),
        this.syncDeviceInfo());
    } finally {
      this.pausePollingTimer = setTimeout(() => {
        this.isPollingPaused = !1;
      }, 650);
    }
  }
  updateLocalLightInfo(e, t) {
    const A =
      "main" === t ? this.deviceInfo.lightInfo : this.deviceInfo.decorateLight;
    if (
      A &&
      (void 0 !== e.mode && (A.mode = e.mode),
      void 0 !== e.luminance && (A.luminance = e.luminance),
      void 0 !== e.speed && (A.speed = e.speed),
      void 0 !== e.colorNumber && (A.staticColor = e.colorNumber),
      "main" === t &&
        void 0 !== e.direction &&
        (A.direction = 1 === e.direction),
      "decorate" === t &&
        void 0 !== e.chroma &&
        (A.chroma = 1 === e.chroma || !0 === e.chroma),
      e.color)
    ) {
      const t = e.color.r.toString(16).padStart(2, "0"),
        i = e.color.g.toString(16).padStart(2, "0"),
        a = e.color.b.toString(16).padStart(2, "0");
      A.dynamicColor = `#${t}${i}${a}`.toUpperCase();
    }
  }
  async setLightChroma(e) {
    if ((this.funcBuf || (await this.GetFunc()), !this.funcBuf))
      return void console.error("funcBuf 为空，无法设置");
    const t = e.lightType ?? 0;
    let A = -1;
    (void 0 !== e.chroma && (A = !0 === e.chroma || 1 === e.chroma ? 1 : 0),
      0 === t
        ? -1 !== A && (this.funcBuf[12] = A)
        : -1 !== A && (this.funcBuf[27] = A),
      await this.saveFuncToDevice(),
      this.refreshFuncInfo(),
      this.syncDeviceInfo());
  }
  async getLedDefine() {
    const e = 512,
      t = new Uint8Array(e),
      A = this.deviceInfo.profile * e;
    try {
      for (let i = 0; i < e; i += 56) {
        const a = A + i,
          s = e - i,
          n = new Uint8Array(s > 56 ? 56 : s),
          o = await this.sendCmdWithWait(10, a, n);
        if (o && 170 === o[0] && 10 === o[1]) {
          const e = o[4],
            A = o.subarray(8, 8 + e);
          t.set(A, i);
        } else console.warn(`LED 读取异常 Offset ${i}`, o);
      }
      ((this.customLightBuff = t), this.refreshCustomLighting());
    } catch (i) {
      return (console.error("获取自定义灯效失败:", i), null);
    }
  }
  refreshCustomLighting() {
    if (!this.customLightBuff || 0 === this.customLightBuff.length)
      return (
        console.warn("customLightBuff 为空，跳过刷新"),
        void (this.deviceInfo.customLighting = [])
      );
    const e = [];
    for (let t = 0; t < 128; t++) {
      const A = 3 * t;
      if (A + 3 > this.customLightBuff.length) break;
      const i = this.customLightBuff[A],
        a = this.customLightBuff[A + 1],
        s = this.customLightBuff[A + 2],
        n = this.deviceInfo.fn1
          ? this.deviceInfo.fn1.find((e) => e.index === t)
          : null;
      e.push({
        index: t,
        name: n ? n.name : `Key ${t}`,
        keyValue: n ? n.key : [],
        r: i,
        g: a,
        b: s,
      });
    }
    this.deviceInfo.customLighting = e;
  }
  async customSetLighting(e) {
    if (!e || void 0 === e.key)
      return void console.error("设置灯效参数错误", e);
    const { key: t, r: A, g: i, b: a } = e,
      s = t,
      n = 512;
    (this.customLightBuff && this.customLightBuff.length === n) ||
      (this.customLightBuff = new Uint8Array(n));
    const o = 3 * s;
    if (o + 2 >= n) return void console.error(`按键索引越界: ${s}`);
    ((this.customLightBuff[o] = A),
      (this.customLightBuff[o + 1] = i),
      (this.customLightBuff[o + 2] = a));
    const r = (this.deviceInfo.profile || 0) * n + o,
      l = new Uint8Array([A, i, a]);
    try {
      (await this.sendCmdWithWait(zs.SetLedDefine, r, l),
        this.refreshCustomLighting());
    } catch (c) {
      console.error("设置灯效失败:", c);
    }
  }
  async getLightingCustom() {
    if (this.isPollingPaused) return null;
    const e = zs.SyncLightUpload,
      t = new Uint8Array(219);
    try {
      for (let A = 0; A < 219; A += 56) {
        const i = 219 - A,
          a = new Uint8Array(i > 56 ? 56 : i),
          s = await this.sendCmdWithWait(e, A, a);
        if (!s || 170 !== s[0] || s[1] !== e)
          return (console.error(`UI数据包 Offset ${A} 读取失败`), null);
        const n = s[4],
          o = s.subarray(8, 8 + n),
          r = Math.min(n, i);
        t.set(o.subarray(0, r), A);
      }
      return this.parseUIPageData(t);
    } catch (A) {
      return (
        (A && A.message && A.message.includes("超时")) ||
          console.error("获取 UI 数据异常:", A),
        null
      );
    }
  }
  parseUIPageData(e) {
    if (!this.deviceInfo.fn1 || 0 === this.deviceInfo.fn1.length)
      return (console.warn("解析失败：fn1 按键表为空"), []);
    const t = [],
      A = {
        69: [16, 0, 7e4],
        70: [16, 0, 70001],
        71: [16, 0, 70002],
        72: [16, 0, 70003],
      },
      i = Math.floor(e.length / 3);
    for (let a = 0; a < i; a++) {
      const i = 3 * a;
      if (i + 2 < e.length) {
        const s = e[i],
          n = e[i + 1],
          o = e[i + 2],
          r = this.deviceInfo.fn1
            ? this.deviceInfo.fn1.find((e) => e.index === a)
            : null;
        let l = (r && r.name) || "";
        ((69 != a && 70 != a && 71 != a && 72 != a) || (l = "Space"),
          t.push({
            index: a,
            name: l,
            keyValue: r ? r.key || [] : A[a] || [],
            r: s,
            g: n,
            b: o,
          }));
      }
    }
    return (
      (this.deviceInfo.customLighting = t),
      xe().setDeviceInfoSingle("customLighting", t),
      t
    );
  }
  async setMacro(e, t) {
    const A = [];
    for (let g = 0; g < (e.length || 32); g++) {
      const t = e[g],
        i = t ? t.macrolist || t.Events || t.content || t.actions : null;
      if (!Array.isArray(i) || 0 === i.length) {
        A.push(new Uint8Array(0));
        continue;
      }
      const a = [];
      for (const e of i) {
        const t = tn(e);
        if (!t) {
          console.warn("Arbit macro action key value not found:", e);
          continue;
        }
        const A = Number(e?.keyStatus ?? e?.status);
        a.push({
          action: e,
          status: 1 === A ? 1 : 0,
          type: t.type,
          code: t.code,
        });
      }
      if (0 === a.length) {
        A.push(new Uint8Array(0));
        continue;
      }
      const s = new Uint8Array(4 * a.length);
      for (let e = 0; e < a.length; e++) {
        const t = a[e];
        if (!t) continue;
        const { action: A, status: i, type: n, code: o } = t,
          r = e === a.length - 1;
        let l = Number(A?.delay ?? A?.timeDifference ?? 0);
        ((!Number.isFinite(l) || l < 0) && (l = 0),
          (l = Math.floor(l)),
          r && 0 === i && l < 2 && (l = 2));
        const c = this.createMacroAction(l, n, i, o, r);
        s.set(c, 4 * e);
      }
      A.push(s);
    }
    let i = 0;
    for (const g of A) i += g.length;
    const a = new Uint8Array(64),
      s = new Uint8Array([0, 0, 128, 0]),
      n = new Uint8Array(i);
    let o = 68,
      r = 0;
    for (let g = 0; g < 32; g++) {
      const e = g < A.length ? (A[g] ?? new Uint8Array(0)) : new Uint8Array(0);
      e.length > 0
        ? ((a[2 * g] = 255 & o),
          (a[2 * g + 1] = (o >> 8) & 255),
          n.set(e, r),
          (r += e.length),
          (o += e.length))
        : ((a[2 * g] = 0), (a[2 * g + 1] = 0));
    }
    const l = new Uint8Array(a.length + n.length + s.length);
    (l.set(a, 0), l.set(s, 64), l.set(n, 68));
    const c = 2048 * (this.deviceInfo.profile || 0);
    try {
      for (let e = 0; e < l.length; e += 56) {
        const t = Math.min(56, l.length - e),
          A = l.subarray(e, e + t),
          i = c + e;
        (await this.sendCmdWithWait(13, i, A), await this.delay(30));
      }
    } catch (d) {
      return !1;
    }
    return (t && (await this.bindMacroKey(t)), !0);
  }
  createMacroAction(e, t, A, i, a) {
    let s = 63 & t;
    (A && (s |= 64), a && (s |= 128));
    return new Uint8Array([255 & e, (e >> 8) & 255, s, 255 & i]);
  }
  async bindMacroKey(e) {
    const { keyIndex: t, macroIndex: A, repeat: i, macroType: a } = e;
    let s = 0;
    2 === a ? (s = 255) : i > 0 && (s = Math.min(i, 254));
    const n = [112, A, s];
    await this.setKey({ key: t, layout: e.layout || 0, value: n }, !0);
  }
  async getKeyTriggerTravel() {
    const e = 1024,
      t = this.deviceInfo.profile,
      A = 1024 * t,
      i = new Uint8Array(e);
    try {
      for (let a = 0; a < e; a += 56) {
        const s = A + a,
          n = e - a,
          o = new Uint8Array(n > 56 ? 56 : n),
          r = await this.sendCmdWithWait(160, s, o);
        if (r && 170 === r[0] && 160 === r[1]) {
          const e = r[4],
            t = r.subarray(8, 8 + e);
          i.set(t, a);
        } else console.error(`读取失败: P${t}-Offset${a}`);
      }
      ((this.triggerTravelBuff = i),
        this.refreshPerformanceModes(),
        this.syncDeviceInfo());
    } catch (a) {
      return (console.error("获取触发参数失败:", a), null);
    }
  }
  refreshPerformanceModes() {
    const e = this.parsePerformanceBufferToArray();
    this.deviceInfo.performanceModes = e;
  }
  parsePerformanceBufferToArray() {
    if (!this.triggerTravelBuff) return [];
    const e = this.triggerTravelBuff,
      t = [],
      A = (e) =>
        2 === e
          ? { label: 0.001, div: 1e3, digits: 3, maxRT: 0.5 }
          : 1 === e
            ? { label: 0.005, div: 1e3, digits: 3, maxRT: 2.5 }
            : { label: 0.01, div: 100, digits: 2, maxRT: 3.5 };
    for (let i = 0; i < 128; i++) {
      const a = 8 * i;
      if (a + 8 > e.length) break;
      const s = e[a],
        n = e[a + 1],
        o = e[a + 2],
        r = e[a + 3],
        l = e[a + 4],
        c = e[a + 5],
        d = e[a + 6],
        g = e[a + 7],
        u = 31 & s,
        h = 15 & n,
        b = (n >> 4) & 15,
        m = Number((((o | ((1 & r) << 8)) + 1) / 100).toFixed(2)),
        f = (r >> 3) & 3,
        p = A((r >> 1) & 3),
        y = A(f),
        v = Number((((l | ((1 & c) << 8)) + 1) / p.div).toFixed(p.digits)),
        w = Number((((c >> 1) & 127) / 100).toFixed(2)),
        B = Number((((d | ((1 & g) << 8)) + 1) / y.div).toFixed(y.digits)),
        k = Number((((g >> 1) & 127) / 100).toFixed(2));
      let C = "single",
        D = 0;
      1 === h ? (C = "rt") : 2 === h && ((C = "rt"), (D = 1));
      const I = Hs.find((e) => e.index === i),
        E = _s.find((e) => e.index === u),
        x = E ? E.doctrine_range_right : 3.3;
      I &&
        t.push({
          keyIndex: i,
          keyValue: I.value,
          singleTravel: m,
          pressTravel: v,
          releaseTravel: B,
          pressDead: w,
          releaseDead: k,
          axis: u,
          axisName: E ? E.axis_name : "",
          axisColor: E ? E.axis_color : "",
          maxTouchTravel: E ? E.doctrine_range_right : 3.3,
          minRTTouchTravel: 0.01,
          minTouchTravel: 0.1,
          touchMode: C,
          socdMode: b,
          fastRt: D,
          pressPrecision: p.label,
          releasePrecision: y.label,
          pressMaxRT: 0.01 === p.label ? x : p.maxRT,
          releaseMaxRT: 0.01 === y.label ? x : y.maxRT,
          precision: 0.01,
        });
    }
    return t;
  }
  async lockCbKey(e, t) {
    if (!this.funcBuf)
      return void console.error("funcBuf 为空，请先执行 GetFunc");
    let A = -1;
    switch (e) {
      case 0:
        A = 0;
        break;
      case 1:
        A = 1;
        break;
      case 2:
        A = 2;
        break;
      default:
        return void console.warn("未知的按键锁定类型:", e);
    }
    !0 === t || 1 === t
      ? (this.funcBuf[6] |= 1 << A)
      : (this.funcBuf[6] &= ~(1 << A));
    try {
      (await this.saveFuncToDevice(),
        this.refreshFuncInfo(),
        this.syncDeviceInfo());
    } catch (i) {
      console.error("设置按键锁失败:", i);
    }
    return !0;
  }
  async rtPreset(e) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return (console.error("Buffer 为空，请先读取参数"), !1);
    const t = this.deviceInfo.presetList,
      A = Array.isArray(t)
        ? t.find((t) => Number(t?.value) === Number(e))
        : null;
    let i = Array.isArray(A?.rtParams) ? A.rtParams : [];
    return (
      0 === i.length &&
        (i = await hn.neonExtremePreset(e, this.deviceInfo.info)),
      Array.isArray(i) && 0 !== i.length
        ? (await this.applyRtConfigList(i), !0)
        : (console.warn(`未找到 value 为 ${e} 的 RT 预设配置`), !1)
    );
  }
  async systemConfig(e, t) {
    try {
      return (
        0 === e &&
        (t && "number" == typeof t.value
          ? await this.rtPreset(t.value)
          : (console.error("官方预设参数无效，需要 params.value"), !1))
      );
    } catch (A) {
      return (console.error("systemConfig 执行失败:", A), !1);
    }
  }
  async resetDistance(e) {
    if (null == e) return !1;
    const t = Array.isArray(e) ? e : [e],
      A = [],
      i = this.deviceInfo?.info?.pid,
      a = this.deviceInfo.profile,
      s = [66, 64, 65, 67],
      n = [16, 66, 26, 28, 20, 24, 17, 19, 21, 23];
    return (
      t.forEach((e) => {
        if (null != e) {
          let t = "rt",
            o = 1.5,
            r = 0.1,
            l = 0.01;
          (8201 === i
            ? 0 == a
              ? ((t = "single"), (o = 1.5), (r = 0.1))
              : 1 == a
                ? ((t = "rt"), (o = 0.5), (r = 0.5))
                : 2 == a && ((t = "rt"), (o = 0.1), (r = 0.1))
            : 0 == a
              ? ((t = "rt"), (o = 1.5), (r = 0.1))
              : 1 == a
                ? ((t = "single"), (o = 1.5), (r = 0.1))
                : 2 == a
                  ? ((t = "rt"), (r = 0.01), (o = s.includes(e) ? 0.5 : 1.5))
                  : 3 == a &&
                    ((t = "rt"), (r = 0.1), (o = n.includes(e) ? 0.5 : 1.5)),
            A.push({
              keyIndex: e,
              touchMode: t,
              rtFirstTouch: o,
              singleTravel: o,
              normalRelease: o,
              pressTravel: r,
              releaseTravel: r,
              pressDead: 0.1,
              releaseDead: 0.1,
              pressPrecision: l,
              releasePrecision: l,
            }));
        }
      }),
      A.length > 0
        ? (await this.applyRtConfigList(A), !0)
        : (console.warn("未能生成有效的恢复配置数据，传入的索引为空"), !1)
    );
  }
  async applyRtConfigList(e) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return (console.error("Buffer 为空，请先读取参数"), !1);
    let t = 0;
    return (
      e.forEach((e) => {
        const A = e.keyIndex;
        if (void 0 === A || A < 0) return;
        const i = 8 * A;
        if (i + 7 >= this.triggerTravelBuff.length) return;
        if (void 0 !== e.axis && null !== e.axis) {
          const t = this.triggerTravelBuff[i];
          this.triggerTravelBuff[i] = (224 & t) | (31 & e.axis);
        }
        const a = 0.001 === e.pressPrecision ? 1 : 0,
          s = 0.001 === e.releasePrecision ? 1 : 0,
          n = 1 === a ? 1e3 : 100,
          o = 1 === s ? 1e3 : 100,
          r = "rt" === e.touchMode,
          l = (r && e.rtFirstTouch) || e.singleTravel;
        let c = Math.round(100 * l) - 1;
        (c < 0 && (c = 0), c > 399 && (c = 399));
        const d = Math.round(e.pressTravel * n) - 1,
          g = Math.round(e.releaseTravel * o) - 1,
          u = Math.round(100 * e.pressDead),
          h = Math.round(100 * e.releaseDead),
          b = this.triggerTravelBuff[i + 1];
        ((this.triggerTravelBuff[i + 1] = (240 & b) | (r ? 1 : 0)),
          (this.triggerTravelBuff[i + 2] = 255 & c));
        const m = this.triggerTravelBuff[i + 3];
        ((this.triggerTravelBuff[i + 3] =
          (224 & m) | (s << 3) | (a << 1) | ((c >> 8) & 1)),
          (this.triggerTravelBuff[i + 4] = 255 & d));
        const f = (127 & u) << 1,
          p = (d >> 8) & 1;
        ((this.triggerTravelBuff[i + 5] = f | p),
          (this.triggerTravelBuff[i + 6] = 255 & g));
        const y = (127 & h) << 1,
          v = (g >> 8) & 1;
        ((this.triggerTravelBuff[i + 7] = y | v), t++);
      }),
      t > 0
        ? (await this.writeTriggerTravelToDevice(),
          this.refreshPerformanceModes(),
          this.syncDeviceInfo())
        : console.warn("RT 预设未应用：未找到匹配的按键索引或预设为空"),
      !0
    );
  }
  async setRtMode(e, t) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return void console.error(
        "未获取到触发参数缓存，请先执行 getKeyTriggerTravel",
      );
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const A = 8 * e + 1;
        if (A < this.triggerTravelBuff.length) {
          const e = 240 & this.triggerTravelBuff[A],
            i = t ? 1 : 0;
          this.triggerTravelBuff[A] = e | i;
        }
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setRtPressTravel(e, t, A) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length) return;
    const i = Array.isArray(e) ? e : [e];
    let a = 0,
      s = 100;
    return (
      0.001 === A ? ((a = 2), (s = 1e3)) : 0.005 === A && ((a = 1), (s = 200)),
      i.forEach((e) => {
        const A = 8 * e;
        if (A + 8 > this.triggerTravelBuff.length) return;
        const i = this.triggerTravelBuff[A + 1];
        0 === (15 & i) && (this.triggerTravelBuff[A + 1] = (240 & i) | 1);
        const n = this.triggerTravelBuff[A + 3];
        this.triggerTravelBuff[A + 3] = (249 & n) | (a << 1);
        let o = Math.round(t * s) - 1;
        (o < 0 && (o = 0),
          o > 511 && (o = 511),
          (this.triggerTravelBuff[A + 4] = 255 & o),
          (this.triggerTravelBuff[A + 5] =
            (254 & this.triggerTravelBuff[A + 5]) | ((o >> 8) & 1)));
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setRtReleaseTravel(e, t, A) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length) return;
    const i = Array.isArray(e) ? e : [e];
    let a = 0,
      s = 100;
    return (
      0.001 === A ? ((a = 2), (s = 1e3)) : 0.005 === A && ((a = 1), (s = 200)),
      i.forEach((e) => {
        const A = 8 * e;
        if (A + 8 > this.triggerTravelBuff.length) return;
        const i = this.triggerTravelBuff[A + 1];
        0 === (15 & i) && (this.triggerTravelBuff[A + 1] = (240 & i) | 1);
        const n = this.triggerTravelBuff[A + 3];
        this.triggerTravelBuff[A + 3] = (231 & n) | (a << 3);
        let o = Math.round(t * s) - 1;
        (o < 0 && (o = 0),
          o > 511 && (o = 511),
          (this.triggerTravelBuff[A + 6] = 255 & o),
          (this.triggerTravelBuff[A + 7] =
            (254 & this.triggerTravelBuff[A + 7]) | ((o >> 8) & 1)));
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setPressPrecision(e, t) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return void console.error(
        "未获取到触发参数缓存，请先执行 getKeyTriggerTravel",
      );
    const A = {
      0.01: { bit: 0, step: 0.01, max: 3.5, min: 0.01 },
      0.005: { bit: 1, step: 0.005, max: 2.5, min: 0.05 },
      0.001: { bit: 2, step: 0.001, max: 0.5, min: 0.001 },
    }[t];
    if (!A) return void console.error("不支持的精度类型:", t);
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const t = 8 * e;
        if (t + 8 > this.triggerTravelBuff.length) return;
        const i = t + 1,
          a = t + 3,
          s = t + 4,
          n = t + 5,
          o = this.triggerTravelBuff[a],
          r = (o >> 1) & 3;
        let l = 0.01;
        1 === r ? (l = 0.005) : 2 === r && (l = 0.001);
        const c =
          this.triggerTravelBuff[s] | ((1 & this.triggerTravelBuff[n]) << 8);
        Number((c * l).toFixed(3));
        let d = !1,
          g = c * A.step;
        (g > A.max && ((g = A.max), (d = !0)),
          g < A.min && ((g = A.min), (d = !0)));
        let u = Math.round(g / A.step);
        (d && (u -= 1),
          u > 511 && (u = 511),
          u < 0 && (u = 0),
          (this.triggerTravelBuff[a] = (249 & o) | (A.bit << 1)),
          (this.triggerTravelBuff[s] = 255 & u));
        const h = this.triggerTravelBuff[n],
          b = (u >> 8) & 1;
        this.triggerTravelBuff[n] = (254 & h) | b;
        const m = this.triggerTravelBuff[i];
        15 & m || (this.triggerTravelBuff[i] = (240 & m) | 1);
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setReleasePrecision(e, t) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return void console.error(
        "未获取到触发参数缓存，请先执行 getKeyTriggerTravel",
      );
    const A = {
      0.01: { bit: 0, step: 0.01, max: 3.5, min: 0.01 },
      0.005: { bit: 1, step: 0.005, max: 2.5, min: 0.05 },
      0.001: { bit: 2, step: 0.001, max: 0.5, min: 0.001 },
    }[t];
    if (!A) return void console.error("不支持的精度类型:", t);
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const t = 8 * e;
        if (t + 8 > this.triggerTravelBuff.length) return;
        const i = t + 1,
          a = t + 3,
          s = t + 6,
          n = t + 7,
          o = this.triggerTravelBuff[a];
        let r =
            (this.triggerTravelBuff[s] |
              ((1 & this.triggerTravelBuff[n]) << 8)) *
            A.step,
          l = !1;
        (r > A.max && ((r = A.max), (l = !0)),
          r < A.min && ((r = A.min), (l = !0)));
        let c = Math.round(r / A.step);
        (l && (c -= 1),
          c > 511 && (c = 511),
          c < 0 && (c = 0),
          (this.triggerTravelBuff[a] = (231 & o) | (A.bit << 3)),
          (this.triggerTravelBuff[s] = 255 & c));
        const d = this.triggerTravelBuff[n],
          g = (c >> 8) & 1;
        this.triggerTravelBuff[n] = (254 & d) | g;
        const u = this.triggerTravelBuff[i];
        15 & u || (this.triggerTravelBuff[i] = (240 & u) | 1);
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setFastRT(e, t) {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length)
      return void console.error("未获取到触发参数缓存");
    ((Array.isArray(e) ? e : [e]).forEach((e) => {
      const A = 8 * e + 1;
      if (A < this.triggerTravelBuff.length) {
        const e = 240 & this.triggerTravelBuff[A],
          i = !0 === t || 1 === t ? 2 : 1;
        this.triggerTravelBuff[A] = e | i;
      }
    }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo());
  }
  async setSingleTravel(e, t, A = "single") {
    if (!this.triggerTravelBuff || 0 === this.triggerTravelBuff.length) return;
    const i = Array.isArray(e) ? e : [e];
    return (
      t < 0.1 && (t = 0.1),
      i.forEach((e) => {
        const i = 8 * e;
        if (i + 8 > this.triggerTravelBuff.length) return;
        const a = this.triggerTravelBuff[i + 1];
        "rt" === A
          ? 0 === (15 & a) && (this.triggerTravelBuff[i + 1] = (240 & a) | 1)
          : (this.triggerTravelBuff[i + 1] = 240 & a);
        let s = Math.round(100 * t) - 1;
        (s < 0 && (s = 0),
          s > 511 && (s = 511),
          (this.triggerTravelBuff[i + 2] = 255 & s),
          (this.triggerTravelBuff[i + 3] =
            (254 & this.triggerTravelBuff[i + 3]) | ((s >> 8) & 1)));
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setBottomOptimization(e) {
    if (!this.funcBuf)
      return void console.error("未获取到功能变量缓存，请先执行 GetFunc");
    const t = this.funcBuf[7];
    !0 === e || 1 === e ? (this.funcBuf[7] |= 2) : (this.funcBuf[7] &= -3);
    try {
      (await this.saveFuncToDevice(),
        this.refreshFuncInfo(),
        this.syncDeviceInfo());
    } catch (A) {
      ((this.funcBuf[7] = t),
        (this.funcBuf[7] = t),
        console.error("同步触底优化到设备失败，已回滚缓存:", A));
    }
    return !0;
  }
  async setReportingRate(e) {
    if (this.funcBuf)
      return (
        (this.funcBuf[4] = (240 & this.funcBuf[4]) | (15 & e)),
        await this.saveFuncToDevice(!0),
        !0
      );
  }
  async setSleepTime(e) {
    if (this.funcBuf) {
      this.funcBuf[35] = e;
      try {
        (await this.saveFuncToDevice(),
          this.refreshFuncInfo(),
          this.syncDeviceInfo());
      } catch (t) {
        console.error("设置睡眠时间失败:", t);
      }
    }
  }
  async keyShake(e) {
    if (this.funcBuf) {
      this.funcBuf[7] = (31 & this.funcBuf[7]) | ((7 & e) << 5);
      try {
        (await this.saveFuncToDevice(),
          this.refreshFuncInfo(),
          this.syncDeviceInfo());
      } catch (t) {
        console.error("设置防抖等级失败:", t);
      }
      return !0;
    }
  }
  async saveFuncToDevice(e = !1) {
    if (!this.funcBuf) return;
    const t = 64 * this.deviceInfo.profile;
    try {
      for (let A = 0; A < 64; A += 56) {
        const i = t + A,
          a = 64 - A,
          s = a > 56 ? 56 : a,
          n = this.funcBuf.slice(A, A + s);
        if (e) (await this.sendFormattedReport(6, i, n), await this.delay(100));
        else {
          const e = await this.sendCmdWithWait(6, i, n);
          if (!e || 170 !== e[0] || 6 !== e[1])
            throw new Error(`设备拒绝写入: Offset ${A}`);
        }
      }
    } catch (A) {
      console.error("保存功能变量失败:", A);
    }
  }
  async saveLightToDevice() {
    if (!this.funcBuf) return;
    const e = 64 * this.deviceInfo.profile;
    try {
      const t = e,
        A = this.funcBuf.slice(0, 56),
        i = await this.sendCmdWithWait(6, t, A);
      if (!i || 170 !== i[0] || 6 !== i[1])
        throw new Error("设备拒绝写入: Offset light");
    } catch (t) {
      console.error("保存功能变量失败:", t);
    }
  }
  async setAxis(e, t) {
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const A = 8 * e;
        if (A < this.triggerTravelBuff.length) {
          let e = this.triggerTravelBuff[A];
          ((e = (224 & e) | (31 & t)), (this.triggerTravelBuff[A] = e));
        }
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setDp(e, t) {
    if (!this.triggerTravelBuff) return;
    let A = Math.round(100 * t);
    (A < 0 && (A = 0), A > 100 && (A = 100));
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const t = 8 * e + 5;
        if (t < this.triggerTravelBuff.length) {
          const e = 1 & this.triggerTravelBuff[t],
            i = (127 & A) << 1;
          this.triggerTravelBuff[t] = e | i;
        }
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setDr(e, t) {
    if (!this.triggerTravelBuff) return;
    let A = Math.round(100 * t);
    (A < 0 && (A = 0), A > 100 && (A = 100));
    return (
      (Array.isArray(e) ? e : [e]).forEach((e) => {
        const t = 8 * e + 7;
        if (t < this.triggerTravelBuff.length) {
          const e = 1 & this.triggerTravelBuff[t],
            i = (127 & A) << 1;
          this.triggerTravelBuff[t] = e | i;
        }
      }),
      await this.writeTriggerTravelToDevice(),
      this.refreshPerformanceModes(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async writeTriggerTravelToDevice() {
    const e = 1024 * this.deviceInfo.profile;
    try {
      for (let t = 0; t < 544; t += 56) {
        const A = e + t,
          i = 544 - t,
          a = i > 56 ? 56 : i,
          s = this.triggerTravelBuff.slice(t, t + a);
        await this.sendCmdWithWait(161, A, s);
      }
    } catch (t) {
      console.error("行程参数写入失败:", t);
    }
  }
  async getDksInfo() {
    const e = 768,
      t = new Uint8Array(e),
      A = this.deviceInfo.profile * e;
    try {
      for (let i = 0; i < e; i += 56) {
        const a = A + i,
          s = e - i,
          n = new Uint8Array(s > 56 ? 56 : s),
          o = await this.sendCmdWithWait(162, a, n);
        if (o && 170 === o[0] && 162 === o[1]) {
          const e = o[4],
            A = o.subarray(8, 8 + e);
          t.set(A, i);
        }
      }
      this.dksBuff = t;
    } catch (i) {
      return (console.error("获取 DKS 失败:", i), []);
    }
  }
  refreshAdvancedDksKeys() {
    const e = this.parseDksBufferToArray(),
      t = this.deviceInfo.advancedKey
        .filter((e) => "DKS" !== e.keyType)
        .map((e) => M(e));
    this.deviceInfo.advancedKey = [...t, ...e];
  }
  parseDksBufferToArray() {
    if (!this.dksBuff || !this.deviceInfo.fn1) return [];
    const e = this.dksBuff,
      t = [];
    return (
      ["fn1", "fn2", "fn3", "fn4"].forEach((A, i) => {
        const a = this.deviceInfo[A];
        a &&
          Array.isArray(a) &&
          a.forEach((a) => {
            if (!a.advancedValue || a.advancedValue.length < 3) return;
            const [s, n] = a.advancedValue;
            if (144 === s) {
              const s = 24 * n;
              if (s + 24 <= e.length) {
                const o = [e[s], e[s + 1], e[s + 2], e[s + 3]],
                  r = [];
                for (let t = 0; t < 4; t++) {
                  const A = s + 4 + 5 * t,
                    i = e[A],
                    a = e[A + 1],
                    n = e[A + 2],
                    o = e[A + 3],
                    l = e[A + 4],
                    c = this.parseTrps(o, l);
                  r.push({
                    pointIndex: t,
                    type: i,
                    codeL: a,
                    codeH: n,
                    trps: c,
                  });
                }
                const l = {
                  keyIndex: a.index,
                  name: a.name,
                  level: i,
                  layerName: A,
                  keyType: "DKS",
                  db: o[0] / 10,
                  db1: o[1] / 10,
                  db2: o[2] / 10,
                  db3: o[3] / 10,
                  dks1: [r[0].type, r[0].codeL, r[0].codeH],
                  dks2: [r[1].type, r[1].codeL, r[1].codeH],
                  dks3: [r[2].type, r[2].codeL, r[2].codeH],
                  dks4: [r[3].type, r[3].codeL, r[3].codeH],
                  trps1: r[0].trps,
                  trps2: r[1].trps,
                  trps3: r[2].trps,
                  trps4: r[3].trps,
                  keyValue: [a.key[0], a.key[1], a.key[2]],
                  slotIndex: n,
                };
                t.push(l);
              }
            }
          });
      }),
      t
    );
  }
  parseTrps(e, t) {
    const A = ((t << 8) | e).toString(2).padStart(12, "0"),
      i = [];
    for (let s = 0; s < A.length; s += 3) i.push(A.substr(s, 3));
    let a = [];
    return (
      (a =
        "111" == i[3] && "111" == i[2]
          ? [4, 1, 1, this.dksStringNum(i[0])]
          : "111" == i[3]
            ? [3, 1, this.dksStringNum(i[1]), this.dksStringNum(i[0])]
            : "111" == i[2]
              ? [this.dksStringNum(i[3]), 3, 1, this.dksStringNum(i[0])]
              : [
                  this.dksStringNum(i[3]),
                  this.dksStringNum(i[2]),
                  this.dksStringNum(i[1]),
                  this.dksStringNum(i[0]),
                ]),
      a
    );
  }
  dksStringNum(e) {
    let t = 0;
    return (
      "001" == e ? (t = 1) : "011" == e ? (t = 2) : "111" == e && (t = 3),
      t
    );
  }
  dksValToBits(e) {
    return 4 === e || 3 === e ? 7 : 2 === e ? 3 : 1 === e ? 1 : 0;
  }
  encodeTrps(e) {
    let t = this.dksValToBits(e[0]),
      A = this.dksValToBits(e[1]),
      i = this.dksValToBits(e[2]),
      a = this.dksValToBits(e[3]);
    4 === e[0] && ((t = 7), (A = 7));
    const s = (a << 9) | (i << 6) | (A << 3) | t;
    return { s1: 255 & s, s2: (s >> 8) & 255 };
  }
  async setDKs(e) {
    const t = 144,
      A = 768;
    (this.dksBuff && this.dksBuff.length === A) ||
      (console.warn("DKS 缓存为空，重新初始化全 0 缓存"),
      (this.dksBuff = new Uint8Array(A)));
    const i = this.deviceInfo.level,
      a = this.deviceInfo.advancedKey.find(
        (t) => t.keyIndex === e.keyIndex && t.level === i,
      );
    if (a && "DKS" !== a.keyType) {
      const t = hn.getValueByIndexFast(e.keyIndex) || void 0;
      (await this.deleteHighLevelKey(e.keyIndex, t), await this.delay(100));
    }
    const s = ["fn1", "fn2", "fn3", "fn4"],
      n = s[this.deviceInfo.level || 0],
      o = this.deviceInfo[n],
      r = o ? o.find((t) => t.index === e.keyIndex) : null;
    let l = 0,
      c = 0;
    r &&
      r.advancedValue &&
      ((l = r.advancedValue[0]), (c = r.advancedValue[1]));
    let d = -1;
    if (l === t) d = c;
    else {
      const e = new Set();
      s.forEach((A) => {
        const i = this.deviceInfo[A];
        i &&
          Array.isArray(i) &&
          i.forEach((A) => {
            let i = 0,
              a = -1;
            (A.advancedValue &&
              Array.isArray(A.advancedValue) &&
              ((i = A.advancedValue[0]), (a = A.advancedValue[1])),
              i === t && a >= 0 && a < 32 && e.add(a));
          });
      });
      for (let t = 0; t < 32; t++)
        if (!e.has(t)) {
          d = t;
          break;
        }
      if (-1 === d)
        return void console.error("DKS 存储空间已满 (32组)，无法新增");
    }
    const g = 24 * d;
    ((this.dksBuff[g] = Math.round(10 * e.db)),
      (this.dksBuff[g + 1] = Math.round(10 * e.db1)),
      (this.dksBuff[g + 2] = Math.round(10 * e.db2)),
      (this.dksBuff[g + 3] = Math.round(10 * e.db3)));
    const u = [
      { code: e.dks1, trps: e.trps1 },
      { code: e.dks2, trps: e.trps2 },
      { code: e.dks3, trps: e.trps3 },
      { code: e.dks4, trps: e.trps4 },
    ];
    for (let m = 0; m < 4; m++) {
      const e = u[m],
        t = g + 4 + 5 * m,
        A = Array.isArray(e.code) && e.code.length >= 3 ? e.code : [0, 0, 0];
      ((this.dksBuff[t] = A[0]),
        (this.dksBuff[t + 1] = A[1]),
        (this.dksBuff[t + 2] = A[2]));
      const { s1: i, s2: a } = this.encodeTrps(e.trps);
      ((this.dksBuff[t + 3] = i), (this.dksBuff[t + 4] = a));
    }
    const h = this.deviceInfo.profile * A;
    try {
      for (let e = 0; e < A; e += 56) {
        const t = h + e,
          i = A - e,
          a = i > 56 ? 56 : i,
          s = this.dksBuff.subarray(e, e + a);
        (await this.sendCmdWithWait(163, t, s), await this.delay(10));
      }
      if (l !== t) {
        const A = {
          key: e.keyIndex,
          layout: this.deviceInfo.level,
          value: [t, d, 0],
        };
        await this.setKey(A, !0);
      }
      (this.refreshAdvancedDksKeys(), this.syncDeviceInfo());
    } catch (b) {
      console.error("设置 DKS 失败:", b);
    }
  }
  async deleteHighLevelKey(e, t) {
    const A = ["fn1", "fn2", "fn3", "fn4"][this.deviceInfo.level || 0],
      i = this.deviceInfo[A];
    if (!i) return void console.error(`未找到当前层 ${A} 的数据`);
    const a = i.find((t) => t.index === e);
    if (!a) return void console.warn(`Key ${e} 不存在于 ${A} 层`);
    if (
      !a.advancedValue ||
      !Array.isArray(a.advancedValue) ||
      a.advancedValue.length < 3 ||
      0 === a.advancedValue[0]
    )
      return void console.warn(`Key ${e} 已经不是高级键，无需删除`);
    const s = a.advancedValue,
      n = s[0];
    if ((s[1], [147, 148].includes(n))) {
      const e = s[2],
        t = i.find((t) => t.index === e);
      if (t) {
        const A = { key: e, layout: this.deviceInfo.level, value: [...t.key] };
        await this.setKey(A, !0);
      } else console.warn(`[联动] 未找到队友 Key ${e}，可能已被删除或数据异常`);
    }
    const o = t && 3 === t.length ? t : [...a.key],
      r = { key: e, layout: this.deviceInfo.level, value: o };
    return (
      await this.setKey(r, !0),
      [146, 147, 148, 149].includes(n)
        ? await this.compactMtBuffer()
        : 145 === n
          ? await this.compactTglBuffer()
          : 150 === n && (await this.compactDksBuffer()),
      this.refreshAllAdvancedKeys(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async compactTglBuffer() {
    if (!this.tglBuff || this.tglBuff.length < 128)
      return void console.warn("tglBuff 未初始化，无法压缩");
    const e = Math.floor(128 / 3),
      t = [];
    (["fn1", "fn2", "fn3", "fn4"].forEach((A, i) => {
      const a = this.deviceInfo[A];
      a &&
        Array.isArray(a) &&
        a.forEach((A) => {
          if (
            A.advancedValue &&
            Array.isArray(A.advancedValue) &&
            145 === A.advancedValue[0]
          ) {
            const a = A.advancedValue[1];
            a >= 0 &&
              a < e &&
              t.push({ keyItem: A, oldSlot: a, layoutIndex: i });
          }
        });
    }),
      t.sort((e, t) => e.oldSlot - t.oldSlot));
    const A = new Uint8Array(128),
      i = new Map();
    let a = 0;
    for (const n of t) {
      const e = 3 * n.oldSlot,
        t = 3 * a;
      (A.set(this.tglBuff.subarray(e, e + 3), t),
        i.set(n.oldSlot, a),
        (n.keyItem.advancedValue[1] = a),
        a++);
    }
    (3 * a < 128 && A.fill(0, 3 * a), this.tglBuff.set(A));
    const s = 128 * this.deviceInfo.profile;
    for (let n = 0; n < 128; n += 56) {
      const e = Math.min(56, 128 - n),
        t = this.tglBuff.subarray(n, n + e);
      await this.sendCmdWithWait(167, s + n, t);
    }
    for (const n of t) {
      const e = i.get(n.oldSlot);
      if (void 0 !== e && e !== n.oldSlot) {
        const t = [145, e, 0];
        await this.setKey(
          { key: n.keyItem.index, layout: n.layoutIndex, value: t },
          !0,
        );
      }
    }
  }
  async compactDksBuffer() {
    if (!this.dksBuff || this.dksBuff.length < 768)
      return void console.warn("dksBuff 未初始化，无法压缩");
    const e = [];
    (["fn1", "fn2", "fn3", "fn4"].forEach((t, A) => {
      const i = this.deviceInfo[t];
      i &&
        Array.isArray(i) &&
        i.forEach((t) => {
          if (
            t.advancedValue &&
            Array.isArray(t.advancedValue) &&
            144 === t.advancedValue[0]
          ) {
            const i = t.advancedValue[1];
            i >= 0 &&
              i < 32 &&
              e.push({ keyItem: t, oldSlot: i, layoutIndex: A });
          }
        });
    }),
      e.sort((e, t) => e.oldSlot - t.oldSlot));
    const t = new Uint8Array(768),
      A = new Map();
    let i = 0;
    for (const s of e) {
      const e = 24 * s.oldSlot,
        a = 24 * i;
      (t.set(this.dksBuff.subarray(e, e + 24), a),
        A.set(s.oldSlot, i),
        (s.keyItem.advancedValue[1] = i),
        i++);
    }
    (24 * i < 768 && t.fill(0, 24 * i), this.dksBuff.set(t));
    const a = 768 * this.deviceInfo.profile;
    for (let s = 0; s < 768; s += 56) {
      const e = Math.min(56, 768 - s),
        t = this.dksBuff.subarray(s, s + e);
      await this.sendCmdWithWait(162, a + s, t);
    }
    for (const s of e) {
      const e = A.get(s.oldSlot);
      if (void 0 !== e && e !== s.oldSlot) {
        const t = [
          s.keyItem.advancedValue[0],
          e,
          s.keyItem.advancedValue[2] || 0,
        ];
        await this.setKey(
          { key: s.keyItem.index, layout: s.layoutIndex, value: t },
          !0,
        );
      }
    }
  }
  refreshAllAdvancedKeys() {
    const e = this.parseMtBufferToArray() || [],
      t = this.parseTglBufferToArray ? this.parseTglBufferToArray() : [],
      A = this.parseDksBufferToArray ? this.parseDksBufferToArray() : [];
    let i = [];
    this.deviceInfo.advancedKey &&
      Array.isArray(this.deviceInfo.advancedKey) &&
      (i = this.deviceInfo.advancedKey.filter((e) => "COMB" === e.keyType));
    let a = [...e, ...t, ...A, ...i];
    (a.sort((e, t) => {
      const A = void 0 !== e.layer ? e.layer : void 0 !== e.level ? e.level : 0,
        i = void 0 !== t.layer ? t.layer : void 0 !== t.level ? t.level : 0;
      return A !== i ? A - i : e.index - t.index;
    }),
      (this.deviceInfo.advancedKey = a));
  }
  refreshAdvancedMtKeys() {
    const e = this.parseMtBufferToArray(),
      t = ["MT", "RS", "SOCD", "OKS"],
      A = this.deviceInfo.advancedKey
        .filter((e) => !t.includes(e.keyType))
        .map((e) => M(e));
    this.deviceInfo.advancedKey = [...A, ...e];
  }
  parseMtBufferToArray() {
    if (!this.rsSocdMtBuff || !this.deviceInfo.fn1) return [];
    const e = this.rsSocdMtBuff,
      t = [],
      A = [146, 147, 148, 149],
      i = (e, t, A) => {
        const i = Hs.find(
          (i) =>
            (i?.value?.[0] ?? 0) === e &&
            (i?.value?.[1] ?? 0) === t &&
            (i?.value?.[2] ?? 0) === A,
        );
        return i ? i.index : -1;
      };
    return (
      ["fn1", "fn2", "fn3", "fn4"].forEach((a, s) => {
        const n = this.deviceInfo[a];
        n &&
          Array.isArray(n) &&
          n.forEach((n) => {
            if (!n.advancedValue || n.advancedValue.length < 3) return;
            const [o, r, l] = n.advancedValue;
            if (A.includes(o)) {
              const A = 6 * r;
              if (A + 6 <= e.length) {
                const r = e[A],
                  c = e[A + 1],
                  d = e[A + 2],
                  g = e[A + 3],
                  u = e[A + 4],
                  h = e[A + 5],
                  b = i(r, c, d),
                  m = i(g, u, h);
                let f = null;
                const p = {
                  keyIndex: n.index,
                  name: n.name,
                  keyValue: [n.key[0], n.key[1], n.key[2]],
                  level: s,
                  layerName: a,
                  key1Index: b,
                  key2Index: m,
                };
                if (148 === o) {
                  const e = this.deviceInfo.performanceModes
                    ? this.deviceInfo.performanceModes.find(
                        (e) => e.keyIndex === n.index,
                      )
                    : null;
                  f = {
                    ...p,
                    keyType: "SOCD",
                    mode: e ? e.socdMode : 0,
                    key1: [r, c, d],
                    key2: [g, u, h],
                    pos1: [r, c, d],
                    pos2: [g, u, h],
                  };
                } else
                  147 === o
                    ? (f = {
                        ...p,
                        keyType: "RS",
                        key1: [r, c, d],
                        key2: [g, u, h],
                      })
                    : 149 === o
                      ? (f = { ...p, keyType: "OKS", delay: l, value: n.key })
                      : 146 === o &&
                        (f = {
                          ...p,
                          keyType: "MT",
                          delay: 10 * l,
                          dks1: [g, u, h],
                          dks2: [r, c, d],
                        });
                f && t.push(f);
              }
            }
          });
      }),
      t
    );
  }
  async compactMtBuffer() {
    const e = [146, 147, 148, 149];
    if (!this.rsSocdMtBuff)
      return void console.warn("rsSocdMtBuff 未初始化，无法压缩");
    const t = [];
    (["fn1", "fn2", "fn3", "fn4"].forEach((A, i) => {
      const a = this.deviceInfo[A];
      if (a && Array.isArray(a))
        for (const s of a)
          if (
            s.advancedValue &&
            Array.isArray(s.advancedValue) &&
            e.includes(s.advancedValue[0])
          ) {
            const e = s.advancedValue[0],
              A = s.advancedValue[1],
              a = s.advancedValue[2];
            t.push({
              keyItem: s,
              type: e,
              oldSlot: A,
              param: a,
              layoutIndex: i,
            });
          }
    }),
      t.sort((e, t) => e.oldSlot - t.oldSlot));
    const A = new Uint8Array(256),
      i = new Map();
    let a = 0;
    for (const n of t) {
      const e = 6 * n.oldSlot,
        t = 6 * a;
      (A.set(this.rsSocdMtBuff.subarray(e, e + 6), t),
        i.set(n.oldSlot, a),
        (n.keyItem.advancedValue[1] = a),
        a++);
    }
    (6 * a < 256 && A.fill(0, 6 * a), this.rsSocdMtBuff.set(A));
    const s = 256 * this.deviceInfo.profile;
    for (let n = 0; n < 256; n += 56) {
      const e = Math.min(56, 256 - n),
        t = this.rsSocdMtBuff.subarray(n, n + e);
      await this.sendCmdWithWait(165, s + n, t);
    }
    for (const n of t) {
      const e = i.get(n.oldSlot);
      if (void 0 !== e && e !== n.oldSlot) {
        const t = [n.type, e, n.param];
        await this.setKey(
          { key: n.keyItem.index, layout: n.layoutIndex, value: t },
          !0,
        );
      }
    }
  }
  async testDelete(e) {
    const t = this.deviceInfo.fn1.find((t) => t.index == e);
    if (
      !t ||
      !t.advancedValue ||
      (0 === t.advancedValue[0] &&
        0 === t.advancedValue[1] &&
        0 === t.advancedValue[2])
    )
      return void console.warn(`Key ${e} 已经不是高级键，无需删除`);
    let A = 0,
      i = -1;
    const a = t.advancedValue;
    Array.isArray(a) && ((A = a[0]), (i = a[1]));
    const s = [147, 148];
    if ([146, 149].includes(A)) {
      if (this.rsSocdMtBuff && i >= 0 && i < 42) {
        const e = 6,
          t = i * e;
        this.rsSocdMtBuff.fill(0, t, t + e);
        const A = 256 * this.deviceInfo.profile,
          a = new Uint8Array(6);
        await this.sendCmdWithWait(165, A + t, a);
      }
    } else if (s.includes(A)) {
      if (this.rsSocdMtBuff && i >= 0 && i < 42) {
        const e = 6,
          t = i * e;
        this.rsSocdMtBuff.fill(0, t, t + e);
        const A = 256 * this.deviceInfo.profile,
          a = new Uint8Array(6);
        await this.sendCmdWithWait(165, A + t, a);
      }
      const e = this.deviceInfo.fn1.find((e) => e.index == a[2]),
        t = a[2];
      if (e) {
        let A = -1;
        if (
          (e.advancedValue &&
            e.advancedValue.length >= 2 &&
            (A = e.advancedValue[1]),
          this.rsSocdMtBuff && A >= 0 && A < 42)
        ) {
          const e = 6,
            t = A * e;
          this.rsSocdMtBuff.fill(0, t, t + e);
          const i = 256 * this.deviceInfo.profile,
            a = new Uint8Array(6);
          await this.sendCmdWithWait(165, i + t, a);
        }
        const i = { key: t, layout: 0, value: [...e.key] };
        if ((await this.setKey(i, !0), this.deviceInfo.advancedKey)) {
          const e = this.deviceInfo.advancedKey.findIndex((e) => e.index === t);
          e > -1 && this.deviceInfo.advancedKey.splice(e, 1);
        }
        if (this.triggerTravelBuff) {
          const e = 8 * t + 1;
          if (
            e < this.triggerTravelBuff.length &&
            0 !== this.triggerTravelBuff[e]
          ) {
            this.triggerTravelBuff[e] = 0;
            const A = 1024 * this.deviceInfo.profile,
              i = this.triggerTravelBuff.subarray(8 * t, 8 * t + 8);
            await this.sendCmdWithWait(161, A + 8 * t, i);
          }
        }
      } else console.warn(`[联动] 未找到队友 Key ${t}，可能已被删除或数据异常`);
    } else if (145 === A) {
      if (this.tglBuff && i >= 0) {
        const e = 3,
          t = i * e;
        this.tglBuff.fill(0, t, t + e);
        const A = 128 * this.deviceInfo.profile,
          a = new Uint8Array(8);
        await this.sendCmdWithWait(167, A + t, a);
      }
    } else if (150 === A && this.dksBuff && i >= 0) {
      const e = 24,
        t = i * e;
      this.dksBuff.fill(0, t, t + e);
      const A = 768 * this.deviceInfo.profile,
        a = new Uint8Array(32);
      await this.sendCmdWithWait(162, A + t, a);
    }
    if (this.triggerTravelBuff && s.includes(A)) {
      const t = 8 * e + 1;
      if (
        t < this.triggerTravelBuff.length &&
        0 !== this.triggerTravelBuff[t]
      ) {
        this.triggerTravelBuff[t] = 0;
        const A = 1024 * this.deviceInfo.profile,
          i = this.triggerTravelBuff.subarray(8 * e, 8 * e + 8);
        await this.sendCmdWithWait(161, A + 8 * e, i);
      }
    }
    const n = { key: e, layout: 0, value: [...t.key] };
    if ((await this.setKey(n, !0), this.deviceInfo.advancedKey)) {
      const t = this.deviceInfo.advancedKey.findIndex((t) => t.index === e);
      t > -1 && this.deviceInfo.advancedKey.splice(t, 1);
    }
  }
  async getAllMtKeyInfo() {
    const e = 256,
      t = new Uint8Array(e),
      A = this.deviceInfo.profile * e;
    try {
      for (let i = 0; i < e; i += 56) {
        const a = A + i,
          s = e - i,
          n = new Uint8Array(s > 56 ? 56 : s),
          o = await this.sendCmdWithWait(164, a, n);
        if (o && 170 === o[0] && 164 === o[1]) {
          const e = o[4],
            A = o.subarray(8, 8 + e);
          t.set(A, i);
        } else console.error(`MT 读取失败 Offset ${i}`);
      }
      this.rsSocdMtBuff = t;
    } catch (i) {
      return (console.error("获取所有 MT 信息失败:", i), []);
    }
  }
  async setRs(e) {
    const { key1: t, key2: A } = e,
      i = hn.getIndexByValue(t),
      a = hn.getIndexByValue(A),
      s = this.deviceInfo.level,
      n = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === i && e.level === s,
      );
    if (n && "RS" !== n.keyType) {
      const e = hn.getValueByIndexFast(i) || void 0;
      (await this.deleteHighLevelKey(i, e), await this.delay(100));
    }
    const o = this.deviceInfo.advancedKey.find(
      (e) => e.keyIndex === a && e.level === s,
    );
    if (o && "RS" !== o.keyType) {
      const e = hn.getValueByIndexFast(a) || void 0;
      (await this.deleteHighLevelKey(a, e), await this.delay(100));
    }
    const r = [...t, ...A],
      l = [...A, ...t];
    await this.updateTriggerForKeys([{ keyIndex: i }, { keyIndex: a }]);
    const c = {
        index: i,
        keyType: "RS",
        value: t[2],
        keyValue1: t,
        keyValue2: A,
        key1Index: i,
        key2Index: a,
      },
      d = {
        index: a,
        keyType: "RS",
        value: A[2],
        keyValue1: t,
        keyValue2: A,
        key1Index: a,
        key2Index: i,
      };
    (await this.setAdvancedKeyCommon([
      { keyIndex: i, type: 147, rawData: r, setKeyParam: a, uiData: c },
      { keyIndex: a, type: 147, rawData: l, setKeyParam: i, uiData: d },
    ]),
      this.syncDeviceInfo());
  }
  async setSocd(e) {
    const { mode: t, key1: A, key2: i } = e,
      a = hn.getIndexByValue(A),
      s = hn.getIndexByValue(i),
      n = this.deviceInfo.level,
      o = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === a && e.level === n,
      );
    if (o && "SOCD" !== o.keyType) {
      const e = hn.getValueByIndexFast(a) || void 0;
      (await this.deleteHighLevelKey(a, e), await this.delay(100));
    }
    const r = this.deviceInfo.advancedKey.find(
      (e) => e.keyIndex === s && e.level === n,
    );
    if (r && "SOCD" !== r.keyType) {
      const e = hn.getValueByIndexFast(s) || void 0;
      (await this.deleteHighLevelKey(s, e), await this.delay(100));
    }
    const l = A,
      c = i,
      d = [...l, ...c],
      g = [...c, ...l],
      u = { index: a, keyType: "SOCD", mode: t },
      h = { index: s, keyType: "SOCD", mode: t };
    let b = 0,
      m = 0;
    switch (t) {
      case 0:
        ((b = 0), (m = 0));
        break;
      case 1:
        ((b = 1), (m = 2));
        break;
      case 2:
        ((b = 2), (m = 1));
        break;
      case 3:
        ((b = 3), (m = 3));
    }
    (await this.updateTriggerForKeys([
      { keyIndex: a, socdMode: b },
      { keyIndex: s, socdMode: m },
    ]),
      await this.setAdvancedKeyCommon([
        { keyIndex: a, type: 148, rawData: d, setKeyParam: s, uiData: u },
        { keyIndex: s, type: 148, rawData: g, setKeyParam: a, uiData: h },
      ]),
      this.syncDeviceInfo());
  }
  async updateTriggerForKeys(e) {
    (this.triggerTravelBuff && 0 !== this.triggerTravelBuff.length) ||
      (console.warn("Trigger 缓存为空，尝试读取..."),
      await this.getKeyTriggerTravel());
    for (const { keyIndex: A, socdMode: i } of e) {
      const e = 8 * A;
      if (e + 8 > this.triggerTravelBuff.length) continue;
      const a = e + 1,
        s = this.triggerTravelBuff[a],
        n = 1;
      let o = 0;
      if (void 0 !== i) {
        o = ((15 & i) << 4) | n;
      } else {
        o = (240 & s) | n;
      }
      this.triggerTravelBuff[a] = o;
      const r = this.triggerTravelBuff.subarray(e, e + 8),
        l = 1024 * this.deviceInfo.profile + e;
      try {
        await this.sendCmdWithWait(161, l, r);
      } catch (t) {
        console.error(`Key ${A} Trigger 写入失败`, t);
      }
    }
    this.refreshPerformanceModes();
  }
  async setAdvancedKeyCommon(e) {
    const t = 256;
    (this.rsSocdMtBuff && this.rsSocdMtBuff.length === t) ||
      (this.rsSocdMtBuff = new Uint8Array(t));
    const A = new Map(),
      i = new Set();
    for (const n of e) {
      let e = this.getOccupiedSlot(n.keyIndex);
      if (((-1 === e || i.has(e)) && (e = this.findFreeSlot(i)), -1 === e))
        return void console.error(`无法为按键 ${n.keyIndex} 分配 MT 槽位`);
      (A.set(n.keyIndex, e), i.add(e));
    }
    for (const n of e) {
      const e = 6 * A.get(n.keyIndex);
      for (let t = 0; t < 6; t++) {
        let A = t < n.rawData.length ? n.rawData[t] : 0;
        ((0 !== t && 3 !== t) || 0 !== A || (A = 16),
          (this.rsSocdMtBuff[e + t] = A));
      }
    }
    const a = this.deviceInfo.profile * t;
    try {
      for (let e = 0; e < t; e += 56) {
        const A = a + e,
          i = Math.min(56, t - e),
          s = this.rsSocdMtBuff.subarray(e, e + i);
        await this.sendCmdWithWait(165, A, s);
      }
      for (const t of e) {
        const e = A.get(t.keyIndex);
        let i = 0;
        if (146 === t.type) {
          const e = (t.uiData && t.uiData.delay) || 0;
          i = Math.floor(e / 10);
        } else
          (147 !== t.type && 148 !== t.type && 149 !== t.type) ||
            (i = t.setKeyParam || 0);
        const a = [t.type, e, i];
        (await this.setKey(
          { key: t.keyIndex, layout: this.deviceInfo.level, value: a },
          !0,
        ),
          this.refreshAdvancedMtKeys());
      }
    } catch (s) {
      console.error("设置失败:", s);
    }
  }
  updateAdvancedKeyList(e) {
    this.deviceInfo.advancedKey || (this.deviceInfo.advancedKey = []);
    const t = this.deviceInfo.advancedKey.findIndex((t) => t.index === e.index);
    t > -1
      ? this.deviceInfo.advancedKey.splice(t, 1, e)
      : this.deviceInfo.advancedKey.push(e);
  }
  getOccupiedSlot(e) {
    const t = ["fn1", "fn2", "fn3", "fn4"][this.deviceInfo.level || 0],
      A = this.deviceInfo[t];
    if (!A) return -1;
    const i = A.find((t) => t.index === e);
    if (!i || !i.advancedValue) return -1;
    let a = 0,
      s = -1;
    i.advancedValue.keyValue && Array.isArray(i.advancedValue.keyValue)
      ? ((a = i.advancedValue.keyValue[0]), (s = i.advancedValue.keyValue[1]))
      : Array.isArray(i.advancedValue) &&
        ((a = i.advancedValue[0]), (s = i.advancedValue[1]));
    return [146, 147, 148, 149].includes(a) ? s : -1;
  }
  findFreeSlot(e) {
    const t = new Set(e);
    ["fn1", "fn2", "fn3", "fn4"].forEach((e) => {
      const A = this.deviceInfo[e];
      A &&
        Array.isArray(A) &&
        A.forEach((e) => {
          let A = 0,
            i = -1;
          (e.advancedValue
            ? e.advancedValue.keyValue
              ? ((A = e.advancedValue.keyValue[0]),
                (i = e.advancedValue.keyValue[1]))
              : Array.isArray(e.advancedValue) &&
                ((A = e.advancedValue[0]), (i = e.advancedValue[1]))
            : e.value && ((A = e.value[0]), (i = e.value[1])),
            [146, 147, 148, 149].includes(A) && i >= 0 && i < 42 && t.add(i));
        });
    });
    for (let A = 0; A < 42; A++) if (!t.has(A)) return A;
    return -1;
  }
  async setMt(e) {
    const { keyIndex: t, dks1: A, dks2: i, delay: a } = e,
      s = this.deviceInfo.level,
      n = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === t && e.level === s,
      );
    if (n && "MT" !== n.keyType) {
      const e = hn.getValueByIndexFast(t) || void 0;
      (await this.deleteHighLevelKey(t, e), await this.delay(100));
    }
    const o = [
        ...(Array.isArray(i) && 3 === i.length ? i : [0, 0, 0]),
        ...(Array.isArray(A) && 3 === A.length ? A : [0, 0, 0]),
      ],
      r = { index: t, keyType: "MT", delay: a, value: t, key1: A, key2: i };
    (await this.setAdvancedKeyCommon([
      { keyIndex: t, type: 146, rawData: o, setKeyParam: a, uiData: r },
    ]),
      this.syncDeviceInfo());
  }
  async getTGLKeyInfo() {
    const e = 128;
    (this.tglBuff && this.tglBuff.length === e) ||
      (this.tglBuff = new Uint8Array(e));
    const t = this.deviceInfo.profile * e;
    try {
      for (let A = 0; A < e; A += 56) {
        const i = t + A,
          a = e - A,
          s = new Uint8Array(a > 56 ? 56 : a),
          n = await this.sendCmdWithWait(166, i, s);
        if (n && 170 === n[0] && 166 === n[1]) {
          const e = n[4];
          if (n.length >= 8 + e) {
            const t = n.subarray(8, 8 + e);
            this.tglBuff.set(t, A);
          }
        } else console.warn(`TGL 读取异常 (Offset ${A}):`, n);
      }
    } catch (A) {
      return void console.error("TGL 读取失败", A);
    }
  }
  refreshAdvancedTglKeys() {
    const e = this.parseTglBufferToArray(),
      t = this.deviceInfo.advancedKey
        .filter((e) => "TGL" !== e.keyType)
        .map((e) => M(e));
    this.deviceInfo.advancedKey = [...t, ...e];
  }
  parseTglBufferToArray() {
    if (!this.tglBuff || !this.deviceInfo.fn1) return [];
    const e = this.tglBuff,
      t = [];
    return (
      ["fn1", "fn2", "fn3", "fn4"].forEach((A, i) => {
        const a = this.deviceInfo[A];
        a &&
          Array.isArray(a) &&
          a.forEach((a) => {
            if (!a.advancedValue || a.advancedValue.length < 2) return;
            const s = a.advancedValue[0],
              n = a.advancedValue[1];
            if (145 === s) {
              const s = 3 * n;
              if (s + 3 <= e.length) {
                const o = e[s],
                  r = e[s + 1],
                  l = e[s + 2],
                  c = {
                    keyIndex: a.index,
                    name: a.name,
                    level: i,
                    layerName: A,
                    keyType: "TGL",
                    value: l,
                    keyValue: [a.key[0], a.key[1], a.key[2]],
                    dks: [o, r, l],
                    slotIndex: n,
                  };
                t.push(c);
              }
            }
          });
      }),
      t
    );
  }
  async setTGL(e) {
    const { keyIndex: t, dks: A, delay: i } = e,
      a = this.deviceInfo.level,
      s = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === t && e.level === a,
      );
    if (s && "TGL" !== s.keyType) {
      const e = hn.getValueByIndexFast(t) || void 0;
      (await this.deleteHighLevelKey(t, e), await this.delay(100));
    }
    let n = this.getOccupiedTglSlot(t);
    if ((-1 === n && (n = this.findFreeTglSlot()), -1 === n))
      return void console.error("TGL 槽位已满 (Max 42)，无法设置");
    const o = 3 * n;
    let r = A[0],
      l = A[1],
      c = A[2];
    ((this.tglBuff[o] = r),
      (this.tglBuff[o + 1] = l),
      (this.tglBuff[o + 2] = c));
    const d = 128 * this.deviceInfo.profile + o,
      g = new Uint8Array(8);
    for (let b = 0; b < 8; b++)
      o + b < this.tglBuff.length && (g[b] = this.tglBuff[o + b]);
    try {
      await this.sendCmdWithWait(167, d, g);
    } catch (h) {
      return void console.error("TGL 数据写入失败", h);
    }
    const u = [145, n, 0];
    (await this.setKey({ key: t, layout: this.deviceInfo.level, value: u }, !0),
      this.refreshAdvancedTglKeys(),
      this.syncDeviceInfo());
  }
  getOccupiedTglSlot(e) {
    const t = ["fn1", "fn2", "fn3", "fn4"][this.deviceInfo.level || 0],
      A = this.deviceInfo[t];
    if (!A) return -1;
    const i = A.find((t) => t.index === e);
    if (!i) return -1;
    if (
      i.advancedValue &&
      Array.isArray(i.advancedValue) &&
      i.advancedValue.length >= 2
    ) {
      const e = i.advancedValue[0],
        t = i.advancedValue[1];
      if (145 === e) return t;
    }
    return -1;
  }
  findFreeTglSlot() {
    const e = Math.floor(128 / 3),
      t = new Set();
    ["fn1", "fn2", "fn3", "fn4"].forEach((e) => {
      const A = this.deviceInfo[e];
      A &&
        Array.isArray(A) &&
        A.forEach((e) => {
          e.advancedValue &&
            Array.isArray(e.advancedValue) &&
            e.advancedValue.length >= 2 &&
            145 === e.advancedValue[0] &&
            t.add(e.advancedValue[1]);
        });
    });
    for (let A = 0; A < e; A++) if (!t.has(A)) return A;
    return -1;
  }
  async calibrationStart() {
    ((this.deviceInfo.calibrations = []),
      this.deviceInfo.fn1 &&
        this.deviceInfo.fn1.forEach((e) => {
          62 !== e.index &&
            68 !== e.index &&
            this.deviceInfo.calibrations.push({
              keyIndex: e.index,
              keyValue: e.key,
              value: 0,
              finalValue: 0,
              type: 0,
              raw: 0,
              max: 0,
            });
        }),
      this.funcBuf || (await this.GetFunc()),
      this.funcBuf && ((this.funcBuf[7] |= 8), await this.saveFuncToDevice()));
    const e = async () => {
      try {
        await this.sendFormattedReport(168, 0, new Uint8Array(0));
      } catch (e) {
        console.error("心跳发送失败", e);
      }
    };
    return (
      await e(),
      this.calibrationTimer && clearInterval(this.calibrationTimer),
      (this.calibrationTimer = setInterval(e, 2e3)),
      !0
    );
  }
  async calibrationEnd() {
    return (
      this.calibrationTimer &&
        (clearInterval(this.calibrationTimer), (this.calibrationTimer = null)),
      await this.sendCmdWithWait(169),
      (this.deviceInfo.calibrations = []),
      this.funcBuf && ((this.funcBuf[7] &= -9), await this.saveFuncToDevice()),
      !0
    );
  }
  parseCalibrationData(e) {
    if (160 !== e[0]) return;
    const t = e[1],
      A = e[2],
      i = e[3],
      a = this.deviceInfo.calibrations.find(
        (e) =>
          e.keyValue &&
          e.keyValue[0] === t &&
          e.keyValue[1] === A &&
          e.keyValue[2] === i,
      );
    if (!a)
      return void console.warn(
        `未找到匹配的校准按键: ${t.toString(16)} ${A.toString(16)} ${i.toString(16)}`,
      );
    const s = e[10];
    let n = 0;
    0 === s ? (n = 0) : 255 === s && (n = 1);
    let o = (e[6] << 8) | e[7];
    (o >= 351 && (o = 350), e[11], e[12], e[13]);
    let r = (e[14] << 8) | e[15];
    (r >= 351 && (r = 350),
      e[16],
      e[17],
      (a.type = n),
      (a.value = o),
      1 == n && (a.value = r),
      (a.raw = o),
      (a.max = r));
  }
  async getRm6X21Calibration() {
    const e = this.deviceInfo.calibrations || [],
      t = e.map((e) => e.raw || 0),
      A = Math.max(...t),
      i = Number((A / 100).toFixed(2));
    return {
      calibrations: JSON.parse(JSON.stringify(e)),
      calibrationsTravels: i,
    };
  }
  async factoryDataReset(e = 255) {
    const t = new Uint8Array([e]);
    try {
      const e = await this.sendCmdWithWait(238, 0, t);
      if (e && 170 === e[0] && 238 === e[1]) return !0;
    } catch (A) {
      console.error("恢复出厂设置失败:", A);
    }
    return !1;
  }
  async setDeviceProfile(e) {
    if (e < 0 || e > 3) return (console.error("无效的板载索引 (0-3)"), !1);
    this.isPollingPaused = !0;
    const t = new Uint8Array([e]);
    try {
      const e = await this.sendCmdWithWait(14, 0, t);
      if (e && 170 === e[0] && 14 === e[1])
        return (await this.getDeviceAllData(), (this.isPollingPaused = !1), !0);
    } catch (A) {
      console.error("切换板载失败:", A);
    } finally {
      this.isPollingPaused = !1;
    }
    return !1;
  }
  parseJoystickData() {
    if (!this.joystickBuff) return;
    const e = this.joystickBuff[2],
      t = this.joystickBuff[4],
      A = this.joystickBuff[8];
    this.deviceInfo.joystick = {
      enableHandle: 0 != e,
      deviceMode: 0 != e ? e : 1,
      enableKeyboard: !!(1 & t),
      enableCover: !!(2 & t),
      enableAngleAdj: !!(4 & t),
      enableSquareGate: !!(8 & t),
      enableExtremePriority: !!(16 & t),
      angleValue: A,
    };
  }
  async getJoystick() {
    const e = new Uint8Array(64);
    try {
      for (let t = 0; t < 64; t += 56) {
        const A = 64 - t,
          i = new Uint8Array(A > 56 ? 56 : A),
          a = await this.sendCmdWithWait(16, t, i);
        if (a && 170 === a[0] && 16 === a[1]) {
          const A = a[4],
            i = a.subarray(8, 8 + A);
          e.set(i, t);
        } else console.error(`获取手柄参数失败: Offset ${t}`);
      }
      return ((this.joystickBuff = e), this.parseJoystickData(), !0);
    } catch (t) {
      return (console.error("获取手柄参数异常:", t), !1);
    }
  }
  async setJoystick(e = {}) {
    (this.joystickBuff ||
      ((this.joystickBuff = new Uint8Array(64)),
      (this.joystickBuff[0] = 170),
      (this.joystickBuff[1] = 187)),
      void 0 !== e.deviceMode && (this.joystickBuff[2] = e.deviceMode));
    let t = this.joystickBuff[4];
    (void 0 !== e.enableKeyboard && (t = (-2 & t) | (e.enableKeyboard ? 1 : 0)),
      void 0 !== e.enableCover && (t = (-3 & t) | (e.enableCover ? 2 : 0)),
      void 0 !== e.enableAngleAdj &&
        (t = (-5 & t) | (e.enableAngleAdj ? 4 : 0)),
      void 0 !== e.enableSquareGate &&
        (t = (-9 & t) | (e.enableSquareGate ? 8 : 0)),
      void 0 !== e.enableExtremePriority &&
        (t = (-17 & t) | (e.enableExtremePriority ? 16 : 0)),
      (this.joystickBuff[4] = t),
      void 0 !== e.angleValue && (this.joystickBuff[8] = e.angleValue));
    try {
      for (let e = 0; e < 64; e += 56) {
        const t = 64 - e,
          A = t > 56 ? 56 : t,
          i = this.joystickBuff.subarray(e, e + A);
        await this.sendCmdWithWait(17, e, i);
      }
      return (this.parseJoystickData(), !0);
    } catch (A) {
      return (console.error("设置手柄参数异常:", A), !1);
    }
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
    } catch (t) {
      return String(e);
    }
  }
  hasConfigTargetProfile(e) {
    return (
      this.hasOwn(e, "profile") ||
      this.hasOwn(e, "profileIndex") ||
      this.hasOwn(e, "targetProfile")
    );
  }
  getConfigTargetProfile(e) {
    const t = this.clampNumber(
      Math.trunc(Number(this.deviceInfo.profile || 0)),
      0,
      3,
    );
    if (!this.hasConfigTargetProfile(e)) return t;
    const A = Number(
      this.hasOwn(e, "profile")
        ? e.profile
        : this.hasOwn(e, "profileIndex")
          ? e.profileIndex
          : e.targetProfile,
    );
    if (!Number.isFinite(A)) return t;
    const i = Math.max(1, Number(this.deviceInfo.maxProfiles || 4));
    return this.clampNumber(Math.trunc(A), 0, i - 1);
  }
  snapshotProfileRuntimeState() {
    return {
      deviceInfo: ee.cloneDeep(this.deviceInfo),
      funcBuf: new Uint8Array(this.funcBuf),
      triggerTravelBuff: new Uint8Array(this.triggerTravelBuff),
      customLightBuff: new Uint8Array(this.customLightBuff),
      dksBuff: new Uint8Array(this.dksBuff),
      rsSocdMtBuff: new Uint8Array(this.rsSocdMtBuff),
      tglBuff: new Uint8Array(this.tglBuff),
      joystickBuff: this.joystickBuff
        ? new Uint8Array(this.joystickBuff)
        : null,
    };
  }
  restoreProfileRuntimeState(e) {
    ((this.deviceInfo = e.deviceInfo),
      (this.funcBuf = e.funcBuf),
      (this.triggerTravelBuff = e.triggerTravelBuff),
      (this.customLightBuff = e.customLightBuff),
      (this.dksBuff = e.dksBuff),
      (this.rsSocdMtBuff = e.rsSocdMtBuff),
      (this.tglBuff = e.tglBuff),
      (this.joystickBuff = e.joystickBuff));
  }
  async prepareDeviceAllDataTargetProfile(e) {
    (e.hasFunctionConfig && (await this.GetFunc()),
      e.hasPerformanceModesConfig && (await this.getKeyTriggerTravel()),
      e.hasAdvancedKeyConfig &&
        !e.hasKeyMatrixConfig &&
        (await this.GetUseKeyMatrix()));
  }
  async ensureFuncBuffer() {
    return (
      (!this.funcBuf || this.funcBuf.length < 64) && (await this.GetFunc()),
      !!this.funcBuf && this.funcBuf.length >= 64
    );
  }
  clampNumber(e, t, A) {
    const i = Number(e);
    return Number.isFinite(i) ? Math.max(t, Math.min(A, i)) : t;
  }
  clampByte(e) {
    return this.clampNumber(Math.round(Number(e)), 0, 255);
  }
  pickNumber(e, t) {
    const A = Number(e);
    return Number.isFinite(A) ? A : t;
  }
  normalizeKeyIndex(e) {
    const t = Number(e);
    if (!Number.isFinite(t)) return -1;
    const A = Math.trunc(t);
    return A < 0 || A >= 128 ? -1 : A;
  }
  normalizeKeyValue(e) {
    return !Array.isArray(e) || e.length < 3
      ? null
      : [this.clampByte(e[0]), this.clampByte(e[1]), this.clampByte(e[2])];
  }
  ensureKeyLayer(e) {
    const t = this.deviceInfo[e];
    if (Array.isArray(t) && t.length > 0) return t;
    const A = Hs.map((e) => ({
      index: e.index,
      name: e.name,
      key: [...(null === e.value ? [0, 0, 0] : e.value)],
      value: [0, 0, 0],
      advancedValue: [0, 0, 0],
    }));
    return ((this.deviceInfo[e] = A), A);
  }
  getKeyMatrixBaseValue(e, t) {
    const A = this.normalizeKeyValue(e?.key) ||
      this.normalizeKeyValue(t?.key) || [0, 0, 0];
    return this.hasAdvancedValue(e)
      ? [...A]
      : this.normalizeKeyValue(e?.value) ||
          this.normalizeKeyValue(t?.value) || [...A];
  }
  hasAdvancedValue(e) {
    const t = this.normalizeKeyValue(e?.advancedValue);
    return !!t && t.some((e) => 0 !== e);
  }
  getHardwareKeyValue(e) {
    const t = [...e],
      A = this.deviceInfo.profile || 0;
    if (240 !== t[0] || 255 !== t[1] || A <= 0) return t;
    const i = t[2] ?? 0;
    let a = i;
    return (
      1 === A
        ? 1 === i
          ? (a = 5)
          : 2 === i
            ? (a = 6)
            : 3 === i && (a = 7)
        : 2 === A
          ? 1 === i
            ? (a = 9)
            : 2 === i
              ? (a = 10)
              : 3 === i && (a = 11)
          : 3 === A &&
            (1 === i ? (a = 13) : 2 === i ? (a = 14) : 3 === i && (a = 15)),
      (t[2] = a),
      t
    );
  }
  getAdvancedKeyLevel(e) {
    const t = Number(e?.level ?? e?.layer);
    if (Number.isFinite(t)) return this.clampNumber(Math.trunc(t), 0, 3);
    if ("string" == typeof e?.layerName) {
      const t = bn.indexOf(e.layerName);
      if (t >= 0) return t;
    }
    return this.clampNumber(this.deviceInfo.level || 0, 0, 3);
  }
  getAdvancedKeyIndex(e) {
    return this.normalizeKeyIndex(e?.keyIndex ?? e?.index);
  }
  getAdvancedPairKey(e, t, A, i) {
    const a = [this.keyValueToPairPart(A), this.keyValueToPairPart(i)].sort();
    return `${e}:${t}:${a[0] ?? ""}:${a[1] ?? ""}`;
  }
  keyValueToPairPart(e) {
    return e.map((e) => e.toString(16).padStart(2, "0")).join("-");
  }
  async resetAdvancedKeyBindings(e) {
    const t = new Set();
    for (const A of e) {
      const e = this.getAdvancedKeyIndex(A),
        i = this.getAdvancedKeyLevel(A);
      if (e < 0) continue;
      const a = `${i}:${e}`;
      if (t.has(a)) continue;
      t.add(a);
      const s = bn[i];
      if (!s) continue;
      const n = this.deviceInfo[s],
        o = Array.isArray(n) ? n.find((t) => t.index === e) : null,
        r = this.normalizeKeyValue(o?.key || A.keyValue) || [0, 0, 0];
      await this.setKey({ key: e, layout: i, value: r }, !0);
    }
  }
  async clearAdvancedKeyStorage() {
    const e = this.deviceInfo.profile || 0;
    ((this.rsSocdMtBuff = new Uint8Array(256)),
      (this.tglBuff = new Uint8Array(128)),
      (this.dksBuff = new Uint8Array(768)),
      await this.writeBufferByChunks(
        zs.SetMtKeyInfo,
        256 * e,
        this.rsSocdMtBuff,
      ),
      await this.writeBufferByChunks(zs.SetTglKeyInfo, 128 * e, this.tglBuff),
      await this.writeBufferByChunks(zs.SetDksInfo, 768 * e, this.dksBuff));
  }
  clearLocalAdvancedKeyState() {
    (bn.forEach((e) => {
      const t = this.deviceInfo[e];
      Array.isArray(t) &&
        t.forEach((e) => {
          e.advancedValue = [0, 0, 0];
        });
    }),
      (this.deviceInfo.advancedKey = []));
  }
  async writeBufferByChunks(e, t, A, i = 56) {
    for (let a = 0; a < A.length; a += i) {
      const s = Math.min(i, A.length - a),
        n = A.subarray(a, a + s);
      await this.sendCmdWithWait(e, t + a, n);
    }
  }
  async setEnableHandel(e) {
    const t = e ? 1 : 0;
    return await this.setJoystick({ deviceMode: t });
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async waitUntilReady(e = 12e3, t = 500) {
    const A = this.device,
      i = Date.now();
    for (; Date.now() - i < e;) {
      try {
        A.opened || (await A.open());
        const e = await this.sendCmdWithWait(zs.GetInfo, 0, new Uint8Array(32));
        if (e && 170 === e[0] && e[1] === zs.GetInfo) return !0;
      } catch (a) {}
      await this.delay(t);
    }
    return !1;
  }
  async sendCmdWithWait(e, t = 0, A = new Uint8Array(0)) {
    let i;
    for (let s = 1; s <= 3; s++)
      try {
        return await new Promise((i, a) => {
          const n = setTimeout(() => {
            ((this.responseResolver = null),
              (this.currentCmd = null),
              a(new Error(`设备响应超时 (1000ms) - 第 ${s} 次尝试`)));
          }, 1e3);
          ((this.responseResolver = (e) => {
            (clearTimeout(n), i(e));
          }),
            (this.currentCmd = e),
            this.sendFormattedReport(e, t, A).catch(a));
        });
      } catch (a) {
        ((i = a), s < 3 && (await new Promise((e) => setTimeout(e, 30))));
      }
    throw i || new Error("达到最大重试次数，仍无有效响应");
  }
  async sendFormattedReport(e, t = 0, A = new Uint8Array(0)) {
    if (A.length > 56)
      throw new Error(`数据负载过长: ${A.length} 字节（最大允许 56）`);
    const i = this.reportBuffer;
    (i.fill(0),
      (i[0] = 85),
      (i[1] = e),
      (i[2] = 0),
      (i[4] = A.length),
      (i[5] = 255 & t),
      (i[6] = (t >> 8) & 255),
      (i[7] = 0),
      A.length > 0 && i.set(A, 8));
    let a = 0;
    for (let n = 4; n < 64; n++) a = (a + i[n]) & 255;
    ((i[3] = a), this.device.opened || (await this.device.open()));
    try {
      await this.device.sendReport(this.reportId, i);
    } catch (s) {
      throw (console.error("HID 发送失败:", s), s);
    }
  }
}