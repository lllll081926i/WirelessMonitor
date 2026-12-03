class ng {
  deviceInfo;
  device;
  featureDevice = {};
  reportId = 0;
  isRead = 1;
  mouseKeyBuff = new Uint8Array(0);
  mouseDpiBuff = new Uint8Array(0);
  mouseConfigBuff = new Uint8Array(0);
  pairTimerID = null;
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        deviceOpen: !0,
        connectState: _d.Connecting,
        online: !1,
        addr: [],
        info: {
          cid: 0,
          mid: 0,
          type: 1,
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
        serveProvider: "ryMs",
        manualPath: "",
        groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
        mouseCfg: {
          dpiMin: 50,
          dpiMax: 36e3,
          dpiStep: 50,
          reportRate: 1,
          maxDpiStage: 6,
          enableMaxDpi: 6,
          currentDpi: 2,
          xSpindown: 0,
          ySpindown: 0,
          dpiIsXy: !0,
          debounceTime: 8,
          supportLongDistance: !0,
          longDistance: !1,
          defaultLongDistance: !1,
          angleTune: 0,
          angleTuneState: -1,
          angleTuneType: 1,
          sensor: {
            cfg: {
              range: [
                { min: 50, max: 26e3, step: 50, DPIex: 0 },
                { min: 26e3, max: 36e3, step: 100, DPIex: 17 },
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
            delayMode: 0,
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
            ["1", "0x1000"],
            ["1", "0x0800"],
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
        },
        isSleep: !1,
        lodState: !0,
        moveSyncState: !0,
        straightLineState: !0,
        wavyLineState: !0,
        modeState: !0,
        delayModeState: !0,
        fps20kState: !1,
        fps20kTipsState: !1,
        angleValueState: !0,
      }),
      [6721, 6675, 6660, 6664, 6693, 6699].includes(this.deviceInfo.info.pid) &&
        (this.deviceInfo.isWired = !1));
  }
  async setDevice(e) {
    ((this.featureDevice = e), this.readBuffer());
  }
  async getDeviceAllData() {
    if (0 == this.deviceInfo.isWired) {
      if (0 == (await this.dongleInit()))
        return (console.log("鼠标2.4G连接失败!"), !1);
      await this.getMsDonleVersion();
    }
    if (
      (await this.getMsPowerSupply(),
      await this.getConfig(),
      await this.getMsVersion(),
      await this.getMsKey(),
      await this.getMsDpiInfo(),
      await this.getMsFps(),
      await this.getMsAngleValue(),
      [4100, 6660].includes(this.deviceInfo.info.pid))
    ) {
      this.deviceInfo.manualPath =
        "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf";
      parseInt(this.deviceInfo.version.device, 16) < 2066 &&
        ((this.deviceInfo.delayModeState = !1),
        (this.deviceInfo.angleValueState = !1));
    } else
      [4104, 6664].includes(this.deviceInfo.info.pid)
        ? (this.deviceInfo.manualPath =
            "https://cdn.vgnclub.com/guide/vgn-dragonflyY2V2.pdf")
        : [4168, 6721, 4136, 6693, 4143, 6699].includes(
              this.deviceInfo.info.pid,
            )
          ? ((this.deviceInfo.mouseCfg.sensor.type = "3950"),
            (this.deviceInfo.mouseCfg.dpiMax = 42e3),
            (this.deviceInfo.isSpecialDevice = !0),
            (this.deviceInfo.fps20kTipsState = !0),
            [4136, 6693].includes(this.deviceInfo.info.pid)
              ? (this.deviceInfo.manualPath =
                  "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf")
              : [4143, 6699].includes(this.deviceInfo.info.pid)
                ? (this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V5.pdf")
                : [4168, 6721].includes(this.deviceInfo.info.pid) &&
                  (this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF2V2.pdf"))
          : [4117, 6675].includes(this.deviceInfo.info.pid) &&
            (this.deviceInfo.manualPath =
              "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2.pdf");
    return (
      0 == this.deviceInfo.isWired &&
        (this.pairTimerID = setInterval(this.setStatus.bind(this), 2e3)),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async dongleInit() {
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead);
    if (1 == new Uint8Array(t.buffer, t.byteOffset, t.byteLength)[4]) return !1;
    const A = Uint8Array.of(246, 5, 0, 0, 0, 0, 0);
    await this.sendCmd(A, this.isRead);
  }
  async getDongleData(e = !0) {
    await this.delay(100);
    const t = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      A = await this.sendCmd(t, this.isRead),
      i = new Uint8Array(A.buffer, A.byteOffset, A.byteLength);
    if (e && 0 == i[0]) return await this.getDongleData(e);
    this.deviceInfo.battery = i[2];
    const a = Uint8Array.of(252, 0, 0, 0, 0, 0, 0),
      s = await this.sendCmd(a, this.isRead);
    return null != new Uint8Array(s.buffer, s.byteOffset, s.byteLength) && s;
  }
  async setDongleData() {
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return 1 == A[4]
      ? (xe().setDeviceInfoSingle("isSleep", !0), !1)
      : 0 != A[5] || (await this.setDongleData());
  }
  async setStatus() {
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    let i = !1;
    const a = A[2];
    1 == A[4] && (console.log("设备已休眠"), (i = !0));
    let s = xe().deviceInfo;
    (null == s ||
      (s.info.vid == this.deviceInfo.info.vid &&
        s.info.pid == this.deviceInfo.info.pid)) &&
      (xe().setDeviceInfoSingle("isSleep", i),
      xe().setDeviceInfoSingle("battery", a));
  }
  async getConfig() {
    const e = Uint8Array.of(Jd.GetConfig, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (
      (this.mouseConfigBuff = A),
      (this.deviceInfo.profile = A[8]),
      (this.deviceInfo.mouseCfg.debounceTime = A[9]),
      (this.deviceInfo.mouseCfg.sleepTime = pt(A[11], A[12])),
      (this.deviceInfo.mouseCfg.reportRate = A[15]),
      (this.deviceInfo.mouseCfg.sensor.lod = A[16]),
      (this.deviceInfo.mouseCfg.sensor.angle = 1 == A[17]),
      (this.deviceInfo.mouseCfg.sensor.ripple = 1 == A[18]),
      (this.deviceInfo.mouseCfg.sensor.motionSync = 1 == A[19]),
      (this.deviceInfo.mouseCfg.dpiEffect.state = 1 == A[31]),
      (this.deviceInfo.mouseCfg.dpiEffect.mode = A[32]),
      (this.deviceInfo.mouseCfg.dpiEffect.speed = A[33]),
      (this.deviceInfo.mouseCfg.dpiEffect.brightness = A[34]),
      (this.deviceInfo.mouseCfg.sensor.delayMode = A[40]),
      !0
    );
  }
  async getMsProfile() {
    const e = Uint8Array.of(Jd.GetProfile, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.profile = A[1]), !0);
  }
  async getMsDonleVersion() {
    const e = Uint8Array.of(Jd.GetDongleDeviceInfo, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (
      (this.deviceInfo.version.dongle =
        A[1].toString(16).padStart(2, "0") +
        A[0].toString(16).padStart(2, "0")),
      !0
    );
  }
  async getMsVersion() {
    const e = Uint8Array.of(Jd.GetDeviceInfo, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (
      (this.deviceInfo.version.device =
        A[6].toString(16).padStart(2, "0") +
        A[5].toString(16).padStart(2, "0")),
      !0
    );
  }
  async getMsPowerSupply(e = !0) {
    const t = Uint8Array.of(Jd.GetPowerSupply, 0, 0, 0, 0, 0, 0);
    let A = await this.sendCmd(t, this.isRead);
    if (0 == this.deviceInfo.isWired)
      return ((A = await this.getDongleData(e)), !0);
    const i = new Uint8Array(A.buffer, A.byteOffset, A.byteLength);
    return ((this.deviceInfo.battery = i[1]), !0);
  }
  async getMsKeyIndex(e) {
    const t = Uint8Array.of(Jd.GetKeyIndex, e, 0, 0, 0, 0, 0),
      A = await this.sendCmd(t, this.isRead);
    return new Uint8Array(A.buffer, A.byteOffset, A.byteLength);
  }
  async getMsKey() {
    const e = Uint8Array.of(
      Jd.GetAllKeyInfo,
      this.deviceInfo.profile,
      0,
      0,
      0,
      0,
      0,
    );
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (await this.handleKeyData(A), !0);
  }
  async setMsKeyFunction(e, t) {
    let A = [0, 0, 0, 0];
    const i = 3 === e ? 4 : 4 === e ? 3 : e;
    let a = [t.type, t.param];
    if (t.type == qd.MouseKey) A = eg[t.param];
    else if (t.type == qd.DPISwitch) A = Ag[t.param];
    else if (t.type == qd.UpDownRoll)
      ((A = [1, 0, 245, 255]),
        256 == t.param && (A = [1, 0, 245, 1]),
        (a = ["b", t.param]));
    else {
      if (t.type == qd.ShortcutKey) return !0;
      if (t.type == qd.FireKey) return !0;
      if (t.type == qd.Macro) {
        let e = 0;
        (0 == t.loopType
          ? (e = 2)
          : (1 != t.loopType && 2 != t.loopType) || (e = 1),
          (A = [9, e, t.param, 0]),
          (a = ["6", t.param]));
      }
    }
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const s = Uint8Array.of(Jd.SetKeyIndex, i, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(s, new Uint8Array(A)),
      (this.deviceInfo.mouseCfg.keys[e] = a),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMultimedia(e, t) {
    const A = 3 === e ? 4 : 4 === e ? 3 : e;
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const i = Uint8Array.of(Jd.SetKeyIndex, A, 0, 0, 0, 0, 0),
      a = ig[t];
    await this.sendCmdWithBuffer(i, new Uint8Array(a));
    let s = 0;
    for (const [n, o] of Object.entries(ig))
      if (o.every((e, t) => e === a[t])) {
        s = n;
        break;
      }
    return (
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = {
        isMedia: !0,
        contexts: [{ type: "2", value: s }],
      }),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsShortcutKey(e, t) {
    const A = 3 === e ? 4 : 4 === e ? 3 : e,
      i = Uint8Array.of(Jd.SetKeyIndex, A, 0, 0, 0, 0, 0);
    let a = [0, 0, 0, 0];
    for (let s = 0; s < t.length; s++) {
      let e = t[s].value;
      if (0 == t[s].type)
        switch (e) {
          case 8:
          case 128:
            e = 227;
            break;
          case 1:
            e = 224;
            break;
          case 16:
            e = 228;
            break;
          case 4:
            e = 226;
            break;
          case 64:
            e = 230;
            break;
          case 2:
            e = 225;
            break;
          case 32:
            e = 229;
        }
      a[s + 1] = e;
    }
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(i, new Uint8Array(a)),
      (this.deviceInfo.mouseCfg.keys[e] = ["5", "0x0000"]),
      (this.deviceInfo.mouseCfg.shortCutKey[e] = { isMedia: !1, contexts: t }),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setMsMacro(e) {
    const t = e.id,
      A = this.generateMacroData(e.num, e.content),
      i = Math.floor(A.length / 56);
    for (let a = 0; a <= i; a++) {
      const e = a == i ? 1 : 0,
        s = Uint8Array.of(Jd.SetMacro, t, a, A.length, e, 0, 0);
      let n = 56 * a,
        o = A.slice(n, n + 56);
      if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
        return !1;
      (await this.sendCmdWithBuffer(s, o), await this.delay(100));
    }
    return !0;
  }
  async getMsMacro(e) {
    const t = Uint8Array.of(Jd.GetMacro, e, 0, 0, 0, 0, 0),
      A = await this.sendCmd(t, this.isRead);
    return new Uint8Array(A.buffer, A.byteOffset, A.byteLength);
  }
  async handleKeyData(e) {
    this.mouseKeyBuff = e;
    const t = [
      e.slice(0, 4),
      e.slice(4, 8),
      e.slice(8, 12),
      e.slice(16, 20),
      e.slice(12, 16),
      e.slice(20, 24),
    ];
    for (let A = 0; A < t.length; A++) {
      let e = { name: "", contexts: [], cycleTime: 0 };
      const i = t[A];
      if (1 == i[0])
        switch (i[2]) {
          case 240:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0100"];
            break;
          case 241:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0200"];
            break;
          case 242:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0400"];
            break;
          case 244:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x1000"];
            break;
          case 243:
            this.deviceInfo.mouseCfg.keys[A] = ["1", "0x0800"];
            break;
          case 245:
            245 == i[2] && 0 == i[3]
              ? (this.deviceInfo.mouseCfg.keys[A] = ["3", "0x100"])
              : 245 == i[2] && 1 == i[3]
                ? (this.deviceInfo.mouseCfg.keys[A] = ["b", "0x100"])
                : 245 == i[2] &&
                  255 == i[3] &&
                  (this.deviceInfo.mouseCfg.keys[A] = ["b", "0x200"]);
            break;
          case 246:
            this.deviceInfo.mouseCfg.keys[A] = ["3", "0x200"];
        }
      else if (20 == i[0])
        switch (i[2]) {
          case 0:
            this.deviceInfo.mouseCfg.keys[A] = ["2", "0x0100"];
            break;
          case 1:
            this.deviceInfo.mouseCfg.keys[A] = ["2", "0x0200"];
            break;
          case 2:
            this.deviceInfo.mouseCfg.keys[A] = ["2", "0x0300"];
        }
      else if (0 == i[0]) {
        let e = "5";
        const t = [];
        if (i[1] > 0 && i[2] > 0 && i[3] > 0)
          (i[1] > 0 && t.push({ type: 0, value: Xd[i[1]] }),
            i[2] > 0 && t.push({ type: 0, value: Xd[i[2]] }),
            i[3] > 0 && t.push({ type: 1, value: i[3] }));
        else if (i[1] > 0 && i[2] > 0)
          (i[1] > 0 && t.push({ type: 0, value: Xd[i[1]] }),
            i[2] > 0 && t.push({ type: 1, value: i[2] }));
        else {
          let A = i[1],
            a = 1;
          switch (A) {
            case 227:
              ((A = 8), (a = 0));
              break;
            case 224:
              ((A = 1), (a = 0));
              break;
            case 228:
              ((A = 16), (a = 0));
              break;
            case 226:
              ((A = 4), (a = 0));
              break;
            case 230:
              ((A = 64), (a = 0));
              break;
            case 225:
              ((A = 2), (a = 0));
              break;
            case 229:
              ((A = 32), (a = 0));
              break;
            case 0:
              ((A = 32), (a = 0), (e = "0"));
          }
          t.push({ type: a, value: A });
        }
        ((this.deviceInfo.mouseCfg.keys[A] = [e, "0x0000"]),
          (this.deviceInfo.mouseCfg.shortCutKey[A] = {
            isMedia: !1,
            contexts: t,
          }));
      } else if (3 == i[0]) {
        this.deviceInfo.mouseCfg.keys[A] = ["5", "0x0000"];
        let e = 0;
        for (const [t, A] of Object.entries(ig))
          if (A.every((e, t) => e === i[t])) {
            e = t;
            break;
          }
        this.deviceInfo.mouseCfg.shortCutKey[A] = {
          isMedia: !0,
          contexts: [{ type: "2", value: e }],
        };
      } else 9 == i[0] && (this.deviceInfo.mouseCfg.keys[A] = ["6", i[2]]);
      this.deviceInfo.mouseCfg.macros.push(e);
    }
    return !0;
  }
  async getMsDpiInfo() {
    const e = Uint8Array.of(
      Jd.GetDpiInfo,
      this.deviceInfo.profile,
      0,
      0,
      0,
      0,
      0,
    );
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (this.handleDpiData(A), !0);
  }
  async setMsCurrentDPI(e) {
    ((this.mouseDpiBuff[0] = Jd.SetDpiInfo), (this.mouseDpiBuff[2] = e));
    let t = this.mouseDpiBuff.slice(0, 7),
      A = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(t, A),
      (this.deviceInfo.mouseCfg.currentDpi = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setMsMaxDPI(e) {
    delete this.deviceInfo.mouseCfg.dpis[e];
    let t = [];
    for (let a = 0; a < this.deviceInfo.mouseCfg.dpis.length; a++)
      null != this.deviceInfo.mouseCfg.dpis[a] &&
        t.push(this.deviceInfo.mouseCfg.dpis[a]);
    ((this.mouseDpiBuff[0] = Jd.SetDpiInfo),
      (this.mouseDpiBuff[2] =
        this.deviceInfo.mouseCfg.currentDpi > e
          ? this.deviceInfo.mouseCfg.currentDpi - 1
          : this.deviceInfo.mouseCfg.currentDpi),
      (this.mouseDpiBuff[3] = t.length));
    for (let a = 0; a < t.length; a++) {
      let e = 0,
        A = 0,
        i = "#fd7e00";
      void 0 !== t[a] && ((e = t[a].x), (A = t[a].y), (i = t[a].color));
      const s = ft(e),
        n = 8 + 2 * a;
      ((this.mouseDpiBuff[n] = s[0]), (this.mouseDpiBuff[n + 1] = s[1]));
      const o = ft(A),
        r = 24 + 2 * a;
      ((this.mouseDpiBuff[r] = o[0]), (this.mouseDpiBuff[r + 1] = o[1]));
      const l = gt(i),
        c = 40 + 3 * a;
      ((this.mouseDpiBuff[c] = l.r),
        (this.mouseDpiBuff[c + 1] = l.g),
        (this.mouseDpiBuff[c + 2] = l.b));
    }
    const A = this.mouseDpiBuff.slice(0, 7),
      i = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(A, i),
      (this.deviceInfo.mouseCfg.currentDpi =
        this.deviceInfo.mouseCfg.currentDpi > e
          ? this.deviceInfo.mouseCfg.currentDpi - 1
          : this.deviceInfo.mouseCfg.currentDpi),
      (this.deviceInfo.mouseCfg.dpis = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setMsAddDPI(e, t) {
    ((this.mouseDpiBuff[0] = Jd.SetDpiInfo),
      (this.mouseDpiBuff[2] = this.deviceInfo.mouseCfg.currentDpi),
      (this.mouseDpiBuff[3] = e + 1));
    const A = ft(t.x),
      i = 8 + 2 * e;
    ((this.mouseDpiBuff[i] = A[0]), (this.mouseDpiBuff[i + 1] = A[1]));
    const a = ft(t.y),
      s = 24 + 2 * e;
    ((this.mouseDpiBuff[s] = a[0]), (this.mouseDpiBuff[s + 1] = a[1]));
    const n = gt(t.color),
      o = 40 + 3 * e;
    ((this.mouseDpiBuff[o] = n.r),
      (this.mouseDpiBuff[o + 1] = n.g),
      (this.mouseDpiBuff[o + 2] = n.b));
    const r = this.mouseDpiBuff.slice(0, 7),
      l = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(r, l),
      this.deviceInfo.mouseCfg.dpis.push({
        value: t.value,
        x: t.x,
        y: t.y,
        color: t.color,
      }),
      !0)
    );
  }
  async setMsDPIValue(e, t) {
    const A = ft(t);
    this.mouseDpiBuff[0] = Jd.SetDpiInfo;
    const i = 8 + 2 * e;
    ((this.mouseDpiBuff[i] = A[0]), (this.mouseDpiBuff[i + 1] = A[1]));
    const a = 24 + 2 * e;
    ((this.mouseDpiBuff[a] = A[0]), (this.mouseDpiBuff[a + 1] = A[1]));
    const s = this.mouseDpiBuff.slice(0, 7),
      n = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(s, n),
      (this.deviceInfo.mouseCfg.dpis[e].value = t),
      (this.deviceInfo.mouseCfg.dpis[e].x = t),
      (this.deviceInfo.mouseCfg.dpis[e].y = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setDpiXYValue(e, t, A) {
    const i = ft(t);
    this.mouseDpiBuff[0] = Jd.SetDpiInfo;
    const a = 8 + 2 * e;
    ((this.mouseDpiBuff[a] = i[0]), (this.mouseDpiBuff[a + 1] = i[1]));
    const s = ft(A),
      n = 24 + 2 * e;
    ((this.mouseDpiBuff[n] = s[0]), (this.mouseDpiBuff[n + 1] = s[1]));
    const o = this.mouseDpiBuff.slice(0, 7),
      r = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(o, r),
      (this.deviceInfo.mouseCfg.dpis[e].x = t),
      (this.deviceInfo.mouseCfg.dpis[e].y = A),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  async setMsDPIColor(e, t) {
    const A = gt(t);
    this.mouseDpiBuff[0] = Jd.SetDpiInfo;
    const i = 40 + 3 * e;
    ((this.mouseDpiBuff[i] = A.r),
      (this.mouseDpiBuff[i + 1] = A.g),
      (this.mouseDpiBuff[i + 2] = A.b));
    const a = this.mouseDpiBuff.slice(0, 7),
      s = this.mouseDpiBuff.slice(8, 64);
    return (
      (0 != this.deviceInfo.isWired || 0 != (await this.setDongleData())) &&
      (await this.sendCmdWithBuffer(a, s),
      (this.deviceInfo.mouseCfg.dpis[e].color = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0)
    );
  }
  handleDpiData(e) {
    ((this.mouseDpiBuff = e),
      (this.deviceInfo.mouseCfg.currentDpi = e[2]),
      (this.deviceInfo.mouseCfg.maxDpiStage = e[3]));
    const t = e.slice(8, 24),
      A = e.slice(24, 40),
      i = e.slice(40, 64);
    for (let a = 0; a < this.deviceInfo.mouseCfg.maxDpiStage; a++) {
      const e = 2 * a,
        s = e + 2,
        n = t.slice(e, s),
        o = A.slice(e, s),
        r = 3 * a,
        l = r + 3,
        c = i.slice(r, l),
        d = pt(n[0], n[1]),
        g = pt(o[0], o[1]),
        u = yt(c, 0);
      this.deviceInfo.mouseCfg.dpis[a] = { value: d, x: d, y: g, color: u };
    }
    return !0;
  }
  async getMsReportRate() {
    const e = Uint8Array.of(Jd.GetReportRate, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.reportRate = A[1]), !0);
  }
  async getMsMotionSync() {
    const e = Uint8Array.of(Jd.GetMotionSync, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sensor.motionSync = 1 == A[1]), !0);
  }
  async getMsAngle() {
    const e = Uint8Array.of(Jd.GetAngle, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sensor.angle = 1 == A[1]), !0);
  }
  async getMsRipple() {
    const e = Uint8Array.of(Jd.GetRipple, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sensor.ripple = 1 == A[1]), !0);
  }
  async getMsLod() {
    const e = Uint8Array.of(Jd.GetLod, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sensor.lod = A[1]), !0);
  }
  async getMsDelayMode() {
    const e = Uint8Array.of(Jd.GetDelayMode, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sensor.delayMode = A[1]), !0);
  }
  async getMsSleepTime() {
    const e = Uint8Array.of(Jd.GetSleepTime, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.sleepTime = pt(A[1], A[2])), !0);
  }
  async getMsDebounceTime() {
    const e = Uint8Array.of(Jd.GetDebounceTime, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.mouseCfg.debounceTime = A[1]), !0);
  }
  async setDeviceProfile(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetProfile, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      await this.getDeviceAllData(),
      !0
    );
  }
  async setMsReportRate(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetReportRate, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.reportRate = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsLOD(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetLod, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.lod = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDelayMode(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetDelayMode, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.delayMode = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsMotionSync(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetMotionSync, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.motionSync = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsAngle(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetAngle, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.angle = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsRipple(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetRipple, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.ripple = 0 != e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsPerformanceState(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetFps, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sensor.performanceState = 0 == e ? 0 : 1),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsFps() {
    const e = Uint8Array.of(Jd.GetFps, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (
      (this.deviceInfo.mouseCfg.sensor.performanceState = 0 == A[1] ? 0 : 1),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsDebounceTime(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = Uint8Array.of(Jd.SetDebounceTime, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.debounceTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setMsLightOffTime(e) {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const t = ft(e),
      A = Uint8Array.of(Jd.SetSleepTime, t[0], t[1], 0, 0, 0, 0);
    (await this.sendCmdWithBuffer(A, new Uint8Array(0)), await this.delay(50));
    const i = Uint8Array.of(Jd.SetBluSleepTime, t[0], t[1], 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(i, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.sleepTime = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getMsAngleValue() {
    const e = Uint8Array.of(Jd.GetAngleValue, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    0 == this.deviceInfo.isWired && (t = await this.getDongleData());
    const A = 255 & new Uint8Array(t.buffer, t.byteOffset, t.byteLength)[1];
    return ((this.deviceInfo.mouseCfg.angleTune = A > 127 ? A - 256 : A), !0);
  }
  async setSensorAngleTune(e) {
    0 == this.deviceInfo.isWired && (await this.setDongleData());
    const t = Uint8Array.of(Jd.SetAngleValue, 255 & e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(t, new Uint8Array(0)),
      (this.deviceInfo.mouseCfg.angleTune = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  generateMacroData(e, t) {
    if (!Number.isInteger(e)) throw new Error("重复次数必须是整数");
    if (e < 0 || e > 65535) throw new Error("重复次数必须在0~65535范围内");
    const A = Math.floor(63);
    if (t.length > A) throw new Error(`事件数量超过限制，最多允许${A}个事件`);
    const i = [];
    (i.push(255 & e), i.push((e >> 8) & 255));
    for (const a of t) {
      let { value: e, keyStatus: t, delay: A, deviceType: s, winValue: n } = a;
      if ((2 == s && (n = tg[e]), !Number.isInteger(A) || A < 0 || A > 65535))
        throw new Error(`延迟时间必须是0~65535之间的整数，当前值: ${A}`);
      256 == A && (A = 255);
      const o = t ? 128 : 0,
        r = [255 & A, (A >> 8) & 255];
      (i.push(n), i.push(o), i.push(r[0]), i.push(r[1]));
    }
    if ((i.push(0, 0), i.length > 256))
      throw new Error(`宏数据长度超过256字节限制，当前长度: ${i.length}`);
    return new Uint8Array(i);
  }
  async deviceRestore() {
    if (0 == this.deviceInfo.isWired && 0 == (await this.setDongleData()))
      return !1;
    const e = Uint8Array.of(Jd.RestoreFactoryRelease, 0, 0, 0, 0, 0, 0);
    return (
      await this.sendCmdWithBuffer(e, new Uint8Array(0)),
      await this.delay(2e3),
      await this.getDeviceAllData(),
      !0
    );
  }
  async deviceClose() {
    (clearInterval(this.pairTimerID), (this.pairTimerID = null));
  }
  getReportRate() {
    return $d;
  }
  getLod() {
    return ag[this.deviceInfo.mouseCfg.sensor.type]
      ? ag[this.deviceInfo.mouseCfg.sensor.type]
      : ag[3950];
  }
  getSleeptime() {
    return sg;
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async sendCmdWithBuffer(e, t, A = 0) {
    let i = new Uint8Array(e.length + 1);
    (i.set(e, 0), (i[i.length - 1] = await this.getCrc(i)));
    for (var a = 0; a < t.length; a++) i = new Uint8Array([...i, t[a]]);
    for (; i.length < 64;) i = new Uint8Array([...i, 0]);
    return this.sendHidBuffer(i, A);
  }
  async sendCmd(e, t = 0) {
    let A = new Uint8Array(e.length + 1);
    for (A.set(e, 0), A[A.length - 1] = await this.getCrc(A); A.length < 64;)
      A = new Uint8Array([...A, 0]);
    return this.sendHidBuffer(A, t);
  }
  async sendHidBuffer(e, t) {
    this.device.opened || this.device.open();
    try {
      if ((await this.device.sendFeatureReport(this.reportId, e), t)) {
        return await this.device.receiveFeatureReport(this.reportId);
      }
    } catch (A) {
      return (
        console.error("Failed to send feature report1:", A),
        new DataView(new ArrayBuffer(0))
      );
    }
  }
  async getCrc(e) {
    for (var t = 0, A = 0; A < e.length; A++) t += e[A];
    return 255 - (255 & t);
  }
  readBuffer() {
    this.featureDevice.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer);
      if (15 == t[0]) return !1;
      (12 == t[0] &&
        ((this.deviceInfo.mouseCfg.currentDpi = t[1]),
        (this.mouseDpiBuff[2] = t[1])),
        xe().setDeviceInfo(this.deviceInfo));
    };
  }
}