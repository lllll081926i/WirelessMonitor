class od {
  deviceInfo;
  device;
  reportId = 0;
  receivedData = new Uint8Array(0);
  keyBuf = new Uint8Array(0);
  profileBuf = new Uint8Array(0);
  suspendDeviceInfoSync = !1;
  commandTail = Promise.resolve();
  _resolveKeyRead = void 0;
  _resolveBatteryRead = void 0;
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        deviceOpen: !1,
        connectState: Zc.Disconnected,
        online: !1,
        isSleep: !1,
        addr: [],
        info: {
          cid: 1,
          mid: 2,
          type: 1,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
        pairCID: 0,
        pairStatus: 1,
        type: "mouse",
        isWired: !1,
        maxReportRate: 1e3,
        battery: 0,
        batteryOptimizeInit: !1,
        batteryOptimize: !1,
        version: { dongle: "", device: "--" },
        dongleRGBBar: {
          mode: 0,
          color: "rgb(255,0,0)",
          speed: 3,
          brightness: 3,
          time: 1,
          state: !1,
        },
        supportChangeProfile: !1,
        profile: 0,
        isRestoring: !1,
        serveProvider: "yongjiaxin",
        manualPath: "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf",
        groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
        mouseCfg: {
          dpiMin: 50,
          dpiMax: 12e3,
          dpiStep: 50,
          reportRate: 1,
          maxDpiStage: 6,
          enableMaxDpi: 6,
          currentDpi: 2,
          xSpindown: 0,
          ySpindown: 0,
          debounceTime: 8,
          supportLongDistance: !0,
          longDistance: !1,
          defaultLongDistance: !1,
          sensor: {
            cfg: {
              range: [
                { min: 50, max: 26e3, step: 50, DPIex: 0 },
                { min: 26100, max: 52e3, step: 100, DPIex: 17 },
              ],
            },
            type: this.device.productName.includes("Pro") ? "3395" : "3311",
            lod: 1,
            motionSync: !1,
            angle: !1,
            ripple: !1,
            performanceState: 0,
            performance: 6,
            sensorMode: 0,
          },
          dpis: [
            { value: 400, color: "#ff0000" },
            { value: 800, color: "#0000FF" },
            { value: 1600, color: "#00ff00" },
            { value: 3200, color: "#ffff00" },
            { value: 6400, color: "#00ffff" },
            { value: 8e3, color: "#ff00ff" },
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
            { value: ["1", "0x55"] },
          ],
          shortCutKey: [],
          macros: [],
        },
        lodState: !0,
        moveSyncState: !0,
        straightLineState: !0,
        wavyLineState: !0,
        modeState: !0,
      }),
      4097 == this.deviceInfo.info.pid ||
      6657 == this.deviceInfo.info.pid ||
      16780 == this.deviceInfo.info.pid ||
      16965 == this.deviceInfo.info.pid
        ? ((this.deviceInfo.lodState = !1),
          (this.deviceInfo.moveSyncState = !1),
          (this.deviceInfo.straightLineState = !1),
          (this.deviceInfo.wavyLineState = !1),
          (this.deviceInfo.modeState = !1),
          (this.deviceInfo.info.mid = 2),
          (this.deviceInfo.mouseCfg.dpiMax = 12e3),
          (this.deviceInfo.mouseCfg.sensor.type = "3311"))
        : 4099 == this.deviceInfo.info.pid || 6659 == this.deviceInfo.info.pid
          ? ((this.deviceInfo.modeState = !1),
            (this.deviceInfo.maxReportRate = 1e3),
            (this.deviceInfo.info.mid = 3),
            (this.deviceInfo.mouseCfg.dpiMax = 36e3),
            (this.deviceInfo.mouseCfg.sensor.type = "3395"))
          : 4119 == this.deviceInfo.info.pid || 6676 == this.deviceInfo.info.pid
            ? ((this.deviceInfo.manualPath =
                "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2.pdf"),
              (this.deviceInfo.groupsImage = ""),
              (this.deviceInfo.modeState = !1),
              (this.deviceInfo.info.mid = 5),
              (this.deviceInfo.mouseCfg.dpiMax = 36e3),
              (this.deviceInfo.mouseCfg.sensor.type = "3395"))
            : 4120 == this.deviceInfo.info.pid ||
                6677 == this.deviceInfo.info.pid
              ? ((this.deviceInfo.manualPath =
                  "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2.pdf"),
                (this.deviceInfo.groupsImage = ""),
                (this.deviceInfo.lodState = !1),
                (this.deviceInfo.moveSyncState = !1),
                (this.deviceInfo.straightLineState = !1),
                (this.deviceInfo.wavyLineState = !1),
                (this.deviceInfo.modeState = !1),
                (this.deviceInfo.info.mid = 6),
                (this.deviceInfo.mouseCfg.dpiMax = 16e3),
                (this.deviceInfo.mouseCfg.sensor.type = "3315"))
              : 4121 == this.deviceInfo.info.pid ||
                  6678 == this.deviceInfo.info.pid
                ? ((this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2.pdf"),
                  (this.deviceInfo.groupsImage = ""),
                  (this.deviceInfo.lodState = !1),
                  (this.deviceInfo.moveSyncState = !1),
                  (this.deviceInfo.straightLineState = !1),
                  (this.deviceInfo.wavyLineState = !1),
                  (this.deviceInfo.modeState = !1),
                  (this.deviceInfo.info.mid = 7),
                  (this.deviceInfo.mouseCfg.dpiMax = 12e3),
                  (this.deviceInfo.mouseCfg.sensor.type = "3311"))
                : 4106 == this.deviceInfo.info.pid ||
                    6665 == this.deviceInfo.info.pid
                  ? ((this.deviceInfo.manualPath =
                      "https://cdn.vgnclub.com/guide/vgn-dragonflyY2V2.pdf"),
                    (this.deviceInfo.groupsImage =
                      "https://cdn.vgnclub.com/guide/vgn-qq.png"),
                    (this.deviceInfo.modeState = !1),
                    (this.deviceInfo.info.mid = 8),
                    (this.deviceInfo.mouseCfg.dpiMax = 36e3),
                    (this.deviceInfo.mouseCfg.sensor.type = "3395"))
                  : (4107 != this.deviceInfo.info.pid &&
                      6666 != this.deviceInfo.info.pid) ||
                    ((this.deviceInfo.manualPath =
                      "https://cdn.vgnclub.com/guide/vgn-dragonflyY2V2.pdf"),
                    (this.deviceInfo.groupsImage =
                      "https://cdn.vgnclub.com/guide/vgn-qq.png"),
                    (this.deviceInfo.lodState = !1),
                    (this.deviceInfo.moveSyncState = !1),
                    (this.deviceInfo.straightLineState = !1),
                    (this.deviceInfo.wavyLineState = !1),
                    (this.deviceInfo.modeState = !1),
                    (this.deviceInfo.info.mid = 9),
                    (this.deviceInfo.mouseCfg.dpiMax = 16e3),
                    (this.deviceInfo.mouseCfg.sensor.type = "3315")),
      6657 == this.deviceInfo.info.pid ||
      6659 == this.deviceInfo.info.pid ||
      6676 == this.deviceInfo.info.pid ||
      6677 == this.deviceInfo.info.pid ||
      6678 == this.deviceInfo.info.pid ||
      6665 == this.deviceInfo.info.pid ||
      6666 == this.deviceInfo.info.pid
        ? (this.deviceInfo.isWired = !1)
        : (this.deviceInfo.isWired = !0));
  }
  async getDeviceSummary() {
    return this.deviceInfo.isWired
      ? { isWired: this.deviceInfo.isWired }
      : (await this.getBattery(),
        await this.delay(70),
        { battery: this.deviceInfo.battery, isWired: this.deviceInfo.isWired });
  }
  async getDeviceAllData() {
    return (
      !!(await this.getDeviceOnline()) &&
      (await this.getBattery(),
      await this.delay(100),
      await this.getMouseInfo(),
      await this.delay(100),
      await this.getPerformance(),
      await this.delay(100),
      await this.getUserDefineKey(),
      this.deviceInfo.isWired && (this.deviceInfo.battery = null),
      !0)
    );
  }
  async setDeviceAllData(e) {
    const t = e ?? {};
    if (!this.isConfigObject(t)) return !1;
    if (this.hasOwn(t, "mouseCfg") && !this.isConfigObject(t.mouseCfg))
      return !1;
    const A = t.mouseCfg,
      i = this.hasPerformanceConfig(A),
      a = this.hasOwn(A, "keys") || this.hasOwn(A, "shortCutKey"),
      s = this.hasOwn(t, "macros");
    if (!i && !a && !s) return !0;
    let n = null,
      o = null,
      r = null;
    try {
      (s && (r = this.prepareMacroConfig(t.macros)),
        i && (n = this.buildPerformanceConfigBuffer(A)),
        a && (o = this.buildKeyConfigBuffer(A, r?.definitions ?? null)));
    } catch (l) {
      return (
        console.error(
          "Invalid Yongjiaxin device config:",
          this.getConfigErrorMessage(l),
        ),
        !1
      );
    }
    if (!r && !n && !o) return !0;
    this.suspendDeviceInfoSync = !0;
    try {
      if (r) {
        if (!(await this.writeMacroStorage(r.storage))) return !1;
      }
      if (n) {
        const e = await this.sendCmdWithBuffer(this.setPerformance(), n);
        if (this.isHidFailure(e)) return !1;
        ((this.profileBuf = new Uint8Array(n)),
          this.handlePerformance(this.profileBuf));
      }
      if (o) {
        const e = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]),
          t = await this.sendCmdWithBuffer(e, o);
        if (this.isHidFailure(t)) return !1;
        ((this.keyBuf = new Uint8Array(o)), this.handleKeyData(this.keyBuf));
      }
      return (await this.refreshAppliedConfig(!!n, !!o), !0);
    } catch (l) {
      return (
        console.error(
          "Failed to apply Yongjiaxin device config:",
          this.getConfigErrorMessage(l),
        ),
        !1
      );
    } finally {
      ((this.suspendDeviceInfoSync = !1), this.syncDeviceInfo());
    }
  }
  hasPerformanceConfig(e) {
    if (!e) return !1;
    if (
      [
        "reportRate",
        "maxDpiStage",
        "currentDpi",
        "dpis",
        "wheelDirection",
        "debounceTime",
        "sleepTime",
      ].some((t) => this.hasOwn(e, t))
    )
      return !0;
    if (!this.hasOwn(e, "sensor")) return !1;
    const t = e.sensor;
    return (
      !this.isConfigObject(t) ||
      ["lod", "angle", "ripple", "motionSync", "performanceState"].some((e) =>
        this.hasOwn(t, e),
      )
    );
  }
  buildPerformanceConfigBuffer(e) {
    if (this.profileBuf.length < 46)
      throw new Error(
        `performance buffer is not ready: ${this.profileBuf.length}`,
      );
    const t = new Uint8Array(56);
    t.set(this.profileBuf.subarray(0, 56));
    let A = !1;
    if (this.hasOwn(e, "reportRate")) {
      const i = this.readInteger(e.reportRate, "mouseCfg.reportRate", 0, 255),
        a = this.getReportRate();
      if (!Array.isArray(a) || !a.some((e) => Number(e?.value) === i))
        throw new Error(`unsupported mouseCfg.reportRate: ${i}`);
      ((t[2] = i), (A = !0));
    }
    this.hasOwn(e, "maxDpiStage") &&
      ((t[3] = this.readInteger(e.maxDpiStage, "mouseCfg.maxDpiStage", 1, 6)),
      (A = !0));
    const i = t[3] ?? 0;
    if (i < 1 || i > 6) throw new Error(`invalid final max DPI stage: ${i}`);
    if (this.hasOwn(e, "currentDpi")) {
      const a = this.readInteger(e.currentDpi, "mouseCfg.currentDpi", 0, i - 1);
      ((t[4] = a + 1), (A = !0));
    } else {
      const e = t[4] ?? 0;
      if (e < 1 || e > i)
        throw new Error("current DPI stage exceeds max DPI stage: " + (e - 1));
    }
    if (this.hasOwn(e, "dpis")) {
      if (!Array.isArray(e.dpis) || e.dpis.length > 6)
        throw new Error(
          "mouseCfg.dpis must be an array with at most 6 entries",
        );
      const i = Number(this.deviceInfo.mouseCfg.dpiMin ?? 0),
        a = Number(this.deviceInfo.mouseCfg.dpiMax ?? 65535);
      for (let s = 0; s < e.dpis.length; s++) {
        if (!(s in e.dpis)) continue;
        const n = e.dpis[s];
        if (!this.isConfigObject(n))
          throw new Error(`mouseCfg.dpis[${s}] must be an object`);
        if (this.hasOwn(n, "value")) {
          const e = this.readInteger(
              n.value,
              `mouseCfg.dpis[${s}].value`,
              i,
              Math.min(a, 65535),
            ),
            o = nd.numberToLowHightUint8Array(e),
            r = 5 + 2 * s;
          ((t[r] = o[0] ?? 0), (t[r + 1] = o[1] ?? 0), (A = !0));
        }
        if (this.hasOwn(n, "color")) {
          const e = this.readColor(n.color, `mouseCfg.dpis[${s}].color`),
            i = 17 + 3 * s;
          ((t[i] = e[0]), (t[i + 1] = e[1]), (t[i + 2] = e[2]), (A = !0));
        }
      }
    }
    if (
      (this.hasOwn(e, "wheelDirection") &&
        ((t[40] = this.readInteger(
          e.wheelDirection,
          "mouseCfg.wheelDirection",
          0,
          1,
        )),
        (A = !0)),
      this.hasOwn(e, "debounceTime") &&
        ((t[43] = this.readInteger(
          e.debounceTime,
          "mouseCfg.debounceTime",
          0,
          255,
        )),
        (A = !0)),
      this.hasOwn(e, "sleepTime") &&
        ((t[44] = this.readInteger(e.sleepTime, "mouseCfg.sleepTime", 0, 255)),
        (A = !0)),
      this.hasOwn(e, "sensor"))
    ) {
      const i = e.sensor;
      if (!this.isConfigObject(i))
        throw new Error("mouseCfg.sensor must be an object");
      if (this.hasOwn(i, "lod") && !1 !== this.deviceInfo.lodState) {
        const e = this.readInteger(i.lod, "mouseCfg.sensor.lod", 0, 255),
          a = this.getLod();
        if (!Array.isArray(a) || !a.some((t) => Number(t?.value) === e))
          throw new Error(`unsupported mouseCfg.sensor.lod: ${e}`);
        ((t[41] = e), (A = !0));
      }
      (this.hasOwn(i, "angle") &&
        !1 !== this.deviceInfo.straightLineState &&
        ((t[42] = this.setBit(
          t[42] ?? 0,
          0,
          this.readBoolean(i.angle, "mouseCfg.sensor.angle"),
        )),
        (A = !0)),
        this.hasOwn(i, "ripple") &&
          !1 !== this.deviceInfo.wavyLineState &&
          ((t[42] = this.setBit(
            t[42] ?? 0,
            4,
            this.readBoolean(i.ripple, "mouseCfg.sensor.ripple"),
          )),
          (A = !0)),
        this.hasOwn(i, "motionSync") &&
          !1 !== this.deviceInfo.moveSyncState &&
          ((t[42] = this.setBit(
            t[42] ?? 0,
            5,
            this.readBoolean(i.motionSync, "mouseCfg.sensor.motionSync"),
          )),
          (A = !0)),
        this.hasOwn(i, "performanceState") &&
          !1 !== this.deviceInfo.modeState &&
          ((t[45] = this.readBoolean(
            i.performanceState,
            "mouseCfg.sensor.performanceState",
          )
            ? 1
            : 0),
          (A = !0)));
    }
    return A ? t : null;
  }
  buildKeyConfigBuffer(e, t) {
    if (!this.hasOwn(e, "keys"))
      throw new Error("mouseCfg.keys is required when applying shortcut data");
    if (!Array.isArray(e.keys) || e.keys.length > 6)
      throw new Error("mouseCfg.keys must be an array with at most 6 entries");
    if (this.hasOwn(e, "shortCutKey") && !Array.isArray(e.shortCutKey))
      throw new Error("mouseCfg.shortCutKey must be an array");
    if (this.keyBuf.length < 24)
      throw new Error(`key buffer is not ready: ${this.keyBuf.length}`);
    const A = new Uint8Array(56);
    A.set(this.keyBuf.subarray(0, 56));
    let i = !1;
    for (let a = 0; a < e.keys.length; a++) {
      if (!(a in e.keys)) continue;
      const s = this.encodeKeyBinding(a, e.keys[a], e.shortCutKey?.[a], t);
      (A.set(s, 4 * a), (i = !0));
    }
    return i ? A : null;
  }
  encodeKeyBinding(e, t, A, i) {
    const a = Array.isArray(t) ? t : t?.value;
    if (!Array.isArray(a) || a.length < 2)
      throw new Error(`mouseCfg.keys[${e}] must contain [type, param]`);
    const s = this.readKeyType(a[0], `mouseCfg.keys[${e}][0]`),
      n = this.readInteger(a[1], `mouseCfg.keys[${e}][1]`, 0, 65535);
    if (s === Yc.Disable || (s === Yc.MouseKey && 0 === n)) {
      const t = Xc[e];
      if (void 0 === t) throw new Error(`mouse key ${e} cannot be disabled`);
      return new Uint8Array([0, t, 0, 0]);
    }
    if (s === Yc.MouseKey) {
      const e = n <= 255 ? n : (n >>> 8) & 255;
      if (![1, 2, 4, 8, 16].includes(e))
        throw new Error(`unsupported mouse key code: ${n}`);
      return new Uint8Array([32, e, 0, 0]);
    }
    if (s === Yc.DPISwitch) {
      if (256 === n) return new Uint8Array([33, 85, 0, 0]);
      if (512 === n) return new Uint8Array([240, 1, 1, 0]);
      if (768 === n) return new Uint8Array([240, 1, 2, 0]);
      throw new Error(`unsupported DPI key param: ${n}`);
    }
    if (s === Yc.LeftRightRoll) {
      if (256 === n) return new Uint8Array([33, 248, 255, 0]);
      if (512 === n) return new Uint8Array([33, 248, 1, 0]);
      throw new Error(`unsupported horizontal wheel param: ${n}`);
    }
    if (s === Yc.UpDownRoll) {
      if (256 === n) return new Uint8Array([33, 56, 1, 0]);
      if (512 === n) return new Uint8Array([33, 56, 255, 0]);
      throw new Error(`unsupported vertical wheel param: ${n}`);
    }
    if (s === Yc.ShortcutKey) return this.encodeShortcutBinding(e, A);
    if (s === Yc.Macro) {
      const t = this.readInteger(n, `mouseCfg.keys[${e}] macro id`, 1, 32),
        A = i?.get(t);
      if (!A) throw new Error(`macro key ${e} references missing macro ${t}`);
      const a = td[A.mode];
      if (void 0 === a) throw new Error(`unsupported macro mode: ${A.mode}`);
      return new Uint8Array([112, t, A.num, a]);
    }
    throw new Error(`unsupported mouse key function type: ${s}`);
  }
  encodeShortcutBinding(e, t) {
    if (
      !this.isConfigObject(t) ||
      !Array.isArray(t.contexts) ||
      0 === t.contexts.length
    )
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
        i = nd.numberToLowHightUint8Array(A);
      return new Uint8Array([48, i[0] ?? 0, i[1] ?? 0, 0]);
    }
    const A = t.contexts;
    if (
      1 === A.length &&
      0 ===
        this.readInteger(A[0]?.type, `mouseCfg.shortCutKey[${e}] type`, 0, 1)
    ) {
      const t = this.readInteger(
          A[0]?.value,
          `mouseCfg.shortCutKey[${e}] modifier`,
          0,
          255,
        ),
        i = $c[t];
      if (void 0 === i)
        throw new Error(`unknown modifier for mouse key ${e}: ${t}`);
      return new Uint8Array([16, 0, i, 0]);
    }
    let i = 0;
    for (let n = 0; n < A.length - 1; n++) {
      const t = A[n],
        a = this.readInteger(
          t?.type,
          `mouseCfg.shortCutKey[${e}].contexts[${n}].type`,
          0,
          1,
        ),
        s = this.readInteger(
          t?.value,
          `mouseCfg.shortCutKey[${e}].contexts[${n}].value`,
          0,
          255,
        );
      if (0 !== a || ![1, 2, 4, 8].includes(s))
        throw new Error(
          `invalid modifier at mouseCfg.shortCutKey[${e}].contexts[${n}]`,
        );
      i |= s;
    }
    const a = A[A.length - 1];
    if (
      1 !==
      this.readInteger(a?.type, `mouseCfg.shortCutKey[${e}] key type`, 0, 1)
    )
      throw new Error(`mouse shortcut ${e} must end with a keyboard key`);
    const s = this.readInteger(
      a?.value,
      `mouseCfg.shortCutKey[${e}] key code`,
      1,
      255,
    );
    return new Uint8Array([16, i, s, 0]);
  }
  prepareMacroConfig(e) {
    if (!Array.isArray(e) || e.length > 32)
      throw new Error("config.macros must be an array with at most 32 entries");
    const t = new Map(),
      A = e.map((e, A) => {
        if (!this.isConfigObject(e) || !Array.isArray(e.content))
          throw new Error(`config.macros[${A}] is invalid`);
        const i = this.readInteger(e.id, `config.macros[${A}].id`, 1, 32),
          a = this.readInteger(e.mode, `config.macros[${A}].mode`, 0, 3),
          s = this.readInteger(e.num, `config.macros[${A}].num`, 1, 255);
        if (t.has(i)) throw new Error(`duplicate macro id: ${i}`);
        if (void 0 === td[a]) throw new Error(`unsupported macro mode: ${a}`);
        return (t.set(i, { mode: a, num: s }), { Events: e.content });
      }),
      i = this.buildMacroStorage(A);
    if (!i)
      throw new Error("config.macros cannot be encoded for Yongjiaxin storage");
    return { storage: i, definitions: t };
  }
  async refreshAppliedConfig(e, t) {
    if (e) {
      await this.delay(50);
      const e = await this.getPerformance();
      if (this.isHidFailure(e))
        throw new Error("failed to read back performance config");
      await this.delay(100);
    }
    if (t) {
      const e = await this.getUserDefineKey();
      if (this.isHidFailure(e))
        throw new Error("failed to read back key config");
      await this.delay(50);
    }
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
  readColor(e, t) {
    if ("string" != typeof e || !/^#?[0-9a-f]{6}$/i.test(e))
      throw new Error(`${t} must be a 6-digit hex color`);
    const A = nd.colorhexToBuffer(e);
    if (
      3 !== A.length ||
      A.some((e) => !Number.isInteger(e) || e < 0 || e > 255)
    )
      throw new Error(`${t} cannot be encoded`);
    return [A[0], A[1], A[2]];
  }
  setBit(e, t, A) {
    return A ? e | (1 << t) : e & ~(1 << t);
  }
  isHidFailure(e) {
    return !1 === e || e instanceof Uint8Array;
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
  async getDeviceInfo() {
    return this.getDeviceAllData();
  }
  async getDeviceOnline() {
    const e = new Uint8Array([jc.MouseOnline, 0, 0, 0, 0, 0, 0]);
    return (
      await this.sendCmd(e),
      await this.delay(30),
      6657 == this.deviceInfo.info.pid ||
      6659 == this.deviceInfo.info.pid ||
      16965 == this.deviceInfo.info.pid ||
      6666 == this.deviceInfo.info.pid ||
      6665 == this.deviceInfo.info.pid ||
      6676 == this.deviceInfo.info.pid ||
      6678 == this.deviceInfo.info.pid ||
      6677 == this.deviceInfo.info.pid
        ? this.deviceInfo.online
        : ((this.deviceInfo.online = !0), !0)
    );
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async getPerformance() {
    const e = new Uint8Array([jc.GetPerformance, 0, 0, 0, 0, 0, 0]);
    return this.sendCmd(e);
  }
  async getMouseInfo() {
    const e = new Uint8Array([jc.DeviceInfo, 0, 0, 0, 0, 0, 0]);
    await this.sendCmd(e);
  }
  handlePerformance(e) {
    ((this.deviceInfo.mouseCfg.reportRate = e[2]),
      (this.deviceInfo.mouseCfg.maxDpiStage = e[3]),
      (this.deviceInfo.mouseCfg.currentDpi = e[4] - 1),
      (this.deviceInfo.mouseCfg.wheelDirection = e[40]),
      (this.deviceInfo.mouseCfg.sensor.lod = e[41]),
      (this.deviceInfo.mouseCfg.sensor.angle = !!(1 & e[42])),
      (this.deviceInfo.mouseCfg.sensor.ripple = !!(16 & e[42])),
      (this.deviceInfo.mouseCfg.sensor.motionSync = !!(32 & e[42])),
      (this.deviceInfo.mouseCfg.debounceTime = e[43]),
      (this.deviceInfo.mouseCfg.sleepTime = e[44]),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 1 == e[45] ? 1 : 0));
    for (let t = 0; t < this.deviceInfo.mouseCfg.maxDpiStage; t++)
      this.deviceInfo.mouseCfg.dpis[t].value = nd.lowHighByteToNumber(
        e[5 + 2 * t],
        e[5 + 2 * t + 1],
      );
  }
  syncDeviceInfo() {
    if (this.suspendDeviceInfoSync) return;
    let e = xe().deviceInfo;
    (null == e ||
      (e.info.vid == this.deviceInfo.info.vid &&
        e.info.pid == this.deviceInfo.info.pid)) &&
      xe().setDeviceInfo(this.deviceInfo);
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async getBattery() {
    const e = new Uint8Array([jc.GetBattery, 0, 0, 0, 0, 0, 0]);
    let t;
    const A = new Promise((e) => {
      ((t = e), (this._resolveBatteryRead = e));
    });
    try {
      (await this.sendCmd(e), await Promise.race([A, this.delay(1e3)]));
    } finally {
      this._resolveBatteryRead === t && (this._resolveBatteryRead = void 0);
    }
  }
  async getDeviceStatus() {
    const e = new Uint8Array([jc.GetDeviceStatus, 0, 0, 0, 0, 0, 0]);
    await this.sendCmd(e);
  }
  async getDefaultKey() {
    const e = new Uint8Array([jc.GetDefaultKeyMatrix, 0, 0, 0, 0, 0, 0]);
    await this.sendCmd(e);
  }
  async getUserDefineKey() {
    await this.enqueue(() => this._readKeys());
  }
  enqueue(e) {
    const t = this.commandTail.then(e);
    return (
      (this.commandTail = t.then(
        () => {},
        () => {},
      )),
      t
    );
  }
  async _readKeys() {
    const e = new Promise((e) => {
        this._resolveKeyRead = e;
      }),
      t = new Uint8Array([jc.GetUseKeyMatrix, 0, 0, 0, 0, 0, 0]);
    (await this.sendCmd(t),
      await Promise.race([e, new Promise((e) => setTimeout(e, 1e3))]),
      await this.delay(20));
  }
  async ensureKeyBuffered() {
    this.keyBuf.length < 24 && (await this._readKeys());
  }
  async setMsKeyFunction(e, t) {
    return this.enqueue(async () => {
      (await this.delay(30), await this.ensureKeyBuffered());
      const A = 4 * e,
        i = Uint8Array.from(this.keyBuf);
      if (t.type == Yc.FireKey);
      else if (t.type == Yc.MouseKey) i.set([32, t.param >> 8, 0, 0], A);
      else {
        if (t.type == Yc.ShortcutKey) return !0;
        if (t.type == Yc.DPISwitch)
          256 == t.param
            ? i.set([33, 85, 0, 0], A)
            : 512 == t.param
              ? i.set([240, 1, 1, 0], A)
              : i.set([240, 1, 2, 0], A);
        else if (t.type == Yc.LeftRightRoll)
          256 == t.param
            ? i.set([33, 248, 255, 0], A)
            : i.set([33, 248, 1, 0], A);
        else if (t.type == Yc.UpDownRoll)
          256 == t.param
            ? i.set([33, 56, 1, 0], A)
            : i.set([33, 56, 255, 0], A);
        else if (t.type == Yc.Macro)
          i.set([112, t.param, t.loopNumber, td[t.loopType]], A);
        else if (t.type == Yc.Disable) {
          const t = Xc[e];
          i.set([0, t, 0, 0], A);
        }
      }
      const a = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
      (await this.sendCmdWithBuffer(a, i),
        await this.delay(50),
        await this._readKeys());
    });
  }
  async setMsMultimedia(e, t) {
    return this.enqueue(async () => {
      await this.ensureKeyBuffered();
      const A = 4 * e,
        i = Uint8Array.from(this.keyBuf),
        a = nd.numberToLowHightUint8Array(t);
      i.set([48, a[0], a[1], 0], A);
      const s = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
      (await this.sendCmdWithBuffer(s, i),
        await this.delay(50),
        await this._readKeys());
    });
  }
  async setMsShortcutKey(e, t) {
    return this.enqueue(async () => {
      await this.ensureKeyBuffered();
      const A = 4 * e,
        i = Uint8Array.from(this.keyBuf);
      let a = 0;
      if (t.length > 1)
        for (let e = 0; e < t.length - 1; e++)
          (8 == t[e].value && (a |= 8),
            1 == t[e].value && (a |= 1),
            4 == t[e].value && (a |= 4),
            2 == t[e].value && (a |= 2));
      let s = t[t.length - 1].value;
      if (1 === t.length && 0 === t[0].type) {
        const e = $c[t[0].value];
        if (void 0 === e)
          return void console.error("Unknown modifier:", t[0].value);
        ((a = 0), (s = e));
      }
      i.set([16, a, s, 0], A);
      const n = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
      (await this.sendCmdWithBuffer(n, i),
        await this.delay(50),
        await this._readKeys());
    });
  }
  async setDeviceProfile() {}
  async setMsKeyFunctionProfile(e, t) {
    return this.enqueue(async () => {
      await this.ensureKeyBuffered();
      const A = 4 * e,
        i = Uint8Array.from(this.keyBuf);
      i.set([39, t.param, 0, 0], A);
      const a = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
      (await this.sendCmdWithBuffer(a, i),
        await this.delay(50),
        await this._readKeys());
    });
  }
  async setMsReportRate(e) {
    this.profileBuf[2] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsLOD(e) {
    this.profileBuf[41] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsRipple(e) {
    let t = this.profileBuf[42];
    ((t ^= 16), (this.profileBuf[42] = t));
    const A = this.setPerformance();
    await this.sendCmdWithBuffer(A, this.profileBuf);
  }
  async setMsAngle(e) {
    let t = this.profileBuf[42];
    ((t ^= 1), (this.profileBuf[42] = t));
    const A = this.setPerformance();
    await this.sendCmdWithBuffer(A, this.profileBuf);
  }
  async setMsMotionSync(e) {
    let t = this.profileBuf[42];
    ((t ^= 32), (this.profileBuf[42] = t));
    const A = this.setPerformance();
    await this.sendCmdWithBuffer(A, this.profileBuf);
  }
  async setMsPerformanceState(e) {
    this.profileBuf[45] = 0 === this.profileBuf[45] ? 1 : 0;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsDebounceTime(e) {
    this.profileBuf[43] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsLightOffTime(e) {
    this.profileBuf[44] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsCurrentDPI(e) {
    (await this.delay(30), (this.profileBuf[4] = e + 1));
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setMsDPIValue(e, t) {
    const A = nd.numberToLowHightUint8Array(t),
      i = 5 + 2 * e;
    ((this.profileBuf[i] = A[0]), (this.profileBuf[i + 1] = A[1]));
    const a = this.setPerformance();
    await this.sendCmdWithBuffer(a, this.profileBuf);
  }
  async setMsDPIColor(e, t) {
    const A = nd.colorhexToBuffer(t),
      i = 17 + 3 * e;
    ((this.profileBuf[i] = A[0]),
      (this.profileBuf[i + 1] = A[1]),
      (this.profileBuf[i + 2] = A[2]));
    const a = this.setPerformance();
    await this.sendCmdWithBuffer(a, this.profileBuf);
  }
  async setMsMaxDPI(e) {
    this.profileBuf[3] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  async setWheelDirection(e) {
    this.profileBuf[40] = e;
    const t = this.setPerformance();
    await this.sendCmdWithBuffer(t, this.profileBuf);
  }
  setPerformance() {
    return new Uint8Array([jc.SetPerformance, 0, 0, 46, 1, 1, 0]);
  }
  stopRead() {
    this.device && (this.device.oninputreport = null);
  }
  readHidBuffer() {
    this.device &&
      (this.device.oninputreport = async (e) => {
        const t = new Uint8Array(e.data.buffer);
        this.receivedData = t.slice(8, 64);
        switch (t[1]) {
          case jc.GetBattery:
            if (
              (1 === this.receivedData[1]
                ? ((this.deviceInfo.isWired = !0),
                  (this.deviceInfo.battery = null))
                : ((this.deviceInfo.isWired = !1),
                  (this.deviceInfo.battery = this.receivedData[0])),
              this._resolveBatteryRead)
            ) {
              const e = this._resolveBatteryRead;
              ((this._resolveBatteryRead = void 0), e());
            }
            break;
          case jc.DeviceInfo:
            this.deviceInfo.version.device = this.receivedData
              .slice(15, 18)
              .map((e) => String.fromCharCode(e))
              .join("");
            break;
          case jc.GetDefaultKeyMatrix:
            break;
          case jc.GetUseKeyMatrix:
            if (
              ((this.keyBuf = this.receivedData),
              this.handleKeyData(this.keyBuf),
              this._resolveKeyRead)
            ) {
              const e = this._resolveKeyRead;
              ((this._resolveKeyRead = void 0), e());
            }
            break;
          case jc.GetPerformance:
          case jc.SetPerformance:
            ((this.profileBuf = this.receivedData),
              this.handlePerformance(this.profileBuf));
            break;
          case 250:
            switch (this.receivedData[0]) {
              case 16:
                const e = this.receivedData[1];
                if (void 0 === e) break;
                ((this.profileBuf[4] = e),
                  (this.deviceInfo.mouseCfg.currentDpi = e - 1));
                break;
              case 208:
                ((this.deviceInfo.battery = this.receivedData[1]),
                  1 == this.receivedData[2] &&
                    (this.deviceInfo.battery = null));
            }
            break;
          case jc.MouseOnline:
            (6657 != this.deviceInfo.info.pid &&
              6659 != this.deviceInfo.info.pid &&
              16965 != this.deviceInfo.info.pid &&
              6666 != this.deviceInfo.info.pid &&
              6665 != this.deviceInfo.info.pid &&
              6676 != this.deviceInfo.info.pid &&
              6678 != this.deviceInfo.info.pid &&
              6677 != this.deviceInfo.info.pid) ||
              (1 == this.receivedData[0] || 0 == this.receivedData[0]
                ? ((this.deviceInfo.online = !1),
                  (this.deviceInfo.isSleep = !0))
                : ((this.deviceInfo.online = !0),
                  (this.deviceInfo.isSleep = !1)));
        }
        this.syncDeviceInfo();
      });
  }
  handleKeyData(e) {
    for (let t = 0; t < 6; t++) {
      const A = 4 * t;
      if (A + 3 >= e.length) break;
      const i = e[A],
        a = e[A + 1],
        s = e[A + 2];
      if (
        (e[A + 3],
        (this.deviceInfo.mouseCfg.shortCutKey[t] = {
          isMedia: !1,
          contexts: [],
        }),
        (this.deviceInfo.mouseCfg.macros[t] = {
          name: "",
          contexts: [],
          cycleTimes: 0,
        }),
        32 === i)
      )
        this.deviceInfo.mouseCfg.keys[t] = ["1", Jc[a]];
      else if (33 === i)
        if (56 === a)
          switch (s) {
            case 1:
              this.deviceInfo.mouseCfg.keys[t] = ["b", "0x0100"];
              break;
            case 255:
              this.deviceInfo.mouseCfg.keys[t] = ["b", "0x0200"];
          }
        else
          this.deviceInfo.mouseCfg.keys[t] =
            85 === a
              ? ["2", "0x0100"]
              : 170 === a
                ? ["2", "0x0200"]
                : 248 === a
                  ? 255 === s
                    ? ["3", "0x0100"]
                    : ["3", "0x0200"]
                  : ["2", "0x0000"];
      else if (16 === i)
        if (
          ((this.deviceInfo.mouseCfg.keys[t] = ["5", "0x0000"]),
          (this.deviceInfo.mouseCfg.shortCutKey[t] = {
            isMedia: !1,
            contexts: [{ type: 1, value: s }],
          }),
          0 !== a)
        ) {
          let e = [],
            A = 15 & a;
          (1 & A && e.push({ type: 0, value: 1 }),
            2 & A && e.push({ type: 0, value: 2 }),
            4 & A && e.push({ type: 0, value: 4 }),
            8 & A && e.push({ type: 0, value: 8 }),
            e.push({ type: 1, value: s }),
            (this.deviceInfo.mouseCfg.shortCutKey[t] = {
              isMedia: !1,
              contexts: e,
            }));
        } else {
          const e = ed[s];
          this.deviceInfo.mouseCfg.shortCutKey[t] =
            void 0 !== e
              ? { isMedia: !1, contexts: [{ type: 0, value: e }] }
              : { isMedia: !1, contexts: [{ type: 1, value: s }] };
        }
      else
        48 === i
          ? ((this.deviceInfo.mouseCfg.keys[t] = ["5", "0x0000"]),
            (this.deviceInfo.mouseCfg.shortCutKey[t] = {
              isMedia: !0,
              contexts: [{ type: "2", value: _c(a, s) }],
            }))
          : 112 === i
            ? (this.deviceInfo.mouseCfg.keys[t] = ["6", a])
            : 240 === i && 1 === a
              ? 1 === s
                ? (this.deviceInfo.mouseCfg.keys[t] = ["2", "0x0200"])
                : 2 === s &&
                  (this.deviceInfo.mouseCfg.keys[t] = ["2", "0x0300"])
              : 0 == i && (this.deviceInfo.mouseCfg.keys[t] = ["1", "0x00"]);
    }
  }
  async readMacro() {
    const e = new Uint8Array([jc.GetMacro, 0, 0, 0, 0, 0, 0]);
    await this.sendCmd(e);
  }
  async sendCmd(e) {
    let t = new Uint8Array(e.length + 1);
    for (t[0] = 85, t.set(e, 1); t.length < 64;) t = new Uint8Array([...t, 0]);
    return this.sendHidBuffer(t);
  }
  async sendCmdWithBuffer(e, t) {
    let A = new Uint8Array(e.length + 1);
    ((A[0] = 85), A.set(e, 1));
    for (var i = 0; i < t.length; i++) A = new Uint8Array([...A, t[i]]);
    for (; A.length < 64;) A = new Uint8Array([...A, 0]);
    return this.sendHidBuffer(A);
  }
  async sendHidBuffer(e) {
    this.device.opened || (await this.device.open());
    try {
      await this.device.sendReport(this.reportId, e);
    } catch (t) {
      return (console.error("Failed to write report:", t), new Uint8Array(64));
    }
  }
  async deviceRestore() {
    const e = new Uint8Array([
        32, 1, 0, 0, 32, 2, 0, 0, 32, 4, 0, 0, 32, 8, 0, 0, 32, 16, 0, 0, 33,
        85, 0, 0, 33, 56, 1, 0, 33, 56, 255, 0,
      ]),
      t = new Uint8Array([jc.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
    (await this.sendCmdWithBuffer(t, e), await this.delay(50));
    const A = nd.numberToLowHightUint8Array(this.deviceInfo.mouseCfg.dpiMax),
      i = new Uint8Array([
        0,
        1,
        4,
        6,
        2,
        144,
        1,
        32,
        3,
        64,
        6,
        128,
        12,
        0,
        25,
        A[0],
        A[1],
        144,
        101,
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
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        33,
        8,
        3,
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
      ]),
      a = this.setPerformance();
    (await this.sendCmdWithBuffer(a, i),
      await this.delay(100),
      await this.getDeviceInfo());
  }
  async setMacro(e, t) {
    const A = this.buildMacroStorage(e);
    return A
      ? this.writeMacroStorage(A)
      : (console.error("Invalid Yongjiaxin macro data"), !1);
  }
  async writeMacroStorage(e) {
    try {
      await this.delay(50);
      let t = 0,
        A = 0;
      for (; A < e.length;) {
        const i = Math.min(56, e.length - A),
          a = nd.numberToLowHightUint8Array(t),
          s = a[0] ?? 0,
          n = a[1] ?? 0;
        if (
          (await this.sendCmd(
            new Uint8Array([
              jc.SetMacro,
              0,
              0,
              i,
              s,
              n,
              0,
              ...e.slice(A, A + i),
            ]),
          )) instanceof Uint8Array
        )
          return !1;
        ((t += i), (A += i));
      }
      return !(
        (await this.sendCmd(
          new Uint8Array([jc.SaveMacro, 165, 5, 0, 0, 0, 5]),
        )) instanceof Uint8Array
      );
    } catch (t) {
      return (console.error("Failed to write Yongjiaxin macro data:", t), !1);
    }
  }
  async setMsMacro(e, t) {
    const A = Array.isArray(e) ? e : [e];
    return (
      !A.some((e) => !Array.isArray(e?.content)) &&
      this.setMacro(
        A.map((e) => ({ Events: e.content })),
        t,
      )
    );
  }
  buildMacroStorage(e) {
    const t = Array.isArray(e) ? e : [e];
    if (t.length > 32) return null;
    const A = [];
    let i = 0;
    for (const l of t) {
      if (!Array.isArray(l?.Events)) return null;
      const e = l.Events.map((e, t, A) =>
        this.createMacroAction(e, t === A.length - 1),
      );
      if (e.some((e) => !e)) return null;
      const t = new Uint8Array(4 * e.length);
      (e.forEach((e, A) => t.set(e, 4 * A)), A.push(t), (i += t.length));
    }
    if (64 + i > 4096) return null;
    const a = new Uint8Array(64),
      s = new Uint8Array(i);
    let n = 64,
      o = 0;
    A.forEach((e, t) => {
      0 !== e.length &&
        (a.set(nd.numberToLowHightUint8Array(n), 2 * t),
        s.set(e, o),
        (n += e.length),
        (o += e.length));
    });
    const r = new Uint8Array(64 + i);
    return (r.set(a), r.set(s, 64), r);
  }
  createMacroAction(e, t) {
    const A = Number(e?.deviceType),
      i = Number(e?.keyStatus),
      a = Number(e?.delay);
    if (
      ![1, 2].includes(A) ||
      ![0, 1].includes(i) ||
      !Number.isInteger(a) ||
      a < 0 ||
      a > 65535
    )
      return null;
    let s, n;
    if (1 === A) {
      const t = Number(e?.winValue),
        A = Number(e?.value);
      if (((n = Number.isInteger(t) ? t : (Oc.get(A) ?? -1)), n < 1 || n > 255))
        return null;
      const i = ed[n];
      void 0 !== i ? ((s = Ad.ModifyKey), (n = i)) : (s = Ad.Keyboard);
    } else {
      const t = zc[Number(e?.value)];
      if (void 0 === t) return null;
      ((n = t), (s = Ad.MouseButton));
    }
    return new Uint8Array([
      255 & a,
      (a >>> 8) & 255,
      (63 & s) | (1 === i ? 64 : 0) | (t ? 128 : 0),
      n,
    ]);
  }
  getReportRate() {
    let e = "one";
    return (
      (16780 != this.device.productId &&
        4097 != this.device.productId &&
        4099 != this.device.productId &&
        16450 != this.device.productId &&
        4106 != this.device.productId &&
        4107 != this.device.productId &&
        4119 != this.device.productId &&
        4121 != this.device.productId &&
        4120 != this.device.productId) ||
        (e = "two"),
      id[e] ? id[e] : id.one
    );
  }
  getLod() {
    return ad[this.deviceInfo.mouseCfg.sensor.type]
      ? ad[this.deviceInfo.mouseCfg.sensor.type]
      : ad[3395];
  }
  getSleeptime() {
    return sd;
  }
}