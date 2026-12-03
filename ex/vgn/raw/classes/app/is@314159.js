class is {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  getHigherKey = async (e) =>
    this.deviceBase.sendProtocol(
      () => rs.getHigherKeyData(e),
      (e) => rs.higherKeyUnpackData(e),
    );
  async setHigherKeyNONE(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "NONE" }),
      (e) => rs.higherKeyNoneData(e),
    );
  }
  async setHigherKeyDKS(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "DKS" }),
      (e) => rs.higherKeyDKSData(e),
    );
  }
  async setHigherKeyMPT(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "MPT" }),
      (e) => rs.higherKeyMPTData(e),
    );
  }
  async setHigherKeyMT(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "MT" }),
      (e) => rs.higherKeyMTData(e),
    );
  }
  async setHigherKeyTGL(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "TGL" }),
      (e) => rs.higherKeyTGLData(e),
    );
  }
  async setHigherKeyEND(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "END" }),
      (e) => rs.higherKeyENDData(e),
    );
  }
  async setHigherKeySOCD(e) {
    e.mode = "SOCD";
    const t = rs.setHigherKeyData(e),
      [r, i] = t;
    try {
      const e = await this.deviceBase.sendData(r),
        t = await this.deviceBase.sendData(i),
        n = rs.higherKeySOCDData(e);
      return [n, rs.higherKeySOCDData(t)];
    } catch (e) {
      return e;
    }
  }
  async setHigherKeyRS(e) {
    return this.deviceBase.sendProtocol(
      () => rs.setHigherKeyData({ ...e, mode: "RS" }),
      (e) => rs.higherKeyRSData(e),
    );
  }
}