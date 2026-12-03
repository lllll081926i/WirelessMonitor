class hs {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getPerformance(e) {
    return this.deviceBase.sendProtocol(
      () => us.getPerformance(e),
      (e) => us.getPerformanceData(e),
    );
  }
  async setPerformance(e) {
    return this.deviceBase.sendProtocol(
      () => us.setPerformance(e),
      (e) => us.getPerformanceData(e),
    );
  }
  async getADC(e) {
    return this.deviceBase.sendProtocol(
      () => us.getADC(e),
      (e) => us.getADCData(e),
    );
  }
  async getRoute(e) {
    return this.deviceBase.sendProtocol(
      () => us.getRoute(e),
      (e) => us.getRouteData(e),
    );
  }
  async getCalibrationStatus(e) {
    return this.deviceBase.sendProtocol(
      () => us.getCalibrate(e),
      (e) => us.getCalibrateData(e),
    );
  }
  async getKeyStatus(e) {
    return this.deviceBase.sendProtocol(
      () => us.getKeyStatus(e),
      (e) => us.getKeyStatusData(e),
    );
  }
}