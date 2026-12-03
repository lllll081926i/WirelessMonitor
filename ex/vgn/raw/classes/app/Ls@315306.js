class Ls {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getBasicInfo() {
    return this.deviceBase.sendProtocol(
      () => Fs.getBasicInfo(),
      (e) => Fs.getBasicInfoData(e),
    );
  }
  async setSleepTime(e, t) {
    const r = { shallowSleepTime: e, deepSleepTime: t };
    return this.deviceBase.sendProtocol(
      () => Fs.setSleepTime(r),
      (e) => Fs.getSetSleepTimeData(e),
    );
  }
  async getSleepTime() {
    return this.deviceBase.sendProtocol(
      () => Fs.getSleepTime(),
      (e) => Fs.getSleepTimeData(e),
    );
  }
  getModeName(e) {
    return Fs.getModeName(e);
  }
}