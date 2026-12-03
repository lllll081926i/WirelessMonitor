class Lc {
  buffer = null;
  view = null;
  constructor() {
    ((this.buffer = new ArrayBuffer(2)),
      (this.view = new DataView(this.buffer)));
  }
  get Addr_l() {
    return this.view.getUint8(0);
  }
  set Addr_l(e) {
    this.view.setUint8(0, 255 & e);
  }
  get Addr_h() {
    return this.view.getUint8(1);
  }
  set Addr_h(e) {
    this.view.setUint8(1, 255 & e);
  }
  getBytes() {
    return new Uint8Array(this.buffer);
  }
}