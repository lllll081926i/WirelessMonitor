class Gs {
  deviceInfo;
  device;
  reportId = 75;
  gainMultiple = 10;
  qMultiple = 1e3;
  CMD_WRITE_REG = 87;
  CMD_SAVE_REG = 83;
  CMD_CLEAR_REG = 67;
  CMD_READ_REG = 82;
  VGN_VERSION_REG = 6;
  ADC = 86;
  ADC_STATUS = 65;
  ADC_EQ_GAIN_ADDR = [66, 68, 70, 72, 74, 76];
  ADC_EQ_QV_ADDR = [67, 69, 71, 73, 75, 77];
  DAC = 87;
  DAC_STATUS = 52;
  DAC_EQ_GAIN_ADDR = [53, 55, 57, 59, 61, 63];
  DAC_EQ_QV_ADDR = [54, 56, 58, 60, 62, 64];
  upgradeData = null;
  constructor(e = {}) {
    ((this.device = e),
      (this.deviceInfo = {
        deviceOpen: !0,
        info: {
          vid: this.device.vendorId,
          pid: this.device.productId,
          productName: "VGN Mo",
        },
        type: "KT0231X",
        serveProvider: "ktAs",
        isWired: !0,
        version: "",
        adcMin: 0,
        adcMax: 5,
        dacMin: -50,
        dacMax: 50,
        gainMin: -12,
        gainMax: 12,
        freqMin: 15,
        freqMax: 4e4,
        qvMin: 0,
        qvMax: 60,
        filterType: [
          { name: "峰值滤波器", value: "P" },
          { name: "低通滤波器", value: "LS" },
          { name: "高通滤波器", value: "HS" },
          { name: "低架滤波器", value: "LP" },
          { name: "高架滤波器", value: "HP" },
        ],
        eqConfig: {
          eqMode: 0,
          adc: 0,
          adcStatus: !0,
          dac: 0,
          dacStatus: !0,
          gain: [],
          freq: [],
          qv: [],
          filter: [],
          magnitudeDB: [],
        },
        manualPath: "https://cdn.vgnclub.com/guide/vgn-mojing.pdf",
        groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
      }));
  }
  async getDeviceInfo() {
    return { isWired: !0 };
  }
  async getDeviceAllData() {
    (await this.getDacStatus(),
      await this.getDacGain(),
      await this.getDacQz(),
      await this.getVersion(),
      Xe().isDisabledJump && (await this.sleep(2050)),
      await this.getDac(),
      await this.getAdc(),
      await this.sleep(20),
      await this.magnitudeDB(
        this.deviceInfo.eqConfig.gain,
        this.deviceInfo.eqConfig.freq,
        this.deviceInfo.eqConfig.qv,
        this.deviceInfo.eqConfig.filter,
      ));
  }
  async getVersion() {
    const e = Uint8Array.of(
      this.VGN_VERSION_REG,
      0,
      0,
      0,
      this.CMD_READ_REG,
      0,
      0,
      0,
      0,
    );
    return (await this.sendHidBuffer(e), !0);
  }
  async getDac() {
    const e = Uint8Array.of(
      this.DAC,
      0,
      0,
      0,
      this.CMD_READ_REG,
      0,
      0,
      0,
      0,
      0,
    );
    return (await this.sendHidBuffer(e), !0);
  }
  async getDacStatus() {
    const e = Uint8Array.of(
      this.DAC_STATUS,
      0,
      0,
      0,
      this.CMD_READ_REG,
      0,
      0,
      0,
      0,
      0,
    );
    return (await this.sendHidBuffer(e), !0);
  }
  async setDacStatus(e) {
    const t = Uint8Array.of(
      this.DAC_STATUS,
      0,
      0,
      0,
      this.CMD_WRITE_REG,
      0,
      e,
      0,
      0,
      0,
    );
    return (
      await this.sendHidBuffer(t),
      (this.deviceInfo.eqConfig.dacStatus = 1 == e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDac(e) {
    const t = ft(e > 0 ? Math.abs(e - 50) : e < 0 ? Math.abs(e) + 50 : 50),
      A = Uint8Array.of(
        this.DAC,
        0,
        0,
        0,
        this.CMD_WRITE_REG,
        0,
        t[0],
        t[1],
        0,
        0,
      );
    return (
      await this.sendHidBuffer(A),
      (this.deviceInfo.eqConfig.dac = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getAdc() {
    const e = Uint8Array.of(
      this.ADC,
      0,
      0,
      0,
      this.CMD_READ_REG,
      0,
      0,
      0,
      0,
      0,
    );
    return (await this.sendHidBuffer(e), !0);
  }
  async setAdc(e) {
    const t = 5 - e,
      A = Uint8Array.of(this.ADC, 0, 0, 0, this.CMD_WRITE_REG, 0, t, 0, 0, 0);
    return (
      await this.sendHidBuffer(A),
      (this.deviceInfo.eqConfig.adc = e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getAdcStatus() {
    const e = Uint8Array.of(
      this.ADC_STATUS,
      0,
      0,
      0,
      this.CMD_READ_REG,
      0,
      0,
      0,
      0,
      0,
    );
    return (await this.sendHidBuffer(e), !0);
  }
  async setAdcStatus(e) {
    const t = Uint8Array.of(
      this.ADC_STATUS,
      0,
      0,
      0,
      this.CMD_WRITE_REG,
      0,
      e,
      0,
      0,
      0,
    );
    return (
      await this.sendHidBuffer(t),
      (this.deviceInfo.eqConfig.adcStatus = 0 == e),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async getDacGain() {
    for (let e = 0; e < this.DAC_EQ_GAIN_ADDR.length; e++) {
      const t = this.DAC_EQ_GAIN_ADDR[e],
        A = Uint8Array.of(t, 0, 0, 0, this.CMD_READ_REG, 0, 0, 0, 0, 0);
      (await this.sendHidBuffer(A), await this.sleep(20));
    }
    return !0;
  }
  async getDacQz() {
    for (let e = 0; e < this.DAC_EQ_QV_ADDR.length; e++) {
      const t = this.DAC_EQ_QV_ADDR[e],
        A = Uint8Array.of(t, 0, 0, 0, this.CMD_READ_REG, 0, 0, 0, 0, 0);
      (await this.sendHidBuffer(A), await this.sleep(20));
    }
    return !0;
  }
  async setDacGain(e, t) {
    for (let A = 0; A < this.DAC_EQ_GAIN_ADDR.length; A++) {
      const i = ft(e[A]),
        a = ft(t[A]),
        s = this.DAC_EQ_GAIN_ADDR[A],
        n = Uint8Array.of(
          s,
          0,
          0,
          0,
          this.CMD_WRITE_REG,
          0,
          i[0],
          i[1],
          a[0],
          a[1],
        );
      (await this.sendHidBuffer(n), await this.sleep(20));
    }
    return (
      (this.deviceInfo.eqConfig.gain = e),
      (this.deviceInfo.eqConfig.freq = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDacQz(e, t) {
    for (let A = 0; A < this.DAC_EQ_QV_ADDR.length; A++) {
      const i = ft(e[A] * this.qMultiple),
        a = ft(
          "P" == t[A]
            ? 0
            : "LS" == t[A]
              ? 1
              : "HS" == t[A]
                ? 2
                : "LP" == t[A]
                  ? 3
                  : 4,
        ),
        s = this.DAC_EQ_QV_ADDR[A],
        n = Uint8Array.of(
          s,
          0,
          0,
          0,
          this.CMD_WRITE_REG,
          0,
          i[0],
          i[1],
          a[0],
          a[1],
        );
      (await this.sendHidBuffer(n), await this.sleep(20));
    }
    return (
      (this.deviceInfo.eqConfig.qv = e),
      (this.deviceInfo.eqConfig.filter = t),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  async setDacEqAll(e, t, A, i) {
    for (let a = 0; a < this.DAC_EQ_GAIN_ADDR.length; a++) {
      const A = ft(e[a] * this.gainMultiple),
        i = ft(t[a]),
        s = this.DAC_EQ_GAIN_ADDR[a],
        n = Uint8Array.of(
          s,
          0,
          0,
          0,
          this.CMD_WRITE_REG,
          0,
          A[0],
          A[1],
          i[0],
          i[1],
        );
      (await this.sendHidBuffer(n), await this.sleep(20));
    }
    for (let a = 0; a < this.DAC_EQ_QV_ADDR.length; a++) {
      const e = ft(A[a] * this.qMultiple),
        t = ft(
          "P" == i[a]
            ? 0
            : "LS" == i[a]
              ? 1
              : "HS" == i[a]
                ? 2
                : "LP" == i[a]
                  ? 3
                  : 4,
        ),
        s = this.DAC_EQ_QV_ADDR[a],
        n = Uint8Array.of(
          s,
          0,
          0,
          0,
          this.CMD_WRITE_REG,
          0,
          e[0],
          e[1],
          t[0],
          t[1],
        );
      (await this.sendHidBuffer(n), await this.sleep(20));
    }
    return !0;
  }
  async setFlash() {
    const e = Uint8Array.of(0, 0, 0, 0, this.CMD_SAVE_REG, 0, 0, 0, 0, 0);
    return (await this.sendHidBuffer(e), !0);
  }
  async setFilter(e, t, A) {
    const i = ft(A[e] * this.qMultiple),
      a = ft("P" == t ? 0 : "LS" == t ? 1 : "HS" == t ? 2 : "LP" == t ? 3 : 4),
      s = this.DAC_EQ_QV_ADDR[e],
      n = Uint8Array.of(
        s,
        0,
        0,
        0,
        this.CMD_WRITE_REG,
        0,
        i[0],
        i[1],
        a[0],
        a[1],
      );
    return (await this.sendHidBuffer(n), !0);
  }
  async setQv(e, t, A) {
    const i = ft(t * this.qMultiple),
      a = ft(
        "P" == A[e]
          ? 0
          : "LS" == A[e]
            ? 1
            : "HS" == A[e]
              ? 2
              : "LP" == A[e]
                ? 3
                : 4,
      ),
      s = this.DAC_EQ_QV_ADDR[e],
      n = Uint8Array.of(
        s,
        0,
        0,
        0,
        this.CMD_WRITE_REG,
        0,
        i[0],
        i[1],
        a[0],
        a[1],
      );
    return (await this.sendHidBuffer(n), !0);
  }
  async setGain(e, t, A) {
    const i = ft(t * this.gainMultiple),
      a = ft(A[e]),
      s = this.DAC_EQ_GAIN_ADDR[e],
      n = Uint8Array.of(
        s,
        0,
        0,
        0,
        this.CMD_WRITE_REG,
        0,
        i[0],
        i[1],
        a[0],
        a[1],
      );
    return (await this.sendHidBuffer(n), !0);
  }
  async setFreq(e, t, A) {
    const i = ft(A[e] * this.gainMultiple),
      a = ft(t),
      s = this.DAC_EQ_GAIN_ADDR[e],
      n = Uint8Array.of(
        s,
        0,
        0,
        0,
        this.CMD_WRITE_REG,
        0,
        i[0],
        i[1],
        a[0],
        a[1],
      );
    return (await this.sendHidBuffer(n), !0);
  }
  async magnitudeDB(e, t, A, i) {
    const a = new Bs();
    let s = [];
    for (let r = 0; r < 6; r++) {
      const n = a.addBand(t[r], e[r], A[r], i[r]);
      s.push({
        coefficients: n,
        type: i[r],
        frequency: t[r],
        gainDb: e[r],
        qFactor: A[r],
      });
    }
    const n = a.getFrequencyResponseXYValues(s),
      o = [];
    for (let r = 0; r < n.xAxis.length; r++) {
      const e = [
        isNaN(n.xAxis[r]) ? 0 : n.xAxis[r],
        isNaN(n.yAxis[r]) ? 0 : n.yAxis[r],
      ];
      o.push(e);
    }
    return (
      (this.deviceInfo.eqConfig.gain = e),
      (this.deviceInfo.eqConfig.freq = t),
      (this.deviceInfo.eqConfig.qv = A),
      (this.deviceInfo.eqConfig.filter = i),
      (this.deviceInfo.eqConfig.magnitudeDB = o),
      xe().setDeviceInfo(this.deviceInfo),
      !0
    );
  }
  floatToHex8(e, t = !1) {
    if ("number" != typeof e || isNaN(e))
      throw new Error("输入必须是一个有效的数字");
    const A = new ArrayBuffer(8),
      i = new DataView(A);
    i.setFloat64(0, e, t);
    let a = "";
    for (let s = 0; s < 8; s++) {
      a += i.getUint8(s).toString(16).padStart(2, "0");
    }
    return a.toUpperCase();
  }
  hex8ToFloat(e, t = !1) {
    if (!e || "string" != typeof e) throw new Error("输入必须是一个字符串");
    const A = e.replace(/^0x/i, "");
    if (8 !== A.length) throw new Error("输入必须是8位十六进制字符串");
    if (!/^[0-9A-Fa-f]{8}$/.test(A))
      throw new Error("输入必须是有效的十六进制字符串");
    const i = new ArrayBuffer(4),
      a = new DataView(i);
    for (let s = 0; s < 4; s++) {
      const e = parseInt(A.substr(2 * s, 2), 16);
      a.setUint8(s, e);
    }
    return a.getFloat32(0, t);
  }
  async setReset() {
    const e = [0, 0, 0, 0, 0, 0],
      t = [30, 120, 250, 500, 1e3, 2e3],
      A = [0.7, 0.7, 0.7, 0.7, 0.7, 0.7],
      i = ["P", "P", "P", "P", "P", "P"];
    return (
      await this.setDacEqAll(e, t, A, i),
      await this.magnitudeDB(e, t, A, i),
      await this.setDac(0),
      await this.setAdc(3),
      !0
    );
  }
  async factoryDataReset() {
    const e = Uint8Array.of(0, 0, 0, 0, this.CMD_CLEAR_REG, 0, 0, 0, 0, 0);
    return (await this.sendHidBuffer(e), !0);
  }
  async readBuffer() {
    this.device.oninputreport = async (e) => {
      const t = new Uint8Array(e.data.buffer),
        A = t[0];
      if (A == this.DAC && t[4] == this.CMD_READ_REG) {
        const e = pt(t[6], t[7]),
          A = 0 == e ? 50 : 50 - e;
        this.deviceInfo.eqConfig.dac = A;
      } else if (A == this.ADC && t[4] == this.CMD_READ_REG)
        this.deviceInfo.eqConfig.adc = 5 == t[6] ? 0 : 5 - t[6];
      else if (A == this.DAC_STATUS && t[4] == this.CMD_READ_REG)
        this.deviceInfo.eqConfig.dacStatus = 1 == t[6];
      else if (A == this.ADC_STATUS && t[4] == this.CMD_READ_REG)
        this.deviceInfo.eqConfig.adcStatus = 1 == t[6];
      else if (
        (53 != A && 55 != A && 57 != A && 59 != A && 61 != A && 63 != A) ||
        t[4] != this.CMD_READ_REG
      )
        if (
          (54 != A && 56 != A && 58 != A && 60 != A && 62 != A && 64 != A) ||
          t[4] != this.CMD_READ_REG
        )
          if (A == this.VGN_VERSION_REG && t[4] == this.CMD_READ_REG) {
            const e = [t[6], t[7], t[8], t[9]];
            this.deviceInfo.version = String.fromCharCode(...e);
          } else {
            if (
              102 != t[0] ||
              (0 != t[1] && 1 != t[1] && 2 != t[1] && 3 != t[1])
            )
              return !1;
            (await this.sleep(2e3),
              (this.deviceInfo.eqConfig.eqMode = t[0]),
              (this.deviceInfo.eqConfig.gain = []),
              (this.deviceInfo.eqConfig.freq = []),
              (this.deviceInfo.eqConfig.qv = []),
              (this.deviceInfo.eqConfig.filter = []),
              await this.getDacGain(),
              await this.getDacQz(),
              await this.magnitudeDB(
                this.deviceInfo.eqConfig.gain,
                this.deviceInfo.eqConfig.freq,
                this.deviceInfo.eqConfig.qv,
                this.deviceInfo.eqConfig.filter,
              ));
          }
        else {
          const e = pt(t[6], t[7]) / this.qMultiple,
            A = pt(t[8], t[9]),
            i =
              0 == A
                ? "P"
                : 1 == A
                  ? "LS"
                  : 2 == A
                    ? "HS"
                    : 3 == A
                      ? "LP"
                      : "HP";
          (this.deviceInfo.eqConfig.qv.push(e),
            this.deviceInfo.eqConfig.filter.push(i));
        }
      else {
        const e = pt(t[6], t[7]) / this.gainMultiple,
          A = pt(t[8], t[9]);
        (this.deviceInfo.eqConfig.gain.push(e),
          this.deviceInfo.eqConfig.freq.push(A));
      }
      xe().setDeviceInfo(this.deviceInfo);
    };
  }
  async sleep(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async sendHidBuffer(e) {
    this.device.opened || (await this.device.open());
    try {
      await this.device.sendReport(this.reportId, e);
    } catch (t) {
      return (console.error("Failed to write report:", t), new Uint8Array(11));
    }
  }
  async findDevice(e, t, A) {
    const i = (await navigator.hid.getDevices()).filter(
      (A) => A.vendorId === e && A.productId === t,
    );
    if (0 == i.length) return !1;
    for (let a of i)
      for (let e of a.collections)
        e.usagePage == A.usagePage &&
          e.usage == A.usage &&
          (a.opened || (await a.open()), (this.device = a));
    return !0;
  }
  async setUpgradeMode() {
    this.reportId = 84;
    const e = Uint8Array.of(49, 50, 51, 52, 53, 54, 55, 56, 0);
    return (await this.sendHidBuffer(e), !0);
  }
  async validateBin(e) {
    if (!e) throw new Error("固件文件不能为空");
    return ((this.upgradeData = e), !0);
  }
  async firmwareUpdate() {
    ((xe().upgrade.updateStatus = 1),
      await this.setUpgradeMode(),
      await this.sleep(2e3));
    const e = new Ls();
    return (
      e.setData(this.upgradeData),
      e.setPara({ chipNum: "KT0231H", baud: 115200 }),
      e.setCallbacks({
        onLog: (e) => console.log("[升级日志]", e),
        onProgress: (e, t) => (xe().upgrade.updateProgress = (e / t) * 100),
        onSuccess: () => (xe().upgrade.updateStatus = 2),
        onError: (e) => (xe().upgrade.updateStatus = 0),
      }),
      await e.startBoot(),
      !0
    );
  }
}