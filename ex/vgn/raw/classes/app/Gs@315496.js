class Gs {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getVoiceParams() {
    return this.deviceBase.sendProtocol(
      () => Ns.getVoiceParams(),
      (e) => Ns.getVoiceParamsData(e),
    );
  }
  async getTrumpetListAndPosition() {
    return this.deviceBase.sendProtocol(
      () => Ns.getTrumpetListAndPosition(),
      (e) => Ns.getTrumpetListAndPositionData(e),
    );
  }
  async startVoiceUpdate(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.startVoiceUpdate(e),
      (e) => Ns.getStartVoiceUpdateData(e),
    );
  }
  async sendVoiceFile(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.sendVoiceFile(e),
      (e) => Ns.getSendVoiceFileData(e),
    );
  }
  async stopVoiceUpdate(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.stopVoiceUpdate(e),
      (e) => Ns.getStopVoiceUpdateData(e),
    );
  }
  async readVoiceInfo(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.readVoiceInfo(e),
      (e) => Ns.getReadVoiceInfoData(e),
    );
  }
  async startReadVoiceFile(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.startReadVoiceFile(e),
      (e) => Ns.getStartReadVoiceFileData(e),
    );
  }
  async readVoiceFile(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.readVoiceFile(e),
      (e) => Ns.getReadVoiceFileData(e),
    );
  }
  async stopReadVoiceFile() {
    return this.deviceBase.sendProtocol(
      () => Ns.stopReadVoiceFile(),
      (e) => Ns.getStopReadVoiceFileData(e),
    );
  }
  async playVoiceRealTime(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.playVoiceRealTime(e),
      (e) => Ns.getPlayVoiceRealTimeData(e),
    );
  }
  async playVoice(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.playVoice(e),
      (e) => Ns.getPlayVoiceData(e),
    );
  }
  async voiceSpaceManagement(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.voiceSpaceManagement(e),
      (e) => Ns.getVoiceSpaceManagementData(e),
    );
  }
  async writeKeyVoice(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.writeKeyVoice(e),
      (e) => Ns.getWriteKeyVoiceData(e),
    );
  }
  async readKeyVoice(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.readKeyVoice(e),
      (e) => Ns.getKeyVoiceData(e),
    );
  }
  async readKeyVoiceByPosition(e) {
    return this.deviceBase.sendProtocol(
      () => Ns.readKeyVoiceByPosition(e),
      (e) => Ns.getKeyVoiceByPositionData(e),
    );
  }
  async updateVoiceFile(e, t) {
    const { number: r, fileName: i, wav: n } = e,
      o = e.chunkSize ?? 58,
      s = n.byteLength,
      a = n.slice(0, 44),
      c = n;
    t?.({ current: 0, total: s, percentage: 0, updateStatus: "start" });
    const l = await this.startVoiceUpdate({ number: r, size: s, wavHead: a });
    if (0 !== l?.status && 1 !== l?.status)
      return (
        t?.({
          current: 0,
          total: s,
          percentage: 0,
          updateStatus: "error:start",
        }),
        l
      );
    if (1 === l?.status) {
      const n = await this.stopVoiceUpdate({ number: r, size: s, fileName: i });
      return 0 === n?.status ? this.updateVoiceFile(e, t) : n;
    }
    let u = 0;
    for (let e = 44; e < c.byteLength; e += o) {
      const r = Math.min(e + o, c.byteLength),
        i = c.slice(e, r),
        n = await this.sendVoiceFile({ offset: e, data: i });
      if (n?.error)
        return (
          t?.({
            current: u,
            total: s,
            percentage: Math.floor((u / s) * 100),
            updateStatus: "error:send",
          }),
          n
        );
      ((u = r + 44),
        t?.({
          current: u,
          total: s,
          percentage: Math.floor((u / s) * 100),
          updateStatus: "sending",
        }));
    }
    const h = await this.stopVoiceUpdate({ number: r, size: s, fileName: i });
    return h?.error || 0 !== h?.status
      ? (t?.({
          current: s,
          total: s,
          percentage: 100,
          updateStatus: "error:stop",
        }),
        h)
      : (t?.({ current: s, total: s, percentage: 100, updateStatus: "done" }),
        h);
  }
  async readVoiceFileAll(e, t) {
    const { number: r } = e,
      i = e.chunkSize ?? 56;
    t?.({ current: 0, total: 0, percentage: 0, readStatus: "start" });
    const n = await this.startReadVoiceFile({ number: r });
    if (n?.error || 0 !== n?.status)
      return (
        t?.({ current: 0, total: 0, percentage: 0, readStatus: "error:start" }),
        n
      );
    const o = n?.size ?? 0,
      s = n?.fileName;
    t?.({
      current: 0,
      total: o,
      percentage: 0,
      readStatus: "started",
      fileName: s,
    });
    const a = [];
    let c = 0,
      l = 0;
    for (; c < o;) {
      const e = await this.readVoiceFile({ offset: c });
      if (e?.error)
        return (
          t?.({
            current: l,
            total: o,
            percentage: Math.floor((l / o) * 100),
            readStatus: "error:read",
          }),
          await this.stopReadVoiceFile(),
          e
        );
      const r = e?.data ?? new Uint8Array(0);
      if (!r.length) break;
      (a.push(r),
        (l += r.length),
        (c += r.length || i),
        t?.({
          current: l,
          total: o,
          percentage: Math.min(100, Math.floor((l / o) * 100)),
          readStatus: "reading",
          fileName: s,
        }));
    }
    const u = await this.stopReadVoiceFile();
    if (u?.error || 0 !== u?.status)
      return (
        t?.({
          current: l,
          total: o,
          percentage: Math.floor((l / o) * 100),
          readStatus: "error:stop",
          fileName: s,
        }),
        u
      );
    const h = new Uint8Array(l);
    let d = 0;
    for (const e of a) (h.set(e, d), (d += e.length));
    return (
      t?.({
        current: l,
        total: o,
        percentage: 100,
        readStatus: "done",
        fileName: s,
      }),
      { number: r, size: o, fileName: s, data: h }
    );
  }
  async playVoiceRealTimeFlow(e, t) {
    const { index: r, data: i } = e,
      n = e.chunkSize ?? 60,
      o = i.byteLength;
    t?.({ current: 0, total: o, percentage: 0, rtStatus: "rtStart" });
    const s = await this.playVoiceRealTime({ ctl: Y.Start, index: r });
    if (s?.error || 0 !== s?.status)
      return (
        t?.({ current: 0, total: o, percentage: 0, rtStatus: "error:rtStart" }),
        s
      );
    let a = 0;
    for (let e = 0; e < i.byteLength; e += n) {
      const s = Math.min(e + n, i.byteLength),
        c = i.slice(e, s),
        l = await this.playVoiceRealTime({
          ctl: Y.TransmitDirect,
          index: r,
          data: c,
        });
      if (l?.error || l?.status > 5)
        return (
          t?.({
            current: a,
            total: o,
            percentage: Math.floor((a / o) * 100),
            rtStatus: "error:rtSend",
          }),
          await this.playVoiceRealTime({ ctl: Y.Stop, index: r }),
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
    const c = await this.playVoiceRealTime({ ctl: Y.Stop, index: r });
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