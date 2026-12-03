class As {
  static listeners = new Map();
  static shouldMonitor = false;
  static hasMonitored = false;
  static isUpgrading = false;
  static isUpgradingFail = false;
  static isUpgradingAfterBoot = false;
  static usage = [];
  static uagePage = [];
  static reconnection = null;
  static deviceBase = null;
  static get id() {
    return this.deviceBase?.id ?? "";
  }
  static device = null;
  static onConnect = async ({ device: e }) => {
    const t = e.collections.find(
      (e) => e.usage === this.usage[0] && this.uagePage.includes(e.usagePage),
    );
    let r = false;
    (t &&
      ((this.device = e),
      console.log(" this.isUpgrading", this.isUpgrading),
      (r = await this.reconnection(this.device, this.id, this.isUpgrading))),
      this.shouldMonitor && !this.isUpgrading
        ? t
          ? this.notifyListeners("connect", {
              device: e,
              type: "connect",
              reconnect: r,
            })
          : this.notifyListeners("connect", { device: e, type: "connect" })
        : t
          ? (this.notifyListeners("connect", {
              device: e,
              type: "isUpgrading_connect",
              reconnect: r,
              updateFail: this.isUpgradingAfterBoot,
            }),
            (this.isUpgradingAfterBoot = false))
          : this.notifyListeners("connect", { device: e, type: "connect" }));
  };
  static onDisconnect = ({ device: e }) => {
    const t = e.collections.find(
      (e) => e.usage === this.usage[0] && this.uagePage.includes(e.usagePage),
    );
    this.shouldMonitor && !this.isUpgrading
      ? this.notifyListeners("disconnect", { device: e, type: "disconnect" })
      : t
        ? this.notifyListeners("disconnect", {
            device: e,
            type: "isUpgrading_disconnect",
            updateFail: this.isUpgradingAfterBoot,
          })
        : this.notifyListeners("disconnect", { device: e, type: "disconnect" });
  };
  static startMonitoring() {
    ((this.shouldMonitor = true),
      !this.hasMonitored &&
        navigator.hid &&
        (navigator.hid.addEventListener("connect", this.onConnect),
        navigator.hid.addEventListener("disconnect", this.onDisconnect),
        (this.hasMonitored = true)));
  }
  static stopMonitoring() {
    this.shouldMonitor = false;
  }
  static setUpgrading(e) {
    this.isUpgrading = e;
  }
  static setUpgradingFail(e) {
    this.isUpgradingFail = e;
  }
  static setUpgradingAfterBoot(e) {
    this.isUpgradingAfterBoot = e;
  }
  static reset() {
    ((this.shouldMonitor = false),
      (this.hasMonitored = false),
      (this.isUpgrading = false),
      this.listeners.clear());
  }
  static subscribe(e, t) {
    (this.listeners.has(e) || this.listeners.set(e, []),
      this.listeners.get(e).push(t));
  }
  static unsubscribe(e, t) {
    if (!this.listeners.has(e)) return;
    const r = this.listeners.get(e),
      i = r.indexOf(t);
    -1 !== i && r.splice(i, 1);
  }
  static notifyListeners(e, t) {
    this.listeners.has(e) && this.listeners.get(e).forEach((e) => e(t));
  }
  static bindToDeviceBase(e) {
    ((this.usage = e.usage),
      (this.uagePage = e.uagePage),
      (this.reconnection = e.reconnection.bind(e)),
      (this.deviceBase = e),
      this.subscribe("connect", (t) => {
        e.emit("usbChange", t);
      }),
      this.subscribe("disconnect", (t) => {
        e.emit("usbChange", t);
      }));
  }
}