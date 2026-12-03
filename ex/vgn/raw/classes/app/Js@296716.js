class Js {
  static instance;
  hidService;
  eventHandlers = new Map();
  configs;
  usage;
  uagePage;
  devices = [];
  id = "";
  globalCommandQueue = {};
  globalCommandQueueMultiple = {};
  constructor({ configs: e, usage: t, usagePage: r }) {
    ((this.configs = e),
      (this.usage = Array.isArray(t) ? t : [t]),
      (this.uagePage = Array.isArray(r) ? r : [r]),
      (this.hidService = mt$1.getInstance({
        configs: e,
        usage: t,
        usagePage: r,
      })),
      this.setupEventListeners(),
      Rt$1.bindToDeviceBase(this),
      Rt$1.startMonitoring());
  }
  static getInstance(e) {
    return (this.instance || (this.instance = new Js(e)), this.instance);
  }
  setupEventListeners() {
    (this.hidService.on("deviceStatus", (e) => {
      this.emit("deviceStatus", e);
    }),
      this.hidService.on(
        "deviceInfo",
        ({ status: e, device: t, deviceList: r }) => {
          this.emit("deviceInfo", {
            status: e,
            device: t
              ? {
                  data: t,
                  id: t.id,
                  usage: this.usage[0],
                  usagePage: t.collections?.[0]?.usagePage || -1,
                  vendorId: t.vendorId ?? -1,
                  productId: t.productId ?? -1,
                  productName: t.productName ?? "",
                }
              : null,
            deviceList: r,
          });
        },
      ),
      this.hidService.on("inputReport", ({ data: e }) => {
        const t = new Uint8Array(e.buffer),
          r = t[2].toString(),
          n = ((e, t) => {
            const r = Xs[e];
            if (r) return Zs[r](t.slice(4));
          })(r, t);
        this.emit(r, n);
      }),
      this.hidService.on("error", (e) => {
        this.emit("error", e);
      }));
  }
  on(e, t) {
    if ("function" != typeof t) throw new Error("Handler must be a function");
    const r = Object.entries(Xs).find(([, t]) => t === e)?.[0],
      n = r || e,
      s = this.eventHandlers.get(n) || [];
    (s.push(t), this.eventHandlers.set(n, s));
  }
  emit(e, t) {
    (this.eventHandlers.get(e) || []).forEach((e) => e(t));
  }
  off(e, t) {
    const r = Object.entries(Xs).find(([, t]) => t === e)?.[0],
      n = r || e;
    if (this.eventHandlers.has(n))
      if (t) {
        const e = this.eventHandlers.get(n),
          r = e.indexOf(t);
        (-1 !== r && e.splice(r, 1),
          0 === e.length && this.eventHandlers.delete(n));
      } else this.eventHandlers.delete(n);
  }
  async getDevices() {
    return ((this.devices = await this.hidService.devices()), this.devices);
  }
  async getHidDevices() {
    return this.hidService.getDevices();
  }
  async requestDevice() {
    return this.hidService.requestDevice();
  }
  async init(e) {
    return ((this.id = e), this.hidService.initAndConnectDevice(e));
  }
  async reconnection(e, t, r) {
    (await this.hidService.reconnection(e, t, r),
      (this.commandQueueWrapper.isFlushing = false),
      (this.commandQueueWrapperMultiple.isFlushing = false));
  }
  async sendData(e, t) {
    return new Promise((r, n) => {
      this.commandQueueWrapper.isFlushing ||
      this.commandQueueWrapperMultiple.isFlushing
        ? this.commandQueueWrapper.commandQueue.push({
            res: r,
            rej: n,
            args: e,
            timeout: t,
            sendTime: Date.now(),
          })
        : (this.commandQueueWrapper.commandQueue.push({
            res: r,
            rej: n,
            args: e,
            timeout: t,
            sendTime: Date.now(),
          }),
          this.flushQueue());
    });
  }
  get commandQueueWrapper() {
    return (
      this.globalCommandQueue[this.id] ||
        (this.globalCommandQueue[this.id] = {
          isFlushing: false,
          commandQueue: [],
        }),
      this.globalCommandQueue[this.id]
    );
  }
  async flushQueue() {
    if (true !== this.commandQueueWrapper.isFlushing) {
      this.commandQueueWrapper.isFlushing = true;
      try {
        for (
          ;
          0 !== this.commandQueueWrapper.commandQueue.length &&
          !0 === this.commandQueueWrapper.isFlushing;
        ) {
          const {
            res: e,
            rej: t,
            args: r,
            timeout: n,
            sendTime: s,
          } = this.commandQueueWrapper.commandQueue[0];
          try {
            if ("function" == typeof r) (await r(), e());
            else {
              const t = await this.hidService.sendReportAndWaitResponse(
                r,
                n,
                s,
              );
              e(
                65456 === this.hidService.deviceUsagePage
                  ? new Uint8Array(t.buffer)
                  : new Uint8Array(t.buffer).slice(4),
              );
            }
            this.commandQueueWrapper.commandQueue.shift();
          } catch (e) {
            if ("Read timeout" === e.message) {
              (this.commandQueueWrapper.commandQueue.shift(), t(e));
              continue;
            }
            throw e;
          }
        }
      } finally {
        ((this.commandQueueWrapper.isFlushing = false),
          0 === this.commandQueueWrapperMultiple.commandQueue.length ||
            this.commandQueueWrapperMultiple.isFlushing ||
            this.flushQueueMultiple());
      }
    }
  }
  async sendDataAndWaitMultiple(e, t, r) {
    return new Promise((n, s) => {
      this.commandQueueWrapperMultiple.isFlushing ||
      this.commandQueueWrapper.isFlushing
        ? this.commandQueueWrapperMultiple.commandQueue.push({
            res: n,
            rej: s,
            args: e,
            timeout: r,
            expectedResponses: t,
            sendTime: Date.now(),
          })
        : (this.commandQueueWrapperMultiple.commandQueue.push({
            res: n,
            rej: s,
            args: e,
            timeout: r,
            expectedResponses: t,
            sendTime: Date.now(),
          }),
          this.flushQueueMultiple());
    });
  }
  async flushQueueMultiple() {
    if (true !== this.commandQueueWrapperMultiple.isFlushing) {
      this.commandQueueWrapperMultiple.isFlushing = true;
      try {
        for (
          ;
          0 !== this.commandQueueWrapperMultiple.commandQueue.length &&
          !0 === this.commandQueueWrapperMultiple.isFlushing;
        ) {
          const {
            res: e,
            rej: t,
            args: r,
            timeout: n,
            expectedResponses: s,
            sendTime: i,
          } = this.commandQueueWrapperMultiple.commandQueue[0];
          try {
            if ("function" == typeof r) (await r(), e());
            else {
              e(
                await this.hidService.sendReportAndWaitMultipleResponses(
                  r,
                  s,
                  n,
                  i,
                ),
              );
            }
            this.commandQueueWrapperMultiple.commandQueue.shift();
          } catch (e) {
            if ("Read timeout" === e.message) {
              (this.commandQueueWrapperMultiple.commandQueue.shift(), t(e));
              continue;
            }
            throw e;
          }
        }
      } finally {
        ((this.commandQueueWrapperMultiple.isFlushing = false),
          0 === this.commandQueueWrapper.commandQueue.length ||
            this.commandQueueWrapper.isFlushing ||
            this.flushQueue());
      }
    }
  }
  get commandQueueWrapperMultiple() {
    return (
      this.globalCommandQueueMultiple[this.id] ||
        (this.globalCommandQueueMultiple[this.id] = {
          isFlushing: false,
          commandQueue: [],
        }),
      this.globalCommandQueueMultiple[this.id]
    );
  }
  destroy() {
    Rt$1.stopMonitoring();
  }
}