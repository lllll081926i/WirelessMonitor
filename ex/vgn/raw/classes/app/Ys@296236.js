class Ys {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  light = {
    open: false,
    direction: false,
    superResponse: false,
    speed: 0,
    colors: [],
    mode: 0,
    luminance: 0,
    sleepDelay: 0,
    staticColor: 0,
    dynamicColorId: 0,
  };
  logoLight = {
    open: false,
    direction: false,
    superResponse: false,
    speed: 0,
    colors: [],
    mode: 0,
    luminance: 0,
    sleepDelay: 0,
    staticColor: 0,
  };
  version = "1.0.7";
  async closedLighting() {
    const e = { ...this.light, open: false },
      t = Gs$1.cmdPRGB(false, e, this.version);
    try {
      return (await this.deviceBase.sendData(t), !0);
    } catch (e) {
      return e;
    }
  }
  async getLighting(e = "1.0.7") {
    const t = Gs$1.cmdPRGB(true, this.light, e);
    try {
      const r = await this.deviceBase.sendData(t),
        n = Gs$1.getPRGB(r);
      return ((this.light = n), (this.version = e), n);
    } catch (e) {
      return e;
    }
  }
  async setLighting(e, t = "1.0.7") {
    const {
        direction: r,
        superResponse: n,
        speed: s,
        colors: i,
        mode: o,
        luminance: a,
        sleepDelay: c,
        staticColor: u,
        type: l,
        dynamicColorId: h,
      } = e,
      d = {
        direction: r,
        superResponse: n,
        speed: s,
        mode: o,
        luminance: a,
        sleepDelay: c,
        colors: i,
        staticColor: u,
        dynamicColorId: h,
      };
    "dynamic" === l
      ? (d.staticColor = 0)
      : "static" === l
        ? (d.mode = 0)
        : "custom" === l && (d.mode = 21);
    const p = { ...d, open: true };
    ((this.light = p), (this.version = t));
    const g = Gs$1.cmdPRGB(false, p, t);
    try {
      return await this.deviceBase.sendData(g);
    } catch (e) {
      return e;
    }
  }
  async getLogoLighting() {
    const e = Gs$1.cmdLogoRGB(true, this.light);
    try {
      const t = await this.deviceBase.sendData(e),
        r = Gs$1.getPRGB(t);
      return ((this.logoLight = r), r);
    } catch (e) {
      return e;
    }
  }
  async setLogoLighting(e) {
    const {
        direction: t,
        superResponse: r,
        speed: n,
        colors: s,
        mode: i,
        luminance: o,
        sleepDelay: a,
        staticColor: c,
        type: u,
        open: l,
      } = e,
      h = {
        direction: t,
        superResponse: r,
        speed: n,
        mode: i,
        luminance: o,
        sleepDelay: a,
        colors: s,
        staticColor: c,
      };
    "dynamic" === u ? (h.staticColor = 0) : (h.mode = 0);
    const d = { ...h, open: l };
    this.logoLight = d;
    const p = Gs$1.cmdLogoRGB(false, d);
    try {
      return await this.deviceBase.sendData(p);
    } catch (e) {
      return e;
    }
  }
  async getCustomLighting(e) {
    const t = Gs$1.cmdSingleRGB(true, { key: e });
    try {
      const e = await this.deviceBase.sendData(t);
      return Gs$1.getSingleRGB(e);
    } catch (e) {
      return e;
    }
  }
  async saveCustomLighting() {
    const e = Gs$1.cmdSingleRGB(false, { key: 254, r: 254, g: 254, b: 254 });
    try {
      await this.deviceBase.sendData(e);
    } catch (e) {
      return e;
    }
  }
  async setCustomLighting(e) {
    const t = Gs$1.cmdSingleRGB(false, e);
    try {
      const e = await this.deviceBase.sendData(t);
      return Gs$1.getSingleRGB(e);
    } catch (e) {
      return e;
    }
  }
  async setSpecialLighting(e) {
    const {
        direction: t,
        superResponse: r,
        speed: n,
        colors: s,
        mode: i,
        luminance: o,
        sleepDelay: a,
        staticColor: c,
      } = e,
      u = {
        ...{
          direction: t,
          superResponse: r,
          speed: n,
          mode: i,
          luminance: o,
          sleepDelay: a,
          colors: s,
          staticColor: c,
        },
        open: true,
      };
    this.light = u;
    const l = Gs$1.cmdSRGB(false, u);
    try {
      const e = await this.deviceBase.sendData(l);
      return Gs$1.getSpecialSingleRGB(e);
    } catch (e) {
      return e;
    }
  }
  async getSpecialLighting() {
    const e = Gs$1.cmdSRGB(true, this.light);
    try {
      const t = await this.deviceBase.sendData(e);
      return Gs$1.getSpecialSingleRGB(t);
    } catch (e) {
      return e;
    }
  }
  async setLightingSaturation(e) {
    const t = Gs$1.cmdRGBSaturation(false, e);
    try {
      return await this.deviceBase.sendData(t);
    } catch (e) {
      return e;
    }
  }
}