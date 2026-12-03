class Wr {
  deviceInfo;
  device;
  reportId = 160;
  mouseDpiBuff = new Uint8Array(0);
  upgradeData = null;
  constructor(e = {}) {
    ((this.device = e),
      (this.deviceInfo = {
        deviceOpen: !0,
        connectState: yr.Connecting,
        online: !1,
        addr: [],
        info: {
          cid: 0,
          mid: 0,
          type: 3,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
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
        dongleRGBBar: {},
        dongleLed: [],
        supportChangeProfile: !1,
        profile: null,
        isRestoring: !1,
        serveProvider: "ldMs",
        manualPath: "https://cdn.vgnclub.com/guide/vgn-falcon3.pdf",
        mouseCfg: {
          dpiMin: 100,
          dpiMax: 42e3,
          dpiStep: 50,
          reportRate: 1,
          maxDpiStage: 7,
          enableMaxDpi: 7,
          currentDpi: 2,
          xSpindown: 0,
          ySpindown: 0,
          dpiIsXy: !0,
          debounceTime: 10,
          supportLongDistance: !1,
          longDistance: !1,
          defaultLongDistance: !1,
          angleTune: 0,
          angleTuneState: -1,
          sensor: {
            cfg: { range: [{ min: 50, max: 42e3, step: 50, DPIex: 0 }] },
            type: "3950",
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
          dpis: [],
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
            ["1", "0x0100"],
            ["1", "0x0200"],
            ["1", "0x0400"],
            ["1", "0x0800"],
            ["1", "0x1000"],
            ["2", "0x0100"],
          ],
          shortCutKey: [
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
            { isMedia: !1, contexts: [] },
          ],
          macros: [],
          dpiDynSenList: [
            {
              title: "关闭",
              en_title: "Close",
              mode: 0,
              isDrag: !1,
              check: !1,
              init: {
                x: [0, 10, 20, 30, 40, 50, 60, 70],
                y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
              },
              list: [
                [0, 0],
                [5, 0],
                [10, 0],
                [20, 0],
                [50, 0],
              ],
            },
            {
              title: "经典",
              en_title: "Classic",
              mode: 1,
              isDrag: !1,
              check: !1,
              init: {
                x: [0, 10, 20, 30, 40, 50, 60, 70],
                y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
              },
              list: [
                [0, 1],
                [20, 1.1],
                [40, 1.2],
                [55, 1.3],
                [70, 1.4],
              ],
            },
            {
              title: "自然",
              en_title: "Natural",
              mode: 2,
              isDrag: !1,
              check: !1,
              init: {
                x: [0, 10, 20, 30, 40, 50, 60, 100],
                y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
              },
              list: [
                [0, 1],
                [11, 1.4],
                [20, 1.5],
                [35, 1.5],
                [100, 1.5],
              ],
            },
            {
              title: "跳跃",
              en_title: "Jump",
              mode: 3,
              isDrag: !1,
              check: !1,
              init: {
                x: [0, 10, 20, 30, 40, 50, 60, 100],
                y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
              },
              list: [
                [0, 1],
                [9, 1],
                [21, 1.5],
                [24, 1.5],
                [100, 1.5],
              ],
            },
            {
              title: "自定义",
              en_title: "Custom",
              mode: 4,
              isDrag: !0,
              check: !1,
              init: {
                x: [0, 15, 30, 45, 60, 75, 90, 105],
                y: [0.1, 0.5, 0.8, 1.1, 1.3, 1.5],
              },
              list: [
                [0, 1],
                [20, 1.1],
                [40, 1.2],
                [70, 1.3],
                [100, 1.5],
              ],
            },
          ],
        },
        isSleep: !1,
        lodState: !0,
        moveSyncState: !0,
        straightLineState: !0,
        wavyLineState: !0,
        modeState: !0,
        angleValueState: !0,
        frPowerState: !0,
        dongleLedState: !0,
        fps20kState: !1,
        sliderLodState: !1,
        isDpiDynSenState: !0,
      }),
      (6697 != this.device.productId &&
        6698 != this.device.productId &&
        6680 != this.device.productId) ||
        (this.deviceInfo.isWired = !1),
      (4151 != this.device.productId && 6697 != this.device.productId) ||
        ((this.deviceInfo.mouseCfg.sensor.type = "3955"),
        (this.deviceInfo.mouseCfg.dpiStep = 1),
        (this.deviceInfo.mouseCfg.dpiMax = 5e4),
        (this.deviceInfo.sliderLodState = !0)));
  }
  async getDeviceAllData() {
    return (
      await this.getDeviceInfo(),
      await this.delay(25),
      1 != this.deviceInfo.isSleep &&
        (0 == this.deviceInfo.isWired &&
          (this.getMsDonleVersion(),
          await this.delay(25),
          await this.getDongleIndicatorLed(),
          await this.delay(25),
          await this.getMsRfPower(),
          await this.delay(25)),
        await this.getMsPowerSupply(),
        await this.delay(25),
        await this.getMsCharging(),
        await this.delay(25),
        await this.getMsKey(),
        await this.delay(25),
        await this.getMsDpiInfo(),
        await this.delay(25),
        await this.getMsReportRate(),
        await this.delay(25),
        await this.getMsDebounceTime(),
        await this.delay(25),
        await this.getMsLod(),
        await this.delay(25),
        await this.getMsSleepTime(),
        await this.delay(25),
        await this.getMsMotionSync(),
        await this.delay(25),
        await this.getMsRipple(),
        await this.delay(25),
        await this.getMsAngle(),
        await this.delay(25),
        await this.getMsPerformanceState(),
        await this.delay(25),
        await this.getSensorAngle(),
        await this.delay(25),
        await this.getMsDpiDynSen(),
        !0)
    );
  }
  async getDeviceInfo() {
    const e = Uint8Array.of(pr.GetDeviceInfo, 16, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async getMsDonleVersion() {
    const e = Uint8Array.of(255, 1, 252, 252, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async getMsPowerSupply() {
    const e = Uint8Array.of(pr.GetDeviceInfo, 37, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async getMsCharging() {
    const e = Uint8Array.of(pr.GetDeviceInfo, 180, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async getMsKey() {
    const e = Uint8Array.of(pr.GetKeyInfo, 0, 0, 32, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async getMsDpiDynSen() {
    const e = Uint8Array.of(pr.GetDpiDynSen, 0, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsDpiDynSen(e) {
    const t = new Uint8Array(63);
    if (
      ((t[0] = pr.SetDpiDynSen),
      (t[1] = e.mode),
      (t[2] = e.list.length),
      e.mode > 0)
    )
      for (let A = 0; A < e.list.length; A++) {
        const i = e.list[A],
          a = this.gainToBytes(i[1]);
        ((t[3 + 3 * A] = i[0]), (t[4 + 3 * A] = a[0]), (t[5 + 3 * A] = a[1]));
      }
    await this.sendCmdWithBuffer(t, new Uint8Array(0));
    for (let A = 0; A < this.deviceInfo.mouseCfg.dpiDynSenList.length; A++)
      this.deviceInfo.mouseCfg.dpiDynSenList[A].mode == e.mode
        ? ((this.deviceInfo.mouseCfg.dpiDynSenList[A].check = !0),
          (this.deviceInfo.mouseCfg.dpiDynSenList[A].list = e.list))
        : (this.deviceInfo.mouseCfg.dpiDynSenList[A].check = !1);
    return (xe().setDeviceInfo(this.deviceInfo), !0);
  }
  gainToBytes(e) {
    const t = String(e).split(".").map(Number),
      A = 256 * (t[0] || 0) + 10 * (t[1] || 0) + (t[2] || 0);
    return [255 & A, (A >> 8) & 255];
  }
  bytesToGain(e) {
    const t = e[0] | (e[1] << 8),
      A = t % 256;
    return `${Math.floor(t / 256)}.${Math.floor(A / 10)}`;
  }
  async handleKeyData(e) {
    const t = [
      e.slice(4, 9),
      e.slice(9, 14),
      e.slice(14, 19),
      e.slice(19, 24),
      e.slice(24, 29),
      e.slice(29, 34),
    ];
    for (let A = 0; A < t.length; A++) {
      let e = { name: "", contexts: [], cycleTime: 0 };
      const i = t[A];
      if (255 == i[0] && 255 == i[1] && 255 == i[2]) {
        switch (A + 1) {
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
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0800"];
            break;
          case 5:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x1000"];
            break;
          case 6:
            this.deviceInfo.mouseCfg.keys[A] = ["2", "0x0100"];
        }
      } else if (0 == i[0])
        ((this.deviceInfo.mouseCfg.keys[A] = ["5", "0x0000"]),
          (this.deviceInfo.mouseCfg.shortCutKey[A] = {
            isMedia: !1,
            contexts: [{ type: 1, value: i[1] }],
          }));
      else if (1 == i[0]);
      else if (2 == i[0] || 5 == i[0]) {
        const e = pt(i[1], i[2]);
        ((this.deviceInfo.mouseCfg.keys[A] = ["5", "0x0000"]),
          (this.deviceInfo.mouseCfg.shortCutKey[A] = {
            isMedia: !0,
            contexts: [{ type: "2", value: e }],
          }));
      } else if (3 == i[0]);
      else if (4 == i[0])
        if (i[1] > 0 && (i[3] > 0 || i[4] > 0)) {
          const e =
            "0x" +
            i[1].toString(16).padStart(2, "0") +
            i[4].toString(16).padStart(2, "0");
          this.deviceInfo.mouseCfg.keys[A] = ["4", e];
        } else
          switch (i[1]) {
            case 1:
              this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0100"];
              break;
            case 2:
              this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0200"];
              break;
            case 4:
              this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0400"];
              break;
            case 8:
              this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0800"];
              break;
            case 16:
              this.deviceInfo.mouseCfg.keys[A] = ["1", "0x1000"];
          }
      else if (6 == i[0]);
      else if (7 == i[0]);
      else if (8 == i[0]) {
        let e = 256;
        (0 == i[2] ? (e = 512) : 1 == i[2] && (e = 768),
          (this.deviceInfo.mouseCfg.keys[A] = ["2", e]));
      } else if (16 == i[0]) {
        const e = ot(this.deviceInfo.serveProvider + "macroIndex" + A);
        this.deviceInfo.mouseCfg.keys[A] = ["6", e];
      } else 15 == i[0] && (this.deviceInfo.mouseCfg.keys[A] = ["0", "0x0000"]);
      this.deviceInfo.mouseCfg.macros.push(e);
    }
    return !0;
  }
  async getMsDpiInfo() {
    const e = Uint8Array.of(pr.GetDpiCmd, 0, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  handleDpiData(e) {
    ((this.deviceInfo.mouseCfg.dpis = []),
      (this.deviceInfo.mouseCfg.currentDpi = e[1] - 1));
    const t = e.slice(2, 30),
      A = e.slice(31, 52);
    for (let i = 0; i < t.length / 4; i++) {
      const e = 4 * i,
        a = e + 4,
        s = t.slice(e, a),
        n = pt(s[0], s[1]) * this.deviceInfo.mouseCfg.dpiStep,
        o = pt(s[2], s[3]) * this.deviceInfo.mouseCfg.dpiStep;
      if (0 == n && 0 == o) continue;
      const r = 3 * i,
        l = r + 3,
        c = yt(A.slice(r, l), 0);
      this.deviceInfo.mouseCfg.dpis[i] = { value: n, x: n, y: o, color: c };
    }
    return !0;
  }
  async getMsReportRate() {
    const e = Uint8Array.of(pr.GetReportRate, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsReportRate(e) {
    const t = Uint8Array.of(pr.SetReportRate, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.reportRate = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsDebounceTime() {
    const e = Uint8Array.of(pr.GetDebounceTime, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsDebounceTime(e) {
    const t = Uint8Array.of(pr.SetDebounceTime, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.debounceTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsLod() {
    const e = Uint8Array.of(pr.GetLod, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsLOD(e) {
    let t = e;
    if ("3955" == this.deviceInfo.mouseCfg.sensor.type) {
      const e = Cr[3955]?.find((e) => e.option === t);
      t = e?.value;
    }
    const A = Uint8Array.of(pr.SetLod, t, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(A, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.lod = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsSleepTime() {
    const e = Uint8Array.of(pr.GetSleepTime, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsLightOffTime(e) {
    const t = ft(e),
      A = Uint8Array.of(pr.SetSleepTime, t[0], t[1], 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(A, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sleepTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsMotionSync() {
    const e = Uint8Array.of(pr.GetDeviceConfig, 1, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsMotionSync(e) {
    const t = Uint8Array.of(pr.SetDeviceConfig, 1, e, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.motionSync = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsAngle() {
    const e = Uint8Array.of(pr.GetDeviceConfig, 3, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsAngle(e) {
    const t = Uint8Array.of(pr.SetDeviceConfig, 3, e, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.angle = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsRipple() {
    const e = Uint8Array.of(pr.GetDeviceConfig, 2, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsRipple(e) {
    const t = Uint8Array.of(pr.SetDeviceConfig, 2, e, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.ripple = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsPerformanceState() {
    const e = Uint8Array.of(pr.GetDeviceConfig, 4, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsPerformanceState(e) {
    const t = Uint8Array.of(pr.SetDeviceConfig, 4, e, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.performanceState = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsSensorMode(e) {
    const t = 2 == e ? 1 : 0,
      A = Uint8Array.of(pr.SetDeviceConfig, 4, t, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(A, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.sensorMode = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getSensorAngle() {
    const e = Uint8Array.of(pr.GetDeviceConfig, 7, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setSensorAngleTune(e) {
    const t = ft(e),
      A = Uint8Array.of(pr.SetDeviceConfig, 7, 1, 1, t[0], t[1]);
    return (
      await this.sendCmdWithBuffer(A, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.angleTune = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getDongleIndicatorLed() {
    const e = Uint8Array.of(pr.GetDongleLed, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async SetDongleIndicatorLed(e, t, A) {
    const i = Uint8Array.of(pr.SetDongleLed, 3, e, t, A, 0, 0);
    return (
      await this.sendCmdWithBuffer(i, new Uint8Array(0)),
      (this.deviceInfo.dongleLed = [e, t, A]),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsRfPower() {
    const e = Uint8Array.of(pr.GetRfPower, 0, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), !0);
  }
  async setMsRfPower(e) {
    const t = 0 == e ? 0 : 2,
      A = 0 == e ? 0 : 61,
      i = Uint8Array.of(pr.SetRfPower, e, t, A, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(i, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.frPowerModel = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsKeyFunction(e, t) {
    const A = e + 1,
      i = Uint8Array.of(pr.SetKeyIndex, A);
    let a,
      s = [t.type, t.param];
    if (1 == t.type || 0 == t.type) a = new Uint8Array(wr[t.param]);
    else if (2 == t.type) {
      let e = 3;
      (512 == t.param ? (e = 0) : 768 == t.param && (e = 1),
        (a = [8, 0, e, 0, 0]));
    } else if (4 == t.type) {
      const e = ft(t.param),
        A = 0 == e[0] ? 1 : 0,
        i = 0 == e[0] ? 0 : e[0];
      ((a = new Uint8Array([4, e[1], 0, A, i])), (s = ["4", `0x${t.param}`]));
    } else {
      if (5 == t.type) return !0;
      6 == t.type &&
        ((a =
          0 == t.loopType
            ? new Uint8Array([16, A, 119, 39, 18])
            : 2 == t.loopType
              ? new Uint8Array([16, A, 119, 39, 17])
              : new Uint8Array([16, A, 119, 0, t.loopNumber])),
        nt(this.deviceInfo.serveProvider + "macroIndex" + e, t.param),
        (s = ["6", t.param]));
    }
    return (
      await this.sendCmdWithBuffer(i, a),
      (this.deviceInfo.mouseCfg.keys[e] = s),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMultimedia(e, t) {
    const A = e + 1,
      i = Uint8Array.of(pr.SetKeyIndex, A),
      a = new Uint8Array(kr[t]);
    return (
      await this.sendCmdWithBuffer(i, a),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = {
        isMedia: !0,
        contexts: [{ type: "2", value: t }],
      }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsShortcutKey(e, t) {
    const A = e + 1,
      i = Uint8Array.of(pr.SetKeyIndex, A);
    let a;
    if (t.length > 1) {
      let e,
        A = 0;
      for (let i = 0; i < t.length; i++)
        (0 == t[i].type && (A += t[i].value),
          1 == t[i].type && (e = t[i].value));
      a = new Uint8Array([5, A, e, 0, 0]);
    } else {
      const e = 0 == t[0].type ? 5 : 0,
        A = t[0].value;
      a = new Uint8Array([e, A, 0, 0, 0]);
    }
    return (
      await this.sendCmdWithBuffer(i, a),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = { isMedia: !1, contexts: t }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMacro(e, t) {
    const A = this.generateMacroData(t.content),
      i = Math.floor(A.length / 55);
    for (let a = 0; a <= i; a++) {
      let t = 55 * a,
        i = t + 55,
        s = A.slice(t, i);
      const n = Uint8Array.of(pr.SetMacro, e, 55 * a, A.length);
      (await this.sendCmdWithBuffer(n, s), await this.delay(25));
    }
    return !0;
  }
  generateMacroData(e) {
    const t = Math.floor(50);
    if (e.length > t) throw new Error(`事件数量超过限制，最多允许${t}个事件`);
    for (let i = 0; i < e.length; i++) {
      const t = 0 == i ? 0 : e[i - 1].delay;
      e[i].time = t;
    }
    const A = [];
    for (const i of e) {
      let { deviceType: e, value: t, keyStatus: a, time: s, winValue: n } = i;
      if (2 == e) {
        const e = 1 == a ? Br[t] : 0;
        (A.push(4), A.push(e), A.push(0));
      } else {
        let e = 0,
          t = 1 == a ? n + 128 : n,
          s = 0;
        switch (i.winValue) {
          case 225:
            ((e = 1), (t = 2), (s = 1 == a ? 128 : 0));
            break;
          case 229:
            ((e = 1), (t = 32), (s = 1 == a ? 128 : 0));
            break;
          case 224:
            ((e = 1), (t = 1), (s = 1 == a ? 128 : 0));
            break;
          case 228:
            ((e = 1), (t = 16), (s = 1 == a ? 128 : 0));
            break;
          case 226:
            ((e = 1), (t = 4), (s = 1 == a ? 128 : 0));
            break;
          case 230:
            ((e = 1), (t = 64), (s = 1 == a ? 128 : 0));
            break;
          case 227:
            ((e = 1), (t = 8), (s = 1 == a ? 128 : 0));
            break;
          case 231:
            ((e = 1), (t = 128), (s = 1 == a ? 128 : 0));
        }
        (A.push(e), A.push(t), A.push(s));
      }
      if (!Number.isInteger(s) || s < 0 || s > 65535)
        throw new Error(`延迟时间必须是0~65535之间的整数，当前值: ${s}`);
      const o = [255 & s, (s >> 8) & 255];
      (A.push(o[0]), A.push(o[1]));
    }
    if (A.length > 250)
      throw new Error(`宏数据长度超过250字节限制，当前长度: ${A.length}`);
    return new Uint8Array(A);
  }
  async setMsCurrentDPI(e) {
    return (
      (this.mouseDpiBuff[0] = pr.SetDpiCmd),
      (this.mouseDpiBuff[1] = e + 1),
      await this.sendCmdWithBuffer(
        new Uint8Array(this.mouseDpiBuff),
        new Uint8Array(0),
      ),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDPIValue(e, t, A = 0) {
    -1 == A && (e = this.deviceInfo.mouseCfg.dpis.length);
    const i = ft(t / this.deviceInfo.mouseCfg.dpiStep);
    this.mouseDpiBuff[0] = pr.SetDpiCmd;
    const a = 2 + 4 * e;
    return (
      (this.mouseDpiBuff[a] = i[0]),
      (this.mouseDpiBuff[a + 1] = i[1]),
      (this.mouseDpiBuff[a + 2] = i[0]),
      (this.mouseDpiBuff[a + 3] = i[1]),
      await this.sendCmdWithBuffer(
        new Uint8Array(this.mouseDpiBuff),
        new Uint8Array(0),
      ),
      null == this.deviceInfo.mouseCfg.dpis[e]
        ? (this.deviceInfo.mouseCfg.dpis[e] = {
            value: t,
            x: t,
            y: t,
            color: "#fd7e00",
          })
        : (this.deviceInfo.mouseCfg.dpis[e].value = t),
      xe().setDeviceInfo(this.deviceInfo),
      await this.delay(25),
      !0
    );
  }
  async setDpiXYValue(e, t, A) {
    const i = ft(t / this.deviceInfo.mouseCfg.dpiStep),
      a = ft(A / this.deviceInfo.mouseCfg.dpiStep);
    this.mouseDpiBuff[0] = pr.SetDpiCmd;
    const s = 2 + 4 * e;
    return (
      (this.mouseDpiBuff[s] = i[0]),
      (this.mouseDpiBuff[s + 1] = i[1]),
      (this.mouseDpiBuff[s + 2] = a[0]),
      (this.mouseDpiBuff[s + 3] = a[1]),
      await this.sendCmdWithBuffer(
        new Uint8Array(this.mouseDpiBuff),
        new Uint8Array(0),
      ),
      (this.deviceInfo.mouseCfg.dpis[e].x = t),
      (this.deviceInfo.mouseCfg.dpis[e].y = A),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDPIColor(e, t, A = 0) {
    -1 == A && (e = this.deviceInfo.mouseCfg.dpis.length - 1);
    const i = gt(t);
    this.mouseDpiBuff[0] = pr.SetDpiCmd;
    const a = 31 + 3 * e;
    return (
      (this.mouseDpiBuff[a] = i.r),
      (this.mouseDpiBuff[a + 1] = i.g),
      (this.mouseDpiBuff[a + 2] = i.b),
      await this.sendCmdWithBuffer(
        new Uint8Array(this.mouseDpiBuff),
        new Uint8Array(0),
      ),
      (this.deviceInfo.mouseCfg.dpis[e].color = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMaxDPI(e) {
    delete this.deviceInfo.mouseCfg.dpis[e];
    let t = [];
    for (let A = 0; A < this.deviceInfo.mouseCfg.dpis.length; A++)
      null != this.deviceInfo.mouseCfg.dpis[A] &&
        t.push(this.deviceInfo.mouseCfg.dpis[A]);
    this.mouseDpiBuff[0] = pr.SetDpiCmd;
    for (let A = 0; A < this.deviceInfo.mouseCfg.maxDpiStage; A++) {
      let e = 0,
        i = 0,
        a = "#fd7e00";
      void 0 !== t[A] && ((e = t[A].x), (i = t[A].y), (a = t[A].color));
      const s = ft(e / this.deviceInfo.mouseCfg.dpiStep),
        n = ft(i / this.deviceInfo.mouseCfg.dpiStep),
        o = 2 + 4 * A;
      ((this.mouseDpiBuff[o] = s[0]),
        (this.mouseDpiBuff[o + 1] = s[1]),
        (this.mouseDpiBuff[o + 2] = n[0]),
        (this.mouseDpiBuff[o + 3] = n[1]));
      const r = gt(a),
        l = 31 + 3 * A;
      ((this.mouseDpiBuff[l] = r.r),
        (this.mouseDpiBuff[l + 1] = r.g),
        (this.mouseDpiBuff[l + 2] = r.b));
    }
    return (
      await this.sendCmdWithBuffer(
        new Uint8Array(this.mouseDpiBuff),
        new Uint8Array(0),
      ),
      (this.deviceInfo.mouseCfg.dpis = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async deviceRestore() {
    const e = Uint8Array.of(255, 1, 254, 254, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(e, new Uint8Array(0)),
      await this.delay(1e3),
      (this.deviceInfo.mouseCfg.dpiDynSenList = [
        {
          title: "关闭",
          en_title: "Close",
          mode: 0,
          isDrag: !1,
          check: !1,
          init: {
            x: [0, 10, 20, 30, 40, 50, 60, 70],
            y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
          },
          list: [
            [0, 0],
            [5, 0],
            [10, 0],
            [20, 0],
            [50, 0],
          ],
        },
        {
          title: "经典",
          en_title: "Classic",
          mode: 1,
          isDrag: !1,
          check: !1,
          init: {
            x: [0, 10, 20, 30, 40, 50, 60, 70],
            y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
          },
          list: [
            [0, 1],
            [20, 1.1],
            [40, 1.2],
            [55, 1.3],
            [70, 1.4],
          ],
        },
        {
          title: "自然",
          en_title: "Natural",
          mode: 2,
          isDrag: !1,
          check: !1,
          init: {
            x: [0, 10, 20, 30, 40, 50, 60, 100],
            y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
          },
          list: [
            [0, 1],
            [11, 1.4],
            [20, 1.5],
            [35, 1.5],
            [100, 1.5],
          ],
        },
        {
          title: "跳跃",
          en_title: "Jump",
          mode: 3,
          isDrag: !1,
          check: !1,
          init: {
            x: [0, 10, 20, 30, 40, 50, 60, 100],
            y: [1, 1.1, 1.2, 1.3, 1.4, 1.5],
          },
          list: [
            [0, 1],
            [9, 1],
            [21, 1.5],
            [24, 1.5],
            [100, 1.5],
          ],
        },
        {
          title: "自定义",
          en_title: "Custom",
          mode: 4,
          isDrag: !0,
          check: !1,
          init: {
            x: [0, 15, 30, 45, 60, 75, 90, 105],
            y: [0.1, 0.5, 0.8, 1.1, 1.3, 1.5],
          },
          list: [
            [0, 1],
            [20, 1.1],
            [40, 1.2],
            [70, 1.3],
            [100, 1.5],
          ],
        },
      ]),
      await this.getDeviceAllData(),
      0 == this.deviceInfo.isWired && (await this.setMsRfPower(0)),
      !0
    );
  }
  async readBuffer() {
    this.device.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer),
        A = t[0];
      if (A == pr.GetDeviceInfo)
        (16 == t[1] &&
          (this.deviceInfo.version.device =
            t[9].toString(10) + "." + t[11].toString(10)),
          37 == t[1] && (this.deviceInfo.battery = Number(t[2])));
      else if (A == pr.GetKeyInfo) await this.handleKeyData(t);
      else if (A == pr.GetDpiCmd) {
        this.deviceInfo.mouseCfg.maxDpiStage = t[2];
        const e = t.slice(0, 2),
          A = t.slice(7, 57);
        ((this.mouseDpiBuff = [...e, ...A]),
          this.handleDpiData(this.mouseDpiBuff));
      } else if (80 == A)
        0 == t[1] && 0 == t[2]
          ? (this.deviceInfo.isSleep = !0)
          : ((this.deviceInfo.isSleep = !1),
            (this.deviceInfo.mouseCfg.currentDpi = t[10] - 1),
            (this.deviceInfo.battery = Number(t[7])));
      else if (A == pr.GetReportRate)
        this.deviceInfo.mouseCfg.reportRate = t[1];
      else if (A == pr.GetDebounceTime)
        this.deviceInfo.mouseCfg.debounceTime = t[1];
      else if (A == pr.GetLod)
        this.deviceInfo.mouseCfg.sensor.lod =
          "3955" == this.deviceInfo.mouseCfg.sensor.type
            ? Cr[this.deviceInfo.mouseCfg.sensor.type][t[1]].option
            : t[1];
      else if (A == pr.GetSleepTime) {
        const e = pt(t[1], t[2]);
        this.deviceInfo.mouseCfg.sleepTime = e;
      } else if (A == pr.GetDeviceConfig)
        1 == t[1]
          ? (this.deviceInfo.mouseCfg.sensor.motionSync = 1 == t[2])
          : 2 == t[1]
            ? (this.deviceInfo.mouseCfg.sensor.ripple = 1 == t[2])
            : 3 == t[1]
              ? (this.deviceInfo.mouseCfg.sensor.angle = 1 == t[2])
              : 4 == t[1]
                ? ((this.deviceInfo.mouseCfg.sensor.performanceState =
                    1 == t[2] ? 1 : 0),
                  "3955" == this.deviceInfo.mouseCfg.sensor.type &&
                    (this.deviceInfo.mouseCfg.sensor.sensorMode =
                      1 == t[2] ? 2 : 0))
                : 7 == t[1] &&
                  (this.deviceInfo.mouseCfg.angleTune = this.hexToSignedInt8(
                    t[4],
                  ));
      else if (255 == A && 4 == t[1])
        this.deviceInfo.version.dongle =
          t[3].toString(16) + "." + t[4].toString(16);
      else if (A == pr.GetDongleLed)
        this.deviceInfo.dongleLed = [t[2], t[3], t[4]];
      else if (A == pr.GetRfPower)
        this.deviceInfo.mouseCfg.sensor.frPowerModel = t[1];
      else if (
        A == pr.GetDpiDynSen &&
        ((this.deviceInfo.mouseCfg.dpiDynSenList[t[1]].check = !0),
        (this.deviceInfo.mouseCfg.dpiDynSenList[t[1]].list = []),
        t[2] > 0)
      ) {
        const e = t.slice(3, 3 + 3 * t[2]);
        for (let A = 0; A < t[2]; A++) {
          const i = e.slice(3 * A, 3 + 3 * A),
            a = this.bytesToGain([i[1], i[2]]);
          this.deviceInfo.mouseCfg.dpiDynSenList[t[1]].list.push([
            i[0],
            Number(a),
          ]);
        }
      }
      let i = xe().deviceInfo;
      (null == i ||
        (i.info.vid == this.deviceInfo.info.vid &&
          i.info.pid == this.deviceInfo.info.pid)) &&
        xe().setDeviceInfo(this.deviceInfo);
    };
  }
  async deviceClose() {}
  getReportRate() {
    return vr;
  }
  getLod() {
    return Cr[this.deviceInfo.mouseCfg.sensor.type]
      ? Cr[this.deviceInfo.mouseCfg.sensor.type]
      : Cr[3950];
  }
  getSleeptime() {
    return Dr;
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async sendCmd(e) {
    let t = e;
    for (; t.length < 32;) t = new Uint8Array([...t, 0]);
    return this.sendHidBuffer(t);
  }
  async sendCmdWithBuffer(e, t) {
    let A = e;
    for (var i = 0; i < t.length; i++) A = new Uint8Array([...A, t[i]]);
    for (; A.length < 32;) A = new Uint8Array([...A, 0]);
    return this.sendHidBuffer(A);
  }
  async sendHidBuffer(e) {
    this.device.opened || this.device.open();
    try {
      await this.device.sendReport(this.reportId, e);
    } catch (t) {
      return (console.error("Failed to write report:", t), new Uint8Array(32));
    }
  }
  hexToSignedInt8(e) {
    let t;
    return (
      (t = "string" == typeof e ? parseInt(e, 16) : 255 & e),
      t > 127 ? t - 256 : t
    );
  }
  async findDevice(e, t, A) {
    const i = (await navigator.hid.getDevices()).filter(
      (A) => A.vendorId === e && A.productId === t,
    );
    if (0 == i.length) return i;
    for (let a of i)
      for (let e of a.collections)
        e.usagePage == A.usagePage &&
          e.usage == A.usage &&
          (a.opened || (await a.open()), (this.device = a));
    return !0;
  }
  async validateBin(e) {
    if (!e) throw new Error("固件文件不能为空");
    return ((this.upgradeData = e), !0);
  }
  async firmwareUpdate() {
    xe().upgrade.updateStatus = 1;
    const e = new Hr(this.device);
    return (
      await e.init(),
      await e.getDFUVersion(),
      await Hr.getBinVersion(this.upgradeData),
      await e.startUpgrade(this.upgradeData, (e) => {
        ((xe().upgrade.updateProgress = Number(e.data)),
          (xe().upgrade.updateStatus = e.status));
      }),
      await e.disconnect(),
      !0
    );
  }
}