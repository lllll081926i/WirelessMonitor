class on {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getDisplayerInfo() {
    return this.deviceBase.sendProtocol(
      () => nn.getDisplayerInfoProtocol(),
      (e) => nn.getDeviceProtocolData(e),
    );
  }
  async setDisplayerBoot(e) {
    return this.deviceBase.sendProtocol(() => nn.getDisplayerBootProtocol(e));
  }
  async setDisplayerFlash(e) {
    return this.deviceBase.sendProtocol(() => nn.getDisplayerFlashProtocol(e));
  }
  async setDisplayerGIF(e, t, r, i = 1e4) {
    return this.deviceBase.sendProtocol(
      () => nn.getDisplayerGIFProtocol(e, t, r),
      (e) => nn.getDisplayerGIFData(e),
      i,
    );
  }
  async setDisplayerImageResources(e = 0, t = 0) {
    return this.deviceBase.sendProtocol(() =>
      nn.getDisplayerImageResourcesProtocol(e, t),
    );
  }
  async updateDisplayerGIF(e, t, r, i, n) {
    n?.({
      current: 0,
      total: 0,
      percentage: 0,
      updateStatus: "clearOld",
      index: 0,
    });
    if ((await this.setDisplayerGIF(e, t, r, 3e4)).error)
      return void n?.({
        current: 0,
        total: 0,
        percentage: 0,
        updateStatus: "error",
        index: 0,
      });
    n?.({
      current: 0,
      total: 0,
      percentage: 0,
      updateStatus: "endClearOld",
      index: 0,
    });
    const o = 56;
    let s = 0;
    const a = i.reduce((e, t) => e + t.byteLength, 0);
    for (let e = 0; e < i.length; e++) {
      const t = rn(i[e]);
      console.log(`开始发送第 ${e} 帧，总大小：${t.byteLength}字节`);
      const r = Math.ceil(t.byteLength / o);
      let c = 0;
      for (let i = 0; i < t.byteLength; i += o) {
        c++;
        const l = c === r,
          u = Math.min(i + o, t.byteLength),
          h = u - i,
          d = t.slice(i, u),
          g = new ArrayBuffer(o),
          p = new Uint8Array(g);
        (p.fill(255), p.set(d));
        const f = o - h,
          y = s.toString(16).padStart(8, "0");
        if (
          (console.log(
            `├─ 分片 ${i}-${u} [实际:${h}字节, 填充:${f}字节] 地址:0x${y}`,
          ),
          console.log("isLast", l, h, s),
          await this.setDisplayerFlash({
            address: s,
            data: new Uint8Array(g),
            size: l ? h : 0,
          }),
          n)
        ) {
          const t = Math.min(s, a);
          n({
            current: t,
            total: a,
            percentage: Math.floor((t / a) * 100),
            updateStatus: "isWriting",
            index: e,
          });
        }
        s += l ? h : o;
      }
    }
    (console.log("全部帧发送完成"),
      n({
        current: 100,
        total: a,
        percentage: 100,
        updateStatus: "EndWrite",
        index: i.length - 1,
      }));
  }
}