class Wc {
  device = {};
  reportId = 4;
  sendingFlag = !1;
  deviceInfo;
  functionInformationBuff = new Uint8Array();
  result = new Uint8Array(0);
  customLightingBuff = [];
  customLightingBytes = [];
  allKeyDataBuff = [];
  allKeyDataBytes = [];
  allFnKeyDataBytes = [];
  initKeyDataMatrix = [];
  initFnKeyDataMatrix = [];
  constructor(e) {
    this.device = e;
    let t = this.device.productName;
    (1 == t.includes("RDR") && (t = t.replace(/^RDR\s+/i, "")),
      1 == t.includes("Telink") && (t = t.replace(/^Telink\s+/i, "")),
      this.getKeyboardMatrix(t),
      (this.deviceInfo = {
        baseInfo: { appVersion: "" },
        battery: 0,
        lightInfo: {
          open: !1,
          direction: !0,
          speed: 0,
          colors: wc,
          mode: 1,
          luminance: 0,
          staticColor: 0,
          dynamicColor: "",
          type: "dynamic",
          chroma: !1,
          customizeColor: Bc,
        },
        customLighting: [],
        fn1: [],
        fn2: [],
        dynamicLight: pc,
        sleepList: yc,
        deviceOpen: !1,
        dongle: t.includes("2.4G"),
        isWired: !t.includes("2.4G"),
        productName: t,
        info: {
          type: 1,
          vid: this.device.vendorId,
          pid: this.device.productId,
        },
        performance: {
          scanKeyDelay: !1,
          lockWin: !1,
          sixKey: !1,
          directionKey: !1,
          osMode: !1,
          reportingRate: 0,
          sleepDelay: 0,
        },
        rateList: vc,
      }));
  }
  async getDeviceAllData() {
    (1 == this.deviceInfo.dongle
      ? (await this.getElectricQuantity(),
        await this.getFunctionalInformation(),
        await this.sleep(50),
        await this.getCustomLightEffect(),
        await this.sleep(50),
        await this.readKey(),
        await this.sleep(50),
        await this.getVersion(),
        "" == this.deviceInfo.fn1 && (await this.getDeviceAllData()))
      : (await this.getElectricQuantity(),
        await this.getFunctionalInformation(),
        await this.getCustomLightEffect(),
        await this.readKey(),
        await this.getVersion()),
      (this.deviceInfo.deviceOpen = !0),
      xe().setDeviceInfo(this.deviceInfo));
  }
  syncDeviceInfo() {
    xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async getElectricQuantity() {
    let e = new Uint8Array([0, 0, hc.GetBatterLevel, 6, 0, 0, 0]);
    return (await this.sendBuffer(e), !0);
  }
  async getVersion() {
    let e = [
      [0, 0, hc.GetVersion, 24, 0, 0, 0],
      [0, 0, hc.GetVersion, 24, 24, 0, 0],
    ];
    for (let t = 0; t < e.length; t++)
      (await this.sendBuffer(new Uint8Array(e[t])), await this.sleep(20));
    return !0;
  }
  async factoryDataReset() {
    let e = new Uint8Array([0, 0, hc.RestoreFactorySettings, 0, 0, 0, 0]);
    return (
      await this.sendBuffer(e),
      await this.sleep(2e3),
      await this.getFunctionalInformation(),
      await this.sleep(20),
      await this.getCustomLightEffect(),
      await this.sleep(20),
      await this.readKey(),
      await this.sleep(20),
      !0
    );
  }
  async getFunctionalInformation() {
    let e = [
      [0, 0, hc.GetFunctionInformation, 24, 0, 0, 0],
      [0, 0, hc.GetFunctionInformation, 24, 24, 0, 0],
    ];
    for (let t = 0; t < e.length; t++)
      (await this.sendBuffer(new Uint8Array(e[t])),
        1 == this.deviceInfo.dongle && (await this.sleep(20)));
    return !0;
  }
  async setFunctionalInformation(e) {
    const t = [
      [0, 0, hc.SetFunctionInformation, 24, 0, 0, 0],
      [0, 0, hc.SetFunctionInformation, 24, 24, 0, 0],
    ].map((t, A) => {
      let i = 24 * A;
      return [...t, ...e.slice(i, i + 24)];
    });
    for (let A = 0; A < t.length; A++)
      (await this.sendBuffer(new Uint8Array(t[A])), await this.sleep(20));
    return e;
  }
  async setLightSwitch(e) {
    return (
      (this.functionInformationBuff[28] = e),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLighting(e) {
    if (void 0 !== e.mode) this.functionInformationBuff[1] = e.mode;
    else if (void 0 !== e.color) {
      1 == this.deviceInfo.lightInfo.chroma &&
        (this.functionInformationBuff[5] = 0);
      let t = gt(e.color);
      ((this.functionInformationBuff[6] = t.r),
        (this.functionInformationBuff[7] = t.g),
        (this.functionInformationBuff[8] = t.b));
    } else {
      if (void 0 !== e.luminance)
        return (this.setLightLuminance(e.luminance), !0);
      if (void 0 !== e.speed) {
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
        return (this.setLightSpeed(t), !0);
      }
      if (void 0 !== e.direction)
        return (this.setLightDirection(e.direction), !0);
    }
    return await this.setFunctionalInformation(this.functionInformationBuff);
  }
  async closedLighting() {
    return (
      (this.functionInformationBuff[1] = 20),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLightLuminance(e) {
    return (
      (this.functionInformationBuff[2] = e),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLightSpeed(e) {
    return (
      (this.functionInformationBuff[3] = e),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLightDirection(e) {
    return (
      (this.functionInformationBuff[4] = e),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLightChroma(e) {
    return (
      (this.functionInformationBuff[5] = e.chroma),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setColorRGB(e, t, A) {
    return (
      (this.functionInformationBuff[6] = e),
      (this.functionInformationBuff[7] = t),
      (this.functionInformationBuff[8] = A),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setColorIndex(e) {
    return (
      (this.functionInformationBuff[9] = e),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setCustomColorRGB(e, t, A) {
    return (
      (this.functionInformationBuff[10] = e),
      (this.functionInformationBuff[11] = t),
      (this.functionInformationBuff[12] = A),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setDormancy(e) {
    return (
      (this.functionInformationBuff[13] = fc.DormancyTimeArr[e][0]),
      (this.functionInformationBuff[14] = fc.DormancyTimeArr[e][1]),
      await this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setColorTriggerMode(e) {
    return (
      (this.functionInformationBuff[18] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setDirectionKey(e) {
    return (
      (this.functionInformationBuff[19] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSixKey(e) {
    return (
      (this.functionInformationBuff[20] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLockWin(e) {
    return (
      (this.functionInformationBuff[21] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setReportingRate(e) {
    return (
      (this.functionInformationBuff[22] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setImpactRate(e) {
    return (
      (this.functionInformationBuff[23] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setImpactDelay(e) {
    return (
      (this.functionInformationBuff[24] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setDefineGroupCn(e) {
    return (
      (this.functionInformationBuff[25] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSidelightMode(e) {
    return (
      (this.functionInformationBuff[26] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setOsMode(e) {
    return (
      (this.functionInformationBuff[27] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSidelightLuminance(e) {
    return (
      (this.functionInformationBuff[29] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSidelightSpeed(e) {
    return (
      (this.functionInformationBuff[30] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSidelightChroma(e) {
    return (
      (this.functionInformationBuff[31] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setSidelightColor(e) {
    return (
      (this.functionInformationBuff[32] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setScanKeyDelay(e) {
    return (
      (this.functionInformationBuff[33] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  async setLowKeyDelay(e) {
    return (
      (this.functionInformationBuff[34] = e),
      this.setFunctionalInformation(this.functionInformationBuff)
    );
  }
  initLightingData(e) {
    let t = [
      [0, 0, hc.QuickCommunicationStarts, 0, 0, 0, 0],
      [0, 0, e, 56, 0, 0, 0],
      [0, 0, e, 56, 56, 0, 0],
      [0, 0, e, 56, 112, 0, 0],
      [0, 0, e, 56, 168, 0, 0],
      [0, 0, e, 56, 224, 0, 0],
      [0, 0, e, 56, 24, 1, 0],
      [0, 0, e, 48, 80, 1, 0],
      [0, 0, hc.QuickCommunicationEnd, 0, 0, 0, 0],
    ];
    return (
      1 == this.deviceInfo.dongle &&
        (t = [
          [0, 0, e, 24, 0, 0, 0],
          [0, 0, e, 24, 24, 0, 0],
          [0, 0, e, 24, 48, 0, 0],
          [0, 0, e, 24, 72, 0, 0],
          [0, 0, e, 24, 96, 0, 0],
          [0, 0, e, 24, 120, 0, 0],
          [0, 0, e, 24, 144, 0, 0],
          [0, 0, e, 24, 168, 0, 0],
          [0, 0, e, 24, 192, 0, 0],
          [0, 0, e, 24, 216, 0, 0],
          [0, 0, e, 24, 240, 0, 0],
          [0, 0, e, 24, 8, 1, 0],
          [0, 0, e, 24, 32, 1, 0],
          [0, 0, e, 24, 56, 1, 0],
          [0, 0, e, 24, 80, 1, 0],
        ]),
      t
    );
  }
  createFullCommand(e) {
    if (0 == this.deviceInfo.dongle) {
      if (1 == e[2] || 2 == e[2]) return new Uint8Array(e);
      let t = new Uint8Array(63);
      t.set(e, 0);
      for (let e = 7; e < 63; e++) t[e] = 0;
      return t;
    }
    {
      if (1 == e[2] || 2 == e[2]) return new Uint8Array(e);
      let t = new Uint8Array(31);
      t.set(e, 0);
      for (let e = 7; e < 31; e++) t[e] = 0;
      return t;
    }
  }
  getKeyboardMatrix(e) {
    return (
      e.includes("V98pro V2") ||
      "VGN V98pro V2" === e ||
      "VGN V98 PRO V2 2.4G" === e ||
      "VGN V98pro V2 2.4G" === e
        ? ((this.initKeyDataMatrix = Dc), (this.initFnKeyDataMatrix = Ic))
        : e.includes("V98pro") || "VGN V98pro" === e || "VGN V98pro 2.4G" === e
          ? ((this.initKeyDataMatrix = kc), (this.initFnKeyDataMatrix = Cc))
          : e.includes("S99") || "VGN S99" === e || "VGN S99 2.4G" === e
            ? ((this.initKeyDataMatrix = Ec), (this.initFnKeyDataMatrix = xc))
            : e.includes("S87") || "VGN S87" === e || "VGN S87 2.4G" === e
              ? ((this.initKeyDataMatrix = Mc), (this.initFnKeyDataMatrix = Tc))
              : e.includes("VXE75") ||
                  "VGN VXE75" === e ||
                  "VGN VXE75 2.4G" === e
                ? ((this.initKeyDataMatrix = Qc),
                  (this.initFnKeyDataMatrix = Fc))
                : e.includes("VXE75 V2") ||
                    "VGN VXE75 V2" === e ||
                    "VGN VXE75 V2 2.4G" === e
                  ? ((this.initKeyDataMatrix = Uc),
                    (this.initFnKeyDataMatrix = Vc))
                  : e.includes("N75 PRO") ||
                      "VGN N75 PRO" === e ||
                      "VGN N75 PRO 2.4G" === e
                    ? ((this.initKeyDataMatrix = Gc),
                      (this.initFnKeyDataMatrix = Hc))
                    : (e.includes("VXE V87") ||
                        "VXE V87" === e ||
                        "VXE V87 2.4G" === e) &&
                      ((this.initKeyDataMatrix = Sc),
                      (this.initFnKeyDataMatrix = Rc)),
      !0
    );
  }
  processKeyData(e, t, A, i) {
    let a = [];
    t.includes("V98pro V2") ||
    "VGN V98pro V2" === t ||
    "VGN V98 PRO V2 2.4G" === t ||
    "VGN V98pro V2 2.4G" === t
      ? (a = Dc)
      : t.includes("V98pro") || "VGN V98pro" === t || "VGN V98 PRO 2.4G" === t
        ? (a = kc)
        : t.includes("S99") || "VGN S99" === t || "VGN S99 2.4G" === t
          ? (a = Ec)
          : t.includes("S87") || "VGN S87" === t || "VGN S87 2.4G" === t
            ? (a = Mc)
            : t.includes("VXE75") || "VGN VXE75" === t || "VGN VXE75 2.4G" === t
              ? (a = Qc)
              : t.includes("VXE75 V2") ||
                  "VGN VXE75 V2" === t ||
                  "VGN VXE75 V2 2.4G" === t
                ? (a = Uc)
                : t.includes("N75") ||
                    "VGN N75 PRO" === t ||
                    "VGN N75 PRO 2.4G" === t
                  ? (a = Gc)
                  : (t.includes("V87") ||
                      "VXE V87" === t ||
                      "VXE V87 2.4G" === t) &&
                    (a = Sc);
    let s = [];
    if (1 == i) {
      if ("VXE V87" === t) {
        e = e.slice(0, 51);
        let t = 0;
        for (let A = 0; A < e.length; A++)
          if (33 != A && 44 != A && 46 != A)
            if (0 == A || 31 == A || 32 == A || 34 == A || 41 == A) {
              let i = a[t];
              "" == i.name &&
                (t++,
                (i = a[t]),
                "" == i.name &&
                  (t++,
                  (i = a[t]),
                  "" == i.name &&
                    (t++, (i = a[t]), "" == i.name && (t++, (i = a[t])))));
              const n = gt(Bc[e[A]]);
              let o = {};
              ((o.index = i.index),
                (o.name = i.name),
                (o.keyValue = i.value),
                (o.r = n.r),
                (o.g = n.g),
                (o.b = n.b),
                s.push(o),
                t++);
            } else {
              let i = 0 == e[A] ? ["0", "0"] : e[A].toString(16).split("");
              (i.length > 1 ? (i = [...i].reverse()) : i.push("0"),
                (40 != A && 42 != A && 45 != A && 47 != A) ||
                  ((i = i.filter((e) => "0" !== e)), (i = "" == i ? ["0"] : i)),
                i.map((e) => {
                  const A = parseInt("0x" + e, 16),
                    i = gt(Bc[A]);
                  let n = a[t];
                  "" == n.name &&
                    (t++,
                    (n = a[t]),
                    "" == n.name &&
                      (t++,
                      (n = a[t]),
                      "" == n.name &&
                        (t++, (n = a[t]), "" == n.name && (t++, (n = a[t])))));
                  let o = {};
                  ((o.index = n.index),
                    (o.name = n.name),
                    (o.keyValue = n.value),
                    (o.r = i.r),
                    (o.g = i.g),
                    (o.b = i.b),
                    s.push(o),
                    t++);
                }));
            }
      } else
        for (let t = 0; t < a.length; t++) {
          let A = t;
          ("VGN VXE75 V2" !== this.deviceInfo.productName &&
            "VGN VXE75 V2 2.4G" !== this.deviceInfo.productName) ||
            (t >= 14 && t <= 28 && (A = t + 2),
            t >= 29 && t <= 42 && (A = t + 3),
            43 == t && (A = 62),
            t >= 44 && t <= 55 && (A = t + 4),
            56 == t && (A = 61),
            (57 != t && 58 != t) || (A = t + 6),
            t >= 59 && t <= 68 && (A += 7),
            (69 != t && 70 != t) || (A = t + 8),
            t >= 71 && t <= 73 && (A = t + 9),
            74 == t && (A = 85),
            75 == t && (A = 90),
            t >= 76 && t <= 79 && (A = t + 16));
          let i = 3 * t,
            n = i + 3;
          if (i < e.length) {
            let t = e.slice(i, n),
              o = {};
            ((o.index = a[A].index),
              (o.name = a[A].name),
              (o.keyValue = a[A].value),
              (o.r = t[0]),
              (o.g = t[1]),
              (o.b = t[2]),
              s.push(o));
          }
        }
      this.deviceInfo.customLighting = s;
    } else {
      for (let t = 0; t < a.length; t++) {
        let A = 3 * t,
          i = A + 3;
        if (A < e.length) {
          let n = e.slice(A, i);
          20 == n[0] && 255 == n[2] && (n[2] = 0);
          let o = {};
          ((o.index = a[t].index),
            (o.name = a[t].name),
            (o.key = a[t].value),
            (o.value = n),
            s.push(o));
        }
      }
      !1 === A ? (this.deviceInfo.fn1 = s) : (this.deviceInfo.fn2 = s);
    }
    return !0;
  }
  async getLightEffectMatrixData() {
    let e = this.initLightingData(hc.GetLightEffectMatrix);
    for (var t = 0; t < 9; t++) await this.sendBuffer(new Uint8Array(e[t]));
    return !0;
  }
  async getCustomLightEffect() {
    let e = this.initLightingData(hc.GetCustomLightEffect);
    for (var t = 0; t < e.length; t++)
      (await this.sendBuffer(new Uint8Array(e[t])),
        (1 != this.deviceInfo.dongle &&
          "VXE V87" != this.deviceInfo.productName) ||
          (await this.sleep(20)));
    return !0;
  }
  async customSetLighting(e) {
    if (null == this.customLightingBytes) return !1;
    let t = new Uint8Array(this.customLightingBytes);
    if ("VXE V87" == this.deviceInfo.productName)
      if (
        0 == e.index ||
        62 == e.index ||
        64 == e.index ||
        68 == e.index ||
        82 == e.index
      ) {
        let A = e.index / 2;
        t[A] = e.colorIndex;
      } else if (
        81 == e.index ||
        85 == e.index ||
        91 == e.index ||
        95 == e.index
      ) {
        let A = (e.index - 1) / 2,
          i = e.colorIndex.toString(16) + "0";
        const a = parseInt("0x" + i, 16);
        t[A] = a;
      } else {
        let A = (e.index - 1) / 2,
          i = this.customLightingBytes[Math.round(A)],
          a = 0 == i ? ["0", "0"] : i.toString(16).split("");
        (a.length > 1 ? (a = [...a].reverse()) : a.push("0"),
          (a =
            (e.index - 1) % 2 == 0
              ? e.colorIndex.toString(16) + "" + a[0]
              : a[1] + "" + e.colorIndex.toString(16)));
        const s = parseInt("0x" + a, 16);
        t[Math.round(A)] = s;
      }
    else {
      ("VGN VXE75 V2" !== this.deviceInfo.productName &&
        "VGN VXE75 V2 2.4G" !== this.deviceInfo.productName) ||
        (e.index >= 16 && e.index <= 30 && (e.index = e.index - 2),
        e.index >= 32 && e.index <= 45 && (e.index = e.index - 3),
        e.index >= 48 && e.index <= 59 && (e.index = e.index - 4),
        61 == e.index && (e.index = 56),
        62 == e.index && (e.index = 43),
        (63 != e.index && 64 != e.index) || (e.index = e.index - 6),
        e.index >= 66 && e.index <= 75 && (e.index = e.index - 7),
        (77 != e.index && 78 != e.index) || (e.index = e.index - 8),
        e.index >= 80 && e.index <= 82 && (e.index = e.index - 9),
        85 == e.index && (e.index = 74),
        90 == e.index && (e.index = 75),
        e.index >= 92 && e.index <= 95 && (e.index = e.index - 16));
      let A = 3 * e.index;
      for (let i = 0; i < this.customLightingBytes.length; i += 3)
        ((t[A] = e.r), (t[A + 1] = e.g), (t[A + 2] = e.b));
    }
    let A,
      i = this.initLightingData(hc.SetCustomLightEffect);
    A =
      0 == this.deviceInfo.dongle
        ? i.map((e, A) => {
            let i = this.createFullCommand(e);
            if (A > 0 && A < 8) {
              let e = 56 * (A - 1),
                a = t.slice(e, e + 56);
              i.set(a, 7);
            }
            return i;
          })
        : i.map((e, A) => {
            let i = this.createFullCommand(e),
              a = 24 * A,
              s = t.slice(a, a + 24);
            return (i.set(s, 7), i);
          });
    for (let a = 0; a < A.length; a++)
      (await this.sendBuffer(A[a]),
        (1 != this.deviceInfo.dongle &&
          "VXE V87" != this.deviceInfo.productName) ||
          (await this.sleep(70)));
    return (
      (1 != this.deviceInfo.dongle &&
        "VXE V87" != this.deviceInfo.productName) ||
        (await this.sleep(1e3)),
      !0
    );
  }
  async resetCustomLighting() {
    let e = this.initLightingData(hc.SetCustomLightEffect),
      t = new Uint8Array(56);
    for (let A = 0; A < e.length; A++) {
      let i = [...e[A], ...t];
      (await this.sendBuffer(new Uint8Array(i)),
        (1 != this.deviceInfo.dongle &&
          "VXE V87" != this.deviceInfo.productName) ||
          (await this.sleep(20)));
    }
    return ((this.deviceInfo.customLighting = []), !0);
  }
  async readKey() {
    let e = [hc.ReadKey, hc.FnReadKey];
    for (let t = 0; t < e.length; t++) {
      let A = this.initLightingData(e[t]);
      for (let e = 0; e < A.length; e++)
        (await this.sendBuffer(new Uint8Array(A[e])),
          (1 != this.deviceInfo.dongle &&
            "VXE V87" != this.deviceInfo.productName) ||
            (await this.sleep(20)));
    }
    return !0;
  }
  async setMacro(e) {
    let t = 0;
    for (let d of e) t += d.Events.length;
    let A = 2 * e.length,
      i = 4 * t + 16 + A + 4 * e.length,
      a = new Nc();
    (a.setValidFlag(21930), a.setUseLen(i), a.setMacroCount(e.length));
    let s = Array.from(a.getBytes()),
      n = 16 + A;
    for (let d = 0; d < e.length; d++) {
      d > 0 &&
        e[d - 1].Events.length > 0 &&
        (n += 4 + 4 * e[d - 1].Events.length);
      let t = new Lc();
      ((t.Addr_l = 255 & n), (t.Addr_h = (n >> 8) & 255));
      let A = t.getBytes();
      s.push(...A);
    }
    for (let d of e) {
      let e = d.Events.length;
      if (0 == e) continue;
      let t = new Pc();
      ((t.Action_Num_l = 65535 & e), (t.Action_Num_h = (e >> 8) & 65535));
      let A = t.getBytes();
      s.push(...A);
      for (let i of d.Events) {
        let e = new Kc(),
          t = i.keyStatus,
          A = null === i.delay || void 0 === i.delay ? 0 : parseInt(i.delay);
        ((e.Delay_l = 255 & A), (e.Delay_h = (A >> 8) & 255));
        let a = 10;
        (2 == i.deviceType && ((a = 1), (i.winValue = mc[i.value])),
          (e.KeyFlags = a | ((t << 7) & 128)));
        let n = null === i.winValue || void 0 === i.winValue ? 0 : i.winValue;
        e.KeyCode = 255 & n;
        let o = e.getBytes();
        s.push(...o);
      }
    }
    let o = [0, 0, 21, 56, 0, 0, 0],
      r = s.slice(),
      l = [],
      c = 0;
    if (0 == this.deviceInfo.dongle)
      for (; r.length > 0;) {
        let e = [...o],
          t = Math.min(r.length, 56);
        e[3] = t;
        const A = 56 * c;
        ((e[4] = 255 & A), (e[5] = (A >> 8) & 255));
        let i = r.slice(0, t),
          a = 56 - i.length,
          s = new Array(a).fill(0);
        (l.push([...e, ...i, ...s]), (r = r.slice(t)), c++);
      }
    else
      for (; r.length > 0;) {
        let e = [...o],
          t = 24;
        e[3] = t;
        const A = 24 * c;
        ((e[4] = 255 & A), (e[5] = (A >> 8) & 255));
        let i = r.slice(0, t),
          a = 24 - i.length,
          s = new Array(a).fill(0);
        (l.push([...e, ...i, ...s]), (r = r.slice(t)), c++);
      }
    for (let d = 0; d < l.length; d++) {
      let e = l[d],
        t = new Uint8Array(e);
      (await this.sendBuffer(t),
        (1 != this.deviceInfo.dongle &&
          "VXE V87" != this.deviceInfo.productName) ||
          (await this.sleep(20)));
    }
    return !0;
  }
  async setKey(e) {
    let t = this.allKeyDataBytes,
      A = hc.ChangeKeys;
    1 === e.layout && ((t = this.allFnKeyDataBytes), (A = hc.FnChangeKeys));
    let i = 3 * e.key;
    for (let n = 0; n < t.length; n += 3)
      ((t[i] = e.value[0]),
        (t[i + 1] = e.value[1]),
        (t[i + 2] = 20 == e.value[0] && 0 == e.value[2] ? 255 : e.value[2]));
    let a,
      s = this.initLightingData(A);
    a =
      0 == this.deviceInfo.dongle
        ? s.map((e, A) => {
            let i = this.createFullCommand(e);
            if (A > 0 && A < 8) {
              let e = 56 * (A - 1),
                a = t.slice(e, e + 56);
              i.set(a, 7);
            }
            return i;
          })
        : s.map((e, A) => {
            let i = this.createFullCommand(e),
              a = 24 * A,
              s = t.slice(a, a + 24);
            return (i.set(s, 7), i);
          });
    for (let n = 0; n < a.length; n++)
      (await this.sendBuffer(a[n]),
        (1 != this.deviceInfo.dongle &&
          "VXE V87" != this.deviceInfo.productName) ||
          (await this.sleep(20)));
    return !0;
  }
  async clearAllKey() {
    let e = this.initKeyDataMatrix.reduce((e, t) => e.concat(t.value), []),
      t = this.initFnKeyDataMatrix.reduce((e, t) => e.concat(t.value), []),
      A = [hc.ChangeKeys, hc.FnChangeKeys];
    for (let i = 0; i < A.length; i++) {
      let a;
      a = 9 === A[i] ? e : t;
      let s,
        n = this.initLightingData(A[i]);
      s =
        0 == this.deviceInfo.dongle
          ? n.map((e, t) => {
              let A = this.createFullCommand(e);
              if (t > 0 && t < 8) {
                let e = 56 * (t - 1),
                  i = a.slice(e, e + 56);
                A.set(i, 7);
              }
              return A;
            })
          : n.map((e, t) => {
              let A = this.createFullCommand(e),
                i = 24 * t,
                s = a.slice(i, i + 24);
              return (A.set(s, 7), A);
            });
      for (let e = 0; e < s.length; e++)
        (await this.sendBuffer(s[e]),
          (1 != this.deviceInfo.dongle &&
            "VXE V87" != this.deviceInfo.productName) ||
            (await this.sleep(20)));
    }
    return !0;
  }
  async readBuffer() {
    this.device.oninputreport = async (e) => {
      if (e.reportId === this.reportId) {
        var t = !1;
        let A = new Uint8Array(e.data.buffer),
          i = A.slice(7);
        if (5 == A[2] || 6 == A[2]) {
          if (
            ((this.functionInformationBuff = [
              ...this.functionInformationBuff,
              ...i.slice(0, 24),
            ]),
            24 == A[3] && 24 == A[4])
          ) {
            ((this.deviceInfo.lightInfo.open =
              0 == this.functionInformationBuff[28]),
              (this.deviceInfo.lightInfo.direction =
                0 != this.functionInformationBuff[4]));
            let e =
              4 === this.functionInformationBuff[3]
                ? 0
                : 3 === this.functionInformationBuff[3]
                  ? 1
                  : 2 === this.functionInformationBuff[3]
                    ? 2
                    : 1 === this.functionInformationBuff[3]
                      ? 3
                      : 4;
            ((this.deviceInfo.lightInfo.speed = e),
              (this.deviceInfo.lightInfo.mode =
                this.functionInformationBuff[1]),
              (this.deviceInfo.lightInfo.luminance =
                this.functionInformationBuff[2]),
              (this.deviceInfo.lightInfo.type =
                19 == this.functionInformationBuff[1] ? "custom" : "dynamic"));
            let A =
              "#" +
              this.functionInformationBuff[6].toString(16).padStart(2, "0") +
              this.functionInformationBuff[7].toString(16).padStart(2, "0") +
              this.functionInformationBuff[8].toString(16).padStart(2, "0");
            ((this.deviceInfo.lightInfo.staticColor = wc.indexOf(A)),
              (this.deviceInfo.lightInfo.chroma =
                0 != this.functionInformationBuff[5]),
              (this.deviceInfo.lightInfo.dynamicColor = A),
              (this.deviceInfo.performance.scanKeyDelay =
                0 != this.functionInformationBuff[33]),
              (this.deviceInfo.performance.directionKey =
                0 != this.functionInformationBuff[19]),
              (this.deviceInfo.performance.sixKey =
                0 == this.functionInformationBuff[20]),
              (this.deviceInfo.performance.lockWin =
                0 != this.functionInformationBuff[21]),
              (this.deviceInfo.performance.reportingRate =
                this.functionInformationBuff[22]),
              (this.deviceInfo.performance.osMode =
                0 != this.functionInformationBuff[27]));
            let i = [
                this.functionInformationBuff[13],
                this.functionInformationBuff[14],
              ],
              a = fc.DormancyTimeArr.findIndex(
                (e) => e.toString() === i.toString(),
              );
            ((this.deviceInfo.performance.sleepDelay = a), (t = !0));
          }
        } else
          26 == A[2]
            ? ((this.deviceInfo.battery = i[0]), (t = !0))
            : 3 == A[2] && 24 == A[3] && 24 == A[4]
              ? ((this.deviceInfo.baseInfo.appVersion =
                  i[5].toString(16) + i[4].toString(16).padStart(2, "0")),
                (t = !0))
              : 10 == A[2] || 11 == A[2]
                ? (1 == this.deviceInfo.dongle && (i = i.slice(0, 24)),
                  (this.customLightingBuff = [
                    ...this.customLightingBuff,
                    ...i,
                  ]),
                  ((48 == A[3] && 80 == A[4] && 1 == A[5]) ||
                    (24 == A[3] && 80 == A[4] && 1 == A[5])) &&
                    ((this.customLightingBytes = this.customLightingBuff),
                    this.processKeyData(
                      this.customLightingBuff,
                      this.deviceInfo.productName,
                      !1,
                      !0,
                    ),
                    (this.customLightingBuff = []),
                    (t = !0)))
                : 8 == A[2] || 9 == A[2]
                  ? (1 == this.deviceInfo.dongle && (i = i.slice(0, 24)),
                    (this.allKeyDataBuff = [...this.allKeyDataBuff, ...i]),
                    ((48 == A[3] && 80 == A[4] && 1 == A[5]) ||
                      (24 == A[3] && 80 == A[4] && 1 == A[5])) &&
                      ((this.allKeyDataBytes = this.allKeyDataBuff),
                      this.processKeyData(
                        this.allKeyDataBuff,
                        this.deviceInfo.productName,
                        !1,
                        !1,
                      ),
                      (this.allKeyDataBuff = []),
                      (t = !0)))
                  : (38 != A[2] && 39 != A[2]) ||
                    (1 == this.deviceInfo.dongle && (i = i.slice(0, 24)),
                    (this.allKeyDataBuff = [...this.allKeyDataBuff, ...i]),
                    ((48 == A[3] && 80 == A[4] && 1 == A[5]) ||
                      (24 == A[3] && 80 == A[4] && 1 == A[5])) &&
                      ((this.allFnKeyDataBytes = this.allKeyDataBuff),
                      this.processKeyData(
                        this.allKeyDataBuff,
                        this.deviceInfo.productName,
                        !0,
                        !1,
                      ),
                      (this.allKeyDataBuff = []),
                      (t = !0)));
        1 == t && this.syncDeviceInfo();
      }
    };
  }
  async sendBuffer(e) {
    for (var t = !1, A = 0; A < 5; A++) {
      var i = 0;
      ((t = !0), (this.sendingFlag = !0));
      try {
        await this.device.sendReport(this.reportId, e);
      } catch (s) {
        console.error("Send_HID_Buffer", s);
      }
      do {
        (await this.sleep(5), i++);
      } while (this.sendingFlag && i < 40);
      if (this.sendingFlag) break;
      for (var a = 0; a < 3; a++)
        if (e[a] !== this.result[a]) {
          t = !1;
          break;
        }
      if (1 == t) break;
      await this.sleep(10);
    }
    return t;
  }
  sleep(e) {
    return new Promise((t) => setTimeout(t, e));
  }
}