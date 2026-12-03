class xs extends Ds {
  static instance;
  static Events = {
    DEVICE_STATUS: "deviceStatus",
    DEVICE_INFO: "deviceInfo",
    INPUT_REPORT: "inputReport",
    ERROR: "error",
  };
  requestDeviceStatus = bs;
  hidDevices = {};
  device = null;
  id = "";
  usage;
  usagePage;
  configs;
  inputReportManager = null;
  isReconnecting = false;
  isInputReportListenerSetup = false;
  get deviceUsagePage() {
    return this.device.collections?.[0]?.usagePage || -1;
  }
  constructor({ configs: e, usage: t, usagePage: r }) {
    (super(),
      (this.usage = Array.isArray(t) ? t : [t]),
      (this.usagePage = Array.isArray(r) ? r : [r]),
      (this.configs = e));
  }
  static getInstance({ configs: e, usage: t, usagePage: r }) {
    return (
      this.instance ||
        (this.instance = new xs({ configs: e, usage: t, usagePage: r })),
      this.instance
    );
  }
  async devices(e) {
    let t = await this.getDevices();
    if (0 === t.length) {
      try {
        await this.requestDevice();
      } catch (e) {
        return (console.log("e: ", e), []);
      }
      t = await this.getDevices();
    }
    return t.map((t) => this.tagDevice(t, e?.isUpgrading));
  }
  async requestDevice() {
    if (!Ps) return new Error("WebHID is not supported in this browser.");
    this.updateDeviceStatus(Bs);
    try {
      const e = await navigator.hid.requestDevice({ filters: this.configs });
      if (0 === e.length) return (this.updateDeviceStatus(bs), null);
      e.forEach((e) => this.tagDevice(e, !1));
      const [t] = e;
      return ((this.device = t), this.updateDeviceStatus(Rs), t);
    } catch (e) {
      return (this.updateDeviceStatus(bs), e);
    }
  }
  async getDevices() {
    try {
      return this.filterHIDDevices(await navigator.hid.getDevices());
    } catch (e) {
      return e;
    }
  }
  async initAndConnectDevice(e) {
    if (!e) return null;
    this.id = e;
    const t = this.hidDevices[e];
    return t?.data
      ? ((this.device = t.data), (await this.open()) ? t : null)
      : null;
  }
  async open() {
    if (!this.device) return new Error("当前没有设备");
    try {
      return (
        this.device.opened || (await this.device.open()),
        (this.inputReportManager = new Cs(this.device)),
        this.setupInputReportListener(),
        !0
      );
    } catch (e) {
      return (console.log("e: ", e), false);
    }
  }
  async sendData(e, t = {}) {
    if (!this.inputReportManager) throw new Error("InputReportManager未初始化");
    return this.inputReportManager.sendAndWait(e, t);
  }
  async sendReportAndWaitResponse(e, t, r = 1e3) {
    return this.sendData(e, { timeout: r, sendTime: t });
  }
  async sendMultipleReportsAndWaitResponse(e, t, r = 1e3) {
    return this.sendData(e, { timeout: r, sendTime: t });
  }
  async sendReportAndWaitMultipleResponses(e, t, r, i = 1e3) {
    return this.sendData(e, { expectedResponses: t, timeout: i, sendTime: r });
  }
  async sendDataNoResponse(e) {
    if (!this.inputReportManager) throw new Error("InputReportManager未初始化");
    return this.inputReportManager.sendReport(e);
  }
  reconnection = async (e, t, r) => {
    if (this.isReconnecting) console.warn("Reconnection already in progress");
    else
      try {
        ((this.isReconnecting = !0),
          await this.closeDevice(),
          await new Promise((e) => {
            setTimeout(e, 100);
          }),
          this.device.id === t || e.id || r || ((t = ws()), (e.id = t)),
          r && (this.device = e));
        const i = {
          data: this.device,
          id: t,
          usage: this.usage[0],
          usagePage: this.device.collections?.[0]?.usagePage || -1,
          vendorId: this.device.vendorId ?? -1,
          productId: this.device.productId ?? -1,
          productName: this.device.productName ?? "",
          collections: this.device.collections,
        };
        return (
          (this.hidDevices[t] = i),
          this.device.opened
            ? void console.warn("Device already opened, skipping open")
            : (await this.device.open(),
              (this.inputReportManager = new Cs(this.device)),
              (this.isInputReportListenerSetup = !1),
              this.setupInputReportListener(),
              console.log("Reconnection successful"),
              !0)
        );
      } catch (e) {
        console.error("Reconnection failed:", e);
      } finally {
        this.isReconnecting = false;
      }
  };
  async closeDevice() {
    if (this.device)
      try {
        (this.inputReportManager &&
          (this.inputReportManager.clear(), (this.inputReportManager = null)),
          (this.isInputReportListenerSetup = !1),
          await this.device.close());
      } catch (e) {
        console.error("Failed to close device:", e);
      }
  }
  on(e, t) {
    this.subscribe(e, t);
  }
  off(e, t) {
    this.unsubscribe(e, t);
  }
  tagDevice = (e, t) => {
    const r = e?.id || (t ? this.id : ws());
    e.id = r;
    const { vendorId: i, productId: n, productName: o } = e,
      s = {
        data: e,
        id: r,
        usage: this.usage[0],
        usagePage: e.collections?.[0]?.usagePage || -1,
        vendorId: i ?? -1,
        productId: n ?? -1,
        productName: o ?? "",
        collections: e.collections,
      };
    return ((this.hidDevices[r] = s), s);
  };
  filterHIDDevices = (e) =>
    e.filter((e) =>
      e.collections?.some((e) => {
        for (let t = 0; t < this.usage.length; t++)
          for (let r = 0; r < this.usagePage.length; r++)
            if (e.usage === this.usage[t] && e.usagePage === this.usagePage[r])
              return true;
        return false;
      }),
    );
  updateDeviceStatus(e = this.requestDeviceStatus) {
    ((this.requestDeviceStatus = e),
      this.publish(xs.Events.DEVICE_STATUS, { status: e }),
      this.publish(xs.Events.DEVICE_INFO, {
        status: e,
        device: this.device,
        deviceList: Object.values(this.hidDevices),
      }));
  }
  setupInputReportListener() {
    this.inputReportManager &&
      (this.isInputReportListenerSetup
        ? console.log("Input report listener already setup")
        : (this.inputReportManager.subscribe(Cs.Events.INPUT_REPORT, (e) => {
            this.publish(xs.Events.INPUT_REPORT, e);
          }),
          this.inputReportManager.subscribe(Cs.Events.ERROR, (e) => {
            this.publish(xs.Events.ERROR, e);
          }),
          (this.isInputReportListenerSetup = true)));
  }
}