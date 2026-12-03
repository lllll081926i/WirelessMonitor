class ls {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getMacroData(e) {
    return this.deviceBase.sendProtocol(
      () => cs.macroData(e),
      (e) => cs.macroRecData(e),
    );
  }
  async setMacroData(e) {
    return this.deviceBase.sendProtocol(
      () => cs.setMacroData(e),
      (e) => cs.macroRecData(e),
    );
  }
  async getMacroMode(e) {
    return this.deviceBase.sendProtocol(
      () => cs.macroMode(e),
      (e) => cs.macroModeRecData(e),
    );
  }
  async setMacroMode(e) {
    return this.deviceBase.sendProtocol(
      () => cs.setMacroMode(e),
      (e) => cs.macroModeRecData(e),
    );
  }
}