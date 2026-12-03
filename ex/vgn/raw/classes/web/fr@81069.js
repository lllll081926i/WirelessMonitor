class fr {
  deviceInfo;
  device;
  reportId = 181;
  triggerStep = 0.01;
  dpiAllValueBuff = new Uint8Array(63);
  magneticMicroBuff = new Uint8Array(63);
  upgradeData = null;
  isRealTime = !1;
  constructor(e = {}) {
    ((this.device = e),
      (this.deviceInfo = {
        deviceOpen: !0,
        connectState: 1,
        online: !0,
        addr: [],
        info: {
          cid: -1,
          mid: -1,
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
        dongleRGBBar: {
          mode: 0,
          color: "rgb(255,0,0)",
          speed: 3,
          brightness: 3,
          time: 1,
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
        serveProvider: "kcMs2",
        manualPath: "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V5.pdf",
        groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
        mouseCfg: {
          dpiMin: 1,
          dpiMax: 5e4,
          dpiStep: 1,
          reportRate: 1,
          maxDpiStage: 6,
          enableMaxDpi: 6,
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
          angleTuneType: 1,
          sensor: {
            type: "3955",
            lod: 1,
            lodHeight: 0,
            motionSync: !1,
            angle: !1,
            ripple: !1,
            performanceState: !1,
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
              mode: -1,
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
              mode: 0,
              isDrag: !0,
              check: !1,
              init: {
                x: [0, 10, 20, 30, 40, 60, 80, 100],
                y: [0.1, 0.5, 0.8, 1.1, 1.3, 1.5],
              },
              list: [
                [0, 1],
                [10, 1],
                [20, 1],
                [50, 1],
                [80, 1],
              ],
            },
          ],
          magneticMicro: [
            {
              trigger: 0,
              quickTrigger: 0,
              quickTriggerSwitch: !1,
              tactileFeedback: 0,
              tactileFeedbackSwitch: !1,
              realTimeTrigger: 0,
            },
            {
              trigger: 0,
              quickTrigger: 0,
              quickTriggerSwitch: !1,
              tactileFeedback: 0,
              tactileFeedbackSwitch: !1,
              realTimeTrigger: 0,
            },
          ],
        },
        isSleep: !1,
        lodState: !0,
        moveSyncState: !0,
        straightLineState: !0,
        wavyLineState: !0,
        modeState: !0,
        frPowerState: !1,
        angleValueState: !0,
        fps20kState: !0,
        sliderLodState: !0,
        isDpiDynSenState: !1,
        isMagneticMicroState: !1,
      }),
      [6718, 6715, 6716, 6688, 6689, 6709, 6710, 6691, 6690].includes(
        this.device.productId,
      ) && (this.deviceInfo.isWired = !1),
      [6718, 4165, 4162, 6715, 4156, 6709, 4131, 6688, 4133, 6690].includes(
        this.device.productId,
      ) &&
        ((this.deviceInfo.mouseCfg.sensor.type = "3950"),
        (this.deviceInfo.mouseCfg.dpiMin = 50),
        (this.deviceInfo.mouseCfg.dpiStep = 50),
        (this.deviceInfo.mouseCfg.dpiMax = 42e3),
        (this.deviceInfo.sliderLodState = !1)),
      [4131, 6688, 4132, 6689].includes(this.device.productId) &&
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf"),
      [4156, 6709, 4157, 6710].includes(this.device.productId) &&
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-dragonfly3-mini.pdf"),
      [6718, 4165].includes(this.device.productId) &&
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-dragonfly3-RTJ.pdf"));
  }
  async getDeviceAllData() {
    if (0 == this.deviceInfo.isWired) {
      if (
        (await this.getMsConnectionStatus(),
        await this.delay(50),
        1 == this.deviceInfo.isSleep)
      )
        return !1;
      (await this.getMsDoneleVersion(), await this.delay(50));
    }
    return (
      await this.getDeviceInfo(),
      await this.delay(50),
      await this.getMsKey(),
      await this.delay(50),
      await this.getMsDpiInfo(),
      await this.delay(50),
      await this.getMsLightOffTime(),
      await this.delay(50),
      await this.getMsDpiDynSen(),
      await this.delay(50),
      await this.getMagneticMicro(),
      await this.delay(50),
      await this.getTactileFeedback(),
      await this.delay(50),
      await this.getMsVersion(),
      !0
    );
  }
  async getMsConnectionStatus() {
    const e = new Uint8Array(63);
    return ((this.reportId = 181), (e[0] = 3), await this.sendHidBuffer(e), !0);
  }
  async getMsVersion() {
    nt("version" + this.deviceInfo.info.pid, 0);
    const e = new Uint8Array(63);
    return ((this.reportId = 179), (e[0] = 4), await this.sendHidBuffer(e), !0);
  }
  async getMsDoneleVersion() {
    nt("version" + this.deviceInfo.info.pid, 1);
    const e = new Uint8Array(63);
    return (
      (this.reportId = 179),
      (e[0] = 4),
      (e[1] = 1),
      await this.sendHidBuffer(e),
      !0
    );
  }
  async getDeviceInfo() {
    const e = new Uint8Array(63);
    return ((this.reportId = 179), (e[0] = 6), await this.sendHidBuffer(e), !0);
  }
  async setDeviceProfile(e) {
    const t = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (t[0] = 14),
      (t[1] = e),
      await this.sendHidBuffer(t),
      await this.delay(1e3),
      !0
    );
  }
  async deviceRestore() {
    const e = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (e[0] = 15),
      (e[1] = 255),
      await this.sendHidBuffer(e),
      rt("dpiDynSen-" + this.deviceInfo.info.pid),
      !0
    );
  }
  async getMsKey() {
    const e = new Uint8Array(63);
    ((this.reportId = 179), (e[0] = 98));
    for (let t = 0; t < 5; t++)
      ((e[1] = t), await this.sendHidBuffer(e), await this.delay(100));
    return !0;
  }
  async getMsDpiInfo() {
    const e = new Uint8Array(63);
    return (
      (this.reportId = 179),
      (e[0] = 73),
      await this.sendHidBuffer(e),
      !0
    );
  }
  async getMsDpiDynSen() {
    const e = new Uint8Array(63);
    return (
      (this.reportId = 179),
      (e[0] = 79),
      (e[1] = this.deviceInfo.profile),
      await this.sendHidBuffer(e),
      !0
    );
  }
  async setMsDpiDynSen(e) {
    if (0 == e.mode)
      if (1 == e.type) {
        const t = ot("dpiDynSen-" + this.deviceInfo.info.pid);
        null == t
          ? nt("dpiDynSen-" + this.deviceInfo.info.pid, JSON.stringify(e.list))
          : (e.list = JSON.parse(t));
      } else
        nt("dpiDynSen-" + this.deviceInfo.info.pid, JSON.stringify(e.list));
    const t = new Uint8Array(63);
    if (
      ((this.reportId = 179),
      (t[0] = 78),
      (t[1] = this.deviceInfo.profile),
      (t[2] = -1 == e.mode ? 0 : 1),
      (t[3] = e.mode),
      (t[4] = 0),
      (t[5] = e.list.length),
      e.mode >= 0)
    )
      for (let A = 0; A < e.list.length; A++) {
        const i = e.list[A],
          a = rr(i[0]),
          s = 16 * i[1];
        ((t[6 + 4 * A] = a[0]),
          (t[7 + 4 * A] = a[1]),
          (t[8 + 4 * A] = s),
          (t[9 + 4 * A] = 0));
      }
    await this.sendHidBuffer(t);
    for (let A = 0; A < this.deviceInfo.mouseCfg.dpiDynSenList.length; A++)
      this.deviceInfo.mouseCfg.dpiDynSenList[A].mode == e.mode
        ? ((this.deviceInfo.mouseCfg.dpiDynSenList[A].check = !0),
          (this.deviceInfo.mouseCfg.dpiDynSenList[A].list = e.list))
        : (this.deviceInfo.mouseCfg.dpiDynSenList[A].check = !1);
    return (xe().setDeviceInfo(this.deviceInfo), !0);
  }
  async setMsDpi() {
    return (
      (this.reportId = 179),
      (this.dpiAllValueBuff[0] = 72),
      await this.sendHidBuffer(this.dpiAllValueBuff),
      !0
    );
  }
  async setMsCurrentDPI(e) {
    return (
      1 != this.deviceInfo.isSleep &&
      ((this.dpiAllValueBuff[1] = e),
      (this.dpiAllValueBuff[2] = e),
      (this.dpiAllValueBuff[3] = e),
      await this.setMsDpi(),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setMsDPIValue(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = rr(t);
    return (
      (this.dpiAllValueBuff[5 + 2 * e] = A[0]),
      (this.dpiAllValueBuff[5 + 2 * e + 1] = A[1]),
      (this.dpiAllValueBuff[21 + 2 * e] = A[0]),
      (this.dpiAllValueBuff[21 + 2 * e + 1] = A[1]),
      await this.setMsDpi(),
      (this.deviceInfo.mouseCfg.dpis[e].value = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDpiXYValue(e, t, A) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const i = rr(t);
    ((this.dpiAllValueBuff[5 + 2 * e] = i[0]),
      (this.dpiAllValueBuff[5 + 2 * e + 1] = i[1]));
    const a = rr(A);
    return (
      (this.dpiAllValueBuff[21 + 2 * e] = a[0]),
      (this.dpiAllValueBuff[21 + 2 * e + 1] = a[1]),
      await this.setMsDpi(),
      (this.deviceInfo.mouseCfg.dpis[e].x = t),
      (this.deviceInfo.mouseCfg.dpis[e].y = A),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  handleDpiData(e) {
    ((this.dpiAllValueBuff = e),
      (this.deviceInfo.mouseCfg.currentDpi = e[1]),
      (this.deviceInfo.mouseCfg.maxDpiStage = e[4]));
    const t = e.slice(5, 20),
      A = e.slice(21, 36),
      i = ["#FF0000", "#0000FF", "#00FF00", "#FFFF00", "#00FFFF", "#FF00FF"];
    for (let a = 0; a < this.deviceInfo.mouseCfg.maxDpiStage; a++) {
      const e = 2 * a,
        s = e + 2,
        n = t.slice(e, s),
        o = A.slice(e, s),
        r = lr(n[0], n[1]),
        l = lr(o[0], o[1]);
      if (r > 0 || l > 0) {
        const e = i[a];
        this.deviceInfo.mouseCfg.dpis[a] = { value: r, x: r, y: l, color: e };
      }
    }
    return !0;
  }
  async setMsKeyFunction(e, t) {
    if (1 == this.deviceInfo.isSleep || e > 4) return !1;
    const A = 1 == e ? 2 : 2 == e ? 1 : e,
      i = new Uint8Array(63);
    ((this.reportId = 179), (i[0] = 82), (i[1] = A));
    let a = [t.type, t.param];
    if (0 == t.type) ((i[3] = 9), (i[4] = $o[t.param]));
    else if (1 == t.type) ((i[3] = 1), (i[4] = $o[t.param]));
    else if (2 == t.type) ((i[3] = 5), (i[4] = er[t.param]));
    else if (3 == t.type)
      ((i[3] = 1), (i[4] = 0), (i[5] = 0), (i[6] = 256 == t.param ? 254 : 2));
    else {
      if (6 == t.type) return !0;
      if (11 == t.type)
        ((i[3] = 1),
          (i[4] = 0),
          (i[5] = 256 == t.param ? 2 : 254),
          (a = ["b", t.param]));
      else if (5 == t.type) return !0;
    }
    return (
      await this.sendHidBuffer(i),
      (this.deviceInfo.mouseCfg.keys[e] = a),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMultimedia(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = 1 == e ? 2 : 2 == e ? 1 : e,
      i = new Uint8Array(63);
    ((this.reportId = 179), (i[0] = 82), (i[1] = A));
    const a = tr[t];
    return (
      (i[3] = 1 == [111, 112, 394, 547, 551, 402, 404].includes(t) ? 8 : 3),
      (i[4] = a[0]),
      (i[5] = a[1]),
      (i[6] = a[2]),
      await this.sendHidBuffer(i),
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
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = 1 == e ? 2 : 2 == e ? 1 : e,
      i = new Uint8Array(63);
    ((this.reportId = 179), (i[0] = 82), (i[1] = A), (i[3] = 2));
    let a = t[0].value;
    if (t.length > 1) {
      let e = 0;
      for (let A = 0; A < t.length; A++)
        (0 == t[A].type && (e += t[A].value),
          1 == t[A].type && (a = t[A].value));
      i[4] = e;
    } else
      0 == t[0].type &&
        (8 == a
          ? (a = 227)
          : 128 == a
            ? (a = 231)
            : 1 == a
              ? (a = 224)
              : 16 == a
                ? (a = 228)
                : 4 == a
                  ? (a = 226)
                  : 64 == a
                    ? (a = 230)
                    : 2 == a
                      ? (a = 225)
                      : 32 == a && (a = 229));
    return (
      (i[5] = a),
      await this.sendHidBuffer(i),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = { isMedia: !1, contexts: t }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMagneticMicro(e = !1) {
    const t = new Uint8Array(63);
    return (
      (this.reportId = 179),
      (t[0] = 101),
      (this.isRealTime = e),
      await this.sendHidBuffer(t),
      !0
    );
  }
  async getTactileFeedback() {
    const e = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (e[0] = 105),
      await this.sendHidBuffer(e),
      !0
    );
  }
  handleRealTimeTriggerData(e) {
    const t = e.slice(2, 24),
      A = e.slice(24, 46),
      i = Math.trunc((lr(t[10], t[11]) / 65) * 100);
    this.deviceInfo.mouseCfg.magneticMicro[0].realTimeTrigger = i;
    const a = Math.trunc((lr(A[10], A[11]) / 65) * 100);
    return (
      (this.deviceInfo.mouseCfg.magneticMicro[1].realTimeTrigger = a),
      xe().setDeviceInfoRealTimeTrigger(0, i),
      xe().setDeviceInfoRealTimeTrigger(1, a),
      !0
    );
  }
  handleMagneticKeyData(e) {
    this.magneticMicroBuff = e;
    const t = e.slice(2, 24),
      A = e.slice(24, 46);
    let i = lr(t[5], t[6]);
    const a = sr.find((e) => e.value === i)?.option;
    this.deviceInfo.mouseCfg.magneticMicro[0].trigger = a;
    let s = lr(t[13], t[14]);
    const n = nr.find((e) => e.value === s)?.option,
      o = 18 == t[12];
    ((this.deviceInfo.mouseCfg.magneticMicro[0].quickTrigger =
      null == n ? 1 : n),
      (this.deviceInfo.mouseCfg.magneticMicro[0].quickTriggerSwitch = o),
      (i = lr(A[5], A[6])));
    const r = sr.find((e) => e.value === i)?.option;
    ((this.deviceInfo.mouseCfg.magneticMicro[1].trigger = r),
      (s = lr(A[13], A[14])));
    const l = nr.find((e) => e.value === s)?.option,
      c = 18 == A[12];
    return (
      (this.deviceInfo.mouseCfg.magneticMicro[1].quickTrigger =
        null == l ? 1 : l),
      (this.deviceInfo.mouseCfg.magneticMicro[1].quickTriggerSwitch = c),
      !0
    );
  }
  async setTriggerPoint(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    this.magneticMicroBuff[0] = 85;
    const A = sr.find((e) => e.option === t)?.value,
      [i, a] = rr(A),
      s = 10 == A ? 5 : A - 10,
      [n, o] = rr(s);
    ((1 != e && 0 != e) ||
      ((this.magneticMicroBuff[7] = i),
      (this.magneticMicroBuff[8] = a),
      (this.magneticMicroBuff[9] = n),
      (this.magneticMicroBuff[10] = o),
      (this.deviceInfo.mouseCfg.magneticMicro[0].trigger = t)),
      (2 != e && 0 != e) ||
        ((this.magneticMicroBuff[29] = i),
        (this.magneticMicroBuff[30] = a),
        (this.magneticMicroBuff[31] = n),
        (this.magneticMicroBuff[32] = o),
        (this.deviceInfo.mouseCfg.magneticMicro[1].trigger = t)));
    const r = 12 - t;
    if (
      r < this.deviceInfo.mouseCfg.magneticMicro[0].quickTrigger ||
      r < this.deviceInfo.mouseCfg.magneticMicro[1].quickTrigger
    ) {
      const t = nr.find((e) => e.option === r)?.value ?? 1,
        [A, i] = rr(t);
      ((1 != e && 0 != e) ||
        ((this.magneticMicroBuff[15] = A),
        (this.magneticMicroBuff[16] = i),
        (this.magneticMicroBuff[17] = A),
        (this.magneticMicroBuff[18] = i),
        (this.deviceInfo.mouseCfg.magneticMicro[0].quickTrigger =
          0 == r ? 1 : r),
        (this.deviceInfo.mouseCfg.magneticMicro[0].quickTriggerSwitch =
          0 != r)),
        (2 != e && 0 != e) ||
          ((this.magneticMicroBuff[37] = A),
          (this.magneticMicroBuff[38] = i),
          (this.magneticMicroBuff[39] = A),
          (this.magneticMicroBuff[40] = i),
          (this.deviceInfo.mouseCfg.magneticMicro[1].quickTrigger =
            0 == r ? 1 : r),
          (this.deviceInfo.mouseCfg.magneticMicro[1].quickTriggerSwitch =
            0 != r)));
    }
    this.reportId = 179;
    const l = this.magneticMicroBuff;
    return (
      await this.sendHidBuffer(new Uint8Array(l)),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setQuickTrigger(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = nr.find((e) => e.option === t)?.value ?? 1,
      [i, a] = rr(A);
    ((this.magneticMicroBuff[0] = 85),
      (this.magneticMicroBuff[14] = 1 == A ? 2 : 18),
      (1 != e && 0 != e) ||
        ((this.magneticMicroBuff[15] = i),
        (this.magneticMicroBuff[16] = a),
        (this.magneticMicroBuff[17] = i),
        (this.magneticMicroBuff[18] = a),
        (this.deviceInfo.mouseCfg.magneticMicro[0].quickTrigger =
          0 == t ? 1 : t),
        (this.deviceInfo.mouseCfg.magneticMicro[0].quickTriggerSwitch =
          0 != t)),
      (2 != e && 0 != e) ||
        ((this.magneticMicroBuff[37] = i),
        (this.magneticMicroBuff[38] = a),
        (this.magneticMicroBuff[39] = i),
        (this.magneticMicroBuff[40] = a),
        (this.deviceInfo.mouseCfg.magneticMicro[1].quickTrigger =
          0 == t ? 1 : t),
        (this.deviceInfo.mouseCfg.magneticMicro[1].quickTriggerSwitch =
          0 != t)),
      (this.reportId = 179));
    const s = this.magneticMicroBuff;
    return (await this.sendHidBuffer(new Uint8Array(s)), !0);
  }
  async setTactileFeedback(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = new Uint8Array(20);
    return (
      (A[0] = 89),
      (A[1] = 6),
      (1 != e && 0 != e) ||
        ((A[2] = t),
        (A[3] = t),
        (this.deviceInfo.mouseCfg.magneticMicro[0].tactileFeedback = t),
        (this.deviceInfo.mouseCfg.magneticMicro[0].tactileFeedbackSwitch =
          0 != t)),
      (2 != e && 0 != e) ||
        ((A[4] = t),
        (A[5] = t),
        (this.deviceInfo.mouseCfg.magneticMicro[1].tactileFeedback = t),
        (this.deviceInfo.mouseCfg.magneticMicro[1].tactileFeedbackSwitch =
          0 != t)),
      (this.reportId = 181),
      await this.sendHidBuffer(A),
      !0
    );
  }
  handleKeyData(e) {
    const t = 1 == e[1] ? 2 : 2 == e[1] ? 1 : e[1],
      A = e[3];
    if (0 == A) {
      const e = ["0x0100", "0x0200", "0x0400", "0x0800", "0x1000"];
      this.deviceInfo.mouseCfg.keys[t] = ["1", e[t]];
    } else if (1 == A)
      if (0 == e[4]) {
        if (e[5] > 0) {
          const A = 2 == e[5] ? "0x0100" : "0x0200";
          this.deviceInfo.mouseCfg.keys[t] = ["b", A];
        }
        if (e[6] > 0) {
          const A = 2 == e[6] ? "0x0200" : "0x0100";
          this.deviceInfo.mouseCfg.keys[t] = ["3", A];
        }
      } else {
        const A = "0x" + e[4].toString(16) + "00";
        this.deviceInfo.mouseCfg.keys[t] = ["1", A];
      }
    else if (2 == A && 0 == e[4]) {
      let A = e[5],
        i = "1";
      227 == A
        ? ((A = 8), (i = "0"))
        : 231 == A
          ? ((A = 128), (i = "0"))
          : 224 == A
            ? ((A = 1), (i = "0"))
            : 228 == A
              ? ((A = 16), (i = "0"))
              : 226 == A
                ? ((A = 4), (i = "0"))
                : 230 == A
                  ? ((A = 64), (i = "0"))
                  : 225 == A
                    ? ((A = 2), (i = "0"))
                    : 229 == A && ((A = 32), (i = "0"));
      let a = [];
      (a.push({ type: i, value: A }),
        (this.deviceInfo.mouseCfg.keys[t] = ["5", "0x0000"]),
        (this.deviceInfo.mouseCfg.shortCutKey[t] = {
          isMedia: !1,
          contexts: a,
        }));
    } else if (2 == A && e[4] > 0) {
      let A = [];
      (5 == e[4]
        ? (A.push({ type: "0", value: 1 }), A.push({ type: "0", value: 4 }))
        : 3 == e[4]
          ? (A.push({ type: "0", value: 1 }), A.push({ type: "0", value: 2 }))
          : 9 == e[4]
            ? (A.push({ type: "0", value: 1 }), A.push({ type: "0", value: 8 }))
            : 6 == e[4]
              ? (A.push({ type: "0", value: 2 }),
                A.push({ type: "0", value: 4 }))
              : 12 == e[4]
                ? (A.push({ type: "0", value: 4 }),
                  A.push({ type: "0", value: 8 }))
                : 10 == e[4]
                  ? (A.push({ type: "0", value: 2 }),
                    A.push({ type: "0", value: 8 }))
                  : 7 == e[4]
                    ? (A.push({ type: "0", value: 1 }),
                      A.push({ type: "0", value: 2 }),
                      A.push({ type: "0", value: 4 }))
                    : 13 == e[4]
                      ? (A.push({ type: "0", value: 1 }),
                        A.push({ type: "0", value: 4 }),
                        A.push({ type: "0", value: 8 }))
                      : 11 == e[4]
                        ? (A.push({ type: "0", value: 1 }),
                          A.push({ type: "0", value: 2 }),
                          A.push({ type: "0", value: 8 }))
                        : 14 == e[4]
                          ? (A.push({ type: "0", value: 2 }),
                            A.push({ type: "0", value: 4 }),
                            A.push({ type: "0", value: 8 }))
                          : 15 == e[4]
                            ? (A.push({ type: "0", value: 1 }),
                              A.push({ type: "0", value: 2 }),
                              A.push({ type: "0", value: 4 }),
                              A.push({ type: "0", value: 8 }))
                            : A.push({ type: "0", value: e[4] }),
        A.push({ type: "1", value: e[5] }),
        (this.deviceInfo.mouseCfg.keys[t] = ["5", "0x0000"]),
        (this.deviceInfo.mouseCfg.shortCutKey[t] = {
          isMedia: !1,
          contexts: A,
        }));
    } else if (3 == A || 8 == A) {
      const A = this.findKeyByValue(tr, [e[4], e[5], e[6]]);
      ((this.deviceInfo.mouseCfg.keys[t] = ["5", "0x0000"]),
        (this.deviceInfo.mouseCfg.shortCutKey[t] = {
          isMedia: !0,
          contexts: [{ type: "2", value: A }],
        }));
    } else if (4 == A) {
      const e = ot(this.deviceInfo.serveProvider + "macroIndex" + t);
      this.deviceInfo.mouseCfg.keys[t] = ["6", e];
      let A = { name: "", contexts: [], cycleTime: 0 };
      this.deviceInfo.mouseCfg.macros.push(A);
    } else if (5 == A) {
      const A = "0x" + e[4].toString(16) + "00";
      this.deviceInfo.mouseCfg.keys[t] = ["2", A];
    } else 9 == A && (this.deviceInfo.mouseCfg.keys[t] = ["0", "0x0000"]);
    return !0;
  }
  findKeyByValue(e, t) {
    for (const [A, i] of Object.entries(e))
      if (
        Array.isArray(i) &&
        i.length === t.length &&
        i.every((e, A) => e === t[A])
      )
        return A;
    return null;
  }
  async getMsLightOffTime() {
    const e = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (e[0] = 10),
      (e[1] = 2),
      await this.sendHidBuffer(e),
      !0
    );
  }
  async setMsLightOffTime(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (t[0] = 10),
      (t[1] = 1),
      (t[2] = e),
      (t[4] = e),
      await this.sendHidBuffer(t),
      (this.deviceInfo.mouseCfg.sleepTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsReportRate(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (t[0] = 65),
      (t[1] = e),
      (t[2] = e),
      (t[3] = 0),
      (t[4] = 1),
      (t[5] = 2),
      (t[6] = 3),
      (t[7] = 4),
      (t[8] = 5),
      (t[9] = 7),
      (t[10] = 6),
      await this.sendHidBuffer(t),
      (this.deviceInfo.mouseCfg.reportRate = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDebounceTime(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = new Uint8Array(20);
    return (
      (this.reportId = 181),
      (t[0] = 67),
      (t[1] = this.handleDTimeForSet(e)),
      await this.sendHidBuffer(t),
      (this.deviceInfo.mouseCfg.debounceTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  handleDTimeForSet(e) {
    return (e <= 2 && (e += 2), e);
  }
  handleDTimeForGet(e) {
    return (e <= 4 && (e -= 2), e);
  }
  async setMsDriverPerformance(e, t) {
    this.reportId = 181;
    let A = new Uint8Array(20);
    return (
      (A[0] = 66),
      (A[1] = 0),
      (A[2] = this.deviceInfo.mouseCfg.sensor.ripple ? 1 : 2),
      (A[3] = this.deviceInfo.mouseCfg.sensor.angle ? 1 : 2),
      (A[4] = this.deviceInfo.mouseCfg.sensor.motionSync ? 1 : 2),
      (A[5] = 0),
      (A[6] = 1),
      (A[7] = this.deviceInfo.mouseCfg.sensor.performanceState ? 2 : 1),
      (A[8] = this.deviceInfo.mouseCfg.sensor.fps20k ? 2 : 1),
      (A[9] = 2),
      (A[10] = 255 & this.deviceInfo.mouseCfg.angleTune),
      (A[11] = this.deviceInfo.mouseCfg.sensor.lod),
      (A[e] = t),
      await this.sendHidBuffer(new Uint8Array(A)),
      !0
    );
  }
  async setMsLOD(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    let t = 1,
      A = e;
    if ("3955" == this.deviceInfo.mouseCfg.sensor.type) {
      const e = ir[3955]?.find((e) => e.option === A);
      ((A = e?.value), (t = 11));
    }
    return (
      await this.setMsDriverPerformance(t, A),
      (this.deviceInfo.mouseCfg.sensor.lod = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsRipple(e) {
    return (
      1 != this.deviceInfo.isSleep &&
      ((e = e ? 1 : 2),
      await this.setMsDriverPerformance(2, e),
      (this.deviceInfo.mouseCfg.sensor.ripple = 1 == e),
      !0)
    );
  }
  async setMsAngle(e) {
    return (
      1 != this.deviceInfo.isSleep &&
      ((e = e ? 1 : 2),
      await this.setMsDriverPerformance(3, e),
      (this.deviceInfo.mouseCfg.sensor.angle = 1 == e),
      !0)
    );
  }
  async setMsMotionSync(e) {
    return (
      1 != this.deviceInfo.isSleep &&
      ((e = e ? 1 : 2),
      await this.setMsDriverPerformance(4, e),
      (this.deviceInfo.mouseCfg.sensor.motionSync = 1 == e),
      !0)
    );
  }
  async setMsPerformanceState(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = e ? 2 : 1;
    return (
      await this.setMsDriverPerformance(7, t),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 1 == e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsSensorMode(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = 2 == e ? 2 : 1;
    return (
      await this.setMsDriverPerformance(7, t),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 2 == t),
      (this.deviceInfo.mouseCfg.sensor.sensorMode = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsSensorFPS20K(e) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const t = e ? 2 : 1;
    return (
      await this.setMsDriverPerformance(8, t),
      (this.deviceInfo.mouseCfg.sensor.fps20k = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setSensorAngleTune(e) {
    return (
      1 != this.deviceInfo.isSleep &&
      (await this.setMsDriverPerformance(10, 255 & e),
      (this.deviceInfo.mouseCfg.angleTune = e),
      !0)
    );
  }
  async sendLongData(e, t = 0) {
    let A = 0,
      i = e.length;
    const a = [];
    function s(e, t, A, i) {
      const a = new Uint8Array(63);
      return (
        (a[0] = 113),
        (a[1] = (t << 2) | (i << 1) | A),
        (a[2] = e.length),
        a.set(e, 3),
        a
      );
    }
    for (; i > 0;) {
      const n = i > 59 ? 59 : i,
        o = s(e.slice(59 * A, 59 * A + n), A, i > 59 ? 1 : 0, t);
      (a.push(o), A++, (i -= n));
    }
    return a;
  }
  async setMsMacro(e, t) {
    if (1 == this.deviceInfo.isSleep) return !1;
    const A = 1 == e ? 2 : 2 == e ? 1 : e;
    let i = 0;
    0 == t.mode
      ? (i = 1)
      : 1 == t.mode
        ? (i = 3)
        : 2 == t.mode
          ? (i = 2)
          : 3 == t.mode && (i = 0);
    let a = new Uint8Array(11);
    ((this.reportId = 179), (a[0] = 84), (a[1] = A), (a[2] = 0));
    const s = [];
    for (let c = 0; c < t.content.length; c++) {
      const e = t.content[c];
      if ((s.push(0), 2 == e.deviceType))
        (s.push(1 == e.keyStatus ? 136 : 8), s.push(Ar[e.value]));
      else if (1 == e.deviceType)
        switch (e.winValue) {
          case 225:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(2));
            break;
          case 229:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(32));
            break;
          case 224:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(1));
            break;
          case 228:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(16));
            break;
          case 226:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(4));
            break;
          case 230:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(64));
            break;
          case 227:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(8));
            break;
          case 231:
            (s.push(1 == e.keyStatus ? 130 : 2), s.push(128));
            break;
          default:
            (s.push(1 == e.keyStatus ? 129 : 1), s.push(e.winValue));
        }
      if ((s.push(0), e.delay >= 0)) {
        (s.push(0), s.push(15));
        const t = rr(e.delay);
        (s.push(t[0]), s.push(t[1]));
      }
    }
    const n = new Uint8Array(s),
      o = n.length + 6;
    ((a[3] = 255 & o), (a[4] = (o >>> 8) & 255), (a[5] = 177));
    const r = (i << 13) | t.num;
    ((a[6] = 255 & r),
      (a[7] = (r >>> 8) & 255),
      (a[8] = 0),
      (a[9] = 0),
      (a[10] = (n.length / 4) & 255));
    const l = new Uint8Array([...a, ...n]);
    if (l.length <= 62) await this.sendHidBuffer(l);
    else {
      const e = await this.sendLongData(l);
      for (let t = 0; t < e.length; t++) {
        const A = new Uint8Array(e[t]);
        (await this.sendHidBuffer(A), await this.delay(50));
      }
    }
    return (
      nt(this.deviceInfo.serveProvider + "macroIndex" + e, t.id - 1),
      (this.deviceInfo.mouseCfg.keys[e] = [6, t.id - 1]),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async readBuffer() {
    this.device.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer),
        A = t[0];
      if (4 == A) {
        const e =
          String.fromCharCode(t[2]) +
          String.fromCharCode(t[3]) +
          String.fromCharCode(t[4]) +
          String.fromCharCode(t[5]) +
          String.fromCharCode(t[6]);
        1 == this.deviceInfo.isWired ||
        1 == ot("version" + this.deviceInfo.info.pid)
          ? (this.deviceInfo.version.device = e)
          : (this.deviceInfo.version.dongle = e);
      } else if (6 == A) {
        this.deviceInfo.profile = t[1];
        const e = 1 == this.deviceInfo.isWired ? t[2] : t[3];
        ((this.deviceInfo.mouseCfg.reportRate = (e >> 4) & 15),
          (this.deviceInfo.mouseCfg.sensor.ripple = !!(4 & t[15])),
          (this.deviceInfo.mouseCfg.sensor.angle = !!(8 & t[15])),
          (this.deviceInfo.mouseCfg.sensor.motionSync = !!(16 & t[15])),
          (this.deviceInfo.mouseCfg.sensor.performanceState = !!(128 & t[15])),
          (this.deviceInfo.mouseCfg.sensor.sensorMode = 128 & t[15] ? 2 : 0),
          (this.deviceInfo.mouseCfg.debounceTime = t[30]),
          (this.deviceInfo.mouseCfg.debounceTime = this.handleDTimeForGet(
            t[30],
          )),
          (this.deviceInfo.battery = 127 & t[19]),
          (this.deviceInfo.mouseCfg.sensor.fps20k = 1 == t[52] ? 1 : 0),
          (this.deviceInfo.mouseCfg.angleTune = (t[55] << 24) >> 24),
          (this.deviceInfo.mouseCfg.sensor.lod =
            "3955" == this.deviceInfo.mouseCfg.sensor.type
              ? ir[this.deviceInfo.mouseCfg.sensor.type][t[61] - 1].option
              : 3 & t[15]),
          (this.deviceInfo.info.mid = t[57]));
      } else if (98 == A) this.handleKeyData(t);
      else if (226 == A)
        ((this.deviceInfo.battery = t[4]),
          (this.deviceInfo.mouseCfg.currentDpi = t[5]),
          (this.dpiAllValueBuff[1] = t[5]),
          (this.dpiAllValueBuff[2] = t[5]),
          (this.dpiAllValueBuff[3] = t[5]),
          (this.deviceInfo.mouseCfg.reportRate = t[6]),
          (this.deviceInfo.isSleep = 1 != t[2]));
      else if (73 == A) this.handleDpiData(t);
      else if (10 == A) this.deviceInfo.mouseCfg.sleepTime = t[2];
      else if (3 == A) this.deviceInfo.isSleep = 1 != t[6];
      else if (228 != A || (14 != t[2] && 15 != t[2]))
        if (79 == A) {
          const e = 0 == t[2] ? 0 : 0 == t[3] ? 4 : t[3];
          if (
            ((this.deviceInfo.mouseCfg.dpiDynSenList[e].check = !0),
            (this.deviceInfo.mouseCfg.dpiDynSenList[e].list = []),
            0 != e)
          ) {
            const A = t.slice(6, 6 + 4 * t[5]);
            for (let i = 0; i < t[5]; i++) {
              const t = A.slice(4 * i, 4 + 4 * i),
                a = lr(t[0], t[1]),
                s = Number((t[2] / 16).toFixed(1));
              this.deviceInfo.mouseCfg.dpiDynSenList[e].list.push([a, s]);
            }
          }
        } else if (101 == A) {
          if (1 == this.isRealTime)
            return (this.handleRealTimeTriggerData(t), !0);
          this.handleMagneticKeyData(t);
        } else
          105 == A &&
            ((this.deviceInfo.mouseCfg.magneticMicro[0].tactileFeedback = t[3]),
            (this.deviceInfo.mouseCfg.magneticMicro[0].tactileFeedbackSwitch =
              0 != t[3]),
            (this.deviceInfo.mouseCfg.magneticMicro[1].tactileFeedback = t[3]),
            (this.deviceInfo.mouseCfg.magneticMicro[1].tactileFeedbackSwitch =
              0 != t[3]));
      else (await this.delay(500), await this.getDeviceAllData());
      let i = xe().deviceInfo;
      (null == i ||
        (i.info.vid == this.deviceInfo.info.vid &&
          i.info.pid == this.deviceInfo.info.pid)) &&
        xe().setDeviceInfo(this.deviceInfo);
    };
  }
  async deviceClose() {
    void 0 !== this.device && this.device?.close();
  }
  getReportRate() {
    return _o;
  }
  getLod() {
    return ir[this.deviceInfo.mouseCfg.sensor.type]
      ? ir[this.deviceInfo.mouseCfg.sensor.type]
      : ir[3950];
  }
  getSleeptime() {
    return ar;
  }
  getTriggerOptions() {
    return sr;
  }
  getQuickTriggerOptions() {
    return nr;
  }
  getTactileFeedbackOptions() {
    return or;
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async sendHidBuffer(e) {
    this.device.opened || this.device.open();
    try {
      const t = this.reportId;
      await this.device.sendReport(t, e);
    } catch (t) {
      return (console.error("Failed to write report:", t), new Uint8Array(64));
    }
  }
  async findDevice(e, t, A) {
    let i = (await navigator.hid.getDevices()).filter(
      (A) => A.vendorId === e && A.productId === t,
    );
    if (
      (((13364 == e && 53250 == t) || (14621 == e && 4176 == t)) &&
        (i = await navigator.hid.requestDevice({
          filters: [{ vendorId: e, productId: t }],
        })),
      0 == i.length)
    )
      return i;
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
    if (
      ((xe().upgrade.updateStatus = 1),
      [4165, 4131, 4132, 4156, 4157, 4133, 4134].includes(
        this.device.productId,
      ))
    ) {
      const e = new Uint8Array(20);
      ((this.reportId = 179),
        (e[0] = 151),
        await this.sendHidBuffer(e),
        await this.delay(2e3),
        4165 == this.device.productId
          ? await this.findDevice(14621, 4176, { usagePage: 140, usage: 1 })
          : await this.findDevice(13364, 53250, { usagePage: 140, usage: 1 }));
    } else
      53250 == this.device.productId
        ? await this.findDevice(13364, 53250, { usagePage: 140, usage: 1 })
        : 4176 == this.device.productId &&
          (await this.findDevice(14621, 4176, { usagePage: 140, usage: 1 }));
    await this.delay(1e3);
    const e = new mr(this.device);
    (await e.init(), await e.getDFUVersion());
    const t = await e.startUpgrade(
      this.upgradeData,
      (e) => {
        switch (e.status) {
          case cr.Writing:
            xe().upgrade.updateProgress = Number(e.data);
            break;
          case cr.Verified:
            break;
          case cr.Done:
            ((xe().upgrade.updateProgress = 100),
              (xe().upgrade.updateStatus = 2));
            break;
          case cr.Error:
            ((xe().upgrade.updateStatus = 0),
              console.error("升级失败:", e.error));
        }
      },
      !0,
    );
    return (
      t.status === cr.Error &&
        ((xe().upgrade.updateStatus = 0),
        console.error("升级最终结果失败:", t.error)),
      !0
    );
  }
}