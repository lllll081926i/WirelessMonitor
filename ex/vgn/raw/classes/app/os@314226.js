class os {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getKeyLayoutStyle(e) {
    return this.deviceBase.sendProtocol(
      () => ns.getKeyLayoutStylePack(e),
      (e) => ns.keyLayoutStyleResult(e),
    );
  }
  async getKeyLayout(e) {
    return this.deviceBase.sendProtocol(
      () => ns.getKeyLayoutPack(e),
      (e) => ns.keyLayoutResult(e),
    );
  }
  async setKeyLayout(e) {
    return this.deviceBase.sendProtocol(
      () => ns.setKeyLayoutPack(e),
      (e) => ns.keyLayoutResult(e),
    );
  }
  async getKeyCode(e) {
    return this.deviceBase.sendProtocol(
      () => ns.getKeyCodePack(e),
      (e) => ns.keyCodeResult(e),
    );
  }
  async setKeyCode(e) {
    return this.deviceBase.sendProtocol(
      () => ns.setKeyCodePack(e),
      (e) => ns.keyCodeResult(e),
    );
  }
  async getDefaultKeyLayout(e) {
    return this.deviceBase.sendProtocol(
      () => ns.getDefaultKeyLayoutPack(e),
      (e) => ns.getDefaultKeyLayoutResult(e),
    );
  }
}