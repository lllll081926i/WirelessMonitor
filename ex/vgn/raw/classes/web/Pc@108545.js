class Pc {
  buffer = null;
  view = null;
  constructor() {
    ((this.buffer = new ArrayBuffer(4)),
      (this.view = new DataView(this.buffer)));
  }
  get Action_Num_l() {
    return this.view.getUint16(0, !0);
  }
  set Action_Num_l(e) {
    this.view.setUint16(0, 65535 & e, !0);
  }
  get Action_Num_h() {
    return this.view.getUint16(2, !0);
  }
  set Action_Num_h(e) {
    this.view.setUint16(2, 65535 & e, !0);
  }
  getBytes() {
    return new Uint8Array(this.buffer);
  }
}