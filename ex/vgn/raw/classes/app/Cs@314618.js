class Cs extends Ds {
  device;
  MAX_RETRIES = 3;
  responseQueue = [];
  waitingResolvers = [];
  static Events = { INPUT_REPORT: "inputReport", ERROR: "error" };
  constructor(e) {
    (super(),
      (this.device = e),
      (this.responseQueue = []),
      (this.waitingResolvers = []),
      this.device.addEventListener("inputreport", this.handleInputReport));
  }
  reset() {
    for (this.responseQueue = []; this.waitingResolvers.length > 0;) {
      const e = this.waitingResolvers.shift();
      e && e(null);
    }
    this.device &&
      (this.device.removeEventListener("inputreport", this.handleInputReport),
      this.device.addEventListener("inputreport", this.handleInputReport));
  }
  handleInputReport = (e) => {
    const t = e;
    (this.publish(Cs.Events.INPUT_REPORT, {
      data: t.data,
      reportId: t.reportId,
      time: Date.now(),
    }),
      this.waitingResolvers.length > 0
        ? this.waitingResolvers.shift()(t.data)
        : this.responseQueue.push({ data: t.data, time: Date.now() }));
  };
  async sendReport(e) {
    return this.device.sendReport(0, e);
  }
  async sendData(e) {
    Array.isArray(e)
      ? await Promise.all(e.map((e) => this.sendReport(e)))
      : await this.sendReport(e);
  }
  waitForResponse(e, t) {
    return new Promise((r) => {
      (this.loadedResponseQueue(t),
        this.responseQueue.length > 0
          ? r(this.responseQueue.shift().data)
          : (this.waitingResolvers.push(r),
            setTimeout(() => {
              const e = this.waitingResolvers.indexOf(r);
              -1 !== e &&
                (this.waitingResolvers.splice(e, 1),
                console.log("waitForResponse-timeout"),
                r(null));
            }, e)));
    });
  }
  loadedResponseQueue(e) {
    let t = this.responseQueue.length;
    for (; t && (t--, this.responseQueue[0].time < e);)
      this.responseQueue.shift();
  }
  async waitForResponses(e, t = 1, r = 1e3) {
    const i = Date.now(),
      n = [],
      o = Array(t)
        .fill(0)
        .map(async () => {
          const t = Math.max(0, r - (Date.now() - i));
          return await this.waitForResponse(t, e);
        }),
      s = await Promise.allSettled(o);
    return (
      n.push(
        ...s.map((e) => (e.status, "fulfilled" === e.status ? e.value : null)),
      ),
      n.filter((e) => null !== e)
    );
  }
  async tryOnce(e, t, r, i) {
    if (Array.isArray(e)) {
      const t = [],
        n = Date.now(),
        o = await Promise.all(
          e.map(async (e) => {
            ((this.responseQueue = []), await this.sendReport(e));
            const t = Date.now() - n,
              o = Math.max(0, i - t),
              s = await this.waitForResponses(r, 1, o);
            return (s.length, s.length > 0 ? s[0] : null);
          }),
        );
      return (
        t.push(...o.filter((e) => null !== e)),
        Date.now() - n > i && (t.length, e.length),
        t
      );
    }
    return (await this.sendData(e), await this.waitForResponses(r, t, i));
  }
  async attemptSend(e, t, r, i, n = 0) {
    try {
      const o = await this.tryOnce(e, t, i, r);
      return 0 === o.length && n < this.MAX_RETRIES - 1
        ? await this.attemptSend(e, t, r, i, n + 1)
        : (o.length, o);
    } catch (o) {
      if (n === this.MAX_RETRIES - 1)
        throw new Error(
          `发送/接收数据失败，已重试 ${this.MAX_RETRIES} 次: ${o.message}`,
        );
      return await this.attemptSend(e, t, r, i, n + 1);
    }
  }
  async sendAndWait(e, t = {}) {
    ((this.responseQueue = []), (this.waitingResolvers = []));
    const { expectedResponses: r = 1, timeout: i = 1e3, sendTime: n } = t,
      o = await this.attemptSend(e, r, i, n);
    return 1 === r ? o[0] || null : o;
  }
}