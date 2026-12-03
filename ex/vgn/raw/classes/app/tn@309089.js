class tn {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getDeviceProtocol() {
    return this.deviceBase.sendProtocol(
      () => en.getDeviceProtocol(),
      (e) => en.getDeviceProtocolData(e),
    );
  }
  async getDevicesInfo() {
    return this.deviceBase.sendProtocol(
      () => en.getDeviceInfo(),
      (e) => en.getDeviceInfoData(e),
    );
  }
  async getDeviceFeature() {
    return this.deviceBase.sendProtocol(
      () => en.getDeviceFeature(),
      (e) => en.getDeviceFeatureData(e),
    );
  }
}