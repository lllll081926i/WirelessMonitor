class ks {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getThreeDPerformanceData(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.getThreeDPerformanceData(e),
      (e) => Ts.getThreeDPerformanceRecData(e),
    );
  }
  async setThreeDPerformanceData(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.setThreeDPerformanceData(e),
      (e) => Ts.getThreeDPerformanceRecData(e),
    );
  }
  async threeDCalibrate(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.threeDCalibrate(e),
      (e) => Ts.getThreeDPerformanceRecData(e),
    );
  }
  async threeDCalibrateStart() {
    return this.deviceBase.sendProtocol(
      () => Ts.threeDCalibrate({ setting: 1 }),
      (e) => Ts.getThreeDPerformanceRecData(e),
    );
  }
  async threeDCalibrateStop() {
    return this.deviceBase.sendProtocol(
      () => Ts.threeDCalibrate({ setting: 0 }),
      (e) => Ts.getThreeDPerformanceRecData(e),
    );
  }
  async getThreeDData(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.getThreeDData(e),
      (e) => Ts.getThreeDAxisDataRecData(e),
    );
  }
  async threeDKeycodesSetting(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.threeDKeycodesSetting({ ...e, operation: 2 }),
      (e) => Ts.getThreeDKeycodesRecData(e),
    );
  }
  async getThreeDKeycodes(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.threeDKeycodesSetting({ ...e, operation: 1 }),
      (e) => Ts.getThreeDKeycodesRecData(e),
    );
  }
  async getThreeDAxisCount(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.getThreeDAxisCount(e),
      (e) => Ts.getThreeDAxisCountRecData(e),
    );
  }
  async getThreeDAxisPosition(e) {
    return this.deviceBase.sendProtocol(
      () => Ts.getThreeDAxisPosition(e),
      (e) => Ts.getThreeDAxisPositionRecData(e),
    );
  }
}