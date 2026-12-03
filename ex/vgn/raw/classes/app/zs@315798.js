class zs {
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
  lamp = "SingleLighting";
  constructor({ configs: e, usage: t, usagePage: r }) {
    ((this.configs = e),
      (this.usage = Array.isArray(t) ? t : [t]),
      (this.uagePage = Array.isArray(r) ? r : [r]),
      (this.hidService = xs.getInstance({
        configs: e,
        usage: t,
        usagePage: r,
      })),
      this.setupEventListeners(),
      As.bindToDeviceBase(this),
      As.startMonitoring());
  }
  static getInstance(e) {
    return (this.instance || (this.instance = new zs(e)), this.instance);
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
          [r, i] = t;
        if (2 === r && 10 === i) {
          const [, , , e] = t;
          this.lamp = 1 === e ? "DoubleLighting" : "SingleLighting";
        }
        const n = this.getSdkEventKey(t),
          [o, s] = ((e, t, r = "SingleLighting") => {
            let i = Hs[e];
            if (!i)
              for (const [t, r] of Object.entries(Hs))
                if (t.includes("*")) {
                  const n = t.replace(/\*/g, "\\d+");
                  if (new RegExp(`^${n}$`).test(e)) {
                    i = r;
                    break;
                  }
                } else if (
                  t.startsWith("^") &&
                  t.endsWith("$") &&
                  new RegExp(t).test(e)
                ) {
                  i = r;
                  break;
                }
            const n = Ws[i];
            if (n) return [i, n(t, r)];
            return [null, new Error("eventName error")];
          })(n, t, this.lamp),
          a = Object.entries(Hs).find(([, e]) => e === o)?.[0];
        a && this.emit(a, s);
      }),
      this.hidService.on("error", (e) => {
        this.emit("error", e);
      }));
  }
  getSdkEventKey(e) {
    const t = e[0].toString();
    let r = 3;
    if ("5" === t) r = 4;
    else if ("6" === t) {
      return `${e.slice(0, 2).join("-")}-${e[4]}`;
    }
    return e.slice(0, r).join("-");
  }
  on(e, t) {
    if ("function" != typeof t) throw new Error("Handler must be a function");
    const r = Object.entries(Hs).find(([, t]) => t === e)?.[0],
      i = r || e,
      n = this.eventHandlers.get(i) || [];
    (n.push(t), this.eventHandlers.set(i, n));
  }
  emit(e, t) {
    (this.eventHandlers.get(e) || []).forEach((e) => e(t));
  }
  off(e, t) {
    const r = Object.entries(Hs).find(([, t]) => t === e)?.[0],
      i = r || e;
    if (this.eventHandlers.has(i))
      if (t) {
        const e = this.eventHandlers.get(i),
          r = e.indexOf(t);
        (-1 !== r && e.splice(r, 1),
          0 === e.length && this.eventHandlers.delete(i));
      } else this.eventHandlers.delete(i);
  }
  async getDevices(e) {
    return ((this.devices = await this.hidService.devices(e)), this.devices);
  }
  async init(e) {
    return (
      (this.id = e),
      (this.commandQueueWrapper.isFlushing = false),
      (this.commandQueueWrapper.commandQueue = []),
      (this.commandQueueWrapperMultiple.isFlushing = false),
      (this.commandQueueWrapperMultiple.commandQueue = []),
      this.hidService.initAndConnectDevice(e)
    );
  }
  async closeDevice() {
    return this.hidService.closeDevice();
  }
  async reconnection(e, t, r) {
    const i = await this.hidService.reconnection(e, t, r);
    return (
      (this.commandQueueWrapper.isFlushing = false),
      (this.commandQueueWrapper.commandQueue = []),
      (this.commandQueueWrapperMultiple.isFlushing = false),
      (this.commandQueueWrapperMultiple.commandQueue = []),
      i
    );
  }
  async sendData(e, t) {
    return new Promise((r, i) => {
      this.commandQueueWrapper.isFlushing ||
      this.commandQueueWrapperMultiple.isFlushing
        ? this.commandQueueWrapper.commandQueue.push({
            res: r,
            rej: i,
            args: e,
            timeout: t,
            sendTime: Date.now(),
          })
        : (this.commandQueueWrapper.commandQueue.push({
            res: r,
            rej: i,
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
            timeout: i,
            sendTime: n,
          } = this.commandQueueWrapper.commandQueue[0];
          try {
            if ("function" == typeof r) (await r(), e());
            else {
              const o = await this.hidService.sendReportAndWaitResponse(
                r,
                n,
                i,
              );
              if (null === o) t("timeout");
              else {
                e(
                  65456 === this.hidService.deviceUsagePage ||
                    65408 === this.hidService.deviceUsagePage
                    ? new Uint8Array(o.buffer)
                    : new Uint8Array(o.buffer).slice(4),
                );
              }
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
    return new Promise((i, n) => {
      this.commandQueueWrapperMultiple.isFlushing ||
      this.commandQueueWrapper.isFlushing
        ? this.commandQueueWrapperMultiple.commandQueue.push({
            res: i,
            rej: n,
            args: e,
            timeout: r,
            expectedResponses: t,
            sendTime: Date.now(),
          })
        : (this.commandQueueWrapperMultiple.commandQueue.push({
            res: i,
            rej: n,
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
            timeout: i,
            expectedResponses: n,
            sendTime: o,
          } = this.commandQueueWrapperMultiple.commandQueue[0];
          try {
            if ("function" == typeof r) (await r(), e());
            else {
              e(
                await this.hidService.sendReportAndWaitMultipleResponses(
                  r,
                  n,
                  i,
                  o,
                ),
              );
            }
            this.commandQueueWrapperMultiple.commandQueue.shift();
          } catch (e) {
            if (
              (console.log("catch---eeeee", e), "Read timeout" === e.message)
            ) {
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
    As.stopMonitoring();
  }
  async sendProtocol(e, t = (e) => e, r = 1e3) {
    const i = e();
    return t(await this.sendData(i, r));
  }
  async sendDataNoResponse(e) {
    await this.hidService.sendDataNoResponse(e);
  }
}