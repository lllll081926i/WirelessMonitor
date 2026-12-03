class hg {
  deviceController = {};
  deviceInfo;
  device;
  upportSemanticMouseKey = !1;
  constructor(e) {
    ((this.device = e),
      (this.deviceController = new he(e, {
        reportId: 8,
        timeout: 2e3,
        filter: { outReportId: 8, usagePage: 65284, usage: 1 },
      })),
      (this.deviceInfo = {
        deviceOpen: !0,
        connectState: 1,
        online: !1,
        addr: [],
        info: {
          cid: -1,
          mid: -1,
          type: 1,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
        productName: this.device.productName,
        pairCID: 0,
        pairStatus: 1,
        type: "mouse",
        isWired: !0,
        maxReportRate: 8e3,
        supportPair: !1,
        battery: 0,
        batteryOptimizeInit: !1,
        batteryOptimize: !1,
        version: { dongle: "", device: "" },
        dongleRGBBar: {
          mode: 0,
          color: "rgb(255,0,0)",
          speed: 3,
          brightness: 3,
          time: 1,
        },
        supportChangeProfile: !1,
        profile: null,
        isRestoring: !1,
        serveProvider: "byMs",
        manualPath: "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2.pdf",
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
          dpiIsXy: !1,
          debounceTime: 8,
          supportLongDistance: !0,
          longDistance: !1,
          defaultLongDistance: !1,
          angleTune: 0,
          angleTuneState: -1,
          angleTuneType: 0,
          sensor: {
            type: "3311",
            lod: 1,
            motionSync: !1,
            angle: !1,
            ripple: !1,
            performanceState: 0,
            performance: 6,
            sensorMode: 0,
            delayMode: 0,
          },
          dpis: [],
          dpiEffect: { mode: 1, state: !0, brightness: 3, speed: 3 },
          sleepTime: 3,
          keysCount: 5,
          keys: [
            ["1", "0x0100"],
            ["1", "0x0200"],
            ["1", "0x0400"],
            ["1", "0x1000"],
            ["1", "0x0800"],
          ],
          shortCutKey: [
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
          ],
          macros: [
            { name: "", contexts: [], cycleTime: 0 },
            { name: "", contexts: [], cycleTime: 0 },
            { name: "", contexts: [], cycleTime: 0 },
            { name: "", contexts: [], cycleTime: 0 },
            { name: "", contexts: [], cycleTime: 0 },
          ],
        },
        isSleep: !1,
        lodState: !1,
        moveSyncState: !1,
        straightLineState: !1,
        wavyLineState: !1,
        modeState: !0,
        delayModeState: !1,
      }),
      [6730, 6724, 6702, 6711].includes(this.device.productId) &&
        (this.deviceInfo.isWired = !1),
      [4185, 6730, 4158, 6711].includes(this.device.productId) &&
        ((this.deviceInfo.mouseCfg.sensor.type = "3395"),
        (this.deviceInfo.mouseCfg.dpiIsXy = !0),
        (this.deviceInfo.mouseCfg.dpiMax = 36e3),
        (this.deviceInfo.lodState = !0),
        (this.deviceInfo.moveSyncState = !0),
        (this.deviceInfo.straightLineState = !0),
        (this.deviceInfo.wavyLineState = !0),
        (this.deviceInfo.angleValueState = !0),
        (this.deviceInfo.frPowerState = !0)),
      [4185, 6730, 4179, 6724, 4158, 6711].includes(this.device.productId) &&
        (this.deviceInfo.profileList = [
          { value: 0, name: "profileName.default1" },
          { value: 1, name: "profileName.default2" },
        ]),
      [4179, 6724].includes(this.device.productId) &&
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-dragonflyM3SEJ.pdf"),
      [4185, 6730].includes(this.device.productId) &&
        ((this.deviceInfo.angleValueState = !1),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf")));
  }
  async getDeviceAllData() {
    if (!this.deviceInfo.isWired) {
      if (0 == (await this.getRFBasics())) return !1;
    }
    return (
      await this.getDeviceBasics(),
      await this.getDeviceStatus(),
      await this.getMouseKey(),
      await this.getSensorInfo(),
      await this.getAllDPIInfo(),
      await this.getMouseKeyDebounce(),
      await this.getSleepLevel(),
      await this.getDeviceLongDistance(),
      [4158, 6711].includes(this.device.productId) && (await this.getAngle()),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getDeviceBasics() {
    const e = await this.deviceController.base.getDeviceBasics();
    this.upportSemanticMouseKey = e.supportSemanticMouseKey;
    const t = e.currentProfile - 1;
    return (
      (this.deviceInfo.profile = t),
      (this.deviceInfo.version.device = e.version),
      !0
    );
  }
  async getRFBasics() {
    try {
      const e = await this.deviceController.base.getRFBasics();
      return ((this.deviceInfo.version.dongle = e.version), !0);
    } catch (e) {
      return !1;
    }
  }
  async getDeviceStatus() {
    try {
      const e = await this.deviceController.base.getDeviceStatus();
      this.deviceInfo.battery = e.battery;
    } catch (e) {
      this.deviceInfo.battery = 0;
    }
    return !0;
  }
  async getMouseKey() {
    let e = this.deviceInfo.mouseCfg.keys;
    return (
      (e = this.upportSemanticMouseKey
        ? await this.deviceController.keymap.getMouseKeysWithKeyId(5)
        : await this.deviceController.keymap.getMouseKey(5)),
      this.handleKeyData(e),
      !0
    );
  }
  async getCurrentDPIProfile() {
    const e = await this.deviceController.dpi.getCurrentDPIProfile();
    return (
      (this.deviceInfo.mouseCfg.currentDpi = e.DPILevel - 1),
      (this.deviceInfo.mouseCfg.maxDpiStage = e.DPICount),
      !0
    );
  }
  async getAllDPIInfo() {
    return (
      (await this.deviceController.dpi.getAllDPIInfo()).forEach((e, t) => {
        this.deviceInfo.mouseCfg.dpis[t] = {
          value: e.DPIX,
          x: e.DPIX,
          y: e.DPIY,
          color: yt([e.color.r, e.color.g, e.color.b], 0),
        };
      }),
      !0
    );
  }
  async getSensorInfo() {
    const e = await this.deviceController.performance.getSensorInfo();
    return (
      (this.deviceInfo.mouseCfg.currentDpi = e.currentDpiProfile - 1),
      (this.deviceInfo.mouseCfg.maxDpiStage = e.maxDpiProfile),
      (this.deviceInfo.mouseCfg.reportRate =
        1 == this.deviceInfo.isWired
          ? e.reportRateForWired
          : e.reportRateForWireless),
      (this.deviceInfo.mouseCfg.sensor.performanceState =
        e.workMode != be.OfficeMode && e.workMode != be.LowPowerMode),
      (this.deviceInfo.mouseCfg.sensor.lod = e.lodAltitude),
      (this.deviceInfo.mouseCfg.sensor.angle = e.lineCorrect),
      (this.deviceInfo.mouseCfg.sensor.ripple = e.rippleControl),
      (this.deviceInfo.mouseCfg.sensor.motionSync = e.motionSync),
      !0
    );
  }
  async getMouseKeyDebounce() {
    const e = await this.deviceController.keymap.getMouseKeyDebounce();
    return ((this.deviceInfo.mouseCfg.debounceTime = e.debounce / 1e3), !0);
  }
  async getSleepLevel() {
    const e = await this.deviceController.performance.getSleepLevel();
    return ((this.deviceInfo.mouseCfg.sleepTime = e.level), !0);
  }
  async getDeviceLongDistance() {
    const e = await this.deviceController.performance.getRFLevel();
    return ((this.deviceInfo.mouseCfg.longDistance = 1 == e.level), !0);
  }
  async getLOD() {
    const e = await this.deviceController.performance.getLOD();
    return ((this.deviceInfo.mouseCfg.sensor.lod = e.lod), !0);
  }
  async getMotionSync() {
    const e = await this.deviceController.performance.getMotionSync();
    return ((this.deviceInfo.mouseCfg.sensor.motionSync = e.motionSync), !0);
  }
  async getLineCorrect() {
    const e = await this.deviceController.performance.getLineCorrect();
    return ((this.deviceInfo.mouseCfg.sensor.angle = e.lineCorrect), !0);
  }
  async getRipple() {
    const e = await this.deviceController.performance.getRippleControl();
    return ((this.deviceInfo.mouseCfg.sensor.ripple = e.rippleControl), !0);
  }
  async getAngle() {
    const e = await this.deviceController.performance.getAngle();
    return ((this.deviceInfo.mouseCfg.angleTune = e.angle), !0);
  }
  async setMsKeyFunction(e, t) {
    if (e > 5) return !0;
    let A = { pos: rg[e], times: 1, gap: 50 },
      i = [t.type, t.param];
    if (0 == t.type) ((A.keyType = me.DisabledKey), (A.keyCode = lg[t.param]));
    else if (1 == t.type)
      ((A.keyType = me.MouseKey), (A.keyCode = lg[t.param]));
    else if (2 == t.type)
      ((A.keyType = me.DpiKey),
        (A.DPICode = cg[t.param]),
        (A.reserved1 = 0),
        (A.reserved2 = 0));
    else {
      if (5 == t.type) return !0;
      if (6 == t.type) {
        let a = fe.UntilLoop;
        return (
          0 == t.loopType
            ? (a = fe.UntilRelease)
            : 1 == t.loopType
              ? (a = fe.UntilSameKey)
              : 2 == t.loopType && (a = fe.UntilAnykey),
          (A.keyType = me.MacroKey),
          (A.macroCode = a),
          (A.macroTimes = t.loopNumber),
          (A.macroIdx = t.param),
          await this.deviceController.keymap.setMouseKeyWithMacro(A),
          (this.deviceInfo.mouseCfg.keys[e] = i),
          xe().setDeviceInfo(this.deviceInfo),
          !0
        );
      }
    }
    return (
      await this.deviceController.keymap.setMouseKeyByPos(A),
      (this.deviceInfo.mouseCfg.keys[e] = i),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsShortcutKey(e, t) {
    const A = { pos: rg[e], keyType: me.KeyboardKey, times: 1, gap: 50 };
    return (
      0 == t[0].type
        ? (A.modifyBitMapCode = t[0].value)
        : (A.keycode1 = t[0].value),
      await this.deviceController.keymap.setMouseKeyByPos(A),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = { isMedia: !1, contexts: t }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMultimedia(e, t) {
    let A = { pos: rg[e], times: 1, gap: 50 };
    const i = gg[t];
    if (Array.isArray(i))
      ((A.keyType = me.KeyboardKey),
        (A.modifyBitMapCode = i[0]),
        (A.keycode1 = i[1]),
        (A.keycode2 = i[2]));
    else {
      const e = 255 & i,
        t = (i >> 8) & 255;
      ((A.keyType = me.MultimediaKey),
        (A.mediaLow = e),
        (A.mediaHigh = t),
        (A.reserved = 0));
    }
    return (
      await this.deviceController.keymap.setMouseKeyByPos(A),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = {
        isMedia: !0,
        contexts: [{ type: "2", value: t }],
      }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMacro(e) {
    let t = [];
    for (let A = 0; A < e.length; A++) {
      const i = e[A].name,
        a = e[A].content;
      let s = [];
      if (a.length > 0)
        for (let e = 0; e < a.length; e++) {
          const t = a[e],
            A = 2 === Number(t.deviceType),
            i = A ? pe.Mouse : pe.Keyboard,
            n = A ? dg[t.value] : t.winValue,
            o = {
              type: i,
              name: t.keyCode,
              keyCode: n,
              operation: 1 === Number(t.keyStatus) ? ye.Down : ye.Up,
              delay: t.delay,
            };
          s.push(o);
        }
      t.push({ name: i, actions: s });
    }
    return (await this.deviceController.macro.setMacros(t), !0);
  }
  handleKeyData(e) {
    for (let t = 0; t < e.length; t++) {
      const A = 3 == t ? 4 : 4 == t ? 3 : t,
        i = e[t];
      if (i.keyType == me.KeyboardKey) {
        let e = !1,
          t = [{ type: 1, value: i.keycode1 }],
          a = ["5", "0x0000"];
        if (
          i.modifyBitMapCode > 0 &&
          ((t = [{ type: 0, value: i.modifyBitMapCode }]),
          i.keycode1 > 0 || i.keycode2 > 0)
        ) {
          e = !0;
          let A = pt(i.modifyBitMapCode, i.keycode1);
          (15620 == A
            ? (A = 15624)
            : 11012 == A
              ? (A = 11016)
              : 6152 == A && (A = 3080),
            (t = [{ type: 2, value: A }]));
        }
        ((this.deviceInfo.mouseCfg.keys[A] = a),
          (this.deviceInfo.mouseCfg.shortCutKey[A] = {
            isMedia: e,
            contexts: t,
          }));
      } else if (i.keyType == me.MouseKey)
        switch (i.keyCode) {
          case 1:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0100"];
            break;
          case 2:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0200"];
            break;
          case 3:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0400"];
            break;
          case 4:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x1000"];
            break;
          case 5:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0800"];
        }
      else if (i.keyType == me.MultimediaKey) {
        const e =
          "0x" +
          (i.mediaHigh.toString(16) + i.mediaLow.toString(16))
            .toUpperCase()
            .padStart(4, "0");
        ((this.deviceInfo.mouseCfg.keys[A] = ["5", "0x0000"]),
          (this.deviceInfo.mouseCfg.shortCutKey[A] = {
            isMedia: !0,
            contexts: [{ type: "2", value: e }],
          }));
      } else if (i.keyType == me.MacroKey)
        this.deviceInfo.mouseCfg.keys[A] = ["6", i.macroIdx];
      else if (i.keyType == me.DisabledKey)
        this.deviceInfo.mouseCfg.keys[A] = [0, 0];
      else if (i.keyType == me.DpiKey) {
        const e = Object.entries(cg).find(([e, t]) => t === i.DPICode)?.[0];
        this.deviceInfo.mouseCfg.keys[A] = ["2", e];
      }
    }
  }
  async setMsCurrentDPI(e) {
    return (
      await this.deviceController.dpi.setCurrentDPILevel(e + 1),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDPIValue(e, t) {
    const A = this.deviceInfo.mouseCfg.dpis[e],
      i = gt(A.color),
      a = { level: e + 1, DPIX: t, DPIY: t, color: { r: i.r, g: i.g, b: i.b } };
    return (
      await this.deviceController.dpi.setCurrentDPI(a),
      (this.deviceInfo.mouseCfg.dpis[e].value = t),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDpiXYValue(e, t, A) {
    const i = this.deviceInfo.mouseCfg.dpis[e],
      a = gt(i.color),
      s = { level: e + 1, DPIX: t, DPIY: A, color: { r: a.r, g: a.g, b: a.b } };
    return (
      await this.deviceController.dpi.setCurrentDPI(s),
      (this.deviceInfo.mouseCfg.dpis[e].x = t),
      (this.deviceInfo.mouseCfg.dpis[e].y = A),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsReportRate(e) {
    return (
      await this.deviceController.performance.setReportRate({
        reportRateForWired: e,
        reportRateForWireless: e,
      }),
      (this.deviceInfo.mouseCfg.reportRate = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsLightOffTime(e) {
    return (
      await this.deviceController.performance.setSleepLevel(e),
      (this.deviceInfo.mouseCfg.sleepTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDebounceTime(e) {
    return (
      await this.deviceController.keymap.setMouseKeyDebounce(1e3 * e),
      (this.deviceInfo.mouseCfg.debounceTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsPerformanceState(e) {
    let t = 1 == e ? be.HyperMode : be.OfficeMode;
    return (
      "3395" == this.deviceInfo.mouseCfg.sensor.type &&
        (t = 1 == e ? be.HyperMode : be.LowPowerMode),
      await this.deviceController.performance.setWorkMode(t),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 1 == e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDeviceLongDistance(e) {
    return (
      await this.deviceController.performance.setRFLevel(e),
      (this.deviceInfo.mouseCfg.longDistance = 1 == e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsLOD(e) {
    return (
      await this.deviceController.performance.setLOD(e),
      (this.deviceInfo.mouseCfg.sensor.lod = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMotionSync(e) {
    const t = 1 == e;
    return (
      await this.deviceController.performance.setMotionSync(t),
      (this.deviceInfo.mouseCfg.sensor.motionSync = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsAngle(e) {
    const t = 1 == e;
    return (
      await this.deviceController.performance.setLineCorrect(t),
      (this.deviceInfo.mouseCfg.sensor.angle = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsRipple(e) {
    const t = 1 == e;
    return (
      await this.deviceController.performance.setRippleControl(t),
      (this.deviceInfo.mouseCfg.sensor.ripple = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setSensorAngleTune(e) {
    return (
      await this.deviceController.performance.setAngle(ve(e)),
      (this.deviceInfo.mouseCfg.angleTune = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDeviceProfile(e) {
    return (
      await this.deviceController.base.setCurrentProfile(e + 1),
      await this.delay(50),
      await this.getDeviceAllData(),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async deviceRestore() {
    return (
      await this.deviceController.reset.reset(),
      await this.delay(50),
      await this.getDeviceAllData(),
      !0
    );
  }
  getReportRate() {
    return og;
  }
  getLod() {
    return {
      3311: [],
      3395: [
        { value: 1, option: "1mm" },
        { value: 2, option: "2mm" },
      ],
    }[this.deviceInfo.mouseCfg.sensor.type];
  }
  getSleeptime() {
    return ug;
  }
  async deviceClose() {
    return this.deviceController.destroy();
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async readBuffer() {
    (this.deviceController.on(we.BatteryChange, (e) => {
      ((this.deviceInfo.battery = e.batteryPercentage),
        xe().setDeviceInfo(this.deviceInfo));
    }),
      this.deviceController.on(we.DPIChange, (e) => {
        ((this.deviceInfo.mouseCfg.currentDpi = e.currentDpiProfile - 1),
          xe().setDeviceInfo(this.deviceInfo));
      }),
      this.deviceController.on(we.ConnectChange, (e) => {
        ((this.deviceInfo.isSleep = 0 == e),
          xe().setDeviceInfo(this.deviceInfo));
      }));
  }
}