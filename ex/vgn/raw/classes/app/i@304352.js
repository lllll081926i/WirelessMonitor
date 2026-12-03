class i {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  createSetAnimationProtocol(e) {
    const {
      animationIdx: i,
      totalFrame: n,
      targetFrame: o,
      packIdx: s,
      data: a,
    } = e;
    (t(i, "animationIdx"),
      t(n, "totalFrame"),
      t(o, "targetFrame"),
      t(s, "packIdx"));
    const c = ((e) => {
        if (!Array.isArray(e)) throw new TypeError("data must be an array");
        if (e.length > 56)
          throw new RangeError("data length must be less than or equal to 56");
        const r = new Array(56).fill(0);
        return (
          e.forEach((e, i) => {
            (t(e, `data[${i}]`), (r[i] = e));
          }),
          r
        );
      })(a),
      l = Math.ceil(a.length / 4);
    return r([10, 1, i, n, o, s, l, 0, ...c]);
  }
  createSetAnimationIndexProtocol(e) {
    return (t(e, "animationIdx"), r([10, 3, e]));
  }
  async setAnimation(e) {
    return this.deviceBase.sendProtocol(
      () => this.createSetAnimationProtocol(e),
      (e) => e,
    );
  }
  async setAnimationIndex(e) {
    return this.deviceBase.sendProtocol(
      () => this.createSetAnimationIndexProtocol(e),
      (e) => e,
    );
  }
}