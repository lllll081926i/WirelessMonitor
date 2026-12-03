class Nc {
  buffer = null;
  view = null;
  constructor() {
    ((this.buffer = new ArrayBuffer(16)),
      (this.view = new DataView(this.buffer)),
      this.setValidFlag(0),
      this.setUseLen(0),
      this.setMacroCount(0));
  }
  setValidFlag(e) {
    this.view.setUint16(0, e, !0);
  }
  setUseLen(e) {
    this.view.setUint16(2, e, !0);
  }
  setMacroCount(e) {
    this.view.setUint16(4, e, !0);
  }
  getBytes() {
    return new Uint8Array(this.buffer);
  }
}