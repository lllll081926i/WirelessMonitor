class uc {
  device = {};
  reportId = 0;
  triggerStep = 0.005;
  featureDevice = {};
  deviceInfo;
  isRead = 1;
  masterLightingBuff = new Uint8Array();
  sleepTimeBuff = new Uint8Array();
  customLightEffectBuff = new Uint8Array();
  slaveLightingBuff = new Uint8Array();
  performanceArray = new Uint8Array();
  constructor(e) {
    ((this.device = e),
      (this.deviceInfo = {
        baseInfo: { appVersion: "" },
        axisList: [],
        profile: 0,
        profileList: [
          { value: 0, name: "profileName.default1" },
          { value: 1, name: "profileName.default2" },
          { value: 2, name: "profileName.default3" },
          { value: 3, name: "profileName.default4" },
        ],
        deviceOpen: !0,
        battery: 0,
        performance: {
          reportingRate: 0,
          backlightSleepTime24G: 0,
          bluetoothBacklightSleepTime: 0,
          bluetoothDeepSleepTime: 0,
          preventAccidentalTouch: !1,
          rtStab: 0,
          isRtStatus: 0,
        },
        customLighting: [],
        lightInfo: {
          open: !1,
          colors: dc,
          mode: 1,
          direction: 0,
          speed: 0,
          luminance: 0,
          chroma: !1,
          dynamicColor: "",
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
        info: { vid: this.device.vendorId, pid: this.device.productId, id: 0 },
        isWired: !this.device.productName.includes("2.4G"),
        dongle: this.device.productName.includes("2.4G"),
        productName: this.device.productName.replace("Keyboard", ""),
        fn1: [],
        fn2: [],
        advancedKey: [],
        performanceModes: [],
        calibrations: [],
        rateList: nc,
        dynamicLight: rc,
        decorateDynamicLight: oc,
        presetList: [],
        sleepTimeState: !0,
      }));
  }
  async setDevice(e) {
    ((this.featureDevice = e), this.readBuffer());
  }
  async dongleInit() {
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead);
    if (1 == new Uint8Array(t.buffer, t.byteOffset, t.byteLength)[3]) return !1;
    const A = Uint8Array.of(246, 10, 0, 0, 0, 0, 0);
    await this.sendCmd(A, this.isRead);
  }
  async getDongleData() {
    await this.sleep(150);
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead),
      A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    if (1 == A[3] || 0 == A[0]) return (console.log("2.4G请求数据失败!"), !1);
    this.deviceInfo.battery = A[1] || 100;
    const i = Uint8Array.of(252, 0, 0, 0, 0, 0, 0),
      a = await this.sendCmd(i, this.isRead);
    return null != new Uint8Array(a.buffer, a.byteOffset, a.byteLength) && a;
  }
  async setDongleData() {
    const e = Uint8Array.of(247, 0, 0, 0, 0, 0, 0),
      t = await this.sendCmd(e, this.isRead);
    return (
      0 != new Uint8Array(t.buffer, t.byteOffset, t.byteLength)[5] ||
      (await this.setDongleData())
    );
  }
  async getDeviceAllData() {
    return 1 == this.deviceInfo.dongle && !1 === (await this.dongleInit())
      ? (console.log("键盘2.4G连接失败!"), !1)
      : (await this.getBattery(),
        await this.getProfile(),
        await this.getDeviceInfo(),
        await this.getKbOption(),
        await this.getKbMatrix(),
        await this.getMasterLighting(),
        await this.getCustomLightEffect(),
        await this.getSlaveLighting(),
        await this.getReport(),
        await this.getSleepTime(),
        await this.getAdvancedKey(),
        await this.getKeyItinerary(),
        await this.sleep(50),
        xe().setDeviceInfo(this.deviceInfo),
        !0);
  }
  syncDeviceInfo() {
    xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  async deviceClose() {
    this.syncDeviceInfo();
  }
  async getReport() {
    const e = Uint8Array.of(Ql.GetReturnRate, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.performance.reportingRate = A[2] || 0), !0);
  }
  async setReportingRate(e) {
    1 == this.deviceInfo.dongle && (await this.setDongleData());
    const t = Uint8Array.of(Ql.SetReturnRate, 0, e, 0, 0, 0, 0);
    return (
      await this.sendCmd(t, this.isRead),
      (this.deviceInfo.performance.reportingRate = e),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getBattery() {
    const e = Uint8Array.of(Ql.GetBatterLevel, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength / 4);
    return ((this.deviceInfo.battery = A[1] || 100), !0);
  }
  async getDeviceInfo() {
    const e = Uint8Array.of(Ql.GetDeviceInfo, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength),
      i = this.lowHighByteToNumber(A[1], A[2]);
    this.deviceInfo.info.id = i;
    let a = ee.cloneDeep(hl);
    if (2859 == i)
      ((this.deviceInfo.productName = "VGN Neon75 Pro"),
        (this.deviceInfo.axisList = Object.values(Yl)));
    else if (2905 == i)
      ((this.deviceInfo.productName = "VGN Neon75 Ultra"),
        (this.deviceInfo.axisList = Object.values(Yl)));
    else if (2904 == i)
      ((this.deviceInfo.productName = "VGN Neon75 He"),
        (this.deviceInfo.battery = 0),
        (this.deviceInfo.sleepTimeState = !1),
        (this.deviceInfo.deviceOpen = !1));
    else if (
      3237 == i ||
      3391 == i ||
      20564 == this.deviceInfo.info.pid ||
      20565 == this.deviceInfo.info.pid
    )
      ((this.deviceInfo.productName = "VGN Neon75 Extreme"),
        (this.deviceInfo.axisList =
          3237 == i ? Object.values(Zl) : Object.values(Jl)),
        (this.deviceInfo.presetList = await fl.rtParams("array")),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-neon75Extreme.pdf"));
    else if (
      3421 == this.deviceInfo.info.id ||
      3566 == this.deviceInfo.info.id
    ) {
      ((this.deviceInfo.sleepTimeState = !1),
        (this.deviceInfo.battery = 0),
        (this.deviceInfo.productName = "VGN Neon68 Extreme"),
        (this.deviceInfo.axisList = Object.values(Xl)),
        (this.triggerStep = 0.001),
        (a = ee.cloneDeep(gc)));
      const e = await an();
      (e.length > 0 && (this.deviceInfo.presetList = this.presetListData(e, a)),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-neon68Extreme.pdf"));
    } else if (3884 == i || 3885 == i) {
      ((this.deviceInfo.productName =
        3885 == i ? "Neon75 Air Tri-mode" : "Neon75 Air Wired"),
        (this.deviceInfo.axisList = Object.values(ql)),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-neon75Air.pdf"),
        (this.deviceInfo.dynamicLight = [...lc, ...rc]));
      const e = await an();
      (e.length > 0 && (this.deviceInfo.presetList = this.presetListData(e, a)),
        3884 == i &&
          ((this.deviceInfo.battery = 0),
          (this.deviceInfo.sleepTimeState = !1),
          (this.deviceInfo.deviceOpen = !1)));
    } else if (
      8214 == this.deviceInfo.info.pid ||
      10759 == this.deviceInfo.info.pid
    ) {
      ((this.deviceInfo.productName = "VGN Neon75 Turbo"),
        (this.deviceInfo.axisList = Object.values(_l)),
        (this.deviceInfo.manualPath =
          "https://cdn.vgnclub.com/guide/vgn-neon75Turbo.pdf"),
        (this.deviceInfo.dynamicLight = [...cc, ...rc]));
      const e = await an({
        vid: this.deviceInfo.info.vid,
        pid: this.deviceInfo.info.pid,
      });
      e.length > 0 && (this.deviceInfo.presetList = this.presetListData(e, a));
    }
    return (
      (this.deviceInfo.fn1 = a),
      (this.deviceInfo.baseInfo.appVersion =
        this.byteToHex(A[8]) + "" + this.byteToHex(A[7])),
      !0
    );
  }
  presetListData(e, t) {
    for (let A = 0; A < e.length; A++)
      for (let i = 0; i < e[A].rtParams.length; i++)
        for (let a = 0; a < t.length; a++)
          0 != t[a].keyCode &&
            t[a].value[2] == e[A].rtParams[i].keyValue &&
            ((e[A].rtParams[i].keyIndex = t[a].index),
            (e[A].rtParams[i].keyValue = [0, 0, e[A].rtParams[i].keyValue, 0]));
    return e;
  }
  async getSleepTime() {
    const e = Uint8Array.of(Ql.GetSleepTime, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return (
      (this.sleepTimeBuff = A.slice(8)),
      (this.deviceInfo.performance.bluetoothBacklightSleepTime =
        this.lowHighByteToNumber(A[8], A[9]) / 60),
      (this.deviceInfo.performance.backlightSleepTime24G =
        this.lowHighByteToNumber(A[10], A[11]) / 60),
      (this.deviceInfo.performance.bluetoothDeepSleepTime =
        this.lowHighByteToNumber(A[12], A[13]) / 60),
      !0
    );
  }
  async bluetoothBacklightSleepTime(e) {
    return (await this.setSleepTime({ type: 1, time: e }), !0);
  }
  async backlightSleepTime24G(e) {
    return (await this.setSleepTime({ type: 2, time: e }), !0);
  }
  async bluetoothDeepSleepTime(e) {
    return (await this.setSleepTime({ type: 3, time: e }), !0);
  }
  async setSleepTime(e) {
    let t = this.sleepTimeBuff;
    const A = this.numberToUint8Array(60 * e.time);
    (1 == e.type
      ? ((t[0] = A[0]),
        (t[1] = A[1]),
        (this.deviceInfo.performance.bluetoothBacklightSleepTime = e.time))
      : 2 == e.type
        ? ((t[2] = A[0]),
          (t[3] = A[1]),
          (this.deviceInfo.performance.backlightSleepTime24G = e.time))
        : 3 == e.type &&
          ((t[4] = A[0]),
          (t[5] = A[1]),
          (this.deviceInfo.performance.bluetoothDeepSleepTime = e.time)),
      1 == this.deviceInfo.dongle && (await this.setDongleData()));
    const i = Uint8Array.of(Ql.SetSleepTime, 0, 0, 0, 0, 0, 0);
    return (await this.sendCmdWithBuffer(i, t), (this.sleepTimeBuff = t), !0);
  }
  async setLightOff(e) {
    1 == this.deviceInfo.dongle && (await this.setDongleData());
    const t = Uint8Array.of(Ql.SetCloseLight, e, 0, 0, 0, 0, 0);
    return (await this.sendCmd(t, this.isRead), !0);
  }
  async getMasterLighting() {
    const e = Uint8Array.of(Ql.GetMainLight, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle &&
      ((t = await this.getDongleData()),
      0 == t && (await this.getMasterLighting()));
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    this.masterLightingBuff = A;
    const i = A[1];
    ((this.deviceInfo.lightInfo.open = 0 != i),
      (this.deviceInfo.lightInfo.mode = i));
    let a =
      4 === A[2] ? 0 : 3 === A[2] ? 1 : 2 === A[2] ? 2 : 1 === A[2] ? 3 : 4;
    ((this.deviceInfo.lightInfo.speed = a),
      (this.deviceInfo.lightInfo.luminance = A[3]));
    const s = A[4];
    this.deviceInfo.lightInfo.direction = !1;
    let n = 3 == i || (s % 2 == 0 && 4 != s);
    return (
      8193 == this.deviceInfo.info.pid && (n = 3 == i || s % 2 != 0 || 0 == s),
      (this.deviceInfo.lightInfo.chroma = n),
      !0
    );
  }
  async setLighting(e) {
    if (1 == e.lightType) await this.setSlaveLighting(e);
    else {
      if (0 == this.masterLightingBuff.length) return !1;
      let t = 0,
        A = this.masterLightingBuff.slice(0, 8);
      if (((A[0] = Ql.SetMainLight), void 0 !== e.mode))
        if (
          ((A[1] = e.mode),
          (this.deviceInfo.lightInfo.mode = e.mode),
          (this.deviceInfo.lightInfo.open = 0 != e.mode),
          22 == e.mode)
        ) {
          let e = 0 == this.deviceInfo.lightInfo.chroma ? 4 : 0;
          A[4] = e;
        } else if (3 == e.mode)
          ((A[4] = 8193 == this.deviceInfo.info.pid ? 7 : 8),
            (this.deviceInfo.lightInfo.chroma = !0));
        else if (0 == e.mode) t = 1;
        else {
          let e = 0 == this.deviceInfo.lightInfo.chroma ? 7 : 8;
          (8193 == this.deviceInfo.info.pid &&
            (e = 0 == this.deviceInfo.lightInfo.chroma ? 8 : 7),
            (A[4] = e));
        }
      else if (void 0 !== e.color) {
        const t = gt(e.color);
        ((A[5] = t.r),
          (A[6] = t.g),
          (A[7] = t.b),
          (this.deviceInfo.lightInfo.chroma = !1),
          (this.deviceInfo.lightInfo.dynamicColor = e.color));
      } else if (void 0 !== e.luminance)
        ((A[3] = e.luminance),
          (this.deviceInfo.lightInfo.luminance = e.luminance));
      else if (void 0 !== e.speed) {
        let t =
          4 === e.speed
            ? 0
            : 3 === e.speed
              ? 1
              : 2 === e.speed
                ? 2
                : 1 === e.speed
                  ? 3
                  : 4;
        ((A[2] = t), (this.deviceInfo.lightInfo.speed = e.speed));
      } else {
        if (void 0 === e.chroma) return !0;
        if (22 == A[1]) A[4] = 0 == e.chroma ? 4 : 0;
        else {
          let t = 0 == e.chroma ? 7 : 8;
          (8193 == this.deviceInfo.info.pid && (t = 0 == e.chroma ? 8 : 7),
            (A[4] = t));
        }
        this.deviceInfo.lightInfo.chroma = e.chroma;
      }
      if (
        (8193 == this.deviceInfo.info.pid && (await this.setLightOff(t)),
        1 == this.deviceInfo.dongle && 0 == (await this.setDongleData()))
      )
        return !1;
      (await this.sendCmd(A), (this.masterLightingBuff = A));
    }
    return (this.syncDeviceInfo(), !0);
  }
  async setLightChroma(e) {
    await this.setLighting(e);
  }
  initLightingData(e) {
    return [
      [e, this.deviceInfo.profile, 255, 0, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 1, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 2, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 3, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 4, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 5, 56, 0, 0],
      [e, this.deviceInfo.profile, 255, 6, 42, 1, 0],
    ];
  }
  async getCustomLightEffect() {
    const e = this.initLightingData(Ql.GetCustomizeLight);
    let t = [];
    for (var A = 0; A < e.length; A++) {
      let i = await this.sendCmd(new Uint8Array(e[A]), this.isRead);
      1 == this.deviceInfo.dongle && (i = await this.getDongleData());
      const a = new Uint8Array(i.buffer, i.byteOffset, i.byteLength);
      t = [...t, ...a];
    }
    let i = [];
    for (let a = 0; a < this.deviceInfo.fn1.length; a++) {
      let e = 3 * a,
        A = e + 3;
      if (e < t.length) {
        let s = t.slice(e, A),
          n = {};
        ((n.index = this.deviceInfo.fn1[a].index),
          (n.name = this.deviceInfo.fn1[a].name),
          (n.keyValue = this.deviceInfo.fn1[a].key),
          (n.r = s[0]),
          (n.g = s[1]),
          (n.b = s[2]),
          i.push(n));
      }
    }
    return (
      (this.deviceInfo.customLighting = i),
      (this.customLightEffectBuff = new Uint8Array(t)),
      !0
    );
  }
  async customSetLighting(e) {
    if (0 == this.customLightEffectBuff.length) return !1;
    let t = this.customLightEffectBuff,
      A = 3 * e.key;
    for (let s = 0; s < t.length; s += 3)
      ((t[A] = e.r), (t[A + 1] = e.g), (t[A + 2] = e.b));
    let i = this.initLightingData(Ql.SetCustomizeLight);
    const a = i.map((e, A) => {
      let i = 56 * A;
      return t.slice(i, i + 56);
    });
    for (let s = 0; s < i.length; s++)
      (1 == this.deviceInfo.dongle && (await this.setDongleData()),
        this.sendCmdWithBuffer(new Uint8Array(i[s]), a[s]));
    return (
      (this.customLightEffectBuff = t),
      (this.deviceInfo.customLighting[e.key].r = e.r),
      (this.deviceInfo.customLighting[e.key].g = e.g),
      (this.deviceInfo.customLighting[e.key].b = e.b),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getSlaveLighting() {
    const e = Uint8Array.of(Ql.GetSideLight, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle &&
      ((t = await this.getDongleData()),
      0 == t && (await this.getSlaveLighting()));
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    this.slaveLightingBuff = A;
    const i = A[1] || 0;
    ((this.deviceInfo.decorateLight.open = 0 != i),
      (this.deviceInfo.decorateLight.mode = i),
      (this.deviceInfo.decorateLight.speed = A[2]),
      (this.deviceInfo.decorateLight.luminance = A[3] || 0));
    const a = A[4] || 0;
    this.deviceInfo.decorateLight.direction = a;
    let s = 3 == i || a % 2 == 0;
    return (
      8193 == this.deviceInfo.info.pid && (s = 3 != i && a % 2 != 0),
      (this.deviceInfo.decorateLight.chroma = s),
      !0
    );
  }
  async setSlaveLighting(e) {
    if (0 == this.slaveLightingBuff.length) return !1;
    let t = this.slaveLightingBuff.slice(0, 8);
    if (((t[0] = Ql.SetSideLight), void 0 !== e.mode)) {
      ((t[1] = e.mode),
        (this.deviceInfo.decorateLight.mode = e.mode),
        (this.deviceInfo.decorateLight.open = 0 != e.mode));
      let A = 1 == this.deviceInfo.decorateLight.chroma ? 8 : 7;
      (8193 == this.deviceInfo.info.pid &&
        (A = 1 == this.deviceInfo.decorateLight.chroma ? 7 : 8),
        3 == e.mode && ((A = 7), (this.deviceInfo.decorateLight.chroma = !0)),
        (t[4] = A));
    } else if (void 0 !== e.color) {
      const A = gt(e.color);
      ((t[5] = A.r),
        (t[6] = A.g),
        (t[7] = A.b),
        (this.deviceInfo.decorateLight.dynamicColor = e.color),
        (this.deviceInfo.decorateLight.chroma = !1));
    } else if (void 0 !== e.luminance)
      ((t[3] = e.luminance),
        (this.deviceInfo.decorateLight.luminance = e.luminance));
    else if (void 0 !== e.speed)
      ((t[2] = e.speed), (this.deviceInfo.decorateLight.speed = e.speed));
    else {
      if (void 0 === e.chroma) return !0;
      {
        let A = 0 == e.chroma ? 7 : 8;
        (8193 == this.deviceInfo.info.pid && (A = 0 == e.chroma ? 8 : 7),
          (t[4] = A),
          (this.deviceInfo.decorateLight.chroma = e.chroma));
      }
    }
    return (
      1 == this.deviceInfo.dongle && (await this.setDongleData()),
      await this.sendCmd(t),
      (this.slaveLightingBuff = t),
      !0
    );
  }
  async getProfile() {
    const e = Uint8Array.of(Ql.GetConfig, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength);
    return ((this.deviceInfo.profile = A[1]), !0);
  }
  async setDeviceProfile(e) {
    1 == this.deviceInfo.dongle && (await this.setDongleData());
    const t = Uint8Array.of(Ql.SetConfig, e, 0, 0, 0, 0, 0);
    return (
      await this.sendCmd(t),
      (this.deviceInfo.profile = e),
      await this.sleep(50),
      await this.getDeviceInfo(),
      await this.getKbOption(),
      await this.getKbMatrix(),
      await this.getAdvancedKey(),
      await this.getKeyItinerary(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getKbMatrix() {
    let e = [],
      t = [];
    for (let i = 0; i < 4; i++) {
      let t = [];
      for (let e = 0; e < 8; e++) {
        const A = Uint8Array.of(
          Ql.GetKey,
          this.deviceInfo.profile,
          255,
          e,
          i,
          0,
          0,
        );
        let a = await this.sendCmd(A, this.isRead);
        (1 == this.deviceInfo.dongle && (a = await this.getDongleData()),
          (t = [
            ...t,
            ...new Uint8Array(a.buffer, a.byteOffset, a.byteLength),
          ]));
      }
      let A = 0 == i ? this.deviceInfo.fn1 : e;
      for (let a = 0; a < A.length; a++) {
        let A = 4 * a,
          s = A + 4;
        if (A < t.length) {
          let n = t.slice(A, s);
          const o = ee.cloneDeep(this.deviceInfo.fn1[a]);
          if (0 == i) {
            let t = {};
            if (
              ((t.index = o.index),
              (t.name = o.name),
              (t.key = o.value),
              9 == n[0] && 0 == n[1])
            ) {
              const e = await this.getMacro(n[3], 0);
              n[3] = e[0];
            }
            ((t.value = n), e.push(t));
          } else e[a]["value" + i] = n;
        }
      }
    }
    this.deviceInfo.fn1 = e;
    const A = await this.getFnKeyList();
    for (let i = 0; i < this.deviceInfo.fn1.length; i++) {
      let e = 4 * i,
        a = e + 4,
        s = A.slice(e, a),
        n = {};
      if (
        ((n.index = this.deviceInfo.fn1[i].index),
        (n.name = this.deviceInfo.fn1[i].name),
        (n.key = this.deviceInfo.fn1[i].key),
        0 == s[0] &&
          0 == s[1] &&
          0 == s[2] &&
          0 == s[3] &&
          (s =
            null == this.deviceInfo.fn1[i].value ||
            null == this.deviceInfo.fn1[i].key
              ? s
              : this.deviceInfo.fn1[i].value),
        9 == s[0] && 0 == s[1])
      ) {
        const e = await this.getMacro(s[3], 0);
        s[3] = e[0];
      }
      ((n.value = s), t.push(n));
    }
    return ((this.deviceInfo.fn2 = t), !0);
  }
  async getFnKeyList() {
    let e = [];
    for (let t = 0; t < 8; t++) {
      const A = Uint8Array.of(Ql.GetFnKey, 0, 0, 255, t, 0, 0);
      let i = await this.sendCmd(A, this.isRead);
      (1 == this.deviceInfo.dongle && (i = await this.getDongleData()),
        (e = [...e, ...new Uint8Array(i.buffer, i.byteOffset, i.byteLength)]));
    }
    return e;
  }
  async setKey(e) {
    const t = new Uint8Array(1);
    if (
      ((t[0] = $l),
      await this.setTrigger(Hl, 0, e.key, 0, t),
      1 == this.deviceInfo.dongle && (await this.setDongleData()),
      0 == e.layout)
    ) {
      const t = Uint8Array.of(
        Ql.SetKey,
        this.deviceInfo.profile,
        e.key,
        0,
        0,
        1,
        0,
      );
      (await this.sendCmdWithBuffer(t, e.value),
        (this.deviceInfo.fn1[e.key].value = e.value));
    }
    if (1 == e.layout) {
      const t = 0,
        A = 0,
        i = Uint8Array.of(Ql.SetFnKey, t, A, e.key, 0, 0, 0);
      (await this.sendCmdWithBuffer(i, e.value),
        (this.deviceInfo.fn2[e.key].value = e.value));
    }
    return (this.syncDeviceInfo(), !0);
  }
  async getMacro(e, t) {
    const A = Uint8Array.of(Ql.GetMacro, e, t, 0, 0, 0, 0),
      i = await this.sendCmd(A, this.isRead);
    return new Uint8Array(i.buffer, i.byteOffset, i.byteLength);
  }
  async setMacro(e) {
    let t = Uint8Array.of(
      Ql.SetKey,
      this.deviceInfo.profile,
      e.keyIndex,
      0,
      0,
      1,
      0,
    );
    1 == e.layout &&
      (t = Uint8Array.of(Ql.SetFnKey, 0, 0, e.keyIndex, 0, 0, 0));
    const A = Uint8Array.of(9, e.macroType, e.macroIndex, 0);
    (await this.sendCmdWithBuffer(t, A),
      1 == this.deviceInfo.dongle && (await this.setDongleData()),
      await this.sleep(100));
    const i = this.generateMacroData(e.repeat, e.actions),
      a = Math.floor(i.length / 56);
    for (let s = 0; s <= a; s++) {
      const t = s == a ? 1 : 0,
        A = Uint8Array.of(Ql.SetMacro, e.macroIndex, s, i.length, t, 0, 0);
      let n = 56 * s,
        o = i.slice(n, n + 56);
      (1 == this.deviceInfo.dongle && (await this.setDongleData()),
        await this.sendCmdWithBuffer(A, o),
        await this.sleep(100));
    }
    return (
      0 == e.layout
        ? (this.deviceInfo.fn1[e.keyIndex].value = A)
        : (this.deviceInfo.fn2[e.keyIndex].value = A),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setDisableKey(e) {
    const t = e.index.toString(16);
    return (await this.disableKey(this.deviceInfo.profile, t), !0);
  }
  binaryToBitArray(e) {
    const t = String(e.toString(2).padStart(8, "0")),
      A = [];
    for (let a = 0; a < t.length; a += 2) A.push(t.substr(a, 2));
    let i = [];
    return (
      (i =
        "11" == A[3] && "11" == A[2]
          ? [4, 1, 1, this.dksStringNum(A[0])]
          : "11" == A[3]
            ? [3, 1, this.dksStringNum(A[1]), this.dksStringNum(A[0])]
            : "11" == A[2]
              ? [this.dksStringNum(A[3]), 3, 1, this.dksStringNum(A[0])]
              : [
                  this.dksStringNum(A[3]),
                  this.dksStringNum(A[2]),
                  this.dksStringNum(A[1]),
                  this.dksStringNum(A[0]),
                ]),
      i
    );
  }
  dksStringNum(e) {
    let t = 0;
    return (
      "01" == e ? (t = 1) : "10" == e ? (t = 2) : "11" == e && (t = 3),
      t
    );
  }
  handleDksOption(e) {
    let t = "";
    if (4 == e[0]) t = this.dksNumString(e[3]) + "101111";
    else if (3 == e[0]) {
      let A = this.dksNumString(e[2]);
      t = this.dksNumString(e[3]) + A + "1011";
    } else if (3 == e[1]) {
      let A = this.dksNumString(e[0]);
      t = this.dksNumString(e[3]) + "1011" + A;
    } else {
      let A = this.dksNumString(e[0]),
        i = this.dksNumString(e[1]),
        a = this.dksNumString(e[2]);
      t = this.dksNumString(e[3]) + a + i + A;
    }
    return parseInt(t, 2);
  }
  dksNumString(e) {
    let t = "00";
    return (
      1 == e ? (t = "01") : 2 == e ? (t = "10") : 3 == e && (t = "11"),
      t
    );
  }
  async getAdvancedKey() {
    const e = await this.getTrigger(Hl, 1, 0);
    let t = await this.getTrigger(Nl, 1, 0),
      A = [],
      i = 0;
    for (let a = 0; a < e.length; a++) {
      let s = {};
      const n = this.deviceInfo.fn1[a];
      if (null == n) continue;
      const o = n.index;
      if (e[a] == tc || 130 == e[a]) {
        const e = await this.getTrigger(Wl, 0, o);
        ((s.keyValue = n.key),
          (s.keyIndex = n.index),
          (s.db = parseFloat(
            (
              this.lowHighByteToNumber(t[2 * o], t[2 * o + 1]) *
              this.triggerStep
            ).toFixed(2),
          )),
          (s.db2 = 2.5),
          (s.dks1 = n.value),
          (s.dks2 = n.value1),
          (s.dks3 = n.value2),
          (s.dks4 = n.value3),
          (s.trps1 = this.binaryToBitArray(e[0])),
          (s.trps2 = this.binaryToBitArray(e[1])),
          (s.trps3 = this.binaryToBitArray(e[2])),
          (s.trps4 = this.binaryToBitArray(e[3])),
          (s.keyType = "DKS"),
          (this.deviceInfo.fn1[a].value = this.deviceInfo.fn1[o].key));
      } else if (e[a] == Ac || 131 == e[a]) {
        const e = await this.getTrigger(Kl, 0, o);
        ((s.dks1 = n.value),
          (s.dks2 = n.value1),
          (s.keyValue = n.key),
          (s.keyIndex = n.index),
          (s.delay = 10 * e[0].toString(10)),
          (s.keyType = "MT"),
          (this.deviceInfo.fn1[a].value = this.deviceInfo.fn1[o].key));
      } else if (e[a] == ic || e[a] == ac || 132 == e[a] || 133 == e[a])
        ((s.keyValue = n.key),
          (s.keyIndex = n.index),
          (s.type = e[a]),
          (s.dks = n.value),
          (s.keyType = "TGL"),
          (this.deviceInfo.fn1[a].value = this.deviceInfo.fn1[o].key));
      else {
        if (e[a] != sc && 135 != e[a]) continue;
        {
          const e = await this.getTrigger(zl, 0, o);
          let t = e[3],
            A = e[0];
          i % 2 != 0 && ((t = e[0]), (A = e[3]));
          const r = this.deviceInfo.fn1[t],
            l = this.deviceInfo.fn1[A];
          if (null == r || null == l) continue;
          ((s.dks1 = r.key),
            (s.dks2 = l.key),
            (s.keyValue = n.key),
            (s.keyIndex = n.index),
            (s.keyType = "SNAP"),
            i++,
            (this.deviceInfo.fn1[a].value = this.deviceInfo.fn1[o].key));
        }
      }
      A.push(s);
    }
    return ((this.deviceInfo.advancedKey = A), !0);
  }
  async deleteHighLevelKey(e) {
    const t = this.deviceInfo.fn1[e],
      A = new Uint8Array(1);
    ((A[0] = $l), await this.setTrigger(Hl, 0, t.index, 1, A));
    for (let i = 0; i < 4; i++) {
      const e = 3 == i ? 1 : 0;
      await this.setSingleKey(t.index, t.key, e, i);
    }
    return (
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (e) => e.keyIndex !== t.index,
      )),
      (this.deviceInfo.fn1[t.index].value = t.key),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setDKs(e) {
    let t = new Uint8Array(54);
    for (let a = 1; a <= 4; a++) {
      const A = 4 == a ? 1 : 0;
      (await this.setSingleKey(e.keyIndex, e["dks" + a], A, a - 1),
        (t[a - 1] = this.handleDksOption(e["trps" + a])));
    }
    const A = new Uint8Array(1);
    ((A[0] =
      "rt" == this.deviceInfo.performanceModes[e.keyIndex].touchMode
        ? 130
        : tc),
      await this.setTrigger(Hl, 0, e.keyIndex, 0, A));
    const i = this.numberToUint8Array(Math.round(e.db / this.triggerStep));
    return (
      await this.setTrigger(Nl, 0, e.keyIndex, 0, i),
      await this.setTrigger(Wl, 0, e.keyIndex, 1, t),
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (t) => t.keyIndex !== e.keyIndex,
      )),
      (e.keyValue = this.deviceInfo.fn1[e.keyIndex].key),
      this.deviceInfo.advancedKey.push(e),
      (this.deviceInfo.fn1[e.keyIndex].value = e.keyValue),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setSingleKey(e, t, A, i) {
    1 == this.deviceInfo.dongle && (await this.setDongleData());
    const a = Uint8Array.of(Ql.SetKey, this.deviceInfo.profile, e, 0, 0, A, i);
    return (await this.sendCmdWithBuffer(a, new Uint8Array(t)), !0);
  }
  async setMt(e) {
    for (let i = 0; i <= 1; i++) {
      const t = "dks" + (i + 1);
      await this.setSingleKey(e.keyIndex, e[t], i, i);
    }
    const t = new Uint8Array(1);
    ((t[0] =
      "rt" == this.deviceInfo.performanceModes[e.keyIndex].touchMode
        ? 131
        : Ac),
      await this.setTrigger(Hl, 0, e.keyIndex, 0, t));
    const A = new Uint8Array([e.delay / 10]);
    return (
      await this.setTrigger(Kl, 0, e.keyIndex, 1, A),
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (t) => t.keyIndex !== e.keyIndex,
      )),
      (e.keyValue = this.deviceInfo.fn1[e.keyIndex].key),
      this.deviceInfo.advancedKey.push(e),
      (this.deviceInfo.fn1[e.keyIndex].value = e.keyValue),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setTGL(e) {
    await this.setSingleKey(e.keyIndex, e.dks, 1, 0);
    const t = new Uint8Array(1);
    return (
      (t[0] =
        "rt" == this.deviceInfo.performanceModes[e.keyIndex].touchMode &&
        4 == e.type
          ? 132
          : "rt" == this.deviceInfo.performanceModes[e.keyIndex].touchMode &&
              5 == e.type
            ? 133
            : e.type),
      await this.setTrigger(Hl, 0, e.keyIndex, 1, t),
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (t) => t.keyIndex !== e.keyIndex,
      )),
      (e.keyValue = this.deviceInfo.fn1[e.keyIndex].key),
      this.deviceInfo.advancedKey.push(e),
      (this.deviceInfo.fn1[e.keyIndex].value = e.keyValue),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setSnap(e) {
    const t = new Uint8Array(1),
      A = new Uint8Array(1);
    ((t[0] =
      "rt" == this.deviceInfo.performanceModes[e.dks1].touchMode ? 135 : sc),
      (A[0] =
        "rt" == this.deviceInfo.performanceModes[e.dks2].touchMode ? 135 : sc),
      await this.setTrigger(Hl, 0, e.dks1, 1, t),
      await this.setTrigger(Hl, 0, e.dks2, 1, A));
    const i = new Uint8Array(1);
    ((i[0] = e.dks2), await this.setTrigger(zl, 0, e.dks1, 1, i));
    const a = new Uint8Array(1);
    return (
      (a[0] = e.dks1),
      await this.setTrigger(zl, 0, e.dks2, 1, a),
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (t) => t.keyIndex !== e.dks1,
      )),
      (this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
        (t) => t.keyIndex !== e.dks2,
      )),
      this.deviceInfo.advancedKey.push({
        dks1: this.deviceInfo.fn1[e.dks1].key,
        dks2: this.deviceInfo.fn1[e.dks2].key,
        keyIndex: this.deviceInfo.fn1[e.dks1].index,
        keyType: e.keyType,
        keyValue: this.deviceInfo.fn1[e.dks1].key,
      }),
      this.deviceInfo.advancedKey.push({
        dks1: this.deviceInfo.fn1[e.dks1].key,
        dks2: this.deviceInfo.fn1[e.dks2].key,
        keyIndex: this.deviceInfo.fn1[e.dks2].index,
        keyType: e.keyType,
        keyValue: this.deviceInfo.fn1[e.dks2].key,
      }),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getKeyItinerary() {
    const e = await this.getTrigger(Hl, 1, 0),
      t = await this.getTrigger(Fl, 1, 0),
      A = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(t)),
      i = await this.getTrigger(Ul, 1, 0),
      a = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(i)),
      s = await this.getTrigger(Vl, 1, 0),
      n = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(s)),
      o = await this.getTrigger(Pl, 1, 0),
      r = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(o)),
      l = await this.getTrigger(jl, 1, 0);
    let c = await this.getTrigger(Gl, 1, 0);
    8193 == this.deviceInfo.info.pid &&
      (c = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(c)));
    const d = await this.getTrigger(Ll, 1, 0),
      g = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(d));
    let u = [];
    for (let h = 0; h < this.deviceInfo.fn1.length; h++) {
      let t = {};
      ((t.keyIndex = this.deviceInfo.fn1[h].index),
        (t.keyValue = this.deviceInfo.fn1[h].key),
        (t.singleTravel = A[h] < 0 ? this.triggerStep : A[h]),
        (t.normalRelease = a[h] < 0 ? this.triggerStep : a[h]),
        (t.pressTravel = n[h] < 0 ? this.triggerStep : n[h]),
        (t.releaseTravel = r[h] < 0 ? this.triggerStep : r[h]),
        (t.axis = l[h]));
      const i =
        3237 == this.deviceInfo.info.id
          ? Zl[l[h]]
          : 3391 == this.deviceInfo.info.id ||
              20564 == this.deviceInfo.info.pid ||
              20565 == this.deviceInfo.info.pid
            ? Jl[l[h]]
            : 8193 == this.deviceInfo.info.pid
              ? Xl[l[h]]
              : 3884 == this.deviceInfo.info.id ||
                  3885 == this.deviceInfo.info.id
                ? ql[l[h]]
                : 8214 == this.deviceInfo.info.pid ||
                    10759 == this.deviceInfo.info.pid
                  ? _l[l[h]]
                  : Yl[l[h]];
      ((t.axisName = null == i ? "" : i.axis_name),
        (t.axisColor = null == i ? "" : i.axis_color),
        (t.minTouchTravel =
          null == i ? this.triggerStep : i.doctrine_range_left),
        (t.minRTTouchTravel =
          null == i ? this.triggerStep : i.min_rt_touchTravel),
        (t.maxTouchTravel = null == i ? 3.5 : i.doctrine_range_right));
      let s = c[h] * this.triggerStep;
      (8193 == this.deviceInfo.info.pid && (s = c[h]),
        (t.pressDead = s),
        (t.releaseDead = g[h]),
        (t.precision = this.triggerStep),
        (t.touchMode = e[h] < 128 ? "single" : "rt"),
        u.push(t));
    }
    return ((this.deviceInfo.performanceModes = u), !0);
  }
  async getTrigger(e, t, A) {
    if (0 == t) {
      const i = Uint8Array.of(Ql.GetMagneticAxisTravel, e, 0, A, 0, 0, 0);
      let a = await this.sendCmd(i, this.isRead);
      return 1 == this.deviceInfo.dongle &&
        ((a = await this.getDongleData()), 0 == a)
        ? await this.getTrigger(e, t, A)
        : new Uint8Array(a.buffer);
    }
    if (1 == t) {
      let i = 4;
      5 == e || 7 == e || 9 == e
        ? (i = 3)
        : 10 == e
          ? (i = 8)
          : 252 == e && (i = 2);
      const a = new Uint8Array(64 * i);
      for (let s = 0; s < i; s++) {
        const i = Uint8Array.of(Ql.GetMagneticAxisTravel, e, 1, s, 0, 0, 0);
        let n = await this.sendCmd(i, this.isRead);
        if (
          1 == this.deviceInfo.dongle &&
          ((n = await this.getDongleData()), 0 == n)
        )
          return await this.getTrigger(e, t, A);
        a.set(new Uint8Array(n.buffer, n.byteOffset, n.byteLength), 64 * s);
      }
      return a;
    }
  }
  byteToHex(e) {
    return null == e ? 0 : e.toString(16).padStart(2, "0");
  }
  async setScanKeyDelay(e) {
    const t = 0 == e ? 0 : 1;
    return (
      await this.setKbOption(3, t),
      (this.deviceInfo.performance.preventAccidentalTouch = e),
      (this.performanceArray[3] = t),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setrtStab(e) {
    return (
      await this.setKbOption(4, e),
      (this.deviceInfo.performance.rtStab = e),
      (this.performanceArray[4] = e),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setrtStatus() {
    let e = 0;
    for (let t = 0; t < this.deviceInfo.performanceModes.length; t++) {
      const A = this.deviceInfo.performanceModes[t];
      null != A && "rt" == A.touchMode && (e = 1);
    }
    if (this.deviceInfo.performance.isRtStatus != e)
      return (
        await this.setKbOption(6, e),
        (this.deviceInfo.performance.isRtStatus = e),
        (this.performanceArray[6] = e),
        !0
      );
    this.syncDeviceInfo();
  }
  async setKbOption(e, t) {
    1 == this.deviceInfo.dongle && (await this.setDongleData());
    const A = this.performanceArray,
      i = Uint8Array.of(Ql.SetKeyOption, 0, 0, 0, 0, 0, 0);
    return (
      i.set([A[1], A[2], A[3], A[4], A[5], A[6]], 1),
      i.set([t], e),
      await this.sendCmd(i),
      !0
    );
  }
  async getKbOption() {
    const e = Uint8Array.of(Ql.GetKeyOption, 0, 0, 0, 0, 0, 0);
    let t = await this.sendCmd(e, this.isRead);
    1 == this.deviceInfo.dongle && (t = await this.getDongleData());
    const A = new Uint8Array(t.buffer, t.byteOffset, t.byteLength / 4);
    return (
      (this.performanceArray = A),
      (this.deviceInfo.performance.preventAccidentalTouch = 0 != A[3]),
      (this.deviceInfo.performance.rtStab = A[4] || 0),
      (this.deviceInfo.performance.isRtStatus = A[6] || 0),
      !0
    );
  }
  async calibrationStart() {
    for (let i = 0; i < this.deviceInfo.fn1.length; i++)
      this.deviceInfo.calibrations.push({
        keyIndex: this.deviceInfo.fn1[i].index,
        keyValue: this.deviceInfo.fn1[i].key,
        value: 0,
        type: 0,
      });
    const e = Uint8Array.of(Ql.keyStaticCalibration, 1, 0, 0, 0, 0, 0);
    (await this.sendCmd(e), await this.sleep(2010));
    const t = Uint8Array.of(Ql.keyStaticCalibration, 0, 0, 0, 0, 0, 0);
    (await this.sendCmd(t), await this.sleep(500));
    const A = Uint8Array.of(Ql.keyDynamicCalibration, 1, 0, 0, 0, 0, 0);
    return (await this.sendCmd(A), !0);
  }
  async calibrationEnd() {
    const e = Uint8Array.of(Ql.keyDynamicCalibration, 0, 0, 0, 0, 0, 0);
    return (await this.sendCmd(e), await this.sleep(500), !0);
  }
  async getRm6X21Calibration() {
    await this.sleep(50);
    const e = await this.getTrigger(Ol, 1, 0),
      t = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(e));
    for (let A = 0; A < t.length; A++) {
      const e = t[A];
      e > 3.3 &&
        e < 4 &&
        void 0 !== this.deviceInfo.calibrations[A] &&
        e > this.deviceInfo.calibrations[A].value &&
        ((this.deviceInfo.calibrations[A].value = e),
        (this.deviceInfo.calibrations[A].type = e > 3 ? 1 : 0));
    }
    return {
      calibrations: this.deviceInfo.calibrations,
      calibrationsTravels: Math.max(...t),
    };
  }
  async startTravelTesting() {
    const e = Uint8Array.of(27, 1, 0, 0, 0, 0, 0);
    await this.sendCmd(e);
  }
  async finishTravelTesting() {
    const e = Uint8Array.of(27, 0, 0, 0, 0, 0, 0);
    await this.sendCmd(e);
  }
  async staticCalibration() {
    const e = Uint8Array.of(28, 1, 0, 0, 0, 0, 0);
    (await this.sendCmd(e),
      setTimeout(async () => {
        const e = Uint8Array.of(28, 0, 0, 0, 0, 0, 0);
        await this.sendCmd(e);
      }, 2e3));
  }
  async setAxis(e, t) {
    return (await this.setKeyAxis(e, t), !0);
  }
  async setKeyAxis(e, t) {
    if (1 == e.length) {
      const A = new Uint8Array(1);
      ((A[0] = t), await this.setTrigger(jl, 0, e[0], 1, A));
      const i =
        3237 == this.deviceInfo.info.id
          ? Zl[t]
          : 3391 == this.deviceInfo.info.id ||
              20564 == this.deviceInfo.info.pid ||
              20565 == this.deviceInfo.info.pid
            ? Jl[t]
            : 8193 == this.deviceInfo.info.pid
              ? Xl[t]
              : 3884 == this.deviceInfo.info.id ||
                  3885 == this.deviceInfo.info.id
                ? ql[t]
                : 8214 == this.deviceInfo.info.pid ||
                    10759 == this.deviceInfo.info.pid
                  ? _l[t]
                  : Yl[t];
      ((this.deviceInfo.performanceModes[e[0]].axis = i.index),
        (this.deviceInfo.performanceModes[e[0]].axisColor = i.axis_color),
        (this.deviceInfo.performanceModes[e[0]].axisName = i.axis_name),
        (this.deviceInfo.performanceModes[e[0]].minTouchTravel =
          i.doctrine_range_left),
        (this.deviceInfo.performanceModes[e[0]].minRTTouchTravel =
          i.min_rt_touchTravel),
        (this.deviceInfo.performanceModes[e[0]].maxTouchTravel =
          i.doctrine_range_right));
    } else {
      let i = await this.getTrigger(jl, 1, 0);
      const a =
        3237 == this.deviceInfo.info.id
          ? Zl[t]
          : 3391 == this.deviceInfo.info.id ||
              20564 == this.deviceInfo.info.pid ||
              20565 == this.deviceInfo.info.pid
            ? Jl[t]
            : 8193 == this.deviceInfo.info.pid
              ? Xl[t]
              : 3884 == this.deviceInfo.info.id ||
                  3885 == this.deviceInfo.info.id
                ? ql[t]
                : 8214 == this.deviceInfo.info.pid ||
                    10759 == this.deviceInfo.info.pid
                  ? _l[t]
                  : Yl[t];
      for (var A = 0; A < e.length; A++)
        ((i[e[A]] = t),
          (this.deviceInfo.performanceModes[e[A]].axis = a.index),
          (this.deviceInfo.performanceModes[e[A]].axisColor = a.axis_color),
          (this.deviceInfo.performanceModes[e[A]].axisName = a.axis_name),
          (this.deviceInfo.performanceModes[e[A]].minTouchTravel =
            a.doctrine_range_left),
          (this.deviceInfo.performanceModes[e[0]].minRTTouchTravel =
            a.min_rt_touchTravel),
          (this.deviceInfo.performanceModes[e[A]].maxTouchTravel =
            a.doctrine_range_right));
      await this.setTrigger(jl, 1, 0, 0, i);
    }
    return (this.syncDeviceInfo(), !0);
  }
  getMsKeyModelValue(e, t) {
    return (
      this.deviceInfo.advancedKey.forEach((A, i) => {
        if (A.keyIndex == e)
          switch (A.keyType) {
            case "DKS":
              t += 2;
              break;
            case "MT":
              t += 3;
              break;
            case "TGL_CA":
              t += 4;
              break;
            case "TGL_LD":
              t += 5;
              break;
            case "SNAP":
              t += 7;
          }
      }),
      t
    );
  }
  async setSingleTravel(e, t, A, i = 1) {
    if (1 == e.length) {
      const a = this.getMsKeyModelValue(e[0], "rt" == A ? 128 : 0);
      (await this.setTrigger(Hl, 0, e[0], i, this.numberToUint8Array(a)),
        (this.deviceInfo.performanceModes[e[0]].touchMode = A));
      const s = this.numberToUint8Array(Math.round(t / this.triggerStep));
      (("single" != A && "rt" != A) ||
        (await this.setTrigger(Fl, 0, e[0], i, s),
        (this.deviceInfo.performanceModes[e[0]].singleTravel = t)),
        "signleRelease" == A &&
          (await this.setTrigger(Ul, 0, e[0], i, s),
          (this.deviceInfo.performanceModes[e[0]].normalRelease = t)),
        (this.deviceInfo.performanceModes[e[0]].touchMode =
          "rt" == A ? "rt" : "single"),
        await this.sleep(50));
    } else {
      if ("single" == A || "rt" == A) {
        const A = await this.getTrigger(Fl, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (var a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].singleTravel = t));
        (await this.setTrigger(
          Fl,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), 2),
        ),
          await this.sleep(210));
      }
      if ("signleRelease" == A) {
        const A = await this.getTrigger(Ul, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].normalRelease = t));
        (await this.setTrigger(
          Ul,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), 2),
        ),
          await this.sleep(210));
      }
      let s = await this.getTrigger(Hl, 1, 0);
      for (a = 0; a < e.length; a++) {
        const t = this.getMsKeyModelValue(e[a], "rt" == A ? 128 : 0);
        ((s[e[a]] = t),
          (this.deviceInfo.performanceModes[e[a]].touchMode =
            "rt" == A ? "rt" : "single"));
      }
      (await this.setTrigger(Hl, 1, 0, i, s), await this.sleep(210));
    }
    return (await this.setrtStatus(), this.syncDeviceInfo(), !0);
  }
  async setRtPressTravel(e, t) {
    return (await this.setRtTravel(e, t, "single"), !0);
  }
  async setRtReleaseTravel(e, t) {
    return (await this.setRtTravel(e, t, "signleRelease"), !0);
  }
  async setRtTravel(e, t, A, i = 1) {
    if (1 == e.length) {
      const a = this.getMsKeyModelValue(e[0], 128);
      (await this.setTrigger(Hl, 0, e[0], i, this.numberToUint8Array(a)),
        (this.deviceInfo.performanceModes[e[0]].touchMode = "rt"));
      const s = this.numberToUint8Array(Math.round(t / this.triggerStep));
      ("single" == A &&
        (await this.setTrigger(Vl, 0, e[0], i, s),
        (this.deviceInfo.performanceModes[e[0]].pressTravel = t)),
        "signleRelease" == A &&
          (await this.setTrigger(Pl, 0, e[0], i, s),
          (this.deviceInfo.performanceModes[e[0]].releaseTravel = t)));
    } else {
      if ("single" == A) {
        const A = await this.getTrigger(Vl, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (var a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].pressTravel = t));
        (await this.setTrigger(
          Vl,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), 2),
        ),
          await this.sleep(210));
      }
      if ("signleRelease" == A) {
        const A = await this.getTrigger(Pl, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].releaseTravel = t));
        (await this.setTrigger(
          Pl,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), 2),
        ),
          await this.sleep(210));
      }
      let s = await this.getTrigger(Hl, 1, 0);
      for (a = 0; a < e.length; a++) {
        const t = this.getMsKeyModelValue(e[a], 128);
        ((s[e[a]] = t),
          (this.deviceInfo.performanceModes[e[a]].touchMode = "rt"));
      }
      (await this.setTrigger(Hl, 1, 0, i, s), await this.sleep(210));
    }
    return (await this.setrtStatus(), this.syncDeviceInfo(), !0);
  }
  async setDp(e, t) {
    return (await this.setDeadZone(e, t, "dp"), !0);
  }
  async setDr(e, t) {
    return (await this.setDeadZone(e, t, "dr"), !0);
  }
  async setDeadZone(e, t, A, i = 1) {
    if (1 == e.length) {
      const a = this.numberToUint8Array(Math.round(t / this.triggerStep));
      ("dp" == A &&
        (await this.setTrigger(Gl, 0, e[0], i, a),
        (this.deviceInfo.performanceModes[e[0]].pressDead = t)),
        "dr" == A &&
          (await this.setTrigger(Ll, 0, e[0], i, a),
          (this.deviceInfo.performanceModes[e[0]].releaseDead = t)));
    } else {
      if ("dp" == A) {
        const A = await this.getTrigger(Gl, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (var a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].pressDead = t));
        const n = 8193 == this.deviceInfo.info.pid ? 2 : 1;
        await this.setTrigger(
          Gl,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), n),
        );
      }
      if ("dr" == A) {
        const A = await this.getTrigger(Ll, 1, 0);
        let s = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(A));
        for (a = 0; a < e.length; a++)
          ((s[e[a]] = t),
            (this.deviceInfo.performanceModes[e[a]].releaseDead = t));
        await this.setTrigger(
          Ll,
          1,
          0,
          i,
          this.numberArrayToUint8Array(this.handleNumToStep(s), 2),
        );
      }
    }
    return (this.syncDeviceInfo(), !0);
  }
  handleStep(e) {
    return parseFloat((e / this.triggerStep).toFixed(3));
  }
  handleDataStep(e) {
    const t = [];
    for (var A = 0; A < e.length; A++)
      t[A] = parseFloat((e[A] * this.triggerStep).toFixed(3));
    return t;
  }
  handleNumToStep(e) {
    const t = [];
    for (var A = 0; A < e.length; A++)
      t[A] = Math.round(e[A] / this.triggerStep);
    return t;
  }
  numberArrayToUint8Array(e, t = 1) {
    const A = new Uint8Array(e.length * t);
    if (1 == t) for (var i = 0; i < e.length; i++) A[i] = e[i];
    else
      for (i = 0; i < e.length; i++) {
        const a = this.numberToUint8Array(e[i]);
        A.set(a, i * t);
      }
    return A;
  }
  lowHighByteToNumber(e, t) {
    const A = 255 & Math.floor(e);
    return ((255 & Math.floor(t)) << 8) | A;
  }
  numberToUint8Array(e) {
    const t = new Uint8Array(2);
    return ((t[1] = (e >> 8) & 255), (t[0] = 255 & e), t);
  }
  numberToUint8ArrayHighLow(e) {
    const t = new Uint8Array(2);
    return ((t[0] = (e >> 8) & 255), (t[1] = 255 & e), t);
  }
  uint8ArrayToNumberArrayWithTwoByte(e) {
    if (!e) return [];
    const t = [];
    for (let A = 0; A < e.length; A += 2) {
      const i = e[A],
        a = (e[A + 1] << 8) | i;
      t.push(a);
    }
    return t;
  }
  uint8ArrayToNumberArray(e) {
    if (!e) return [];
    const t = [],
      A = e.length;
    for (let i = 0; i < A; i++) t[i] = e[i];
    return t;
  }
  async setTrigger(e, t, A, i = 0, a) {
    let s;
    if (0 == t) {
      1 == this.deviceInfo.dongle && (await this.setDongleData());
      const t = Uint8Array.of(Ql.SetMagneticAxisTravel, e, 0, A, i, 0, 0);
      s = await this.sendCmdWithBuffer(t, a);
    } else if (1 == t) {
      let t = 3,
        A = 56,
        i = 14;
      (0 != e &&
        1 != e &&
        2 != e &&
        3 != e &&
        4 != e &&
        6 != e &&
        255 != e &&
        251 != e) ||
        (t = 5);
      for (let n = 0; n < t; n++) {
        1 == this.deviceInfo.dongle && (await this.setDongleData());
        let o = 0;
        n + 1 == t && ((o = 1), 5 == t && (i = 32), (A = i));
        const r = Uint8Array.of(Ql.SetMagneticAxisTravel, e, 1, n, o, 0, 0);
        ((s = await this.sendCmdWithBuffer(r, a.subarray(56 * n, 56 * n + A))),
          await this.sleep(15));
      }
    }
    return s;
  }
  async systemConfig(e) {
    let t = await fl.rtPreset(e);
    if (
      8214 == this.deviceInfo.info.pid ||
      10759 == this.deviceInfo.info.pid ||
      3884 == this.deviceInfo.info.id ||
      3885 == this.deviceInfo.info.id ||
      3421 == this.deviceInfo.info.id ||
      3566 == this.deviceInfo.info.id
    ) {
      t = (await an())[e].config;
    }
    let A = [],
      i = [];
    const a = new Uint8Array(256),
      s = new Uint8Array(256),
      n = await this.getTrigger(Gl, 1, 0);
    let o = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(n));
    const r = await this.getTrigger(Ll, 1, 0);
    let l = this.handleDataStep(this.uint8ArrayToNumberArrayWithTwoByte(r));
    for (let d = 0; d < t.length; d++) {
      const e = t[d];
      let n = [];
      const r = e.keyValue;
      for (let t = 0; t < r.length; t++) {
        if (266 == r[t]) {
          n.push(71);
          continue;
        }
        const e = [0, 0, r[t], 0],
          A = this.deviceInfo.fn1.find(
            (t) => "'" + t.key + "'" == "'" + e + "'",
          );
        null != A && n.push(A.index);
      }
      if ("rt" == e.touchMode) {
        const i = Math.round(e.singleTravel / this.triggerStep),
          r = this.numberToUint8Array(i),
          c = Math.round(e.normalRelease / this.triggerStep),
          g = this.numberToUint8Array(c);
        for (let u = 0; u < n.length; u++) {
          const i = d + 1 == t.length && u + 1 == n.length ? 1 : 0,
            c = n[u],
            h = this.numberToUint8Array(
              Math.round(e.normalRelease / this.triggerStep),
            );
          (await this.setTrigger(Fl, 0, c, 0, h),
            (this.deviceInfo.performanceModes[c].singleTravel =
              e.normalRelease));
          const b = this.numberToUint8Array(
            Math.round(e.pressTravel / this.triggerStep),
          );
          (await this.setTrigger(Vl, 0, c, 0, b),
            (this.deviceInfo.performanceModes[c].pressTravel = e.pressTravel));
          const m = this.numberToUint8Array(
            Math.round(e.releaseTravel / this.triggerStep),
          );
          (await this.setTrigger(Pl, 0, c, i, m),
            (this.deviceInfo.performanceModes[c].releaseTravel =
              e.releaseTravel),
            A.push(c),
            (this.deviceInfo.performanceModes[c].touchMode = "rt"),
            a.set(r, 2 * c),
            s.set(g, 2 * c),
            (o[c] = e.pressDead),
            (this.deviceInfo.performanceModes[c].pressDead = e.pressDead),
            (l[c] = e.releaseDead),
            (this.deviceInfo.performanceModes[c].releaseDead = e.releaseDead));
        }
        await this.sleep(200);
      } else {
        const t = Math.round(e.singleTravel / this.triggerStep),
          A = this.numberToUint8Array(t),
          r = Math.round(e.normalRelease / this.triggerStep),
          c = this.numberToUint8Array(r);
        for (let d = 0; d < n.length; d++) {
          const t = n[d];
          ((this.deviceInfo.performanceModes[t].singleTravel = e.singleTravel),
            (this.deviceInfo.performanceModes[t].normalRelease =
              e.normalRelease),
            i.push(t),
            (this.deviceInfo.performanceModes[t].touchMode = "single"),
            a.set(A, 2 * t),
            s.set(c, 2 * t),
            (o[t] = e.pressDead),
            (this.deviceInfo.performanceModes[t].pressDead = e.pressDead),
            (l[t] = e.releaseDead),
            (this.deviceInfo.performanceModes[t].releaseDead = e.releaseDead));
        }
        (await this.setTrigger(Fl, 1, 0, 1, a),
          await this.sleep(300),
          await this.setTrigger(Ul, 1, 0, 1, s),
          await this.sleep(300));
      }
    }
    (await this.setTrigger(
      Gl,
      1,
      0,
      1,
      this.numberArrayToUint8Array(
        this.handleNumToStep(o),
        8193 == this.deviceInfo.info.pid ? 2 : 1,
      ),
    ),
      await this.sleep(300),
      await this.setTrigger(
        Ll,
        1,
        0,
        1,
        this.numberArrayToUint8Array(this.handleNumToStep(l), 2),
      ),
      await this.sleep(300));
    let c = await this.getTrigger(Hl, 1, 0);
    for (let d = 0; d < A.length; d++) c[A[d]] = ec;
    for (let d = 0; d < i.length; d++) c[i[d]] = $l;
    return (
      await this.setTrigger(Hl, 1, 0, 1, c),
      await this.setrtStatus(),
      !0
    );
  }
  async disableKey(e, t) {
    const A = Uint8Array.of(10, e, t, 0, 0, 0, 0);
    await this.sendCmd(A);
  }
  async resetKey(e, t, A) {
    const i = Uint8Array.of(10, e, t, 0, 0, 0, 0);
    await this.sendCmdWithBuffer(i, A);
    for (let l = 1; l <= 3; l++)
      ((i[6] = l), await this.sendCmdWithBuffer(i, new Uint8Array(0)));
    const a = new Uint8Array(0);
    await this.setTrigger(7, 0, t, 0, a);
    const s = new Uint8Array([144, 1, 0, 0]);
    await this.setTrigger(0, 0, t, 0, s);
    const n = new Uint8Array([48, 2, 0, 0]);
    await this.setTrigger(1, 0, t, 0, n);
    const o = new Uint8Array([60, 0, 0, 0]);
    (await this.setTrigger(6, 0, t, 0, o),
      await this.setTrigger(251, 0, t, 0, o));
    const r = new Uint8Array([43, 0, 0, 0]);
    await this.setTrigger(251, 0, t, 1, r);
  }
  async clearAllKey() {
    const e = new Uint8Array(192);
    (await this.setTrigger(Hl, 1, 0, 0, e), await this.sleep(300));
    for (let t = 0; t < this.deviceInfo.fn1.length; t++) {
      const e = t + 1 < this.deviceInfo.fn1.length ? 0 : 1,
        A = this.deviceInfo.fn1[t].index,
        i = this.deviceInfo.fn1[t].key;
      (await this.setSingleKey(A, i, e, 0),
        (this.deviceInfo.fn1[A].value = i),
        (this.deviceInfo.performanceModes[A].touchMode = "single"));
    }
    return (
      (this.deviceInfo.advancedKey = []),
      await this.setrtStatus(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async factoryDataReset() {
    const e = Uint8Array.of(1, 0, 0, 0, 0, 0, 0);
    await this.sendCmd(e, this.isRead);
    for (let t = 0; t < this.deviceInfo.fn1.length; t++) {
      const e = this.deviceInfo.fn1[t].index,
        A = this.deviceInfo.fn1[t].key;
      ((this.deviceInfo.fn1[e].value = A),
        (this.deviceInfo.performanceModes[e].touchMode = "single"),
        (this.deviceInfo.performanceModes[e].singleTravel = 2),
        (this.deviceInfo.performanceModes[e].normalRelease = 2),
        (this.deviceInfo.performanceModes[e].pressDead = 0),
        (this.deviceInfo.performanceModes[e].releaseDead = 0.3));
    }
    return (
      (this.deviceInfo.advancedKey = []),
      (this.deviceInfo.lightInfo.mode =
        3884 == this.deviceInfo.info.id ||
        3885 == this.deviceInfo.info.id ||
        8214 == this.deviceInfo.info.pid ||
        10759 == this.deviceInfo.info.pid
          ? 25
          : 4),
      (this.deviceInfo.lightInfo.speed = 3),
      (this.deviceInfo.lightInfo.luminance = 3),
      (this.deviceInfo.lightInfo.chroma = !0),
      (this.deviceInfo.decorateLight.mode = 4),
      (this.deviceInfo.decorateLight.speed = 0),
      (this.deviceInfo.decorateLight.luminance = 3),
      (this.deviceInfo.decorateLight.chroma = !0),
      (this.deviceInfo.performance.reportingRate = 0),
      (this.deviceInfo.performance.backlightSleepTime24G = 3),
      (this.deviceInfo.performance.bluetoothBacklightSleepTime = 3),
      (this.deviceInfo.performance.bluetoothDeepSleepTime = 27),
      (this.deviceInfo.performance.isRtStatus = 0),
      (this.deviceInfo.performance.preventAccidentalTouch = !1),
      (this.deviceInfo.performance.rtStab = 0),
      await this.sleep(2e3),
      await this.getCustomLightEffect(),
      this.syncDeviceInfo(),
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
      let { keyCode: e, status: t, delay: A, winValue: s } = a;
      if (null == s)
        switch (e) {
          case 1:
            s = 240;
            break;
          case 2:
            s = 241;
            break;
          case 3:
            s = 242;
            break;
          case 4:
            s = 244;
            break;
          case 5:
            s = 243;
            break;
          default:
            s = e;
        }
      if (!((s >= 4 && s <= 239) || (s >= 240 && s <= 248)))
        throw new Error(
          `无效键码: 0x${s.toString(16).toUpperCase()}，必须在[0x04-0xEF]或[0xF0-0xF8]范围内`,
        );
      if (!Number.isInteger(A) || A < 0 || A > 65535)
        throw new Error(`延迟时间必须是0~65535之间的整数，当前值: ${A}`);
      256 == A && (A = 255);
      const n = t ? 128 : 0,
        o = [255 & A, (A >> 8) & 255];
      (i.push(s), i.push(n), i.push(o[0]), i.push(o[1]));
    }
    if ((i.push(0, 0), i.length > 256))
      throw new Error(`宏数据长度超过256字节限制，当前长度: ${i.length}`);
    return new Uint8Array(i);
  }
  async setDeviceAllData(e) {
    if (void 0 !== e.advancedKey && e.advancedKey.length > 0)
      for (let t = 0; t < e.advancedKey.length; t++) {
        let A = e.advancedKey[t];
        if ("DKS" == A.keyType) await this.setDKs(A);
        else if ("MT" == A.keyType) await this.setMt(A);
        else if ("TGL" == A.keyType) await this.setTGL(A);
        else if ("SNAP" == A.keyType) {
          const e = this.deviceInfo.fn1.filter(
              (e) => String(e.key) == String(A.dks1),
            )[0],
            t = this.deviceInfo.fn1.filter(
              (e) => String(e.key) == String(A.dks2),
            )[0];
          ((A.dks1 = e.index), (A.dks2 = t.index), await this.setSnap(A));
        }
      }
    if (void 0 !== e.customLighting && e.customLighting.length > 0)
      for (let t = 0; t < e.customLighting.length; t++) {
        const A = e.customLighting[t];
        null !== A.keyValue &&
          (await this.customSetLighting({
            key: A.index,
            r: A.r,
            g: A.g,
            b: A.b,
          }));
      }
    if (void 0 !== e.lightInfo && void 0 !== e.lightInfo) {
      const t = e.lightInfo;
      (await this.setLighting({ mode: t.mode }),
        await this.setLighting({ luminance: t.luminance }),
        await this.setLighting({ speed: t.speed }),
        await this.setLighting({ chroma: t.chroma }),
        await this.setLighting({ direction: t.direction }));
    }
    if (void 0 !== e.decorateLight && void 0 !== e.decorateLight) {
      const t = e.decorateLight;
      (await this.setSlaveLighting({ mode: t.mode }),
        await this.setSlaveLighting({ mode: t.luminance }),
        await this.setSlaveLighting({ mode: t.speed }),
        await this.setLighting({ chroma: t.chroma }),
        await this.setLighting({ direction: t.direction }));
    }
    if (void 0 !== e.fn1 && e.fn1.length > 0)
      for (let t = 0; t < e.fn1.length; t++) {
        const A = e.fn1[t];
        null !== A.key &&
          (await this.setKey({ layout: 0, key: A.index, value: A.value }));
      }
    if (void 0 !== e.performance) {
      const t = e.performance;
      (await this.setScanKeyDelay(t.preventAccidentalTouch),
        await this.setrtStab(t.rtStab),
        await this.setReportingRate(t.reportingRate),
        await this.setSleepTime({
          type: 1,
          time: t.bluetoothBacklightSleepTime,
        }),
        await this.setSleepTime({ type: 2, time: t.backlightSleepTime24G }),
        await this.setSleepTime({ type: 3, time: t.bluetoothDeepSleepTime }));
    }
    if (void 0 !== e.performanceModes && e.performanceModes.length > 0)
      for (let t = 0; t < e.performanceModes.length; t++) {
        const A = e.performanceModes[t];
        null !== A.keyValue &&
          (await this.setSingleTravel([A.keyIndex], A.singleTravel, "single"),
          "rt" == A.touchMode
            ? (await this.setRtTravel([A.keyIndex], A.pressTravel, "single"),
              await this.setRtTravel(
                [A.keyIndex],
                A.releaseTravel,
                "signleRelease",
              ))
            : await this.setSingleTravel(
                [A.keyIndex],
                A.normalRelease,
                "signleRelease",
              ),
          await this.setDp([A.keyIndex], A.pressDead),
          await this.setDr([A.keyIndex], A.releaseDead));
      }
    return !0;
  }
  async getCrc(e) {
    for (var t = 0, A = 0; A < e.length; A++) t += e[A];
    return 255 - (255 & t);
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
    this.device.opened || (await this.device.open());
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
  async sleep(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  readBuffer() {
    this.featureDevice.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer),
        A = t[0];
      if (4 == A)
        (0 == t[1]
          ? (this.deviceInfo.lightInfo.open = !1)
          : (this.deviceInfo.lightInfo.open = !0),
          (this.deviceInfo.decorateLight.chroma = !1),
          (this.deviceInfo.lightInfo.mode = t[1]));
      else if (A == Ql.SetMainLight)
        this.deviceInfo.lightInfo.chroma = 8 == t[1];
      else if (A == Ql.SetSideLight)
        0 == t[1] || 1 == t[1] || 3 == t[1] || 4 == t[1]
          ? ((this.deviceInfo.decorateLight.open = 0 != t[1]),
            (this.deviceInfo.decorateLight.mode = t[1]),
            (this.deviceInfo.decorateLight.chroma = !0))
          : ((this.deviceInfo.decorateLight.mode = 1),
            (this.deviceInfo.decorateLight.chroma = !1));
      else if (10 == A) this.deviceInfo.decorateLight.luminance = t[1];
      else if (9 == A) this.deviceInfo.decorateLight.speed = t[1];
      else if (6 == A) this.deviceInfo.lightInfo.luminance = t[1];
      else if (5 == A) {
        const e =
          4 === t[1] ? 0 : 3 === t[1] ? 1 : 2 === t[1] ? 2 : 1 === t[1] ? 3 : 4;
        this.deviceInfo.lightInfo.speed = e;
      }
      this.syncDeviceInfo();
    };
  }
}