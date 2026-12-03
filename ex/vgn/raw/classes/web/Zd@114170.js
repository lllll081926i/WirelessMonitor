class Zd {
  deviceInfo;
  device;
  reportId = 32;
  packSize = 56;
  receivedData = new Uint8Array(0);
  keyBuf = new Uint8Array(0);
  dpiBuf = new Uint8Array(0);
  mouseCfgBuf = new Uint8Array(0);
  macroBuf = new Uint8Array(0);
  constructor(e) {
    ((this.device = e),
      (Xe().macroModeSupport = !1),
      (this.deviceInfo = {
        groupsImage:
          "https://cdn.vgnclub.com/vgn/driver/DragonflyKing/VGN_qtw_qq.png",
        deviceOpen: !1,
        connectState: Ud.Disconnected,
        online: !1,
        addr: [],
        info: {
          cid: 1,
          mid: 1,
          type: 5,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
        pairCID: 0,
        pairStatus: 1,
        manualPath: "https://cdn.vgnclub.com/guide/vgn-dragonflyKing.pdf",
        type: "mouse",
        isWired: !1,
        maxReportRate: 8e3,
        supportPair: !1,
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
        },
        supportChangeProfile: !1,
        profile: void 0,
        profileList: [{ value: 0, name: "profileName.default1" }],
        isRestoring: !1,
        serveProvider: "fangge",
        mouseCfg: {
          dpiMin: 50,
          dpiMax: 42e3,
          dpiStep: 50,
          reportRate: 1,
          maxDpiStage: 7,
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
                { min: 50, max: 42e3, step: 50, DPIex: 0 },
                { min: 26100, max: 52e3, step: 100, DPIex: 17 },
              ],
            },
            type: "3950",
            lod: 1,
            motionSync: !1,
            angle: !1,
            ripple: !1,
            performanceState: 0,
            performance: 6,
            sensorMode: 0,
          },
          dpis: [
            { value: 800, color: "#ff0000" },
            { value: 1600, color: "#00FF00" },
            { value: 2400, color: "#0000ff" },
            { value: 3200, color: "#ff00ff" },
            { value: 6400, color: "#ffff00" },
            { value: 3e4, color: "#00ffff" },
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
      }));
  }
  async getDeviceInfo() {
    (await this.getMouseCfg(), await this.delay(100));
    const e = new Uint8Array([Qd.DeviceInfo]);
    (await this.sendCmd(e),
      await this.delay(100),
      await this.getMouseDpi(),
      await this.delay(100),
      await this.getMouseKey(),
      this.deviceInfo.isWired ||
        (await this.delay(30),
        await this.sendCmd(new Uint8Array([Qd.DongleDeviceInfo])),
        await this.delay(50)),
      "3.2.9" != this.deviceInfo.version.device &&
        (Xe().macroModeSupport = !0));
  }
  async getMouseDpi() {
    const e = new Uint8Array(56);
    ((e[0] = Qd.GetUserDPI), await this.sendCmd(e));
  }
  handleDpiData(e) {
    ((this.deviceInfo.mouseCfg.maxDpiStage = e[1]),
      (this.deviceInfo.mouseCfg.currentDpi = e[2] - 1));
    for (let t = 0; t < e[1]; t++)
      this.deviceInfo.mouseCfg.dpis[t].value = Yd.lowHighByteToNumber(
        e[3 + 7 * t],
        e[3 + 7 * t + 1],
      );
  }
  async getMouseCfg() {
    const e = new Uint8Array(40);
    ((e[0] = Qd.GetUserMouseConfig), await this.sendCmd(e));
  }
  handleCfgData(e) {
    ((this.deviceInfo.battery = e[9]),
      (this.deviceInfo.mouseCfg.sensor.lod = e[13]),
      (this.deviceInfo.isWired = !(2 & e[8])),
      (this.deviceInfo.mouseCfg.reportRate = this.deviceInfo.isWired
        ? e[1]
        : e[3]),
      (this.deviceInfo.mouseCfg.sensor.motionSync = !!(4 & e[12])),
      (this.deviceInfo.mouseCfg.sensor.angle = !!(2 & e[12])),
      (this.deviceInfo.mouseCfg.sensor.ripple = !!(1 & e[12])),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 8 & e[12] ? 1 : 0),
      (this.deviceInfo.mouseCfg.sleepTime = e[11]),
      (this.deviceInfo.mouseCfg.debounceTime = e[7]));
  }
  async getMouseKey() {
    const e = new Uint8Array(56);
    ((e[0] = Qd.GetKeyMatrix), (e[1] = 0), (e[2] = 6), (e[3] = 0));
    for (let t = 0; t < 6; t++) {
      let A = 4 + 4 * t;
      ((e[A] = 0), (e[A + 1] = t + 1), (e[A + 2] = 0), (e[A + 3] = 0));
    }
    await this.sendCmd(e);
  }
  handleKeyData(e) {
    for (let t = 0; t < 6; t++) {
      let A = 4 + 4 * t + 1,
        i = e[A],
        a = e[A + 1],
        s = e[A + 2];
      if (0 != i)
        if (
          ((this.deviceInfo.mouseCfg.shortCutKey[t] = {
            isMedia: !1,
            contexts: [],
          }),
          (this.deviceInfo.mouseCfg.macros[t] = {
            name: "",
            contexts: [],
            cycleTimes: 0,
          }),
          Nd.hasOwnProperty(a) && 0 == s)
        )
          this.deviceInfo.mouseCfg.keys[i - 1] = ["1", Nd[a]];
        else if (Ld.hasOwnProperty(a))
          ((this.deviceInfo.mouseCfg.keys[i - 1] = ["5", "0x0000"]),
            (this.deviceInfo.mouseCfg.shortCutKey[i - 1] = {
              isMedia: !0,
              contexts: [{ type: "2", value: Ld[a] }],
            }));
        else {
          let e = !0;
          switch (a) {
            case 214:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["2", "0x0100"];
              break;
            case 221:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["2", "0x0200"];
              break;
            case 222:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["2", "0x0300"];
              break;
            case 219:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["3", "0x0100"];
              break;
            case 220:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["3", "0x0200"];
              break;
            case 218:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["b", "0x0100"];
              break;
            case 217:
              this.deviceInfo.mouseCfg.keys[i - 1] = ["b", "0x0200"];
              break;
            default:
              e = !1;
          }
          if (!e)
            if (
              ((this.deviceInfo.mouseCfg.keys[i - 1] = ["5", "0x0000"]), 0 == s)
            )
              this.deviceInfo.mouseCfg.shortCutKey[i - 1] = {
                isMedia: !1,
                contexts: [{ type: 1, value: a }],
              };
            else if (119 == s) this.deviceInfo.mouseCfg.keys[i - 1] = ["6", a];
            else {
              let e = [],
                t = 15 & s;
              (1 & t && e.push({ type: 0, value: 1 }),
                2 & t && e.push({ type: 0, value: 2 }),
                4 & t && e.push({ type: 0, value: 4 }),
                8 & t && e.push({ type: 0, value: 8 }),
                e.push({ type: 1, value: a }),
                (this.deviceInfo.mouseCfg.shortCutKey[i - 1] = {
                  isMedia: !1,
                  contexts: e,
                }));
            }
        }
    }
  }
  async setMsKeyFunction(e, t) {
    const A = new Uint8Array([Qd.SetKeyMatrix, 0, 1, 0, 0, e + 1, 0, 0]);
    if (t.type == Fd.FireKey);
    else if (t.type == Fd.Macro)
      ((A[7] = 119),
        (A[6] = t.param),
        "3.2.9" != this.deviceInfo.version.device &&
          (await this.SetMacroLoopType(e, t), await this.delay(50)));
    else if (t.type == Fd.Disable) A[6] = 1;
    else if (t.type == Fd.MouseKey) {
      const e = t.param;
      if (!Pd.hasOwnProperty(t.param))
        return (
          console.warn(`Key parameter ${t.param} not found in MsKeyMap`),
          !1
        );
      A[6] = Pd[e];
    } else {
      if (t.type == Fd.ShortcutKey) return !0;
      t.type == Fd.DPISwitch
        ? 256 == t.param
          ? (A[6] = 214)
          : 512 == t.param
            ? (A[6] = 221)
            : (A[6] = 222)
        : t.type == Fd.LeftRightRoll
          ? 256 == t.param
            ? (A[6] = 219)
            : (A[6] = 220)
          : t.type == Fd.UpDownRoll &&
            (256 == t.param ? (A[6] = 218) : (A[6] = 217));
    }
    (await this.sendCmd(A), await this.delay(40));
  }
  async SetMacroLoopType(e, t) {
    let A = 0,
      i = 0;
    switch (t.loopType) {
      case 0:
        A = 2;
        break;
      case 1:
        A = 3;
        break;
      case 2:
        A = 4;
        break;
      case 3:
        ((A = 1), (i = t.loopNumber));
    }
    const a = new Uint8Array([
      Qd.SetMacroLoopType,
      0,
      1,
      0,
      0,
      e + 1,
      t.param,
      119,
      A,
      i,
      0,
      0,
    ]);
    await this.sendCmd(a);
  }
  async setMsMultimedia(e, t) {
    const A = new Uint8Array([Qd.SetKeyMatrix, 0, 1, 0, 0, e + 1, 0, 0]);
    let i = t;
    if (
      ((i = "0x" + i.toString(16).toUpperCase().padStart(4, "0")),
      !Kd.hasOwnProperty(i))
    )
      return (
        console.warn(
          `Key parameter ${keyFunction.param} not found in MsKeyMap`,
        ),
        !1
      );
    ((A[6] = Kd[i]), await this.sendCmd(A));
  }
  async setMsShortcutKey(e, t) {
    const A = new Uint8Array([Qd.SetKeyMatrix, 0, 1, 0, 0, e + 1, 0, 0]);
    let i = 128;
    if (t.length > 1)
      for (let a = 0; a < t.length - 1; a++)
        (8 == t[a].value && (i |= 8),
          1 == t[a].value && (i |= 1),
          4 == t[a].value && (i |= 4),
          2 == t[a].value && (i |= 2));
    ((A[6] = t[t.length - 1].value), (A[7] = i), await this.sendCmd(A));
  }
  async setMsKeyFunctionProfile(e, t) {
    const A = 4 * e;
    this.keyBuf.set([39, t.param, 0, 0], A);
    const i = new Uint8Array([Qd.SetUseKeyMatrix, 0, 0, 32, 0, 0, 0]);
    (await this.sendCmdWithBuffer(i, this.keyBuf),
      await this.getUserDefineKey());
  }
  async setMsReportRate(e) {
    (this.deviceInfo.isWired
      ? (this.mouseCfgBuf[1] = e)
      : (this.mouseCfgBuf[3] = e),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsLOD(e) {
    ((this.mouseCfgBuf[13] = e),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsRipple(e) {
    let t = this.mouseCfgBuf[12];
    ((t ^= 1),
      (this.mouseCfgBuf[12] = t),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsAngle(e) {
    let t = this.mouseCfgBuf[12];
    ((t ^= 2),
      (this.mouseCfgBuf[12] = t),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsMotionSync(e) {
    let t = this.mouseCfgBuf[12];
    ((t ^= 4),
      (this.mouseCfgBuf[12] = t),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsPerformanceState(e) {
    let t = this.mouseCfgBuf[12];
    ((t ^= 8),
      (this.mouseCfgBuf[12] = t),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsRollDirection(e) {
    ((this.mouseCfgBuf[14] = e),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.dpiBuf));
  }
  async setMsDebounceTime(e) {
    ((this.mouseCfgBuf[7] = e),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsLightOffTime(e) {
    ((this.mouseCfgBuf[11] = e),
      (this.mouseCfgBuf[0] = Qd.SetUserMouseConfig),
      await this.sendCmd(this.mouseCfgBuf));
  }
  async setMsCurrentDPI(e) {
    ((this.dpiBuf[2] = e + 1),
      (this.dpiBuf[0] = Qd.SetUserDPI),
      await this.sendCmd(this.dpiBuf));
  }
  async setMsDPIValue(e, t) {
    const A = Yd.numberToLowHighUint8Array(t),
      i = 3 + 7 * e;
    ((this.dpiBuf[i] = A[0]),
      (this.dpiBuf[i + 1] = A[1]),
      (this.dpiBuf[i + 2] = A[0]),
      (this.dpiBuf[i + 3] = A[1]),
      (this.dpiBuf[0] = Qd.SetUserDPI),
      await this.sendCmd(this.dpiBuf));
  }
  async setMsDPIColor(e, t) {}
  async setMsMaxDPI(e) {
    ((this.dpiBuf[1] = e),
      (this.dpiBuf[0] = Qd.SetUserDPI),
      await this.sendCmd(this.dpiBuf));
  }
  async readHidBuffer() {
    this.device &&
      (this.device.oninputreport = async (e) => {
        const t = new Uint8Array(e.data.buffer);
        this.receivedData = t.slice(7, 64);
        switch (this.receivedData[0]) {
          case Qd.DeviceInfo:
            let e = this.receivedData[5],
              t = this.receivedData[6],
              A = this.receivedData[7];
            1 == this.deviceInfo.isWired
              ? (this.deviceInfo.version.device = A + "." + t + "." + e)
              : (this.deviceInfo.version.dongle = A + "." + t + "." + e);
            break;
          case Qd.DongleDeviceInfo:
            let i = this.receivedData[5],
              a = this.receivedData[6],
              s = this.receivedData[7];
            1 == this.deviceInfo.isWired
              ? (this.deviceInfo.version.dongle = s + "." + a + "." + i)
              : (this.deviceInfo.version.device = s + "." + a + "." + i);
            break;
          case Qd.GetUserDPI:
          case Qd.SetUserDPI:
            ((this.dpiBuf = this.receivedData),
              this.handleDpiData(this.dpiBuf));
            break;
          case Qd.GetUserMouseConfig:
          case Qd.SetUserMouseConfig:
            ((this.mouseCfgBuf = this.receivedData.slice(0, 41)),
              this.handleCfgData(this.mouseCfgBuf));
            break;
          case Qd.GetMacro:
            this.macroBuf = this.receivedData;
            break;
          case Qd.GetKeyMatrix:
            ((this.keyBuf = this.receivedData),
              this.handleKeyData(this.keyBuf));
            break;
          case Qd.SetKeyMatrix:
            this.handleKeyData(this.receivedData);
            break;
          case Qd.DeviceReport:
            this.handleDeviceReport(this.receivedData);
        }
        xe().setDeviceInfo(this.deviceInfo);
      });
  }
  handleDeviceReport(e) {
    this.deviceInfo.mouseCfg.currentDpi = e[2] - 1;
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async readMacro() {
    const e = new Uint8Array(56);
    ((e[0] = Qd.GetMacro), await this.sendCmd(e), await this.delay(30));
    const t = this.macroBuf[1],
      A = null == t ? 0 : t / 4;
    if (0 == A) return null;
    const i = 4 * (A - 1) + 1,
      a = new Uint8Array([
        this.macroBuf[i],
        this.macroBuf[i + 1],
        this.macroBuf[i + 2],
        this.macroBuf[i + 3],
      ]),
      s =
        Yd.lowHighByteToNumber(a[0], a[1]) + Yd.lowHighByteToNumber(a[2], a[3]),
      n = new Uint8Array(s),
      o = Math.ceil(s / this.packSize),
      r = Yd.numberToLowHighUint8Array(o);
    let l = s;
    for (let d = 0; d < o; d++) {
      const e = l > this.packSize - 1 ? this.packSize - 1 : l,
        t = Yd.numberToLowHighUint8Array(e),
        A = new Uint8Array(e);
      ((A[0] = Qd.GetMacro), await this.sendCmd(A, t, r), await this.delay(30));
      let i = new Uint8Array(
        this.macroBuf.buffer,
        1,
        Math.min(e, this.macroBuf.length - 1),
      );
      (n.set(i), (l -= e));
    }
    const c = [];
    for (let d = 0; d < A; d++) {
      const e = 4 * d,
        t = n[n[e]],
        A = n.slice(n[e] + 1, t + n[e] + 1),
        i = Yd.uint8ArrayToString(A);
      c.push(i);
    }
    return c;
  }
  async sendCmd(e, t = new Uint8Array([1, 0]), A = new Uint8Array([1, 0])) {
    let i = new Uint8Array([17, 0, e.length, t[0], t[1], A[0], A[1]]),
      a = new Uint8Array(i.length + e.length);
    for (a.set(i, 0), a.set(e, i.length); a.length < 63;)
      a = new Uint8Array([...a, 0]);
    return this.sendHidBuffer(a);
  }
  async sendHidBuffer(e) {
    this.device.opened || this.device.open();
    try {
      await this.device.sendReport(this.reportId, e);
    } catch (t) {
      return (console.error("Failed to write report:", t), new Uint8Array(64));
    }
  }
  async deviceRestore() {
    const e = new Uint8Array([129, 0, 1, 1, 1, 0, 3, 0]),
      t = new Uint8Array(41);
    return (
      t.set(e, 0),
      await this.sendCmd(t),
      this.deviceInfo.isWired ||
        (await this.delay(4500), await this.getDeviceInfo()),
      !0
    );
  }
  async setMsMacro(e) {
    const t = new Uint8Array(4 * e.length),
      A = [];
    let i = 4 * e.length,
      a = 0;
    for (let g = 0; g < e.length; g++) {
      const s = e[g].macrolist ? e[g].macrolist : e[g].content,
        n = e[g].macroName ? e[g].macroName : e[g].name,
        o = Yd.stringToUint8Array(n),
        r = o.length,
        l = new Uint8Array(4 * s.length);
      for (let e = 0; e < s.length; e++) {
        let t = s[e].deviceType;
        [225, 229, 224, 228, 226, 230, 227, 231].includes(s[e].winValue) &&
          (t = 3);
        const A = null == s[e].winValue ? s[e].value : s[e].winValue,
          i = Yd.createMacroAction({
            actionType: Yd.handleMacroActionType(t),
            pressState: 1 == s[e].keyStatus,
            delay: 0 == s[e].delay ? 1 : s[e].delay,
            keyCode: A,
            button: A,
          });
        l.set(i, 4 * e);
      }
      const c = new Uint8Array([r, ...o, ...l]);
      ((a += c.length), A.push(c));
      const d = Yd.numberToLowHighUint8Array(i),
        u = Yd.numberToLowHighUint8Array(c.length);
      (t.set(d, 4 * g), t.set(u, 4 * g + 2), (i += c.length));
    }
    const s = new Uint8Array(a);
    let n = 0;
    for (let g = 0; g < A.length; g++) {
      if (n + A[g].length > a)
        throw new Error(`Offset ${n} + ${A[g].length} exceeds bodyLen ${a}`);
      (s.set(A[g], n), (n += A[g].length));
    }
    const o = new Uint8Array([...t, ...s]);
    let r = o.length;
    const l = Math.ceil(r / this.packSize),
      c = Yd.numberToLowHighUint8Array(l);
    let d = 0;
    for (let g = 0; g < l; g++) {
      const e = r > this.packSize - 1 ? this.packSize - 1 : r,
        t = Yd.numberToLowHighUint8Array(g + 1),
        A = new Uint8Array(e + 1);
      ((A[0] = Qd.SetMacro),
        A.set(o.slice(d, d + e), 1),
        await this.sendCmd(A, t, c),
        await this.delay(50),
        (r -= e),
        (d += e));
    }
    await this.delay(30);
  }
  async deviceClose() {}
  getReportRate() {
    return Vd;
  }
  getLod() {
    return Gd[this.deviceInfo.mouseCfg.sensor.type]
      ? Gd[this.deviceInfo.mouseCfg.sensor.type]
      : Gd[3950];
  }
  getSleeptime() {
    return Hd;
  }
}