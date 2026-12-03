class as {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async getLightingBase(e, t = "SingleLighting") {
    const r = ss.getLightingBaseProtocol(e);
    try {
      const e = await this.deviceBase.sendData(r);
      return ss.lightingBaseData(e, t);
    } catch (e) {
      return e;
    }
  }
  async setLightingBase(e, t = "SingleLighting") {
    return this.deviceBase.sendProtocol(
      () => ss.setLightingBaseProtocol(e),
      (e) => ss.lightingBaseData(e, t),
    );
  }
  async getLightingPalette(e) {
    return this.deviceBase.sendProtocol(
      () => ss.getLightingBaseProtocol(e),
      (e) => ss.lightingPaletteData(e),
    );
  }
  async setLightingPalette(e) {
    return this.deviceBase.sendProtocol(
      () => ss.setLightingPaletteProtocol(e),
      (e) => ss.lightingPaletteData(e),
    );
  }
  async setLightingColorCorrection(e) {
    return this.deviceBase.sendProtocol(
      () => ss.setLightingColorCorrectionProtocol(e),
      (e) => ss.lightingColorCorrectionData(e),
    );
  }
  async getLightingColorCorrection(e) {
    return this.deviceBase.sendProtocol(
      () => ss.getLightingBaseProtocol(e),
      (e) => ss.lightingColorCorrectionData(e),
    );
  }
  async getLightingCustom() {
    try {
      const e = [[], [], [], [], [], []];
      let t = 0,
        r = 0;
      const i = new Array(9).fill(0);
      for (let n = 0; n < i.length && !(t >= 6); n++) {
        const i = ss.getLightingCustom("Keyboard", n),
          o = await this.deviceBase.sendData(i),
          s = ss.lightingCustomData(o);
        let a = 0;
        for (; a < s.length && t < 6;) {
          const i = 21 - r,
            n = Math.min(i, s.length - a),
            o = s.slice(a, a + n);
          (e[t].push(...o), (r += n), (a += n), 21 === r && (t++, (r = 0)));
        }
      }
      return e;
    } catch (e) {
      return e;
    }
  }
  async saveLightingCustom() {
    try {
      const e = [[], [], [], [], [], []];
      let t = 0,
        r = 0;
      const i = new Array(9).fill(0);
      for (let n = 0; n < i.length && !(t >= 6); n++) {
        const i = ss.getSaveLightingCustom("Keyboard", n),
          o = await this.deviceBase.sendData(i),
          s = ss.lightingCustomData(o);
        let a = 0;
        for (; a < s.length && t < 6;) {
          const i = 21 - r,
            n = Math.min(i, s.length - a),
            o = s.slice(a, a + n);
          (e[t].push(...o), (r += n), (a += n), 21 === r && (t++, (r = 0)));
        }
      }
      return e;
    } catch (e) {
      return e;
    }
  }
  async getDecorate1Custom(e) {
    const { rows: t, cols: r, area: i } = e;
    try {
      const e = Array(t)
        .fill(0)
        .map(() => []);
      let n = 0,
        o = 0;
      const s = Math.ceil((t * r) / 15),
        a = new Array(s).fill(0);
      for (let s = 0; s < a.length && !(n >= t); s++) {
        const a = ss.getLightingCustom(i, s),
          c = await this.deviceBase.sendData(a),
          l = ss.lightingCustomData(c);
        let u = 0;
        for (; u < l.length && n < t;) {
          const t = r - o,
            i = Math.min(t, l.length - u),
            s = l.slice(u, u + i);
          (e[n].push(...s), (o += i), (u += i), o === r && (n++, (o = 0)));
        }
      }
      return e;
    } catch (e) {
      return e;
    }
  }
  async setLightingCustom(e) {
    try {
      const t = new Array(9).fill(0);
      return t.map(async (t, r) => {
        const i = ss.getLightingCustomProtocol(e, r);
        return await this.deviceBase.sendData(i);
      });
    } catch (e) {
      return e;
    }
  }
  async setDecorate1Custom(e) {
    try {
      const { data: t } = e,
        r = t.flat(),
        i = new Array(Math.ceil(r.length / 15)).fill(0);
      return i.map(async (t, r) => {
        const i = ss.getLightingCustomProtocol(e, r);
        return await this.deviceBase.sendData(i);
      });
    } catch (e) {
      return e;
    }
  }
  async setLightingDirectDrive(
    e,
    { rows: t, cols: r } = { rows: 6, cols: 21 },
  ) {
    const { area: i, data: n } = e,
      o = [];
    let s = 0;
    for (let e = 0; e < n.length; e++)
      for (let t = 0; t < n[e].length; t++) o.push(n[e][t]);
    for (let e = 0; e < o.length; e += 15) {
      const t = o.slice(e, e + 15),
        r = ss.setLightingDirectDrive(i, t, s);
      try {
        (await this.deviceBase.sendDataNoResponse(r), s++);
      } catch (r) {
        throw (
          console.error(
            `发送第 ${s} 包（第 ${e}~${e + t.length - 1} 个数据）失败`,
            r,
          ),
          r
        );
      }
    }
    return { rows: t, cols: r };
  }
  async setLightingCaps(e) {
    try {
      const t = ss.setLightingCapsProtocol(e);
      return await this.deviceBase.sendData(t);
    } catch (e) {
      return e;
    }
  }
}