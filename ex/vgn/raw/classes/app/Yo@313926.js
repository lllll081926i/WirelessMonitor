class Yo {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getBlackoutStatus() {
    return this.deviceBase.sendProtocol(
      () => Xo.getBlackoutProtocol(),
      (e) => Xo.getBlackoutProtocolResult(e),
    );
  }
  async openBlackout() {
    return this.deviceBase.sendProtocol(() => Xo.getOpenBlackoutProtocol());
  }
  async closeBlackout() {
    return this.deviceBase.sendProtocol(() => Xo.getCloseBlackoutProtocol());
  }
  async GFSRestore(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSRestore(e),
      (e) => Xo.GFSRestoreResult(e),
    );
  }
  async GFSParamSave(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSParamSave(e),
      (e) => Xo.GFSParamSaveResult(e),
    );
  }
  async getSystemTypeList({ crwType: e, writeType: t }) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSSystemSettingList(e, t),
      (e) => Xo.GFSSystemSettingResultList(e),
    );
  }
  async GFSSystemSetting({ crwType: e, writeType: t }) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSSystemSetting(e, t),
      (e) => Xo.GFSSystemSettingResult(e),
    );
  }
  async GFSRateOfReturnList() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSRateOfReturnList(),
      (e) => Xo.GFSRateOfReturnListResult(e),
    );
  }
  async GFSRateOfReturn({ crwType: e, writeType: t }) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSRateOfReturn(e, t),
      (e) => Xo.GFSRateOfReturnResult(e),
    );
  }
  async getConfigList(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSConfigSwitchList(e),
      (e) => Xo.GFSConfigSwitchListResult(e),
    );
  }
  async getRtPrecision() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSRtPrecisionGet(),
      (e) => Xo.GFSRtPrecisionGetResult(e),
    );
  }
  async getMacroSpaceInfo() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSMacroSpaceInfoGet(),
      (e) => Xo.GFSMacroSpaceInfoGetResult(e),
    );
  }
  async getConfigName(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSConfigNameGet(e),
      (e) => Xo.GFSConfigNameGetResult(e),
    );
  }
  async setConfigName(e, t) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSConfigNameSet(e, t),
      (e) => Xo.GFSConfigNameSetResult(e),
    );
  }
  async GFSConfigSwitch(e, t) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSConfigSwitch(e, t),
      (e) => Xo.GFSConfigSwitchResult(e),
    );
  }
  async GFSCalibration(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSCalibration(e),
      (e) => Xo.GFSCalibrationResult(e),
    );
  }
  async getAxisList(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSAxisLibQuery(e),
      (e) => Xo.GFSAxisLibQueryAllResult(e),
    );
  }
  async getCurrentAxis(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSAxisLibQuery(e),
      (e) => Xo.GFSAxisLibQueryCurrentResult(e),
    );
  }
  async getLightingArea() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSLightingAreaQuery(),
      (e) => Xo.GFSLightingAreaQueryResult(e),
    );
  }
  async openWebDriver(e = 1, t = 2, r = 0) {
    return this.deviceBase.sendProtocol(() => Xo.GFSOpenWebDriver(e, t, r));
  }
  async setDefaultAxis(e) {
    return this.deviceBase.sendProtocol(() => Xo.GFSDefaultAxisSet(e));
  }
  async getDefaultAxis() {
    return this.deviceBase.sendProtocol(() => Xo.GFSDefaultAxisGet());
  }
  async getDoubleLighting() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSDoubleLightingQuery(),
      (e) => Xo.GFSDoubleLightingResult(e),
    );
  }
  async getSpecialLighting() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSSpecialLightingQuery(),
      (e) => Xo.GFSSpecialLightingResult(e),
    );
  }
  async getLightingSleepTime() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSLightingSleepTimeGet(),
      (e) => Xo.GFSLightingSleepTimeResult(e),
    );
  }
  async setLightingSleepTime(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSLightingSleepTimeSet(e),
      (e) => Xo.GFSLightingSleepTimeResult(e),
    );
  }
  async getDeviceShellColor(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.getDeviceShellColor(e),
      (e) => Xo.getDeviceShellColorData(e),
    );
  }
  async setDeviceShellColor(e, t) {
    return this.deviceBase.sendProtocol(
      () => Xo.setDeviceShellColor(e, t),
      (e) => Xo.setDeviceShellColorData(e),
    );
  }
  async setShakeOptimizationSwitch(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSShakeOptimizationSwitchSet(e),
      (e) => Xo.GFSShakeOptimizationSwitchSetResult(e),
    );
  }
  async getShakeOptimizationSwitch() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSShakeOptimizationSwitchGet(),
      (e) => Xo.GFSShakeOptimizationSwitchGetResult(e),
    );
  }
  async getUSBModeStatus() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSUSBModeGetStatus(),
      (e) => Xo.GFSUSBModeGetStatusResult(e),
    );
  }
  async getUSBModeStored() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSUSBModeGetStored(),
      (e) => Xo.GFSUSBModeGetStoredResult(e),
    );
  }
  async setUSBMode(e, t) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSUSBModeSet(e, t),
      (e) => Xo.GFSUSBModeSetResult(e),
    );
  }
  async getKeyboardColor() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSKeyboardColorGet(),
      (e) => Xo.GFSKeyboardColorGetResult(e),
    );
  }
  async setKeyboardColor(e) {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSKeyboardColorSet(e),
      (e) => Xo.GFSKeyboardColorSetResult(e),
    );
  }
  async highPollingRateReset() {
    return this.deviceBase.sendProtocol(
      () => Xo.GFSHighPollingRateReset(),
      (e) => Xo.GFSHighPollingRateResetResult(e),
    );
  }
}