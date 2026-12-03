class Qs {
  deviceBase;
  configs;
  deviceController;
  displayerController;
  lightingController;
  globalSettingController;
  handleController;
  exportController;
  keyController;
  performanceController;
  higherKeyController;
  macroController;
  systemController;
  voiceController;
  touchController;
  threeModeController;
  threeDController;
  customController;
  constructor(e) {
    ((this.configs = e),
      (this.deviceBase = zs.getInstance(e)),
      (this.higherKeyController = new is(this.deviceBase)),
      (this.deviceController = new tn(this.deviceBase)),
      (this.handleController = new ts(this.deviceBase)),
      (this.keyController = new os(this.deviceBase)),
      (this.lightingController = new as(this.deviceBase)),
      (this.displayerController = new on(this.deviceBase)),
      (this.globalSettingController = new Yo(this.deviceBase)),
      (this.exportController = new Jo(this)),
      (this.performanceController = new hs(this.deviceBase)),
      (this.macroController = new ls(this.deviceBase)),
      (this.systemController = new _s(this.deviceBase)),
      (this.voiceController = new Gs(this.deviceBase)),
      (this.touchController = new Es(this.deviceBase)),
      (this.threeModeController = new Ls(this.deviceBase)),
      (this.threeDController = new ks(this.deviceBase)),
      (this.customController = new i(this.deviceBase)));
  }
  getDevices = async () => this.deviceBase.getDevices();
  init = (e) => this.deviceBase.init(e);
  closeDevice = () => this.deviceBase.closeDevice();
  reconnection = async (e, t) => {
    this.deviceBase.reconnection(e, t);
  };
  on = (e, t) => this.deviceBase.on(e, t);
  off = (e) => this.deviceBase.off(e);
  ensureCustomBand = (e) => {
    if (!["magnegic"].includes(e))
      throw new Error("This custom command requires band=magnegic");
  };
  sendCustomProtocol = async (e, t = (e) => e, r = 1e3) =>
    t(await this.deviceBase.sendData(e, r));
  sendRawData = async (e) => {
    await this.deviceBase.sendDataNoResponse(e);
  };
  setCustomAnimation = async (e) => {
    const { band: t, ...r } = e;
    return (this.ensureCustomBand(t), this.customController.setAnimation(r));
  };
  setCustomAnimationIndex = async ({ band: e, animationIdx: t }) => (
    this.ensureCustomBand(e),
    this.customController.setAnimationIndex(t)
  );
  getDeviceFeature = async () => this.deviceController.getDeviceFeature();
  getProtocolVersion = async () => this.deviceController.getDeviceProtocol();
  getDevicesInfo = async () => this.deviceController.getDevicesInfo();
  getKeyboardMode = async () => this.handleController.getKeyboardMode();
  openHandleMode = async (e) => this.handleController.openHandleMode(e);
  closeHandleMode = async () => this.handleController.closeHandleMode();
  openCompatibility = async () => this.handleController.openCompatibility();
  closeCompatibility = async () => this.handleController.closeCompatibility();
  getDisplayerInfo = async () => this.displayerController.getDisplayerInfo();
  setDisplayerBoot = async (e) => this.displayerController.setDisplayerBoot(e);
  updateDisplayerGIF = async (e, t, r, i, n) =>
    this.displayerController.updateDisplayerGIF(e, t, r, i, n);
  getLightingBase = async (e, t = "SingleLighting") =>
    this.lightingController.getLightingBase(e, t);
  setLightingBase = async (e, t = "SingleLighting") =>
    this.lightingController.setLightingBase(e, t);
  getLightingPalette = async (e) =>
    this.lightingController.getLightingPalette(e);
  setLightingPalette = async (e) =>
    this.lightingController.setLightingPalette(e);
  getLightingColorCorrection = async (e) =>
    this.lightingController.getLightingColorCorrection(e);
  setLightingColorCorrection = async (e) =>
    this.lightingController.setLightingColorCorrection(e);
  getLightingCustom = async () => this.lightingController.getLightingCustom();
  saveLightingCustom = async () => this.lightingController.saveLightingCustom();
  setLightingCustom = async (e) => this.lightingController.setLightingCustom(e);
  getDecorate1Custom = async (e) =>
    this.lightingController.getDecorate1Custom(e);
  setDecorate1Custom = async (e) =>
    this.lightingController.setDecorate1Custom(e);
  setLightingCaps = async (e) => this.lightingController.setLightingCaps(e);
  setLightingDirectDrive = async (
    e,
    { rows: t, cols: r } = { rows: 6, cols: 21 },
  ) => this.lightingController.setLightingDirectDrive(e, { rows: t, cols: r });
  getBlackoutStatus = async () =>
    this.globalSettingController.getBlackoutStatus();
  openBlackout = async () => this.globalSettingController.openBlackout();
  closeBlackout = async () => this.globalSettingController.closeBlackout();
  GFSRestore = async (e) => this.globalSettingController.GFSRestore(e);
  GFSParamSave = async (e) => this.globalSettingController.GFSParamSave(e);
  getSystemTypeList = async () =>
    this.globalSettingController.getSystemTypeList({ crwType: "ReadList" });
  exportConfiguration = async (e, t = "keyboard_config.json") =>
    this.exportController.exportConfiguration(e, t);
  openWebDriver = async (e = 1, t = 2, r = 0) =>
    this.globalSettingController.openWebDriver(e, t, r);
  exportNOEncryptConfiguration = async (e, t = "keyboard_config.json") =>
    this.exportController.exportNOEncryptConfiguration(e, t);
  importNOEncryptConfiguration = async (e, t, r) =>
    this.exportController.importNOEncryptConfiguration(e, t, r);
  importConfiguration = async (e, t, r) =>
    this.exportController.importConfiguration(e, t, r);
  importConfigurationData = async (e, t, r) =>
    this.exportController.importConfigurationData(e, t, r);
  importNOEncryptConfigurationData = async (e, t, r) =>
    this.exportController.importNOEncryptConfigurationData(e, t, r);
  exportConfigurationData = async (e) =>
    this.exportController.exportConfigurationData(e);
  getMacroSpaceInfo = async () =>
    this.globalSettingController.getMacroSpaceInfo();
  getRtPrecision = async () => this.globalSettingController.getRtPrecision();
  getSystemType = async () =>
    this.globalSettingController.GFSSystemSetting({ crwType: "Read" });
  setSystemType = async (e) =>
    this.globalSettingController.GFSSystemSetting({
      crwType: "Write",
      writeType: e,
    });
  getRateOfReturnList = async () =>
    this.globalSettingController.GFSRateOfReturnList();
  getRateOfReturn = async () =>
    this.globalSettingController.GFSRateOfReturn({ crwType: "Read" });
  setRateOfReturn = async (e) =>
    this.globalSettingController.GFSRateOfReturn({
      crwType: "Write",
      writeType: e,
    });
  setDefaultAxis = async (e) => this.globalSettingController.setDefaultAxis(e);
  getDefaultAxis = async () => this.globalSettingController.getDefaultAxis();
  getConfigList = async () =>
    this.globalSettingController.getConfigList("ReadList");
  getConfig = async () => this.globalSettingController.GFSConfigSwitch("Read");
  setConfig = async (e) =>
    this.globalSettingController.GFSConfigSwitch("Write", e);
  getConfigName = (e) => this.globalSettingController.getConfigName(e);
  setConfigName = (e, t) => this.globalSettingController.setConfigName(e, t);
  calibrationStart = async () =>
    this.globalSettingController.GFSCalibration("Open");
  calibrationEnd = async () =>
    this.globalSettingController.GFSCalibration("Close");
  getAxisList = async () => this.globalSettingController.getAxisList("All");
  getLightingArea = async () => this.globalSettingController.getLightingArea();
  getDoubleLighting = async () =>
    this.globalSettingController.getDoubleLighting();
  getSpecialLighting = async () =>
    this.globalSettingController.getSpecialLighting();
  getLightingSleepTime = async () =>
    this.globalSettingController.getLightingSleepTime();
  setLightingSleepTime = async (e) =>
    this.globalSettingController.setLightingSleepTime(e);
  getDeviceShellColor = async () =>
    this.globalSettingController.getDeviceShellColor("Read");
  setDeviceShellColor = async (e) =>
    this.globalSettingController.setDeviceShellColor("Write", e);
  getUSBModeStatus = async () =>
    this.globalSettingController.getUSBModeStatus();
  getUSBModeStored = async () =>
    this.globalSettingController.getUSBModeStored();
  setUSBMode = async (e, t) => this.globalSettingController.setUSBMode(e, t);
  getKeyboardColor = async () =>
    this.globalSettingController.getKeyboardColor();
  setKeyboardColor = async (e) =>
    this.globalSettingController.setKeyboardColor(e);
  highPollingRateReset = async () =>
    this.globalSettingController.highPollingRateReset();
  getKeyLayoutStyle = async (e) => this.keyController.getKeyLayoutStyle(e);
  getKeyLayout = async (e) => this.keyController.getKeyLayout(e);
  setKeyLayout = async (e) => this.keyController.setKeyLayout(e);
  getKeyCode = async (e) => this.keyController.getKeyCode(e);
  setKeyCode = async (e) => this.keyController.setKeyCode(e);
  getDefaultKeyLayout = async (e) => this.keyController.getDefaultKeyLayout(e);
  getPerformance = async (e) => this.performanceController.getPerformance(e);
  setPerformance = async (e) => this.performanceController.setPerformance(e);
  getADCSample = async (e) => this.performanceController.getADC(e);
  getRoute = async (e) => this.performanceController.getRoute(e);
  getCalibrationStatus = async (e) =>
    this.performanceController.getCalibrationStatus(e);
  getKeyStatus = async (e) => this.performanceController.getKeyStatus(e);
  getHigherKey = async (e) => this.higherKeyController.getHigherKey(e);
  setHigherKeyNONE = async (e) => this.higherKeyController.setHigherKeyNONE(e);
  setHigherKeyDKS = async (e) => this.higherKeyController.setHigherKeyDKS(e);
  setHigherKeyMPT = async (e) => this.higherKeyController.setHigherKeyMPT(e);
  setHigherKeyMT = async (e) => this.higherKeyController.setHigherKeyMT(e);
  setHigherKeyTGL = async (e) => this.higherKeyController.setHigherKeyTGL(e);
  setHigherKeyEND = async (e) => this.higherKeyController.setHigherKeyEND(e);
  setHigherKeySOCD = async (e) => this.higherKeyController.setHigherKeySOCD(e);
  setHigherKeyRS = async (e) => this.higherKeyController.setHigherKeyRS(e);
  getMacroMode = async (e) => this.macroController.getMacroMode(e);
  setMacroMode = async (e) => this.macroController.setMacroMode(e);
  getMacroData = async (e) => this.macroController.getMacroData(e);
  setMacroData = async (e) => this.macroController.setMacroData(e);
  upgrade = async (e, t, r) => this.systemController.upgrade(e, t, r);
  appToBoot = async () => this.systemController.appToBoot();
  bootToApp = async () => this.systemController.bootToApp();
  resetUpgradeStatus = () => this.systemController.resetUpgradeStatus();
  getVoiceParams = async () => this.voiceController.getVoiceParams();
  getTrumpetListAndPosition = async () =>
    this.voiceController.getTrumpetListAndPosition();
  startVoiceUpdate = async (e) => this.voiceController.startVoiceUpdate(e);
  sendVoiceFile = async (e) => this.voiceController.sendVoiceFile(e);
  stopVoiceUpdate = async (e) => this.voiceController.stopVoiceUpdate(e);
  updateVoiceFile = async (e, t) => this.voiceController.updateVoiceFile(e, t);
  readVoiceInfo = async (e) => this.voiceController.readVoiceInfo(e);
  startReadVoiceFile = async (e) => this.voiceController.startReadVoiceFile(e);
  readVoiceFile = async (e) => this.voiceController.readVoiceFile(e);
  stopReadVoiceFile = async () => this.voiceController.stopReadVoiceFile();
  readVoiceFileAll = async (e, t) =>
    this.voiceController.readVoiceFileAll(e, t);
  playVoiceRealTime = async (e) => this.voiceController.playVoiceRealTime(e);
  playVoiceRealTimeFlow = async (e, t) =>
    this.voiceController.playVoiceRealTimeFlow(e, t);
  playVoice = async (e) => this.voiceController.playVoice(e);
  voiceSpaceManagement = async (e) =>
    this.voiceController.voiceSpaceManagement(e);
  writeKeyVoice = async (e) => this.voiceController.writeKeyVoice(e);
  readKeyVoice = async (e) => this.voiceController.readKeyVoice(e);
  readKeyVoiceByPosition = async (e) =>
    this.voiceController.readKeyVoiceByPosition(e);
  getHapticParams = async () => this.touchController.getHapticParams();
  getHapticListAndPosition = async () =>
    this.touchController.getHapticListAndPosition();
  startHapticUpdate = async (e) => this.touchController.startHapticUpdate(e);
  sendHapticData = async (e) => this.touchController.sendHapticData(e);
  stopHapticUpdate = async (e) => this.touchController.stopHapticUpdate(e);
  updateHapticFile = async (e, t) =>
    this.touchController.updateHapticFile(e, t);
  hapticRealTime = async (e) => this.touchController.hapticRealTime(e);
  hapticRealTimeFlow = async (e, t) =>
    this.touchController.hapticRealTimeFlow(e, t);
  hapticFunction = async (e) => this.touchController.hapticFunction(e);
  getHapticRuntimeStatus = async () =>
    this.touchController.getHapticRuntimeStatus();
  setLocalHapticSwitch = async () =>
    this.touchController.setLocalHapticSwitch();
  getThreeModeBasicInfo = async () => this.threeModeController.getBasicInfo();
  setThreeModeSleepTime = async (e, t) =>
    this.threeModeController.setSleepTime(e, t);
  getThreeModeSleepTime = async () => this.threeModeController.getSleepTime();
  getThreeModeName = (e) => this.threeModeController.getModeName(e);
  setShakeOptimizationSwitch = async (e) =>
    this.globalSettingController.setShakeOptimizationSwitch(e);
  getShakeOptimizationSwitch = async () =>
    this.globalSettingController.getShakeOptimizationSwitch();
  getThreeDPerformanceData = async (e) =>
    this.threeDController.getThreeDPerformanceData(e);
  setThreeDPerformanceData = async (e) =>
    this.threeDController.setThreeDPerformanceData(e);
  threeDCalibrate = async (e) => this.threeDController.threeDCalibrate(e);
  threeDCalibrateStart = async () =>
    this.threeDController.threeDCalibrateStart();
  threeDCalibrateStop = async () => this.threeDController.threeDCalibrateStop();
  getThreeDData = async (e) => this.threeDController.getThreeDData(e);
  threeDKeycodesSetting = async (e) =>
    this.threeDController.threeDKeycodesSetting(e);
  getThreeDKeycodes = async (e) => this.threeDController.getThreeDKeycodes(e);
  getThreeDAxisCount = async (e) => this.threeDController.getThreeDAxisCount(e);
  getThreeDAxisPosition = async (e) =>
    this.threeDController.getThreeDAxisPosition(e);
}