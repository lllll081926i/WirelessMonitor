class da {
  deviceInfo;
  device;
  reportId = 8;
  flashData = new Uint8Array(8192).fill(0);
  receivedData = new Uint8Array(0);
  visit = !1;
  getBatteryFlag = !1;
  driverOnlineFlag = !1;
  sendingFlag = !1;
  isDestroyed = !1;
  suspendDeviceInfoSync = !1;
  deviceConfigWriteChain = Promise.resolve();
  pairTimerID = null;
  pairResult = { pairStatus: 0, pairLeftTime: 20 };
  getFlashTimerID = 0;
  onlineTimerID = 0;
  sendHIDBufferTimerID = 0;
  sendHIDBufferTimerTimeOut = !1;
  batteryTimerID = 0;
  flashEndAddress = 0;
  getPairResultTimeCount = 0;
  seriesMid = {
    y2: [2, 3, 4, 5],
    f2: [1, 6, 7, 8, 9, 10, 11, 12],
    y2master: [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 55, 56, 75, 76],
    f2master: [28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 46],
    d3: [40, 41, 42, 43, 44, 45, 47, 48],
    f1se: [13, 14, 15, 16],
    f1v2: [49, 50, 51, 52, 53, 54, 67],
    y2gt: [62, 63],
    d3gt: [57, 58, 59, 60, 61],
    f2gt: [64, 65, 66],
  };
  constructor(e) {
    var t;
    ((this.device = e),
      (this.deviceInfo = {
        groupsImage: "",
        deviceOpen: !1,
        connectState: aa.Disconnected,
        online: !1,
        addr: [],
        info: {
          cid: 1,
          mid: 1,
          type: 1,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
        manualPath: "",
        pairCID: 0,
        pairStatus: 1,
        type: "mouse",
        isWired: !1,
        maxReportRate: 1e3,
        supportPair: !0,
        batteryInfo:
          ((t = 20),
          {
            level: t,
            charging: !1,
            voltage: 3728,
            valueOf() {
              return this.level;
            },
            toString() {
              return String(this.level);
            },
          }),
        battery: 0,
        batteryOptimizeInit: !1,
        batteryOptimize: !1,
        version: { dongle: "", device: "--" },
        dongleRGBBar: {
          mode: 2,
          color: "#000",
          speed: 3,
          brightness: 3,
          time: 1,
          state: !1,
        },
        supportChangeProfile: !1,
        profile: 0,
        profileList: [
          { value: 0, name: "profileName.default1" },
          { value: 1, name: "profileName.default2" },
          { value: 2, name: "profileName.default3" },
          { value: 3, name: "profileName.default4" },
        ],
        isRestoring: !1,
        serveProvider: "jm",
        mouseCfg: {
          dpiMin: 50,
          dpiMax: 26e3,
          dpiStep: 50,
          reportRate: 1,
          maxDpiStage: 4,
          enableMaxDpi: 8,
          dpiIsXy: !0,
          currentDpi: 2,
          xSpindown: 0,
          ySpindown: 0,
          debounceTime: 8,
          wheelDebounceTime: 0,
          supportLongDistance: !0,
          longDistance: !1,
          defaultLongDistance: !1,
          angleTune: 0,
          angleTuneState: 0,
          sensor: {
            cfg: {
              range: [
                { min: 50, max: 26e3, step: 50, DPIex: 0 },
                { min: 26100, max: 52e3, step: 100, DPIex: 17 },
              ],
            },
            type: "3395",
            lod: 1,
            motionSync: !1,
            angle: !1,
            ripple: !1,
            performanceState: 0,
            performance: 6,
            sensorMode: 0,
            frPowerModel: 0,
            fps20k: 0,
          },
          dpis: [
            { value: 400, color: "#ff0000", x: 0, y: 0 },
            { x: 0, y: 0, value: 800, color: "#0000FF" },
            { x: 0, y: 0, value: 1600, color: "#00ff00" },
            { x: 0, y: 0, value: 3200, color: "#ffff00" },
            { x: 0, y: 0, value: 6400, color: "#00ffff" },
            { x: 0, y: 0, value: 8e3, color: "#ff00ff" },
            { x: 0, y: 0, value: 200, color: "#795548" },
            { x: 0, y: 0, value: 200, color: "#8bc34a" },
          ],
          dpiEffect: { mode: 1, state: !0, brightness: 3, speed: 3 },
          lightEffect: {
            mode: 2,
            brightness: 3,
            speed: 3,
            color: "#ff0000",
            state: !0,
            movingOffState: !1,
          },
          sleepTime: 3,
          keysCount: 6,
          keys: [
            { value: ["1", "0x01"] },
            { value: ["1", "0x02"] },
            { value: ["1", "0x04"] },
            { value: ["1", "0x10"] },
            { value: ["1", "0x08"] },
            { value: ["2", "0x01"] },
          ],
          shortCutKey: [],
          macros: [],
        },
        isSleep: !1,
        lodState: !0,
        moveSyncState: !0,
        straightLineState: !0,
        wavyLineState: !0,
        modeState: !0,
        angleValueState: !1,
        delayModeState: !1,
        dpilockState: !1,
        frPowerState: !1,
        sliderLodState: !1,
        fps20kState: !1,
        dpilightState: !1,
        wheelDebounceState: !0,
      }));
  }
  async setDeviceProfile(e) {
    let t = await this.getDeviceOnline();
    if (t) {
      let t = [];
      (t.push(e),
        await this.sendCommandWithValue(ea.SetCurrentConfig, t),
        0 == this.visit &&
          (await this.readMouseFlash(),
          (this.deviceInfo.connectState = aa.Connected)));
    }
    return t;
  }
  async setDeviceEepromArray(e, t) {
    let A = Uint8Array.of(
        7,
        0,
        e >> 8,
        255 & e,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        239,
      ),
      i = !1,
      a = t.length % 10;
    a = a > 0 ? Math.floor(t.length / 10) + 1 : Math.floor(t.length / 10);
    for (let s = 0; s < a; s++) {
      let a = e + 10 * s,
        n = 10 * (s + 1) > t.length ? t.length - 10 * s : 10;
      ((A[0] = 7), (A[1] = 0), (A[2] = a >> 8), (A[3] = 255 & a), (A[4] = n));
      for (let e = 0; e < 10; e++) A[5 + e] = e < n ? t[e + 10 * s] : 0;
      if (
        ((A[15] = this.getCrc(A) - this.reportId),
        (i = await this.sendHidBuffer(A)),
        0 == i)
      )
        break;
    }
    if (i) {
      for (let A = 0; A < t.length; A++) this.flashData[A + e] = t[A];
      await this.updateMouseInfo();
    }
    return i;
  }
  async writeMouseFlash(e) {
    let t = await this.getDeviceOnline();
    if (t) {
      ((this.getBatteryFlag = !1),
        (this.deviceInfo.connectState = aa.Connecting));
      let t = [];
      t.length = 256;
      for (let A = 0; A < 256; A++) t[A] = e[A];
      if (
        (await this.setDeviceEepromArray(0, t),
        "3955" == this.deviceInfo.mouseCfg.sensor.type)
      ) {
        let t = [];
        t.length = 48;
        for (let A = 0; A < 48; A++) t[A] = e[A + ta.Sensor3955DPI];
        await this.setDeviceEepromArray(ta.Sensor3955DPI, t);
      }
      (this.updateMouseInfo(),
        (this.deviceInfo.mouseCfg.shortCutKey = []),
        (this.deviceInfo.mouseCfg.macros = []));
      for (let A = 0; A < this.deviceInfo.mouseCfg.keysCount; A++) {
        let i = 4 * A + 96,
          a = (e[i + 1] << 8) + e[i + 2],
          s = [e[i].toString(16), "0x" + a.toString(16).padStart(4, "0")];
        this.deviceInfo.mouseCfg.keys[A] = s;
        let n = !0,
          o = 0;
        for (let d = 0; d < 2; d++) {
          ((n = !0),
            0 == d
              ? ((t.length = 32), (o = ta.ShortcutKey))
              : ((t.length = 384), (o = ta.Macro)),
            (o += A * t.length));
          for (let A = 0; A < t.length; A++)
            ((t[A] = e[o + A]), this.flashData[o + A] != t[A] && (n = !1));
          0 == n && (await this.setDeviceEepromArray(o, t));
        }
        let r = { isMedia: !1, contexts: [] };
        const l = parseInt(s[0], 16);
        (l == Aa.ShortcutKey && (r = this.updateMouseShortcutKey(A)),
          this.deviceInfo.mouseCfg.shortCutKey.push(r));
        let c = { name: "", contexts: [], cycleTimes: e[i + 2] };
        if (l == Aa.Macro) {
          let e = this.updateMouseMacro(A);
          ((c.name = e?.name || ""), (c.contexts = e?.contexts || []));
        }
        this.deviceInfo.mouseCfg.macros.push(c);
      }
      ((this.deviceInfo.connectState = aa.Connected),
        (this.getBatteryFlag = !0));
    }
    return t;
  }
  async setDeviceEepromValue(e, t) {
    let A = Uint8Array.of(
      7,
      0,
      e >> 8,
      255 & e,
      2,
      8,
      77,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    ((A[5] = t), (A[6] = 85 - t));
    let i = this.getCrc(A);
    ((A[15] = i - this.reportId),
      (await this.sendHidBuffer(A)) &&
        ((this.flashData[e] = t),
        (this.flashData[e + 1] = A[6]),
        await this.updateMouseInfo()));
  }
  async setDeviceEnterPairMode() {
    let e = Uint8Array.of(
        ea.DongleEnterPair,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        239,
      ),
      t = 0;
    ((e[4] = 2),
      (e[5] = 0),
      (e[6] = 0),
      (e[7] = 118),
      (t = this.getCrc(e)),
      (e[15] = t - this.reportId),
      await this.sendHidBuffer(e));
  }
  async deviceRestore() {
    let e = await this.getDeviceOnline();
    if (!this.visit && e) {
      ((this.deviceInfo.isRestoring = !0), (this.getBatteryFlag = !1));
      let e = 0,
        t = Uint8Array.of(
          ea.ClearSetting,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          0,
          239,
        ),
        A = this.getCrc(t);
      ((t[15] = A - this.reportId),
        await this.device.sendReport(this.reportId, t));
      do {
        (await this.sleep(300), e++);
      } while (this.deviceInfo.isRestoring && e < 4);
      (this.deviceInfo.isRestoring ||
        (await this.readMouseFlash(),
        await this.getDeviceProfile(),
        void 0 !== this.deviceInfo.mouseCfg.defaultLongDistance &&
          0 == this.deviceInfo.isWired &&
          this.deviceInfo.mouseCfg.supportLongDistance &&
          (await this.setDeviceLongDistance(
            this.deviceInfo.mouseCfg.defaultLongDistance ? 1 : 0,
          ),
          (this.deviceInfo.mouseCfg.longDistance =
            this.deviceInfo.mouseCfg.defaultLongDistance)),
        (this.deviceInfo.connectState = aa.Connected)),
        (this.getBatteryFlag = !0));
    }
  }
  async getDeviceInfo() {
    let e = [];
    ((e[0] = Math.floor(256 * Math.random()) + 0),
      (e[1] = Math.floor(256 * Math.random()) + 0),
      (e[2] = Math.floor(256 * Math.random()) + 0),
      (e[3] = Math.floor(256 * Math.random()) + 0),
      (e[4] = 0),
      (e[5] = 0),
      (e[6] = 0),
      (e[7] = 0));
    let t = {};
    return (
      (await this.sendCommandWithValue(ea.EncryptionData, e)) &&
        (t = {
          cid: this.deviceInfo.info.cid,
          mid: this.deviceInfo.info.mid,
          type: this.deviceInfo.info.type,
        }),
      t
    );
  }
  async getDeviceSummary() {
    const e = await this.getDeviceInfo();
    return (
      await this.sendCommand(ea.DeviceOnLine),
      1 === this.receivedData[5] && (await this.sendCommand(ea.BatteryLevel)),
      {
        cid: e.cid ?? 0,
        mid: e.mid ?? 0,
        isWired: this.deviceInfo.isWired,
        battery: this.deviceInfo.battery,
      }
    );
  }
  async getDeviceAllData() {
    return (
      await this.getDeviceInfo(),
      await this.deviceConnect(),
      this.deviceInfo
    );
  }
  async setDeviceAllData(e) {
    const t = this.deviceConfigWriteChain.then(
      () => this.setDeviceAllDataInternal(e),
      () => this.setDeviceAllDataInternal(e),
    );
    return (
      (this.deviceConfigWriteChain = t.then(
        () => {},
        () => {},
      )),
      t
    );
  }
  async setDeviceAllDataInternal(e) {
    const t = e ?? {};
    if (!this.isConfigObject(t)) return !1;
    if (this.hasOwn(t, "mouseCfg") && !this.isConfigObject(t.mouseCfg))
      return !1;
    const A = t.mouseCfg,
      i = this.hasJmWritableConfig(A),
      a = this.hasOwn(t, "macros");
    if (!i && !a) return !0;
    let s;
    try {
      s = this.prepareDeviceConfig(A, t.macros, a);
    } catch (r) {
      return (
        console.error(
          "Invalid JM device config:",
          this.getConfigErrorMessage(r),
        ),
        !1
      );
    }
    const n = [
      ...s.macroSegments,
      ...s.shortcutSegments,
      ...s.extendedSegments,
      ...s.baseSegments,
    ];
    if (0 === n.length) return !0;
    const o = this.pausePolling();
    this.suspendDeviceInfoSync = !0;
    try {
      return (
        !!(await this.getDeviceOnline()) &&
        !!(await this.writeConfigSegments(s.macroSegments)) &&
        !!(await this.writeConfigSegments(s.shortcutSegments)) &&
        !!(await this.writeConfigSegments(s.extendedSegments)) &&
        !!(await this.writeConfigSegments(s.baseSegments)) &&
        !!(await this.verifyConfigSegments(n)) &&
        (await this.updateMouseInfo(),
        s.refreshKeys && this.updateMouseFunctionKeysFromFlash(),
        !0)
      );
    } catch (r) {
      return (
        console.error(
          "Failed to apply JM device config:",
          this.getConfigErrorMessage(r),
        ),
        !1
      );
    } finally {
      (this.restorePolling(o),
        (this.suspendDeviceInfoSync = !1),
        this.syncDeviceInfo());
    }
  }
  prepareDeviceConfig(e, t, A) {
    if (this.flashData.length < 256)
      throw new Error(`EEPROM buffer is not ready: ${this.flashData.length}`);
    const i = new Uint8Array(this.flashData),
      a = [],
      s = [],
      n = this.prepareConfigMacros(t, A, this.hasOwn(e, "keys"));
    e && this.applyPerformanceConfig(i, a, s, e);
    const o = this.applyKeyConfig(i, a, e, n);
    return {
      macroSegments: o.macroSegments,
      shortcutSegments: o.shortcutSegments,
      extendedSegments: this.createWriteSegments(i, s),
      baseSegments: this.createWriteSegments(i, a),
      refreshKeys: o.refreshKeys,
    };
  }
  hasJmWritableConfig(e) {
    if (!e) return !1;
    return [
      "reportRate",
      "maxDpiStage",
      "currentDpi",
      "xSpindown",
      "ySpindown",
      "dpis",
      "dpiEffect",
      "lightEffect",
      "debounceTime",
      "wheelDebounceTime",
      "sleepTime",
      "angleTune",
      "angleTuneState",
      "sensor",
      "keys",
      "shortCutKey",
    ].some((t) => this.hasOwn(e, t));
  }
  prepareConfigMacros(e, t, A) {
    if (!t) return null;
    if (!Array.isArray(e) || e.length > 16)
      throw new Error("config.macros must be an array with at most 16 entries");
    if (e.length > 0 && !A)
      throw new Error("mouseCfg.keys is required when applying JM macros");
    const i = new Map();
    return (
      e.forEach((e, t) => {
        if (!this.isConfigObject(e) || !Array.isArray(e.content))
          throw new Error(`config.macros[${t}] is invalid`);
        const A = this.readInteger(e.id, `config.macros[${t}].id`, 1, 16),
          a = this.readInteger(e.mode, `config.macros[${t}].mode`, 0, 3),
          s = this.readInteger(e.num, `config.macros[${t}].num`, 1, 250);
        if (i.has(A)) throw new Error(`duplicate macro id: ${A}`);
        if (void 0 !== e.name && "string" != typeof e.name)
          throw new Error(`config.macros[${t}].name must be a string`);
        if (!this.buildMsMacro(0, { name: e.name, Events: e.content }))
          throw new Error(
            `config.macros[${t}] cannot be encoded for JM storage`,
          );
        i.set(A, { id: A, name: e.name, mode: a, num: s, content: e.content });
      }),
      i
    );
  }
  createWriteSegments(e, t) {
    if (0 === t.length) return [];
    const A = t
        .filter((e) => e.length > 0)
        .map((e) => ({ address: e.address, length: e.length }))
        .sort((e, t) => e.address - t.address),
      i = [];
    for (const a of A) {
      if (a.address < 0 || a.address + a.length > e.length)
        throw new Error(
          `EEPROM range is out of bounds: 0x${a.address.toString(16)} + ${a.length}`,
        );
      const t = i[i.length - 1];
      t && a.address <= t.address + t.length
        ? (t.length =
            Math.max(t.address + t.length, a.address + a.length) - t.address)
        : i.push(a);
    }
    return i.flatMap((t) => {
      const A = e.slice(t.address, t.address + t.length),
        i = this.flashData.subarray(t.address, t.address + t.length);
      return this.bytesEqual(A, i) ? [] : [{ address: t.address, data: A }];
    });
  }
  async writeConfigSegments(e) {
    for (const t of e)
      if (!(await this.setDeviceEepromArray(t.address, t.data))) return !1;
    return !0;
  }
  async verifyConfigSegments(e) {
    for (const t of e) {
      if (!(await this.readDeviceEepromRange(t.address, t.data.length)))
        return !1;
      const e = this.flashData.subarray(t.address, t.address + t.data.length);
      if (!this.bytesEqual(t.data, e)) return !1;
    }
    return !0;
  }
  async readDeviceEepromRange(e, t) {
    let A = 0;
    for (; A < t;) {
      const i = Math.min(10, t - A),
        a = e + A,
        s = new Uint8Array(16);
      if (
        ((s[0] = ea.ReadFlashData),
        (s[2] = (a >>> 8) & 255),
        (s[3] = 255 & a),
        (s[4] = i),
        (s[15] = (this.getCrc(s) - this.reportId) & 255),
        !(await this.sendHidBuffer(s)))
      )
        return !1;
      if (
        this.receivedData[0] !== ea.ReadFlashData ||
        0 !== this.receivedData[1] ||
        this.receivedData[2] !== s[2] ||
        this.receivedData[3] !== s[3] ||
        this.receivedData[4] !== i ||
        this.receivedData.length < 5 + i
      )
        return !1;
      (this.flashData.set(this.receivedData.subarray(5, 5 + i), a), (A += i));
    }
    return !0;
  }
  applyPerformanceConfig(e, t, A, i) {
    if (this.hasOwn(i, "reportRate")) {
      const A = this.readInteger(
        i.reportRate,
        "mouseCfg.reportRate",
        1,
        this.deviceInfo.maxReportRate,
      );
      if (!this.getReportRate().some((e) => Number(e.value) === A))
        throw new Error(`unsupported mouseCfg.reportRate: ${A}`);
      const a = A <= 1e3 ? 1e3 / A : (A / 2e3) * 16;
      if (!Number.isInteger(a) || a < 1 || a > 255)
        throw new Error(`mouseCfg.reportRate cannot be encoded: ${A}`);
      this.patchValueRecord(e, t, ta.ReportRate, a);
    }
    const a = this.hasOwn(i, "maxDpiStage"),
      s = this.hasOwn(i, "currentDpi");
    if (a || s) {
      const A = this.readInteger(
          this.deviceInfo.mouseCfg.enableMaxDpi,
          "deviceInfo.mouseCfg.enableMaxDpi",
          1,
          8,
        ),
        n = a
          ? this.readInteger(i.maxDpiStage, "mouseCfg.maxDpiStage", 1, A)
          : (e[ta.maxDpiStage] ?? 0),
        o = s
          ? this.readInteger(i.currentDpi, "mouseCfg.currentDpi", 0, n - 1)
          : (e[ta.CurrentDPI] ?? 0);
      if (n < 1 || n > A || o < 0 || o >= n)
        throw new Error(`invalid final DPI stage: current=${o}, max=${n}`);
      (a && this.patchValueRecord(e, t, ta.maxDpiStage, n),
        s && this.patchValueRecord(e, t, ta.CurrentDPI, o));
    }
    if (
      (this.hasOwn(i, "xSpindown") &&
        this.patchValueRecord(
          e,
          t,
          6,
          this.readInteger(i.xSpindown, "mouseCfg.xSpindown", 0, 255),
        ),
      this.hasOwn(i, "ySpindown") &&
        this.patchValueRecord(
          e,
          t,
          8,
          this.readInteger(i.ySpindown, "mouseCfg.ySpindown", 0, 255),
        ),
      this.hasOwn(i, "dpis"))
    ) {
      if (
        !Array.isArray(i.dpis) ||
        i.dpis.length > this.deviceInfo.mouseCfg.enableMaxDpi
      )
        throw new Error(
          `mouseCfg.dpis must be an array with at most ${this.deviceInfo.mouseCfg.enableMaxDpi} entries`,
        );
      for (let a = 0; a < i.dpis.length; a++) {
        if (!(a in i.dpis)) continue;
        const s = i.dpis[a];
        if (!this.isConfigObject(s))
          throw new Error(`mouseCfg.dpis[${a}] must be an object`);
        this.applyDpiConfig(e, t, A, a, s);
      }
    }
    if (this.hasOwn(i, "dpiEffect") && !1 !== this.deviceInfo.dpilightState) {
      const A = i.dpiEffect;
      if (!this.isConfigObject(A))
        throw new Error("mouseCfg.dpiEffect must be an object");
      if (
        (this.hasOwn(A, "mode") &&
          this.patchValueRecord(
            e,
            t,
            ta.DPIEffectMode,
            this.readInteger(A.mode, "mouseCfg.dpiEffect.mode", 0, 255),
          ),
        this.hasOwn(A, "brightness"))
      ) {
        const i = this.readInteger(
          A.brightness,
          "mouseCfg.dpiEffect.brightness",
          1,
          10,
        );
        this.patchValueRecord(
          e,
          t,
          ta.DPIEffectBrightness,
          this.indexToDPILightBrightness(i),
        );
      }
      (this.hasOwn(A, "speed") &&
        this.patchValueRecord(
          e,
          t,
          ta.DPIEffectSpeed,
          this.readInteger(A.speed, "mouseCfg.dpiEffect.speed", 0, 255),
        ),
        this.hasOwn(A, "state") &&
          this.patchValueRecord(
            e,
            t,
            ta.DPIEffectState,
            this.readBoolean(A.state, "mouseCfg.dpiEffect.state") ? 1 : 0,
          ));
    }
    if (this.hasOwn(i, "lightEffect")) {
      const A = i.lightEffect;
      if (!this.isConfigObject(A))
        throw new Error("mouseCfg.lightEffect must be an object");
      if (
        ["mode", "color", "speed", "brightness"].some((e) => this.hasOwn(A, e))
      ) {
        const i = e.slice(ta.Light, ta.Light + 7);
        if (
          (this.hasOwn(A, "mode") &&
            (i[0] = this.readInteger(
              A.mode,
              "mouseCfg.lightEffect.mode",
              0,
              6,
            )),
          this.hasOwn(A, "color"))
        ) {
          const e = this.readColor(A.color, "mouseCfg.lightEffect.color", !0);
          i.set(e, 1);
        }
        (this.hasOwn(A, "speed") &&
          (i[4] = this.readInteger(
            A.speed,
            "mouseCfg.lightEffect.speed",
            0,
            9,
          )),
          this.hasOwn(A, "brightness") &&
            (i[5] = this.readInteger(
              A.brightness,
              "mouseCfg.lightEffect.brightness",
              0,
              9,
            )),
          (i[6] = this.getCrc(i)),
          this.patchRecord(e, t, ta.Light, i));
      }
      (this.hasOwn(A, "state") &&
        this.patchValueRecord(
          e,
          t,
          167,
          this.readBoolean(A.state, "mouseCfg.lightEffect.state") ? 1 : 0,
        ),
        this.hasOwn(A, "movingOffState") &&
          this.patchValueRecord(
            e,
            t,
            ta.MovingOffLight,
            this.readBoolean(
              A.movingOffState,
              "mouseCfg.lightEffect.movingOffState",
            )
              ? 1
              : 0,
          ));
    }
    if (
      (this.hasOwn(i, "debounceTime") &&
        this.patchValueRecord(
          e,
          t,
          ta.DebounceTime,
          this.readInteger(i.debounceTime, "mouseCfg.debounceTime", 0, 255),
        ),
      this.hasOwn(i, "wheelDebounceTime") &&
        !1 !== this.deviceInfo.wheelDebounceState &&
        this.patchValueRecord(
          e,
          t,
          ta.WheelDebounceTime,
          this.readInteger(
            i.wheelDebounceTime,
            "mouseCfg.wheelDebounceTime",
            10,
            100,
          ),
        ),
      this.hasOwn(i, "sleepTime"))
    ) {
      const A = this.readInteger(i.sleepTime, "mouseCfg.sleepTime", 0, 255);
      if (!this.getSleeptime().some((e) => Number(e.value) === A))
        throw new Error(`unsupported mouseCfg.sleepTime: ${A}`);
      this.patchValueRecord(e, t, ta.SleepTime, A);
    }
    if (this.hasOwn(i, "angleTune") && !1 !== this.deviceInfo.angleValueState) {
      const A = this.readInteger(i.angleTune, "mouseCfg.angleTune", -30, 30);
      this.patchValueRecord(e, t, ta.AngleTune, 255 & A);
    }
    if (
      (this.hasOwn(i, "angleTuneState") &&
        !1 !== this.deviceInfo.angleValueState &&
        this.patchValueRecord(
          e,
          t,
          ta.AngleTuneState,
          this.readBoolean(i.angleTuneState, "mouseCfg.angleTuneState") ? 1 : 0,
        ),
      this.hasOwn(i, "sensor"))
    ) {
      const A = i.sensor;
      if (!this.isConfigObject(A))
        throw new Error("mouseCfg.sensor must be an object");
      if (this.hasOwn(A, "lod") && !1 !== this.deviceInfo.lodState) {
        let i = Number(A.lod);
        if (!0 === this.deviceInfo.sliderLodState) {
          const e = ra[i];
          if (!Number.isFinite(i) || void 0 === e)
            throw new Error(`unsupported mouseCfg.sensor.lod: ${A.lod}`);
          i = e;
        } else {
          i = this.readInteger(A.lod, "mouseCfg.sensor.lod", 0, 255);
          const e = this.getLod();
          if (!Array.isArray(e) || !e.some((e) => Number(e.value) === i))
            throw new Error(`unsupported mouseCfg.sensor.lod: ${i}`);
        }
        this.patchValueRecord(e, t, ta.LOD, i);
      }
      (this.hasOwn(A, "motionSync") &&
        !1 !== this.deviceInfo.moveSyncState &&
        this.patchValueRecord(
          e,
          t,
          ta.MotionSync,
          this.readBoolean(A.motionSync, "mouseCfg.sensor.motionSync") ? 1 : 0,
        ),
        this.hasOwn(A, "angle") &&
          !1 !== this.deviceInfo.straightLineState &&
          this.patchValueRecord(
            e,
            t,
            ta.Angle,
            this.readBoolean(A.angle, "mouseCfg.sensor.angle") ? 1 : 0,
          ),
        this.hasOwn(A, "ripple") &&
          !1 !== this.deviceInfo.wavyLineState &&
          this.patchValueRecord(
            e,
            t,
            ta.Ripple,
            this.readBoolean(A.ripple, "mouseCfg.sensor.ripple") ? 1 : 0,
          ),
        this.hasOwn(A, "performanceState") &&
          !1 !== this.deviceInfo.modeState &&
          this.patchValueRecord(
            e,
            t,
            ta.PerformanceState,
            this.readBoolean(
              A.performanceState,
              "mouseCfg.sensor.performanceState",
            )
              ? 1
              : 0,
          ),
        this.hasOwn(A, "performance") &&
          !1 !== this.deviceInfo.modeState &&
          this.patchValueRecord(
            e,
            t,
            ta.Performance,
            this.readInteger(
              A.performance,
              "mouseCfg.sensor.performance",
              0,
              255,
            ),
          ),
        this.hasOwn(A, "sensorMode") &&
          !1 !== this.deviceInfo.modeState &&
          this.patchValueRecord(
            e,
            t,
            ta.SensorMode,
            this.readInteger(A.sensorMode, "mouseCfg.sensor.sensorMode", 0, 2),
          ),
        this.hasOwn(A, "fps20k") &&
          !1 !== this.deviceInfo.fps20kState &&
          this.patchValueRecord(
            e,
            t,
            ta.SensorFPS20K,
            this.readBoolean(A.fps20k, "mouseCfg.sensor.fps20k") ? 1 : 0,
          ));
    }
  }
  applyDpiConfig(e, t, A, i, a) {
    const s = this.hasOwn(a, "value"),
      n = this.hasOwn(a, "x"),
      o = this.hasOwn(a, "y");
    if (s || n || o) {
      const r = this.deviceInfo.mouseCfg.dpis[i],
        l = r?.value,
        c = n ? a.x : s ? a.value : (r?.x ?? l),
        d = o ? a.y : s ? a.value : (r?.y ?? l),
        g = Number(this.deviceInfo.mouseCfg.dpiMin ?? 1),
        u = Number(this.deviceInfo.mouseCfg.dpiMax ?? 65535),
        h = this.readInteger(c, `mouseCfg.dpis[${i}].x`, g, u),
        b = this.readInteger(d, `mouseCfg.dpis[${i}].y`, g, u);
      if (!1 === this.deviceInfo.mouseCfg.dpiIsXy && h !== b)
        throw new Error(
          `mouseCfg.dpis[${i}] does not support separate X/Y values`,
        );
      const m = this.encodeDpiRecord(h, b, i),
        f =
          "3955" === this.deviceInfo.mouseCfg.sensor.type
            ? ta.Sensor3955DPI + 6 * i
            : ta.DPIValue + 4 * i;
      this.patchRecord(
        e,
        "3955" === this.deviceInfo.mouseCfg.sensor.type ? A : t,
        f,
        m,
      );
    }
    if (
      this.hasOwn(a, "color") &&
      "3955" !== this.deviceInfo.mouseCfg.sensor.type
    ) {
      const A = this.readColor(a.color, `mouseCfg.dpis[${i}].color`, !1),
        s = new Uint8Array([A[0] ?? 0, A[1] ?? 0, A[2] ?? 0, 0]);
      ((s[3] = this.getCrc(s)), this.patchRecord(e, t, ta.DPIColor + 4 * i, s));
    }
  }
  encodeDpiRecord(e, t, A) {
    const i = this.dpiToEepromValue(e),
      a = this.dpiToEepromValue(t);
    if (!(
      Number.isInteger(i?.val) &&
      Number.isInteger(a?.val) &&
      Number.isInteger(i?.dpiEx) &&
      Number.isInteger(a?.dpiEx)
    ))
      throw new Error(`mouseCfg.dpis[${A}] cannot be encoded`);
    if (
      this.eepromValueToDpi(i.val, i.dpiEx) !== e ||
      this.eepromValueToDpi(a.val, a.dpiEx) !== t
    )
      throw new Error(`mouseCfg.dpis[${A}] is not exactly representable`);
    if ("3955" === this.deviceInfo.mouseCfg.sensor.type) {
      if (
        i.val < 0 ||
        i.val > 262143 ||
        a.val < 0 ||
        a.val > 262143 ||
        i.dpiEx < 0 ||
        i.dpiEx > 255 ||
        a.dpiEx < 0 ||
        a.dpiEx > 255
      )
        throw new Error(`mouseCfg.dpis[${A}] exceeds 3955 encoding range`);
      const e = 3 & i.dpiEx,
        t = 3 & a.dpiEx,
        s = new Uint8Array(6);
      return (
        (s[0] = 255 & i.val),
        (s[1] = (i.val >>> 8) & 255),
        (s[2] = 255 & a.val),
        (s[3] = (a.val >>> 8) & 255),
        (s[4] =
          (((i.val >>> 16) & 3) << 2) |
          (((a.val >>> 16) & 3) << 6) |
          e |
          (t << 4)),
        (s[5] = this.getCrc(s)),
        s
      );
    }
    if (
      i.val < 0 ||
      i.val > 1023 ||
      a.val < 0 ||
      a.val > 1023 ||
      i.dpiEx < 0 ||
      i.dpiEx > 255 ||
      a.dpiEx < 0 ||
      a.dpiEx > 255
    )
      throw new Error(`mouseCfg.dpis[${A}] exceeds sensor encoding range`);
    const s = 3 & i.dpiEx,
      n = 3 & a.dpiEx,
      o = new Uint8Array(4);
    return (
      (o[0] = 255 & i.val),
      (o[1] = 255 & a.val),
      (o[2] =
        (((i.val >>> 8) & 3) << 2) | (((a.val >>> 8) & 3) << 6) | s | (n << 4)),
      (o[3] = this.getCrc(o)),
      o
    );
  }
  applyKeyConfig(e, t, A, i) {
    const a = this.hasOwn(A, "keys"),
      s = this.hasOwn(A, "shortCutKey");
    if (!a) {
      if (s)
        throw new Error(
          "mouseCfg.keys is required when applying shortcut data",
        );
      return { macroSegments: [], shortcutSegments: [], refreshKeys: !1 };
    }
    if (
      !Array.isArray(A?.keys) ||
      A.keys.length > this.deviceInfo.mouseCfg.keysCount
    )
      throw new Error(
        `mouseCfg.keys must be an array with at most ${this.deviceInfo.mouseCfg.keysCount} entries`,
      );
    if (
      s &&
      (!Array.isArray(A?.shortCutKey) ||
        A.shortCutKey.length > this.deviceInfo.mouseCfg.keysCount)
    )
      throw new Error(
        `mouseCfg.shortCutKey must be an array with at most ${this.deviceInfo.mouseCfg.keysCount} entries`,
      );
    const n = [],
      o = [];
    for (let r = 0; r < A.keys.length; r++) {
      if (!(r in A.keys)) continue;
      const a = A.keys[r],
        s = Array.isArray(a) ? a : a?.value;
      if (!Array.isArray(s) || s.length < 2)
        throw new Error(`mouseCfg.keys[${r}] must contain [type, param]`);
      const l = this.readKeyType(s[0], `mouseCfg.keys[${r}][0]`);
      if (!Object.values(Aa).includes(l))
        throw new Error(`unsupported mouse key function type: ${l}`);
      let c = this.readInteger(s[1], `mouseCfg.keys[${r}][1]`, 0, 65535);
      if (l === Aa.ShortcutKey) {
        const t = A.shortCutKey?.[r],
          i = this.encodeShortcutConfig(r, t),
          a = ta.ShortcutKey + 32 * r;
        if (a + i.length > e.length)
          throw new Error(`shortcut slot ${r} exceeds EEPROM`);
        (e.set(i, a),
          this.bytesEqual(i, this.flashData.subarray(a, a + i.length)) ||
            o.push({ address: a, data: i }));
      } else if (l === Aa.Macro) {
        const t = this.readInteger(c, `mouseCfg.keys[${r}] macro id`, 1, 16),
          A = i?.get(t);
        if (!A) throw new Error(`macro key ${r} references missing macro ${t}`);
        const a = this.buildMsMacro(r, { name: A.name, Events: A.content });
        if (!a) throw new Error(`macro ${t} cannot be encoded for key ${r}`);
        if (a.data.length > 384)
          throw new Error(`macro ${t} exceeds JM slot size`);
        const s = ta.Macro + 384 * r;
        (e.set(a.data, s),
          this.bytesEqual(
            a.data,
            this.flashData.subarray(s, s + a.data.length),
          ) || n.push({ address: s, data: a.data }),
          (c = (A.mode << 8) | A.num));
      }
      const d = new Uint8Array([l, (c >>> 8) & 255, 255 & c, 0]);
      ((d[3] = this.getCrc(d)),
        this.patchRecord(e, t, ta.KeyFunction + 4 * r, d));
    }
    return { macroSegments: n, shortcutSegments: o, refreshKeys: !0 };
  }
  encodeShortcutConfig(e, t) {
    if (!this.isConfigObject(t) || !Array.isArray(t.contexts))
      throw new Error(`mouseCfg.shortCutKey[${e}] is invalid`);
    if (!0 === t.isMedia) {
      if (1 !== t.contexts.length)
        throw new Error(`media key ${e} must contain one context`);
      const A = this.readInteger(
          t.contexts[0]?.value,
          `mouseCfg.shortCutKey[${e}] media value`,
          0,
          65535,
        ),
        i = new Uint8Array([
          2,
          130,
          255 & A,
          (A >>> 8) & 255,
          66,
          255 & A,
          (A >>> 8) & 255,
          0,
        ]);
      return ((i[i.length - 1] = this.getCrc(i)), i);
    }
    if (t.contexts.length < 1 || t.contexts.length > 5)
      throw new Error(`shortcut key ${e} must contain 1 to 5 contexts`);
    const A = t.contexts.map((t, A) => ({
        type: this.readInteger(
          t?.type,
          `mouseCfg.shortCutKey[${e}].contexts[${A}].type`,
          0,
          63,
        ),
        value: this.readInteger(
          t?.value,
          `mouseCfg.shortCutKey[${e}].contexts[${A}].value`,
          0,
          65535,
        ),
      })),
      i = new Uint8Array(2 + 6 * A.length);
    i[0] = 2 * A.length;
    let a = 1;
    for (const s of A)
      ((i[a++] = 128 | s.type),
        (i[a++] = 255 & s.value),
        (i[a++] = (s.value >>> 8) & 255));
    for (let s = A.length - 1; s >= 0; s--) {
      const e = A[s];
      ((i[a++] = 64 | e.type),
        (i[a++] = 255 & e.value),
        (i[a++] = (e.value >>> 8) & 255));
    }
    return ((i[i.length - 1] = this.getCrc(i)), i);
  }
  patchValueRecord(e, t, A, i) {
    const a = this.readInteger(i, `EEPROM[0x${A.toString(16)}]`, 0, 255);
    this.patchRecord(e, t, A, new Uint8Array([a, (85 - a) & 255]));
  }
  patchRecord(e, t, A, i) {
    if (A < 0 || A + i.length > e.length)
      throw new Error(
        `EEPROM record is out of bounds: 0x${A.toString(16)} + ${i.length}`,
      );
    (e.set(i, A), t.push({ address: A, length: i.length }));
  }
  hasOwn(e, t) {
    return !!e && Object.prototype.hasOwnProperty.call(e, t);
  }
  isConfigObject(e) {
    return null !== e && "object" == typeof e && !Array.isArray(e);
  }
  readInteger(e, t, A, i) {
    let a;
    if ("number" == typeof e) a = e;
    else {
      if ("string" != typeof e || !/^(?:0x[0-9a-f]+|\d+)$/i.test(e.trim()))
        throw new Error(`${t} must be an integer`);
      a = Number(e.trim());
    }
    if (!Number.isInteger(a) || a < A || a > i)
      throw new Error(`${t} is out of range: ${e}`);
    return a;
  }
  readKeyType(e, t) {
    return "string" == typeof e && /^[a-f]$/i.test(e.trim())
      ? Number.parseInt(e.trim(), 16)
      : this.readInteger(e, t, 0, 255);
  }
  readBoolean(e, t) {
    if ("boolean" == typeof e) return e;
    if (0 === e || 1 === e) return 1 === e;
    throw new Error(`${t} must be a boolean or 0/1`);
  }
  readColor(e, t, A) {
    if ("string" != typeof e) throw new Error(`${t} must be a color string`);
    const i = /^#?([0-9a-f]{6})$/i.exec(e.trim());
    if (i) {
      const e = i[1];
      return new Uint8Array([
        Number.parseInt(e.slice(0, 2), 16),
        Number.parseInt(e.slice(2, 4), 16),
        Number.parseInt(e.slice(4, 6), 16),
      ]);
    }
    if (A) {
      const t =
        /^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$/i.exec(
          e.trim(),
        );
      if (t) {
        const e = t.slice(1).map(Number);
        if (e.every((e) => Number.isInteger(e) && e >= 0 && e <= 255))
          return new Uint8Array(e);
      }
    }
    throw new Error(`${t} must be #RRGGBB${A ? " or rgb(r, g, b)" : ""}`);
  }
  bytesEqual(e, t) {
    if (e.length !== t.length) return !1;
    for (let A = 0; A < e.length; A++) if (e[A] !== t[A]) return !1;
    return !0;
  }
  getConfigErrorMessage(e) {
    if (e instanceof Error) return e.message;
    if ("string" == typeof e) return e;
    try {
      return JSON.stringify(e);
    } catch {
      return String(e);
    }
  }
  pausePolling() {
    const e = {
      batteryTimerActive: 0 !== this.batteryTimerID,
      onlineTimerActive: 0 !== this.onlineTimerID,
      getBatteryFlag: this.getBatteryFlag,
    };
    return (
      this.batteryTimerID && clearInterval(this.batteryTimerID),
      this.onlineTimerID && clearInterval(this.onlineTimerID),
      (this.batteryTimerID = 0),
      (this.onlineTimerID = 0),
      (this.getBatteryFlag = !1),
      e
    );
  }
  restorePolling(e) {
    this.isDestroyed ||
      ((this.getBatteryFlag = e.getBatteryFlag),
      e.batteryTimerActive &&
        !this.batteryTimerID &&
        (this.batteryTimerID = setInterval(
          this.getDeviceBattery.bind(this),
          5e3,
        )),
      e.onlineTimerActive &&
        !this.onlineTimerID &&
        (this.onlineTimerID = setInterval(
          this.getOnlineInterval.bind(this),
          1500,
        )));
  }
  syncDeviceInfo() {
    if (this.isDestroyed || this.suspendDeviceInfoSync) return;
    const e = xe().serve;
    if (e && M(e) !== M(this)) return;
    let t = xe().deviceInfo;
    (null == t ||
      (t.info.vid == this.deviceInfo.info.vid &&
        t.info.pid == this.deviceInfo.info.pid)) &&
      xe().setDeviceInfo(this.deviceInfo);
  }
  destroy() {
    ((this.isDestroyed = !0),
      (this.getBatteryFlag = !1),
      clearInterval(this.pairTimerID ?? void 0),
      clearInterval(this.batteryTimerID),
      clearInterval(this.onlineTimerID),
      clearTimeout(this.getFlashTimerID),
      clearTimeout(this.sendHIDBufferTimerID),
      (this.device.oninputreport = null));
  }
  readHidBuffer() {
    this.device &&
      !this.isDestroyed &&
      (this.device.oninputreport = async (e) => {
        if (!this.isDestroyed && e.reportId === this.reportId) {
          this.receivedData = new Uint8Array(e.data.buffer);
          let t = this.receivedData[0];
          if (0 == this.receivedData[1]) {
            switch (t) {
              case ea.EncryptionData:
                if (
                  ((this.deviceInfo.info.cid = this.receivedData[9]),
                  (this.deviceInfo.info.mid = this.receivedData[10]),
                  (this.deviceInfo.info.type = this.receivedData[11]),
                  118 == this.deviceInfo.info.cid &&
                    this.deviceInfo.info.mid > 16 &&
                    ![25, 26, 27].includes(this.deviceInfo.info.mid) &&
                    (this.deviceInfo.fps20kState = !0),
                  2 == this.deviceInfo.info.type
                    ? ((this.deviceInfo.isWired = !0),
                      (this.deviceInfo.maxReportRate = 1e3))
                    : 3 == this.deviceInfo.info.type
                      ? ((this.deviceInfo.isWired = !0),
                        (this.deviceInfo.maxReportRate = 8e3))
                      : ((this.deviceInfo.isWired = !1),
                        0 == this.deviceInfo.info.type
                          ? (this.deviceInfo.maxReportRate = 1e3)
                          : 1 == this.deviceInfo.info.type
                            ? (this.deviceInfo.maxReportRate = 4e3)
                            : 4 == this.deviceInfo.info.type
                              ? (this.deviceInfo.maxReportRate = 2e3)
                              : 5 == this.deviceInfo.info.type &&
                                (this.deviceInfo.maxReportRate = 8e3)),
                  109 == this.deviceInfo.info.cid ||
                    118 == this.deviceInfo.info.cid)
                ) {
                  const e = [
                      1, 2, 3, 6, 7, 8, 21, 22, 23, 24, 32, 33, 34, 35, 38, 39,
                      40, 41, 42, 46, 48, 56, 75, 76,
                    ],
                    t = this.deviceInfo.info.mid;
                  e.includes(t) &&
                    ((this.deviceInfo.mouseCfg.dpiMax = 42e3),
                    (this.deviceInfo.mouseCfg.sensor.type = "3950"),
                    (this.deviceInfo.angleValueState = !1),
                    (this.deviceInfo.mouseCfg.sensor.cfg.range =
                      ca[this.deviceInfo.mouseCfg.sensor.type].range));
                  [
                    4, 5, 9, 10, 11, 12, 17, 18, 19, 20, 25, 26, 27, 28, 29, 30,
                    31, 36, 37, 43, 44, 45, 47, 55,
                  ].includes(t) &&
                    ((this.deviceInfo.mouseCfg.dpiMax = 36e3),
                    (this.deviceInfo.mouseCfg.sensor.cfg.range =
                      ca[this.deviceInfo.mouseCfg.sensor.type].range));
                }
                (2 == this.deviceInfo.info.cid &&
                  ((this.deviceInfo.dpilightState = !0),
                  (this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/vgn/driver/F1/蜻蜓f1说明书_0413.pdf")),
                  118 == this.deviceInfo.info.cid &&
                    ((this.deviceInfo.groupsImage =
                      "https://cdn.vgnclub.com/guide/vgn-qq.png"),
                    this.seriesMid.y2.includes(this.deviceInfo.info.mid)
                      ? (this.deviceInfo.manualPath =
                          "https://cdn.vgnclub.com/guide/%E9%A3%9E%E9%BE%99Y2%E8%AF%B4%E6%98%8E%E4%B9%A6.pdf")
                      : this.seriesMid.f2.includes(this.deviceInfo.info.mid)
                        ? (this.deviceInfo.manualPath =
                            "https://cdn.vgnclub.com/vgn/driver/F2/蜻蜓F2说明书-电子版.pdf")
                        : this.seriesMid.f2master.includes(
                              this.deviceInfo.info.mid,
                            ) ||
                            this.seriesMid.f2gt.includes(
                              this.deviceInfo.info.mid,
                            )
                          ? (this.deviceInfo.manualPath =
                              "https://cdn.vgnclub.com/guide/vgn-dragonflyF2Master.pdf")
                          : this.seriesMid.y2master.includes(
                                this.deviceInfo.info.mid,
                              )
                            ? (this.deviceInfo.manualPath =
                                "https://cdn.vgnclub.com/guide/vgn-dragonflyY2Master.pdf")
                            : this.seriesMid.d3.includes(
                                  this.deviceInfo.info.mid,
                                ) ||
                                this.seriesMid.d3gt.includes(
                                  this.deviceInfo.info.mid,
                                )
                              ? (this.deviceInfo.manualPath =
                                  "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf")
                              : this.seriesMid.y2gt.includes(
                                  this.deviceInfo.info.mid,
                                ) &&
                                (this.deviceInfo.manualPath =
                                  "https://cdn.vgnclub.com/guide/vgn-dragonflyY2Series.pdf")),
                  (64337 != this.deviceInfo.info.pid &&
                    64336 != this.deviceInfo.info.pid &&
                    62737 != this.deviceInfo.info.pid &&
                    4152 != this.deviceInfo.info.pid &&
                    6706 != this.deviceInfo.info.pid &&
                    4153 != this.deviceInfo.info.pid &&
                    6707 != this.deviceInfo.info.pid) ||
                    ((this.deviceInfo.maxReportRate = 1e3),
                    (this.deviceInfo.mouseCfg.dpiMax = 12e3),
                    (this.deviceInfo.mouseCfg.sensor.type = "3311"),
                    (this.deviceInfo.mouseCfg.dpiIsXy = !1),
                    (this.deviceInfo.angleValueState = !1),
                    (this.deviceInfo.lodState = !1),
                    (this.deviceInfo.fps20kState = !1),
                    (this.deviceInfo.mouseCfg.sensor.cfg.values =
                      ca[this.deviceInfo.mouseCfg.sensor.type].values),
                    (this.deviceInfo.mouseCfg.sensor.cfg.range =
                      ca[this.deviceInfo.mouseCfg.sensor.type].range),
                    4152 == this.deviceInfo.info.pid ||
                    6706 == this.deviceInfo.info.pid
                      ? (this.deviceInfo.manualPath =
                          "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2SE.pdf")
                      : (this.deviceInfo.manualPath =
                          "https://cdn.vgnclub.com/guide/vgn-dragonflyF1SE.pdf")));
                [4125, 6682, 4148, 6703, 4146, 4141, 4150, 6705].includes(
                  this.deviceInfo.info.pid,
                ) &&
                  ((this.deviceInfo.angleValueState = !0),
                  (this.deviceInfo.maxReportRate = 8e3),
                  (this.deviceInfo.mouseCfg.dpiMax = 5e4),
                  (this.deviceInfo.mouseCfg.dpiMin = 1),
                  (this.deviceInfo.mouseCfg.enableMaxDpi = 6),
                  (this.deviceInfo.mouseCfg.dpiStep = 1),
                  (this.deviceInfo.dpilockState = !0),
                  (this.deviceInfo.mouseCfg.sensor.type = "3955"),
                  (this.deviceInfo.frPowerState = !0),
                  (this.deviceInfo.sliderLodState = !0),
                  (this.deviceInfo.fps20kState = !0),
                  (this.deviceInfo.wheelDebounceState = !0),
                  (this.deviceInfo.mouseCfg.sensor.cfg.range =
                    ca[this.deviceInfo.mouseCfg.sensor.type].range));
                break;
              case ea.PCDriverStatus:
                break;
              case ea.DeviceOnLine:
                ((this.deviceInfo.online = 1 === this.receivedData[5]),
                  (this.deviceInfo.isSleep = !this.deviceInfo.online),
                  (this.deviceInfo.addr.length = 3),
                  (this.deviceInfo.addr[2] = this.receivedData[6]),
                  (this.deviceInfo.addr[1] = this.receivedData[7]),
                  (this.deviceInfo.addr[0] = this.receivedData[8]));
                break;
              case ea.BatteryLevel:
                ((this.deviceInfo.batteryInfo.level = this.receivedData[5]),
                  (this.deviceInfo.batteryInfo.charging =
                    1 == this.receivedData[6]),
                  (this.deviceInfo.batteryInfo.voltage =
                    (this.receivedData[7] << 8) + this.receivedData[8]),
                  0 == this.deviceInfo.batteryOptimize
                    ? (0 == this.deviceInfo.batteryOptimizeInit &&
                        Yi.batteryHandleInit(
                          this.deviceInfo.addr,
                          this.deviceInfo.batteryInfo,
                        ),
                      (this.deviceInfo.batteryOptimizeInit = !0),
                      Yi.setDisplayLevel(this.deviceInfo.batteryInfo),
                      (this.deviceInfo.battery = Yi.getDisplayLevel()),
                      (this.deviceInfo.batteryOptimize = !0))
                    : (Yi.setDisplayLevel(this.deviceInfo.batteryInfo),
                      (this.deviceInfo.battery = Yi.getDisplayLevel())));
                break;
              case ea.DongleEnterPair:
                ((this.getBatteryFlag = !1),
                  (this.getPairResultTimeCount = 0),
                  null == this.pairTimerID &&
                    (this.pairTimerID = setInterval(
                      this.getDevicePairResult.bind(this),
                      1e3,
                    )));
                break;
              case ea.GetPairState:
                ((this.pairResult.pairStatus = this.receivedData[5]),
                  (this.pairResult.pairLeftTime = this.receivedData[6]),
                  (this.pairResult.pairStatus != ia.Fail &&
                    this.pairResult.pairStatus != ia.Success) ||
                    ((this.deviceInfo.pairStatus = this.pairResult.pairStatus),
                    this.deviceInfo.connectState == aa.Connected &&
                      (this.getBatteryFlag = !0),
                    this.pairTimerID &&
                      (window.clearInterval(this.pairTimerID),
                      (this.pairTimerID = null))),
                  xe().setDeviceInfoSingle(
                    "pairStatus",
                    this.pairResult.pairStatus,
                  ));
                break;
              case ea.WriteFlashData:
                (this.receivedData[3],
                  this.receivedData[4],
                  this.receivedData[4],
                  this.receivedData[5]);
                break;
              case ea.ReadFlashData: {
                let e = (this.receivedData[2] << 8) + this.receivedData[3],
                  t = this.receivedData[4];
                for (let A = 0; A < t; A++)
                  this.flashData[e + A] = this.receivedData[5 + A];
                ((e == ta.ReportRate && 2 == t) ||
                  (e == ta.CurrentDPI && 2 == t) ||
                  (e == ta.DPIEffectMode && 8 == t) ||
                  (e == ta.Light && 7 == t)) &&
                  this.updateMouseInfo();
                break;
              }
              case ea.ClearSetting:
                this.deviceInfo.isRestoring = !1;
                break;
              case ea.SetDongleRGBBarMode:
              case ea.GetDongleRGBBarMode:
                ((this.deviceInfo.dongleRGBBar.mode = this.receivedData[5]),
                  (this.deviceInfo.dongleRGBBar.color = Zi.Buffer_To_Colorhex(
                    this.receivedData,
                    6,
                  )),
                  (this.deviceInfo.dongleRGBBar.speed = this.receivedData[9]),
                  (this.deviceInfo.dongleRGBBar.brightness =
                    this.receivedData[10]),
                  (this.deviceInfo.dongleRGBBar.time = this.receivedData[11]),
                  (this.deviceInfo.dongleRGBBar.state =
                    0 != this.deviceInfo.dongleRGBBar.mode));
                break;
              case ea.StatusChanged: {
                if (this.suspendDeviceInfoSync) break;
                let e = this.receivedData[5];
                (1 & ~e || this.getMsCurrentDPI(),
                  2 & ~e || this.getMsReportRate(),
                  4 & ~e ||
                    (await this.readMouseFlash(), this.getDeviceProfile()),
                  8 & ~e || this.getMsDPILightEffect(),
                  32 & ~e || this.getMsLight(),
                  64 & ~e || this.getDeviceBattery());
                break;
              }
              case ea.GetCurrentConfig:
                ((this.deviceInfo.supportChangeProfile = !0),
                  (this.deviceInfo.profile = this.receivedData[5]));
                break;
              case ea.SetCurrentConfig:
                break;
              case ea.ReadVersionID: {
                let e =
                  this.receivedData[5].toString() +
                  "" +
                  this.receivedData[6].toString(16).padStart(2, "0");
                this.deviceInfo.version.device = e;
                break;
              }
              case ea.SetLongRangeMode:
                break;
              case ea.GetLongRangeMode:
                ((this.deviceInfo.mouseCfg.supportLongDistance = !0),
                  (this.deviceInfo.mouseCfg.longDistance =
                    1 == this.receivedData[5]),
                  (this.deviceInfo.mouseCfg.sensor.frPowerModel =
                    this.receivedData[5]));
                break;
              case ea.GetDongleVersion: {
                let e =
                  this.receivedData[5].toString() +
                  "" +
                  this.receivedData[6].toString(16).padStart(2, "0");
                this.deviceInfo.version.dongle = e;
                break;
              }
            }
            t !== ea.DongleEnterPair &&
              t !== ea.GetPairState &&
              this.syncDeviceInfo();
          } else if (1 == this.receivedData[1])
            switch (t) {
              case ea.GetLongRangeMode:
                this.deviceInfo.mouseCfg.supportLongDistance = !1;
                break;
              case ea.GetCurrentConfig:
                this.deviceInfo.supportChangeProfile = !1;
            }
          this.sendingFlag = !1;
        }
      });
  }
  async getMsLight() {
    await this.getDeviceEepromBuffer(ta.Light, 7);
  }
  async getMsDPILightEffect() {
    await this.getDeviceEepromBuffer(ta.DPIEffectMode, 8);
  }
  async getMsCurrentDPI() {
    await this.getDeviceEepromBuffer(ta.CurrentDPI, 2);
  }
  async getMsReportRate() {
    await this.getDeviceEepromBuffer(ta.ReportRate, 2);
  }
  async getDeviceOnline() {
    return (
      !this.isDestroyed &&
      (await this.sendCommand(ea.DeviceOnLine),
      this.syncDeviceInfo(),
      this.deviceInfo.online)
    );
  }
  async getDeviceBattery() {
    if (this.getBatteryFlag) {
      const e = await this.getDeviceOnline();
      if (this.isDestroyed) return;
      e
        ? await this.sendCommand(ea.BatteryLevel)
        : ((this.getBatteryFlag = !1),
          (this.deviceInfo.batteryOptimize = !1),
          clearInterval(this.onlineTimerID),
          (this.onlineTimerID = setInterval(
            this.getOnlineInterval.bind(this),
            5e3,
          )));
    }
  }
  sendHIDBufferTimeout(e) {
    ((this.sendHIDBufferTimerTimeOut = !1),
      this.sendHIDBufferTimerID && clearTimeout(this.sendHIDBufferTimerID),
      (this.sendHIDBufferTimerID = window.setTimeout(() => {
        this.sendHIDBufferTimerTimeOut = !0;
      }, e)));
  }
  startFlashTimeout() {
    (this.getFlashTimerID && clearTimeout(this.getFlashTimerID),
      (this.getFlashTimerID = window.setTimeout(() => {
        this.deviceInfo.connectState == aa.Connecting && this.deviceClose();
      }, 1e4)));
  }
  async deviceClose() {
    (void 0 !== this.driverOnlineFlag &&
      this.driverOnlineFlag &&
      (await this.setPCSate(0)),
      this.handleExit(),
      0 == this.visit && void 0 !== this.device && this.device?.close());
  }
  async setPCSate(e) {
    let t = [];
    ((t[0] = e), await this.sendCommandWithValue(ea.PCDriverStatus, t));
  }
  async getDeviceProfile() {
    await this.sendCommand(ea.GetCurrentConfig);
  }
  async getDeviceVersion() {
    await this.sendCommand(ea.ReadVersionID);
  }
  async setDeviceLongDistance(e) {
    let t = await this.getDeviceOnline();
    if (1 == t) {
      ((this.deviceInfo.mouseCfg.longDistance = 1 == e),
        (this.deviceInfo.mouseCfg.sensor.frPowerModel = e));
      let t = new Uint8Array(10);
      ((t[0] = e), await this.sendCommandWithValue(ea.SetLongRangeMode, t));
    }
    return t;
  }
  async getDeviceLongDistance() {
    await this.sendCommand(ea.GetLongRangeMode);
  }
  async getDongleVersion() {
    await this.sendCommand(ea.GetDongleVersion);
  }
  async getOnlineInterval() {
    if (this.isDestroyed) return !1;
    let e = await this.getDeviceOnline();
    if (this.isDestroyed) return !1;
    if (e) {
      (clearInterval(this.onlineTimerID), this.startFlashTimeout());
      try {
        if ((await this.readMouseFlash(), this.isDestroyed)) return !1;
        ((this.getBatteryFlag = !0),
          await this.getDeviceBattery(),
          await this.getDeviceProfile(),
          await this.getDeviceVersion(),
          await this.getDongleVersion(),
          await this.getDeviceDongleRGBBar(),
          void 0 !== this.deviceInfo.mouseCfg.defaultLongDistance
            ? this.deviceInfo.isWired
              ? (this.deviceInfo.mouseCfg.supportLongDistance = !1)
              : await this.getDeviceLongDistance()
            : (this.deviceInfo.mouseCfg.supportLongDistance = !1),
          (this.deviceInfo.connectState = aa.Connected),
          this.getFlashTimerID &&
            (clearTimeout(this.getFlashTimerID), (this.getFlashTimerID = 0)));
      } catch (t) {
        return !this.isDestroyed && (this.deviceClose(), e);
      }
    }
    return e;
  }
  readFlashPromise = null;
  async readMouseFlash() {
    return (
      this.readFlashPromise ||
        (this.readFlashPromise = this._readMouseFlash().finally(() => {
          this.readFlashPromise = null;
        })),
      this.readFlashPromise
    );
  }
  async _readMouseFlash() {
    ((this.deviceInfo.connectState = aa.Connecting), this.flashData.fill(255));
    let e = Uint8Array.of(8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239),
      t = 0;
    do {
      if (this.isDestroyed) return;
      let A = !0;
      ((e[2] = t >> 8), (e[3] = 255 & t), (e[4] = 10));
      let i = this.getCrc(e);
      ((e[15] = i - this.reportId), await this.sendHidBuffer(e));
      for (let t = 0; t < 5; t++)
        if (e[t] !== this.receivedData[t]) {
          A = !1;
          break;
        }
      if (A) {
        for (let e = 0; e < 10; e++)
          this.flashData[t + e] = this.receivedData[e + 5];
        t += 10;
      } else console.error("read fail", t);
    } while (t < 256);
    ("3955" == this.deviceInfo.mouseCfg.sensor.type &&
      (await this.readDeviceFlash(ta.Sensor3955DPI, ta.Sensor3955DPI + 48)),
      await this.updateMouseInfo(),
      await this.getMouseFunctionKeys());
  }
  async getDeviceEepromBuffer(e, t) {
    let A = Uint8Array.of(
        8,
        0,
        e >> 8,
        255 & e,
        t,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        239,
      ),
      i = 0;
    ((i = this.getCrc(A)),
      (A[15] = i - this.reportId),
      await this.sendHidBuffer(A));
  }
  async getMsShortcutKey(e) {
    await this.getDeviceEepromBuffer(ta.ShortcutKey + 32 * e, 10);
    let t = this.flashData[ta.ShortcutKey + 32 * e];
    if (t > 2) {
      let A = 10,
        i = 3 * t + 2;
      do {
        let t = i - A > 10 ? 10 : i - A;
        (await this.getDeviceEepromBuffer(ta.ShortcutKey + 32 * e + A, t),
          (A += 10));
      } while (A < i);
    }
  }
  updateMouseShortcutKey(e) {
    let t = { isMedia: !1, contexts: [] },
      A = ta.ShortcutKey + 32 * e,
      i = this.flashData[A],
      a = [];
    for (let s = 0; s < i / 2; s++) {
      let e = {
        type: 15 & this.flashData[A + 3 * s + 1],
        value:
          (this.flashData[A + 3 * s + 3] << 8) + this.flashData[A + 3 * s + 2],
      };
      a.push(e);
    }
    if (1 == a.length && 2 == a[0].type) {
      t.isMedia = !0;
      let e = {
        type: a[0].type,
        value: "0x" + a[0].value.toString(16).padStart(4, "0").toUpperCase(),
      };
      t.contexts.push(e);
    }
    return (0 == t.isMedia && (t.contexts = a), t);
  }
  async getMouseFunctionKeys() {
    if (this.deviceInfo.connectState == aa.Connecting) {
      for (let e = 0; e < this.deviceInfo.mouseCfg.keysCount; e++) {
        const t = 4 * e + ta.KeyFunction;
        (this.flashData[t] == Aa.ShortcutKey &&
          (await this.getMsShortcutKey(e)),
          this.flashData[t] == Aa.Macro && (await this.getMsMacro(e)));
      }
      if (this.isDestroyed) return;
      (this.updateMouseFunctionKeysFromFlash(),
        clearInterval(this.batteryTimerID),
        (this.batteryTimerID = setInterval(
          this.getDeviceBattery.bind(this),
          5e3,
        )),
        this.syncDeviceInfo());
    }
  }
  updateMouseFunctionKeysFromFlash() {
    ((this.deviceInfo.mouseCfg.shortCutKey = []),
      (this.deviceInfo.mouseCfg.macros = []));
    for (let e = 0; e < this.deviceInfo.mouseCfg.keysCount; e++) {
      const t = ta.KeyFunction + 4 * e,
        A = this.flashData[t] ?? 0,
        i = ((this.flashData[t + 1] ?? 0) << 8) | (this.flashData[t + 2] ?? 0);
      this.deviceInfo.mouseCfg.keys[e] = [
        A.toString(16),
        `0x${i.toString(16).padStart(4, "0")}`,
      ];
      const a =
        A === Aa.ShortcutKey
          ? this.updateMouseShortcutKey(e)
          : { isMedia: !1, contexts: [] };
      this.deviceInfo.mouseCfg.shortCutKey.push(a);
      const s = {
        name: "",
        contexts: [],
        cycleTimes: this.flashData[t + 2] ?? 0,
      };
      if (A === Aa.Macro) {
        const t = this.updateMouseMacro(e);
        ((s.name = t?.name || ""), (s.contexts = t?.contexts || []));
      }
      this.deviceInfo.mouseCfg.macros.push(s);
    }
  }
  updateMouseMacro(e) {
    let t = ta.Macro + 384 * e,
      A = this.flashData[t],
      i = this.flashData[t + 31];
    if (A <= 30 && A > 0 && i <= 70) {
      let e = new Uint8Array(A);
      for (let i = 0; i < A; i++) e[i] = this.flashData[t + 1 + i];
      let a = Zi.UTF8_To_String(e),
        s = [];
      for (let A = 0; A < i; A++) {
        let e = this.flashData[t + 32 + 5 * A],
          i = e >> 6;
        i = 2 === i ? 0 : 1;
        let a = {
          status: i,
          type: 15 & e,
          value:
            (this.flashData[t + 32 + 5 * A + 2] << 8) +
            this.flashData[t + 32 + 5 * A + 1],
          delay:
            (this.flashData[t + 32 + 5 * A + 3] << 8) +
            this.flashData[t + 32 + 5 * A + 4],
        };
        s.push(a);
      }
      return { name: a, contexts: s };
    }
    return null;
  }
  async getMsMacroName(e) {
    let t = ta.Macro + 384 * e;
    await this.getDeviceEepromBuffer(t, 10);
    let A = this.flashData[t] + 1;
    if (A > 10) {
      let e = 10,
        i = A;
      do {
        let A = i - e > 10 ? 10 : i - e;
        (await this.getDeviceEepromBuffer(t + e, A), (e += 10));
      } while (e < i);
    }
  }
  async getMsMacroContext(e) {
    let t = ta.Macro + 384 * e + 31;
    await this.getDeviceEepromBuffer(t, 10);
    let A = this.flashData[t];
    if (A > 2) {
      let e = 10,
        i = 5 * A + 2;
      do {
        let A = i - e > 10 ? 10 : i - e;
        (await this.getDeviceEepromBuffer(t + e, A), (e += 10));
      } while (e < i);
    }
  }
  async getMsMacro(e) {
    (await this.getMsMacroName(e), await this.getMsMacroContext(e));
  }
  setVisitMode(e) {
    this.visit = e;
  }
  setDriverOnline(e) {
    this.driverOnlineFlag = e;
  }
  setPairCID(e) {
    this.deviceInfo.pairCID = e;
  }
  async getDevicePairResult() {
    (this.getPairResultTimeCount++,
      (!1 === (await this.sendCommand(ea.GetPairState)) ||
        this.getPairResultTimeCount >= 20) &&
        ((this.getBatteryFlag = !0),
        (this.pairResult.pairStatus = ia.Fail),
        this.pairTimerID &&
          (window.clearInterval(this.pairTimerID), (this.pairTimerID = null))));
  }
  getCrc(e) {
    let t = 0;
    for (let A = 0; A < e.length - 1; A++) t += e[A];
    return ((t &= 255), (t = 85 - t), t);
  }
  async sendCommand(e) {
    let t = Uint8Array.of(e, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239),
      A = this.getCrc(t);
    return ((t[15] = A - this.reportId), await this.sendHidBuffer(t));
  }
  async sendCommandWithValue(e, t) {
    let A = Uint8Array.of(e, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239),
      i = 0;
    A[4] = t.length;
    for (let a = 0; a < t.length; a++) A[5 + a] = t[a];
    return (
      (i = this.getCrc(A)),
      (A[15] = i - this.reportId),
      await this.sendHidBuffer(A)
    );
  }
  async sendHidBuffer(e) {
    let t = !1;
    if (this.visit) return this.visit;
    for (let i = 0; i < 5; i++) {
      if (this.isDestroyed) return !1;
      let i = 0;
      ((t = !0), (this.sendingFlag = !0));
      try {
        await this.device.sendReport(this.reportId, e);
      } catch (A) {
        if (this.isDestroyed) return !1;
        this.device && !this.device.opened && (await this.device.open());
      }
      do {
        (await this.sleep(5), i++);
      } while (this.sendingFlag && i < 40);
      let a = 3;
      8 == e[0] && (a = 5);
      for (let A = 0; A < a; A++) {
        if (1 === this.receivedData[1]) {
          t = !0;
          break;
        }
        if (e[A] !== this.receivedData[A]) {
          t = !1;
          break;
        }
      }
      if (1 == t) break;
      await this.sleep(10);
    }
    return t;
  }
  sleep(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async deviceConnect() {
    const e = await this.getOnlineInterval();
    this.isDestroyed ||
      (0 == e &&
        ((this.onlineTimerID = setInterval(
          this.getOnlineInterval.bind(this),
          1500,
        )),
        await this.getDongleVersion()));
  }
  handleExit() {
    (this.pairTimerID && clearInterval(this.pairTimerID),
      this.batteryTimerID && clearInterval(this.batteryTimerID),
      this.onlineTimerID && clearInterval(this.onlineTimerID),
      this.getFlashTimerID && clearTimeout(this.getFlashTimerID),
      Yi.batteryHandleExit(),
      (this.deviceInfo.batteryOptimize = !1),
      (this.deviceInfo.batteryOptimizeInit = !1),
      (this.deviceInfo.deviceOpen = !1));
  }
  async updateMouseInfo() {
    ((this.deviceInfo.mouseCfg.reportRate = Zi.FlashData_To_ReportRate(
      this.flashData[0],
    )),
      this.deviceInfo.mouseCfg.reportRate > this.deviceInfo.maxReportRate &&
        (this.deviceInfo.mouseCfg.reportRate = this.deviceInfo.maxReportRate));
    const e = this.flashData[ta.LOD] ?? 0;
    if (
      ((this.deviceInfo.mouseCfg.sensor.lod =
        !0 === this.deviceInfo.sliderLodState ? (oa[e] ?? e) : e),
      this.updateMouseDpi(),
      (this.deviceInfo.mouseCfg.maxDpiStage = this.flashData[ta.maxDpiStage]),
      (this.deviceInfo.mouseCfg.currentDpi = this.flashData[ta.CurrentDPI]),
      (this.deviceInfo.mouseCfg.dpiEffect.mode =
        this.flashData[ta.DPIEffectMode]),
      (this.deviceInfo.mouseCfg.dpiEffect.brightness =
        this.dPILightBrightnessToIndex(this.flashData[ta.DPIEffectBrightness])),
      (this.deviceInfo.mouseCfg.dpiEffect.speed =
        this.flashData[ta.DPIEffectSpeed]),
      (this.deviceInfo.mouseCfg.dpiEffect.state =
        1 == this.flashData[ta.DPIEffectState]),
      (this.deviceInfo.mouseCfg.lightEffect.mode = this.flashData[ta.Light]),
      (this.deviceInfo.mouseCfg.lightEffect.color = Zi.Buffer_To_Color(
        this.flashData,
        161,
      )),
      (this.deviceInfo.mouseCfg.lightEffect.speed =
        this.flashData[164] > 9 ? 9 : this.flashData[164]),
      (this.deviceInfo.mouseCfg.lightEffect.brightness =
        this.flashData[165] > 9 ? 9 : this.flashData[165]),
      (this.deviceInfo.mouseCfg.lightEffect.state = 1 == this.flashData[167]),
      (this.deviceInfo.mouseCfg.lightEffect.movingOffState =
        1 == this.flashData[ta.MovingOffLight]),
      (this.deviceInfo.mouseCfg.sleepTime = this.flashData[ta.SleepTime]),
      (this.deviceInfo.mouseCfg.debounceTime = this.flashData[ta.DebounceTime]),
      85 ==
        ((this.flashData[ta.WheelDebounceTime] +
          this.flashData[ta.WheelDebounceTime + 1]) &
          255) &&
        (this.deviceInfo.mouseCfg.wheelDebounceTime =
          this.flashData[ta.WheelDebounceTime]),
      (this.deviceInfo.mouseCfg.sensor.motionSync =
        1 == this.flashData[ta.MotionSync]),
      (this.deviceInfo.mouseCfg.sensor.performance =
        this.flashData[ta.Performance]),
      (this.deviceInfo.mouseCfg.sensor.angle = 1 == this.flashData[ta.Angle]),
      (this.deviceInfo.mouseCfg.sensor.ripple = 1 == this.flashData[ta.Ripple]),
      85 ==
        ((this.flashData[ta.AngleTune] + this.flashData[ta.AngleTune + 1]) &
          255) &&
        85 ==
          ((this.flashData[ta.AngleTuneState] +
            this.flashData[ta.AngleTuneState + 1]) &
            255))
    ) {
      ((this.deviceInfo.angleValueState = !0),
        (this.deviceInfo.info.mid <= 16 ||
          [25, 26, 27, 67, 77, 78, 68, 69, 70, 77, 78, 79].includes(
            this.deviceInfo.info.mid,
          )) &&
          (this.deviceInfo.angleValueState = !1));
      let e = this.flashData[ta.AngleTune];
      (this.flashData[ta.AngleTune] >= 128 && (e -= 256),
        (this.deviceInfo.mouseCfg.angleTune = e),
        (this.deviceInfo.mouseCfg.angleTuneState =
          this.flashData[ta.AngleTuneState]));
    } else this.deviceInfo.angleValueState = !1;
    (85 ==
      ((this.flashData[ta.SensorFPS20K] + this.flashData[ta.SensorFPS20K + 1]) &
        255) &&
      (this.deviceInfo.mouseCfg.sensor.fps20k =
        this.flashData[ta.SensorFPS20K]),
      (this.deviceInfo.mouseCfg.sensor.performanceState =
        this.flashData[ta.PerformanceState]),
      (this.deviceInfo.mouseCfg.sensor.sensorMode =
        this.flashData[ta.SensorMode]),
      this.syncDeviceInfo());
  }
  updateMouseDpi() {
    for (let e = 0; e < this.deviceInfo.mouseCfg.enableMaxDpi; e++) {
      let t =
          "3955" == this.deviceInfo.mouseCfg.sensor.type
            ? 6 * e + ta.Sensor3955DPI
            : 4 * e + ta.DPIValue,
        A = "3955" == this.deviceInfo.mouseCfg.sensor.type ? 4 : 2,
        i = 0,
        a = 3 & this.flashData[t + A],
        s = 12 & this.flashData[t + A];
      ((s >>= 2),
        (i =
          "3955" == this.deviceInfo.mouseCfg.sensor.type
            ? this.flashData[t] + (this.flashData[t + 1] << 8) + (s << 16)
            : this.flashData[t] + (s << 8)),
        (this.deviceInfo.mouseCfg.dpis[e].x = this.deviceInfo.mouseCfg.dpis[
          e
        ].value =
          this.eepromValueToDpi(i, a)),
        (a = 48 & this.flashData[t + A]),
        (a >>= 4),
        (s = 192 & this.flashData[t + A]),
        (s >>= 6),
        (i =
          "3955" == this.deviceInfo.mouseCfg.sensor.type
            ? this.flashData[t + 2] + (this.flashData[t + 3] << 8) + (s << 16)
            : this.flashData[t + 1] + (s << 8)),
        (this.deviceInfo.mouseCfg.dpis[e].y = this.eepromValueToDpi(i, a)),
        "3955" != this.deviceInfo.mouseCfg.sensor.type &&
          (this.deviceInfo.mouseCfg.dpis[e].color = Zi.Buffer_To_Colorhex(
            this.flashData,
            4 * e + ta.DPIValue + 32,
          )));
    }
  }
  dPILightBrightnessToIndex(e) {
    let t = 0;
    if (e % 30 == 0) t = e / 30 + 1;
    else
      switch (e) {
        case 16:
          t = 1;
          break;
        case 128:
        default:
          t = 5;
          break;
        case 230:
          t = 9;
          break;
        case 255:
          t = 10;
      }
    return t;
  }
  async setMsReportRate(e) {
    let t = await this.getDeviceOnline();
    if (1 == t) {
      let t = 1;
      ((t = e <= 1e3 ? 1e3 / e : (e / 2e3) * 16),
        await this.setDeviceEepromValue(ta.ReportRate, t));
    }
    return t;
  }
  async setMsMaxDPI(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.maxDpiStage, e)), t);
  }
  async setMsCurrentDPI(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.CurrentDPI, e)), t);
  }
  async setMsXSpindown(e) {
    await this.setDeviceEepromValue(6, e);
  }
  async setMsYSpindown(e) {
    await this.setDeviceEepromValue(8, e);
  }
  async setMsDPIColor(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = ta.DPIColor + 4 * e,
        i = Zi.Colorhex_To_Buffer(t),
        a = Uint8Array.of(i[0], i[1], i[2], 0);
      ((a[3] = this.getCrc(a)), await this.setDeviceEepromArray(A, a));
    }
    return A;
  }
  async setMsDPILightMode(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        (await this.setDeviceEepromValue(ta.DPIEffectMode, e),
        0 == this.deviceInfo.mouseCfg.dpiEffect.state &&
          ((this.deviceInfo.mouseCfg.dpiEffect.state = !0),
          await this.setDeviceEepromValue(ta.DPIEffectState, 1))),
      t
    );
  }
  async setMsDPILightBrightness(e) {
    let t = await this.getDeviceOnline();
    if (1 == t) {
      let t = this.indexToDPILightBrightness(e);
      await this.setDeviceEepromValue(ta.DPIEffectBrightness, t);
    }
    return t;
  }
  indexToDPILightBrightness(e) {
    let t = 0;
    switch (e) {
      case 1:
        t = 16;
        break;
      case 2:
      case 3:
      case 4:
      case 6:
      case 7:
      case 8:
        t = 30 * (e - 1);
        break;
      case 5:
      default:
        t = 128;
        break;
      case 9:
        t = 230;
        break;
      case 10:
        t = 255;
    }
    return t;
  }
  async setMsDPILightSpeed(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t && (await this.setDeviceEepromValue(ta.DPIEffectSpeed, e)),
      t
    );
  }
  async setMsDPILightOff() {
    let e = await this.getDeviceOnline();
    return (
      1 == e &&
        ((this.deviceInfo.mouseCfg.dpiEffect.state = this.off),
        await this.setDeviceEepromValue(ta.DPIEffectState, 0)),
      e
    );
  }
  async setRGBColor(e) {
    1 == (await this.getDeviceOnline()) &&
      (await this.setDeviceEepromArray(84, e));
  }
  async setRGBEffect(e) {
    1 == (await this.getDeviceOnline()) &&
      (await this.setDeviceEepromValue(88, e));
  }
  async setRGBSpeed(e) {
    1 == (await this.getDeviceOnline()) &&
      (await this.setDeviceEepromValue(90, e));
  }
  async setRGBBri(e) {
    1 == (await this.getDeviceOnline()) &&
      (await this.setDeviceEepromValue(92, e));
  }
  async setMsLightPowerSave(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(94, e)), t);
  }
  async setMsLight() {
    let e = Uint8Array.of(0, 0, 0, 0, 0, 0, 0);
    e[0] = this.deviceInfo.mouseCfg.lightEffect.mode;
    let t = Zi.Color_To_Buffer(this.deviceInfo.mouseCfg.lightEffect.color);
    ((e[1] = t[0]),
      (e[2] = t[1]),
      (e[3] = t[2]),
      (e[4] = this.deviceInfo.mouseCfg.lightEffect.speed),
      (e[5] = this.deviceInfo.mouseCfg.lightEffect.brightness),
      (e[6] = this.getCrc(e)),
      await this.setDeviceEepromArray(ta.Light, e));
  }
  async setMsLightColor(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        ((this.deviceInfo.mouseCfg.lightEffect.color = Zi.Buffer_To_Color(
          e,
          0,
        )),
        await this.setMsLight()),
      t
    );
  }
  async setMsLightMode(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        (0 == e
          ? 1 == this.deviceInfo.mouseCfg.lightEffect.state &&
            (await this.setDeviceEepromValue(167, 0),
            (this.deviceInfo.mouseCfg.lightEffect.state = !1))
          : (0 == this.deviceInfo.mouseCfg.lightEffect.state &&
              (await this.setDeviceEepromValue(167, 1),
              (this.deviceInfo.mouseCfg.lightEffect.state = !0)),
            (this.deviceInfo.mouseCfg.lightEffect.mode = e),
            await this.setMsLight())),
      t
    );
  }
  async setMsLightBrightness(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        ((this.deviceInfo.mouseCfg.lightEffect.brightness = e),
        await this.setMsLight()),
      t
    );
  }
  async setMsLightSpeed(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        ((this.deviceInfo.mouseCfg.lightEffect.speed = e),
        await this.setMsLight()),
      t
    );
  }
  async setMsLOD(e) {
    let t = await this.getDeviceOnline();
    if (!0 === this.deviceInfo.sliderLodState) {
      const t = ra[e];
      if (void 0 === t) return !1;
      e = t;
    }
    return (1 == t && (await this.setDeviceEepromValue(ta.LOD, e)), t);
  }
  async setMsWheelDebounceTime(e) {
    let t = await this.getDeviceOnline();
    if (1 == t) {
      const t = Number.isFinite(e) ? Math.round(e) : 10,
        A = Math.min(100, Math.max(10, t));
      await this.setDeviceEepromValue(ta.WheelDebounceTime, A);
    }
    return t;
  }
  async setMsDebounceTime(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.DebounceTime, e)), t);
  }
  async setMsMotionSync(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.MotionSync, e)), t);
  }
  async setMsLightOffTime(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.SleepTime, e)), t);
  }
  async setMsAngle(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.Angle, e)), t);
  }
  async setMsRipple(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.Ripple, e)), t);
  }
  async setMsMovingOffState(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t && (await this.setDeviceEepromValue(ta.MovingOffLight, e)),
      t
    );
  }
  async setMsPerformanceState(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t && (await this.setDeviceEepromValue(ta.PerformanceState, e)),
      t
    );
  }
  async setMsSensorFPS20K(e) {
    let t = await this.getDeviceOnline();
    return (
      1 == t &&
        (await this.setDeviceEepromValue(ta.SensorFPS20K, e),
        (this.deviceInfo.mouseCfg.sensor.fps20k = e)),
      t
    );
  }
  async setMsRfPower(e) {
    return await this.setDeviceLongDistance(e);
  }
  async setMsPerformanceTime(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.Performance, e)), t);
  }
  async setMsSensorMode(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(ta.SensorMode, e)), t);
  }
  async setMsKeyFunction(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = ta.KeyFunction + 4 * e,
        i = Uint8Array.of(8, 0, 0, 0);
      ((i[0] = t.type),
        (i[1] = t.param >> 8),
        (i[2] = 255 & t.param),
        (i[3] = this.getCrc(i)),
        await this.setDeviceEepromArray(A, i));
      let a = [
        t.type.toString(16),
        "0x" + t.param.toString(16).padStart(4, "0"),
      ];
      ((this.deviceInfo.mouseCfg.keys[e] = a),
        this.syncDeviceInfo(),
        await this.getMouseFunctionKeys());
    }
    return A;
  }
  async setMsKeyFunctionProfile(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = ta.KeyFunction + 4 * e,
        i = Uint8Array.of(8, 0, 0, 0);
      ((i[0] = t.type),
        (i[1] = 255 & t.param),
        (i[3] = this.getCrc(i)),
        await this.setDeviceEepromArray(A, i));
      let a = [
        t.type.toString(16),
        "0x" + t.param.toString(16).padStart(4, "0"),
      ];
      this.deviceInfo.mouseCfg.keys[e] = a;
    }
    return A;
  }
  async setMsMultimedia(e, t) {
    const A = "number" == typeof t ? t : Zi.String_To_Hex(t);
    if (!Number.isInteger(A) || A < 0 || A > 65535)
      throw new Error(`invalid multimedia usage: ${t}`);
    let i = await this.getDeviceOnline();
    if (1 == i) {
      let t = ta.ShortcutKey + 32 * e,
        i = [],
        a = 0;
      ((i[a++] = 2),
        (i[a++] = 130),
        (i[a++] = 255 & A),
        (i[a++] = A >> 8),
        (i[a++] = 66),
        (i[a++] = 255 & A),
        (i[a++] = A >> 8),
        (i[a] = 0),
        (i[a] = this.getCrc(i)),
        await this.setDeviceEepromArray(t, i));
      let s = { isMedia: !0, contexts: [] };
      ((s = this.updateMouseShortcutKey(e)),
        (this.deviceInfo.mouseCfg.shortCutKey[e] = s));
    }
    return i;
  }
  async setMsShortcutKey(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = ta.ShortcutKey + 32 * e,
        i = [],
        a = t.length;
      i.push(2 * a);
      for (let e = 0; e < a; e++) {
        let A = t[e];
        (i.push(128 | A.type),
          i.push(255 & A.value),
          i.push((A.value >> 8) & 255));
      }
      for (let e = 0; e < a; e++) {
        let A = t[a - 1 - e];
        (i.push(64 | A.type),
          i.push(255 & A.value),
          i.push((A.value >> 8) & 255));
      }
      (i.push(0),
        (i[i.length - 1] = this.getCrc(i)),
        await this.setDeviceEepromArray(A, i));
      let s = { isMedia: !0, contexts: [] };
      ((s = this.updateMouseShortcutKey(e)),
        (this.deviceInfo.mouseCfg.shortCutKey[e] = s));
    }
    return A;
  }
  async setMsMacroName(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = Zi.String_To_UTF8(t),
        i = new Uint8Array(31);
      (i.fill(255), (i[0] = A.length));
      for (let e = 0; e < A.length; e++) i[e + 1] = A[e];
      let a = ta.Macro + 384 * e;
      (await this.setDeviceEepromArray(a, i),
        (this.deviceInfo.mouseCfg.macros[e].name = t));
    }
    return A;
  }
  async setMsMacroContext(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A) {
      let A = [];
      A[0] = t.length;
      for (let e = 0; e < t.length; e++) {
        let i = 0;
        switch (t[e].status) {
          case 0:
            i = 2;
            break;
          case 1:
            i = 1;
        }
        let a = (i << 6) + t[e].type;
        (A.push(a),
          (a = 255 & t[e].value),
          A.push(a),
          (a = t[e].value >> 8),
          A.push(a),
          (a = t[e].delay >> 8),
          A.push(a),
          (a = 255 & t[e].delay),
          A.push(a));
      }
      (A.push(0), (A[A.length - 1] = this.getCrc(A)));
      let i = ta.Macro + 384 * e + 31;
      (await this.setDeviceEepromArray(i, A),
        (this.deviceInfo.mouseCfg.macros[e].contexts = t));
    }
    return A;
  }
  async setMsMacro(e, t) {
    const A = this.buildMsMacro(e, t);
    if (!A) return !1;
    try {
      if (!(await this.getDeviceOnline())) return !1;
      const t = ta.Macro + 384 * e;
      if (!(await this.setDeviceEepromArray(t, A.data))) return !1;
      const i = this.deviceInfo.mouseCfg.macros[e];
      return (
        (this.deviceInfo.mouseCfg.macros[e] = {
          name: A.name,
          contexts: A.contexts,
          cycleTimes: A.cycleTimes ?? i?.cycleTimes ?? 1,
        }),
        this.syncDeviceInfo(),
        !0
      );
    } catch (i) {
      return (console.error("Failed to set JM mouse macro:", i), !1);
    }
  }
  buildMsMacro(e, t) {
    const A = Array.isArray(t?.Events)
      ? t.Events
      : Array.isArray(t?.contexts)
        ? t.contexts
        : null;
    if (!Number.isInteger(e) || e < 0 || e >= 6 || !A) return null;
    if (A.length > 70) return null;
    if (
      void 0 !== t.cycleTimes &&
      (!Number.isInteger(t.cycleTimes) ||
        t.cycleTimes < 0 ||
        t.cycleTimes > 255)
    )
      return null;
    let i;
    if (void 0 === t.name || "" === t.name) i = `Macro${e + 1}`;
    else {
      if ("string" != typeof t.name) return null;
      i = t.name;
    }
    const a = Zi.String_To_UTF8(i);
    if (a.length > 30) return null;
    const s = [];
    for (const r of A) {
      const e = this.encodeMsMacroAction(r);
      if (!e) return null;
      s.push(e);
    }
    const n = new Uint8Array(5 * s.length + 1);
    (s.forEach((e, t) => {
      const A = 5 * t;
      ((n[A] = e.statusByte),
        (n[A + 1] = 255 & e.context.value),
        (n[A + 2] = (e.context.value >>> 8) & 255),
        (n[A + 3] = (e.context.delay >>> 8) & 255),
        (n[A + 4] = 255 & e.context.delay));
    }),
      (n[n.length - 1] = (this.getCrc(n) - s.length) & 255));
    const o = new Uint8Array(33 + 5 * s.length);
    return (
      o.fill(255),
      (o[0] = a.length),
      o.set(a, 1),
      (o[31] = s.length),
      o.set(n, 32),
      {
        name: i,
        contexts: s.map((e) => e.context),
        cycleTimes: t.cycleTimes,
        data: o,
      }
    );
  }
  encodeMsMacroAction(e) {
    const t = e?.deviceType,
      A = e?.keyStatus,
      i = e?.delay;
    if (
      (1 !== t && 2 !== t) ||
      (0 !== A && 1 !== A) ||
      !Number.isInteger(e?.value) ||
      !Number.isInteger(i) ||
      i < 0 ||
      i > 65535
    )
      return null;
    let a, s;
    if (1 === t) {
      if (
        ((s = Number.isInteger(e.winValue)
          ? e.winValue
          : (qi.get(e.value) ?? -1)),
        s < 1 || s > 255)
      )
        return null;
      const t = _i[s];
      void 0 !== t ? ((a = 0), (s = t)) : (a = 1);
    } else {
      const t = $i[e.value];
      if (void 0 === t) return null;
      ((a = 4), (s = t));
    }
    return {
      statusByte: ((1 === A ? 2 : 1) << 6) | a,
      context: { status: 1 === A ? 0 : 1, type: a, value: s, delay: i },
    };
  }
  async restoreMsMacro(e) {
    if (await this.getDeviceOnline()) {
      let t = new Uint8Array(384),
        A = { name: "", contexts: [], cycleTimes: 1 };
      this.deviceInfo.mouseCfg.macros[e] = A;
      let i = ta.Macro + 384 * e;
      await this.setDeviceEepromArray(i, t);
    }
  }
  async setMsRFTXTime(e) {
    let t = await this.getDeviceOnline();
    return (1 == t && (await this.setDeviceEepromValue(187, e)), t);
  }
  async setDeviceDongleRGBBar(e, t = 8, A = 9, i = "#000000") {
    let a = new Uint8Array(10);
    a[0] = e;
    let s = Zi.Colorhex_To_Buffer(i);
    ((a[1] = s[0]),
      (a[2] = s[1]),
      (a[3] = s[2]),
      (a[4] = t),
      (a[5] = A),
      (a[6] = 0),
      await this.sendCommandWithValue(ea.SetDongleRGBBarMode, a),
      await this.getDeviceDongleRGBBar());
  }
  async getDeviceDongleRGBBar() {
    await this.sendCommand(ea.GetDongleRGBBarMode);
  }
  getProfiles() {
    return [
      { label: "板载配置1", value: 1, dpi: {}, macro: [] },
      { label: "板载配置2", value: 2, dpi: {}, macro: [] },
      { label: "板载配置3", value: 3, dpi: {}, macro: [] },
    ];
  }
  dpiToEepromValue(e) {
    let t,
      A = 0,
      i = 0,
      a = 1;
    if (
      void 0 !== this.deviceInfo.mouseCfg.sensor.cfg.office &&
      null !== this.deviceInfo.mouseCfg.sensor.cfg.office
    ) {
      let a = !1;
      for (t = 0; t < this.deviceInfo.mouseCfg.sensor.cfg.office.length; t++)
        if (e == this.deviceInfo.mouseCfg.sensor.cfg.office[t]) {
          ((A = t), (a = !0));
          break;
        }
      if (0 == a)
        for (t = 0; t < this.deviceInfo.mouseCfg.sensor.cfg.office.length; t++)
          if (e == 2 * this.deviceInfo.mouseCfg.sensor.cfg.office[t]) {
            ((A = t), (i = 17), (a = !0));
            break;
          }
    } else {
      for (
        t = this.deviceInfo.mouseCfg.sensor.cfg.range.length - 1;
        t >= 0 && !(e >= this.deviceInfo.mouseCfg.sensor.cfg.range[t].min);
        t--
      );
      if (
        ((i = this.deviceInfo.mouseCfg.sensor.cfg.range[t].DPIex),
        3 == t ? (a = 4) : (1 != t && 2 != t) || (a = 2),
        "OM76" == this.deviceInfo.mouseCfg.sensor.type && 34 == i
          ? (a = 10)
          : "OM76" == this.deviceInfo.mouseCfg.sensor.type &&
            51 == i &&
            (a = 20),
        (A = e / a),
        void 0 !== this.deviceInfo.mouseCfg.sensor.cfg.values &&
          null !== this.deviceInfo.mouseCfg.sensor.cfg.values)
      )
        if ("3315" == this.deviceInfo.mouseCfg.sensor.type) {
          let a = !(2 & ~i);
          ((A = e / (!(1 & ~i) ? 2 : 1)),
            (t =
              (A - this.deviceInfo.mouseCfg.sensor.cfg.range[a ? 1 : 0].min) /
              this.deviceInfo.mouseCfg.sensor.cfg.range[a ? 1 : 0].step),
            (A = this.deviceInfo.mouseCfg.sensor.cfg.values[a ? 1 : 0][t]));
        } else
          ((t =
            (A - this.deviceInfo.mouseCfg.sensor.cfg.range[0].min) /
            this.deviceInfo.mouseCfg.sensor.cfg.range[0].step),
            (A = this.deviceInfo.mouseCfg.sensor.cfg.values[t]));
      else
        ((A /= this.deviceInfo.mouseCfg.sensor.cfg.range[0].step),
          ("OM76" == this.deviceInfo.mouseCfg.sensor.type && e > 1e4) ||
          "S312" == this.deviceInfo.mouseCfg.sensor.type
            ? (A -= 0)
            : (A -= 1));
    }
    return { val: A, dpiEx: i };
  }
  eepromValueToDpi(e, t) {
    let A = e,
      i = !(1 & ~t),
      a = !(2 & ~t),
      s = 0;
    if (
      void 0 !== this.deviceInfo.mouseCfg.sensor.cfg.office &&
      null !== this.deviceInfo.mouseCfg.sensor.cfg.office
    ) {
      for (s = 0; s < this.deviceInfo.mouseCfg.sensor.cfg.office.length; s++)
        if (s == e) {
          A = this.deviceInfo.mouseCfg.sensor.cfg.office[s];
          break;
        }
    } else if (
      void 0 !== this.deviceInfo.mouseCfg.sensor.cfg.values &&
      null !== this.deviceInfo.mouseCfg.sensor.cfg.values
    ) {
      if ("3315" == this.deviceInfo.mouseCfg.sensor.type)
        for (
          s = 0;
          s < this.deviceInfo.mouseCfg.sensor.cfg.values[a ? 1 : 0].length &&
          this.deviceInfo.mouseCfg.sensor.cfg.values[a ? 1 : 0][s] != A;
          s++
        );
      else
        for (
          s = 0;
          s < this.deviceInfo.mouseCfg.sensor.cfg.values.length &&
          this.deviceInfo.mouseCfg.sensor.cfg.values[s] != A;
          s++
        );
      A =
        "3315" == this.deviceInfo.mouseCfg.sensor.type && a
          ? s * this.deviceInfo.mouseCfg.sensor.cfg.range[1].step +
            this.deviceInfo.mouseCfg.sensor.cfg.range[1].min
          : s * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step +
            this.deviceInfo.mouseCfg.sensor.cfg.range[0].min;
    } else
      "OM76" == this.deviceInfo.mouseCfg.sensor.type
        ? (A =
            A * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step +
            (0 == a ? this.deviceInfo.mouseCfg.sensor.cfg.range[0].min : 0))
        : "S312" == this.deviceInfo.mouseCfg.sensor.type
          ? (A *= this.deviceInfo.mouseCfg.sensor.cfg.range[0].step)
          : (A = (A + 1) * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step);
    return (
      i && (A *= 2),
      a &&
        ("OM76" == this.deviceInfo.mouseCfg.sensor.type
          ? (A *= 10)
          : "3315" == this.deviceInfo.mouseCfg.sensor.type || (A *= 2)),
      A
    );
  }
  async setMsDPIValue(e, t) {
    let A = await this.getDeviceOnline();
    if (1 == A)
      if ("3955" == this.deviceInfo.mouseCfg.sensor.type) {
        let A = ta.Sensor3955DPI + 6 * e,
          i = Uint8Array.of(0, 0, 0, 0, 0, 0),
          a = this.dpiToEepromValue(t);
        ((i[0] = a.val),
          (i[1] = a.val >> 8),
          (i[2] = a.val),
          (i[3] = a.val >> 8));
        let s = 0;
        ((s = a.val >> 16),
          (i[4] = (s << 2) | (s << 6) | a.dpiEx | (a.dpiEx << 4)),
          (i[4] |= a.dpiEx),
          (i[5] = this.getCrc(i)),
          await this.setDeviceEepromArray(A, i),
          (this.deviceInfo.mouseCfg.dpis[e].value = t));
      } else {
        let A = ta.DPIValue + 4 * e,
          i = Uint8Array.of(0, 0, 0, 0),
          a = this.dpiToEepromValue(t);
        i[0] = a.val;
        let s = 0;
        ((i[1] = a.val),
          (s = a.val >> 8),
          (i[2] = (s << 2) | (s << 6) | a.dpiEx | (a.dpiEx << 4)),
          (i[3] = this.getCrc(i)),
          await this.setDeviceEepromArray(A, i),
          (this.deviceInfo.mouseCfg.dpis[e].x =
            this.deviceInfo.mouseCfg.dpis[e].y =
            this.deviceInfo.mouseCfg.dpis[e].value =
              t));
      }
    return A;
  }
  async setDpiXYValue(e, t, A) {
    let i = await this.getDeviceOnline();
    if (1 == i)
      if ("3955" == this.deviceInfo.mouseCfg.sensor.type) {
        let i = ta.Sensor3955DPI + 6 * e,
          a = Uint8Array.of(0, 0, 0, 0, 0, 0),
          s = this.dpiToEepromValue(t),
          n = this.dpiToEepromValue(A);
        ((a[0] = s.val),
          (a[1] = s.val >> 8),
          (a[2] = n.val),
          (a[3] = n.val >> 8));
        let o = s.val >> 16,
          r = n.val >> 16;
        ((a[4] = (o << 2) | (r << 6) | s.dpiEx | (n.dpiEx << 4)),
          (a[5] = this.getCrc(a)),
          await this.setDeviceEepromArray(i, a),
          (this.deviceInfo.mouseCfg.dpis[e].x = this.deviceInfo.mouseCfg.dpis[
            e
          ].value =
            t),
          (this.deviceInfo.mouseCfg.dpis[e].y = A));
      } else {
        let i = ta.DPIValue + 4 * e,
          a = Uint8Array.of(0, 0, 0, 0),
          s = this.dpiToEepromValue(t),
          n = this.dpiToEepromValue(A);
        ((a[0] = s.val), (a[1] = n.val));
        let o = s.val >> 8,
          r = n.val >> 8;
        ((a[2] = (o << 2) | (r << 6) | s.dpiEx | (n.dpiEx << 4)),
          (a[3] = this.getCrc(a)),
          await this.setDeviceEepromArray(i, a),
          (this.deviceInfo.mouseCfg.dpis[e].x = this.deviceInfo.mouseCfg.dpis[
            e
          ].value =
            t),
          (this.deviceInfo.mouseCfg.dpis[e].y = A));
      }
    return i;
  }
  async updateDeviceParam() {
    ((this.deviceInfo.connectState = aa.Connecting),
      this.flashData.fill(255),
      await this.readDeviceFlash(0, 256),
      "3955" == this.deviceInfo.mouseCfg.sensor.type &&
        (await this.readDeviceFlash(ta.Sensor3955DPI, ta.Sensor3955DPI + 48)));
    let e = 0,
      t = 0;
    for (let A = 0; A < 256; A++) 255 != this.flashData[A] && (t = A);
    for (let A = 0; A < 256; A++) {
      if (255 == this.flashData[A] && 0 == e && A >= t) {
        this.flashEndAddress = t;
        break;
      }
      ((e += this.flashData[A]), 85 == (255 & e) && (e = 0));
    }
    (await this.updateMouseInfo(), await this.getMouseFunctionKeys());
  }
  async readDeviceFlash(e, t) {
    let A = !1,
      i = Uint8Array.of(8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239),
      a = e,
      s = -1,
      n = 0;
    for (; a < t;) {
      if (this.isDestroyed) return !1;
      if (a != s)
        try {
          ((this.sendingFlag = !0), (i[2] = a >> 8), (i[3] = 255 & a));
          let e = t - a > 10 ? 10 : t - a;
          i[4] = e;
          let A = this.getCrc(i);
          ((i[15] = A - this.reportId),
            await this.device.sendReport(this.reportId, i),
            this.sendHIDBufferTimeout(200),
            (s = a));
        } catch (o) {
          console.error(o);
          break;
        }
      if (0 == this.sendingFlag) {
        this.startFlashTimeout();
        let e = !0;
        for (let t = 0; t < 5; t++)
          if (i[t] !== this.receivedData[t]) {
            e = !1;
            break;
          }
        if (e) ((n = 0), (a += 10));
        else {
          if ((n++, n >= 5)) {
            ((A = !1), console.log("Read_Device_Flash error count max"));
            break;
          }
          s = -1;
        }
      } else if (this.sendHIDBufferTimerTimeOut) {
        if ((n++, n >= 5)) {
          ((A = !1), console.log("Read_Device_Flash error count max"));
          break;
        }
        s = -1;
      }
      await this.sleep(1);
    }
    return A;
  }
  getReportRate() {
    return sa;
  }
  getLod() {
    return na[this.deviceInfo.mouseCfg.sensor.type]
      ? na[this.deviceInfo.mouseCfg.sensor.type]
      : na[3950];
  }
  getSleeptime() {
    return la;
  }
  async setSensorAngleTune(e) {
    let t = e;
    (e < 0 && (t += 256),
      (this.deviceInfo.mouseCfg.angleTune = e),
      await this.setDeviceEepromValue(ta.AngleTune, t));
  }
  async setSensorAngleTuneState(e) {
    ((this.deviceInfo.mouseCfg.angleTuneState = e),
      await this.setDeviceEepromValue(ta.AngleTuneState, e));
  }
}