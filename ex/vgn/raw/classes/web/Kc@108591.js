class Kc {
  buffer = null;
  view = null;
  constructor() {
    ((this.buffer = new ArrayBuffer(4)),
      (this.view = new DataView(this.buffer)));
  }
  get Delay_l() {
    return this.view.getUint8(0);
  }
  set Delay_l(e) {
    this.view.setUint8(0, 255 & e);
  }
  get Delay_h() {
    return this.view.getUint8(1);
  }
  set Delay_h(e) {
    this.view.setUint8(1, 255 & e);
  }
  get KeyFlags() {
    return this.view.getUint8(2);
  }
  set KeyFlags(e) {
    this.view.setUint8(2, 255 & e);
  }
  get KeyCode() {
    return this.view.getUint8(3);
  }
  set KeyCode(e) {
    this.view.setUint8(3, 255 & e);
  }
  getBytes() {
    return new Uint8Array(this.buffer);
  }
}