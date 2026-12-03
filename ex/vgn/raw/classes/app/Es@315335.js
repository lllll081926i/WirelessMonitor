class Es {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getHapticParams() {
    return this.deviceBase.sendProtocol(
      () => Ks.getHapticParams(),
      (e) => Ks.getHapticParamsData(e),
    );
  }
  async getHapticListAndPosition() {
    return this.deviceBase.sendProtocol(
      () => Ks.getHapticListAndPosition(),
      (e) => Ks.getHapticListAndPositionData(e),
    );
  }
  async startHapticUpdate(e) {
    return this.deviceBase.sendProtocol(
      () => Ks.startHapticUpdate(e),
      (e) => Ks.getStartHapticUpdateData(e),
    );
  }
  async sendHapticData(e) {
    return this.deviceBase.sendProtocol(
      () => Ks.sendHapticData(e),
      (e) => Ks.getSendHapticDataData(e),
    );
  }
  async stopHapticUpdate(e) {
    return this.deviceBase.sendProtocol(
      () => Ks.stopHapticUpdate(e),
      (e) => Ks.getStopHapticUpdateData(e),
    );
  }
  async hapticRealTime(e) {
    return this.deviceBase.sendProtocol(
      () => Ks.hapticRealTime(e),
      (e) => Ks.getHapticRealTimeData(e),
    );
  }
  async hapticFunction(e) {
    return this.deviceBase.sendProtocol(
      () => Ks.hapticFunction(e),
      (e) => Ks.getHapticFunctionData(e),
    );
  }
  async getHapticRuntimeStatus() {
    return this.deviceBase.sendProtocol(
      () => Ks.getHapticRuntimeStatus(),
      (e) => Ks.getHapticRuntimeStatusData(e),
    );
  }
  async setLocalHapticSwitch() {
    return this.deviceBase.sendProtocol(
      () => Ks.setLocalHapticSwitch(),
      (e) => Ks.getLocalHapticSwitchData(e),
    );
  }
  async updateHapticFile(e, t) {
    const { data: r } = e,
      i = r.byteLength;
    t?.({ current: 0, total: i, percentage: 0, updateStatus: "start" });
    const n = await this.startHapticUpdate({ size: i });
    if (0 !== n?.status && 1 !== n?.status)
      return (
        t?.({
          current: 0,
          total: i,
          percentage: 0,
          updateStatus: "error:start",
        }),
        n
      );
    if (1 === n?.status) {
      const r = await this.stopHapticUpdate({ size: i });
      return 0 === r?.status ? this.updateHapticFile(e, t) : r;
    }
    let o = 0;
    for (let e = 0; e < r.byteLength; e += 56) {
      const n = Math.min(e + 56, r.byteLength),
        s = r.slice(e, n),
        a = await this.sendHapticData({ offset: e, data: s });
      if (a?.error)
        return (
          t?.({
            current: o,
            total: i,
            percentage: Math.floor((o / i) * 100),
            updateStatus: "error:send",
          }),
          a
        );
      ((o = n),
        t?.({
          current: o,
          total: i,
          percentage: Math.floor((o / i) * 100),
          updateStatus: "sending",
        }));
    }
    const s = await this.stopHapticUpdate({ size: i });
    return s?.error || 0 !== s?.status
      ? (t?.({
          current: i,
          total: i,
          percentage: 100,
          updateStatus: "error:stop",
        }),
        s)
      : (t?.({ current: i, total: i, percentage: 100, updateStatus: "done" }),
        s);
  }
  async hapticRealTimeFlow(e, t) {
    const { index: r, data: i } = e,
      n = e.chunkSize ?? 60,
      o = i.byteLength;
    t?.({ current: 0, total: o, percentage: 0, rtStatus: "rtStart" });
    const s = await this.hapticRealTime({ ctl: 1, index: r });
    if (s?.error || 0 !== s?.status)
      return (
        t?.({ current: 0, total: o, percentage: 0, rtStatus: "error:rtStart" }),
        s
      );
    let a = 0;
    for (let e = 0; e < i.byteLength; e += n) {
      const s = Math.min(e + n, i.byteLength),
        c = i.slice(e, s),
        l = await this.hapticRealTime({ ctl: 2, index: r, data: c });
      if (l?.error || l?.status > 5)
        return (
          t?.({
            current: a,
            total: o,
            percentage: Math.floor((a / o) * 100),
            rtStatus: "error:rtSend",
          }),
          await this.hapticRealTime({ ctl: 0, index: r }),
          l
        );
      ((a = s),
        t?.({
          current: a,
          total: o,
          percentage: Math.floor((a / o) * 100),
          rtStatus: "rtSending",
        }));
    }
    const c = await this.hapticRealTime({ ctl: 0, index: r });
    return c?.error || 0 !== c?.status
      ? (t?.({
          current: o,
          total: o,
          percentage: 100,
          rtStatus: "error:rtStop",
        }),
        c)
      : (t?.({ current: o, total: o, percentage: 100, rtStatus: "rtDone" }), c);
  }
}