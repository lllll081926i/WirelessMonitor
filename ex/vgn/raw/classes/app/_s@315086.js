class _s {
  deviceBase;
  constructor(e) {
    this.deviceBase = e;
  }
  async appToBoot(e) {
    const t = Ms.getAppToBoot();
    console.log("appToBoot-protocol", t);
    const r = await this.deviceBase.sendData(t, e);
    return (console.log("appToBoot-result", r), r);
  }
  async bootToApp() {
    const e = Ms.getBootToApp();
    return await this.deviceBase.sendData(e);
  }
  async getValiDate() {
    const e = Ms.getValiDatePack();
    return 1 === (await this.deviceBase.sendData(e))[2];
  }
  async getFlash(e) {
    const t = Ms.getFlash(e);
    try {
      const e = await this.deviceBase.sendData(t);
      return 4095 !== e[2];
    } catch (e) {
      throw new Error(e);
    }
  }
  delay(e) {
    return new Promise((t) => {
      setTimeout(t, e);
    });
  }
  async upgrade(e, t, r = { toBootDelay: 6e3, toAppDelay: 3e3 }) {
    try {
      (console.log("upgradebin...", e, t), As.setUpgrading(!0));
      const i = new tn(this.deviceBase),
        n = await i.getDevicesInfo();
      (console.log("runModeVersion1", n.runModeVersion),
        t?.({
          current: 0,
          total: e.length,
          percentage: 0,
          updateStatus: "beforeToBoot",
        }),
        255 !== n.runModeVersion && (await this.appToBoot(1e4)),
        t?.({
          current: 0,
          total: e.length,
          percentage: 0,
          updateStatus: "afterToBoot",
        }),
        t?.({
          current: 0,
          total: e.length,
          percentage: 0,
          updateStatus: "beforeToBootDelay",
        }),
        await this.delay(r.toBootDelay),
        t?.({
          current: 0,
          total: e.length,
          percentage: 0,
          updateStatus: "afterToBootDelay",
        }),
        console.log("appToBoot end----"),
        As.setUpgradingAfterBoot(!0));
      const o = await this.deviceBase.getDevices({ isUpgrading: !0 });
      if (!o[0])
        return void t?.({
          current: 0,
          total: e.length,
          percentage: 0,
          updateStatus: "noDevice",
        });
      const { runModeVersion: s } = await i.getDevicesInfo();
      if ((console.log("runModeVersion2", s), 0 === s))
        throw new Error("Device is not in boot mode");
      const a = 56,
        c = e.length;
      for (let r = 0; r < c; r += a) {
        const i = c - r,
          n = Math.min(a, i),
          o = e.slice(r, r + n);
        if ((await this.getFlash({ address: r, data: o }), t)) {
          const e = Math.min(r + n, c);
          t({
            current: e,
            total: c,
            percentage: Math.floor((e / c) * 100),
            updateStatus: "isWriting",
          });
        }
      }
      const l = await this.getValiDate();
      if ((console.log("check", l), l)) {
        (t?.({
          current: 100,
          total: e.length,
          percentage: 100,
          updateStatus: "afterWrite",
        }),
          As.setUpgradingAfterBoot(!1),
          t?.({
            current: 100,
            total: e.length,
            percentage: 100,
            updateStatus: "beforeToApp",
          }),
          await this.bootToApp(),
          t?.({
            current: 100,
            total: e.length,
            percentage: 100,
            updateStatus: "AfterToApp",
          }),
          t?.({
            current: 100,
            total: e.length,
            percentage: 100,
            updateStatus: "beforeToAppDelay",
          }),
          await this.delay(r.toAppDelay),
          t?.({
            current: 100,
            total: e.length,
            percentage: 100,
            updateStatus: "AfterToAppDelay",
          }),
          As.setUpgrading(!1));
        const i = await this.deviceBase.getDevices({ isUpgrading: !0 });
        return (
          !!i[0] ||
          void t?.({
            current: 100,
            total: e.length,
            percentage: 100,
            updateStatus: "APPNoDevice",
          })
        );
      }
      throw new Error("Vali Failed");
    } catch (e) {
      throw (console.log("upgrade error", e), new Error(e));
    } finally {
      As.setUpgrading(false);
    }
  }
  resetUpgradeStatus() {
    (As.setUpgrading(false), As.setUpgradingAfterBoot(false));
  }
}