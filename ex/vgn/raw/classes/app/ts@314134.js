class ts {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getKeyboardMode() {
    return this.deviceBase.sendProtocol(
      () => es.getKeyboardModeProticol(),
      (e) => es.getKeyboardTypeProtocolData(e),
    );
  }
  async openHandleMode(e) {
    return this.deviceBase.sendProtocol(() => es.openHandleModeProtocol(e));
  }
  async closeHandleMode() {
    return this.deviceBase.sendProtocol(() => es.closeHandleModeProtocol());
  }
  async openCompatibility() {
    return this.deviceBase.sendProtocol(() => es.openCompatibilityProtocol());
  }
  async closeCompatibility() {
    return this.deviceBase.sendProtocol(() => es.closeCompatibilityProtocol());
  }
}