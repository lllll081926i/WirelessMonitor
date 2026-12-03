class Xr {
  constructor(e, t) {
    ((this.vid = e), (this.pid = t), (this.deviceConfig = Jr(e, t)));
  }
  serve = null;
  initPromise = null;
  deviceConfig;
  async validateBin(e) {
    return (await this.getServe()).validateBin(e);
  }
  async firmwareUpdate(...e) {
    return (await this.getServe()).firmwareUpdate(...e);
  }
  async getServe() {
    return this.serve
      ? this.serve
      : (this.initPromise || (this.initPromise = this.initServe()),
        this.initPromise);
  }
  async initServe() {
    if (!this.deviceConfig)
      throw ((this.initPromise = null), new Error("当前设备暂不支持固件升级"));
    const e = this.createServe(this.deviceConfig.type, this.vid, this.pid);
    if (
      !1 === (await e.findDevice(this.vid, this.pid, this.deviceConfig.channel))
    )
      throw ((this.initPromise = null), new Error("未找到可升级设备"));
    return ((this.serve = e), e);
  }
  createServe(e, t, A) {
    if ("keyboard" === e) return new Ro();
    if (
      "mouse" === e &&
      (function (e, t) {
        return Yr.some(([A, i]) => A === e && i === t);
      })(t, A)
    )
      return new qo();
    if ("headphones" === e && 14621 === t && 4 === A) return new Gs();
    if (
      "mouse" === e &&
      [
        6718, 4165, 4131, 6688, 4132, 6689, 4156, 6709, 4157, 6710, 4133, 6690,
        4134, 6691, 53250,
      ].includes(A)
    )
      return new fr();
    if ("mouse" === e && [4142, 6698, 4151, 6697].includes(A)) return new Wr();
    throw new Error("鼠标固件升级暂未接入");
  }
}