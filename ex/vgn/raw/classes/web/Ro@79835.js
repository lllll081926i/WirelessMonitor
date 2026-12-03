class Ro {
  deviceInfo;
  keyboard;
  keyboardV2;
  vid;
  pid;
  needsKeyboardV2BootAuthorization = !1;
  constructor() {
    this.deviceInfo = { updateStatus: 1, updateProgress: 0, isWired: !0 };
  }
  async validateBin() {
    return (await this.delay(1e3), !0);
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  getKeyboardV2BootDeviceFilters() {
    const e = [{ vendorId: this.vid, productId: this.pid }];
    return (
      e.some((e) => 7334 === e.vendorId && 1332 === e.productId) ||
        e.push({ vendorId: 7334, productId: 1332 }),
      e
    );
  }
  getKeyboardV2BootOnlyDeviceFilters() {
    return [{ vendorId: 7334, productId: 1332 }];
  }
  shouldPreAuthorizeKeyboardV2BootDevice() {
    return 14621 === this.vid && 8194 === this.pid;
  }
  isKeyboardV2BootDevice() {
    return 7334 === this.vid && 1332 === this.pid;
  }
  isKeyboardV2UpgradeDevice() {
    return (
      (7334 === this.vid && [259, 260, 261, 1332].includes(this.pid)) ||
      (14621 === this.vid && 8194 === this.pid)
    );
  }
  findTargetDevice(e, t) {
    return e.find((e) =>
      t.some((t) => e.vendorId === t.vendorId && e.productId === t.productId),
    );
  }
  async requestHidDevice(e) {
    const t = navigator.hid;
    if (!t?.requestDevice) throw new Error("当前浏览器不支持 WebHID 设备授权");
    await this.delay(3e3);
    const A = await t.requestDevice({ filters: e });
    if (!A || 0 === A.length) throw new Error("用户未授权 Boot 模式设备");
  }
  async ensureHidDeviceAuthorized(e, t) {
    const A = await e.getDevices();
    this.findTargetDevice(A, t) || (await this.requestHidDevice(t));
  }
  async getAuthorizedDevice(e, t) {
    let A = await e.getDevices(),
      i = this.findTargetDevice(A, t);
    if (i) return i;
    if (
      (await this.requestHidDevice(t),
      (A = await e.getDevices()),
      (i = this.findTargetDevice(A, t)),
      !i)
    )
      throw new Error("未找到已授权的 Boot 模式设备");
    return i;
  }
  isBootAuthorizationGestureError(e) {
    const t = String(e?.message ?? "");
    return "SecurityError" === e?.name && t.includes("requestDevice");
  }
  async findDevice(e, t) {
    if (
      (xe().setDeviceInfoSingle("isWired", !0),
      (this.vid = e),
      (this.pid = t),
      (9642 == this.vid && 4097 == this.pid) ||
        (7331 == this.vid && 518 == this.pid))
    ) {
      this.keyboard = new Ce({
        configs: [
          {
            vendorId: this.vid,
            productId: this.vid,
            usagePage: 65440,
            usage: 1,
          },
        ],
        usage: 1,
        usagePage: 65440,
      });
      const e = (await this.keyboard.getDevices()).find(
        (e) => e.vendorId === this.vid && e.productId === this.pid,
      );
      if (!e) return !1;
      const { id: t } = e;
      await this.keyboard.init(t);
    } else if (this.isKeyboardV2UpgradeDevice()) {
      this.keyboardV2 = new De({
        configs: [
          {
            vendorId: this.vid,
            productId: this.pid,
            usagePage: 65456,
            usage: 1,
          },
        ],
        usage: 1,
        usagePage: 65456,
      });
      const e = (await this.keyboardV2.getDevices()).find(
        (e) => e.vendorId === this.vid && e.productId === this.pid,
      );
      if (!e) return !1;
      const { id: t } = e;
      await this.keyboardV2.init(t);
    }
  }
  async firmwareUpdate(...e) {
    const t = "number" == typeof e[0] ? e[2] : e[0];
    if (!t || 0 === t.byteLength) throw new Error("无效固件 buffer");
    if (
      (9642 == this.vid && 4097 == this.pid) ||
      (7331 == this.vid && 518 == this.pid)
    ) {
      const e = t instanceof Uint8Array ? t.slice().buffer : t;
      try {
        if (9642 == this.vid && 4097 == this.pid) {
          ((this.deviceInfo.updateStatus = 1),
            (this.deviceInfo.updateProgress = 0),
            (xe().upgrade.updateStatus = 1),
            (xe().upgrade.updateProgress = 0),
            await this.keyboard.toBoot());
          const e = [
              { vendorId: 9642, productId: 518 },
              { vendorId: 7331, productId: 518 },
            ],
            t = new Ce({
              configs: e.map((e) => ({ ...e, usagePage: 65440, usage: 1 })),
              usage: 1,
              usagePage: 65440,
            }),
            A = await this.getAuthorizedDevice(t, e),
            { id: i } = A;
          (await t.init(i), (this.keyboard = t));
        }
        ((xe().upgrade.updateStatus = 1), (xe().upgrade.updateProgress = 0));
        let t = !1;
        const i = (e) => {
            if (t) return;
            if (0 === e.current && this.deviceInfo.updateProgress > 0) return;
            const A = e.total > 0 ? Math.round((e.current / e.total) * 100) : 0;
            ((this.deviceInfo.updateProgress = A),
              (xe().upgrade.updateProgress = A));
          },
          a = await this.keyboard.updateBin(e, i);
        if (((t = !0), a?.success)) {
          try {
            const e = await navigator.hid.getDevices();
            for (const t of e)
              !t.opened ||
                (9642 !== t.vendorId && 7331 !== t.vendorId) ||
                (await t.close());
          } catch (A) {
            console.warn("关闭原生设备失败:", A);
          }
          ((this.deviceInfo.updateStatus = 2),
            (this.deviceInfo.updateProgress = 100),
            (xe().upgrade.updateStatus = 2),
            (xe().upgrade.updateProgress = 100));
        } else
          (console.error("固件升级失败:", a),
            (this.deviceInfo.updateStatus = 0),
            (this.deviceInfo.updateProgress = 0));
        return a;
      } catch (i) {
        throw (
          console.error("固件升级失败:", i),
          (this.deviceInfo.updateStatus = 0),
          (this.deviceInfo.updateProgress = 0),
          i
        );
      } finally {
        ((this.deviceInfo.updateStatus = 0),
          (this.deviceInfo.updateProgress = 0));
      }
    } else if (this.isKeyboardV2UpgradeDevice())
      try {
        ((this.deviceInfo.updateStatus = 1),
          (this.deviceInfo.updateProgress = 0),
          (xe().upgrade.updateStatus = 1),
          (xe().upgrade.updateProgress = 0));
        const e = this.getKeyboardV2BootDeviceFilters();
        if (
          !this.isKeyboardV2BootDevice() &&
          !this.needsKeyboardV2BootAuthorization
        ) {
          if (!(await this.keyboardV2.appToBoot()))
            throw new Error("无法切换到 Bootloader 模式");
          this.shouldPreAuthorizeKeyboardV2BootDevice()
            ? (await this.ensureHidDeviceAuthorized(
                this.keyboardV2,
                this.getKeyboardV2BootOnlyDeviceFilters(),
              ),
              await this.delay(6e3))
            : await this.delay(6e3);
        }
        this.needsKeyboardV2BootAuthorization &&
          (await this.ensureHidDeviceAuthorized(this.keyboardV2, e));
        const A = await this.getAuthorizedDevice(this.keyboardV2, e);
        this.needsKeyboardV2BootAuthorization = !1;
        const { id: i } = A;
        await this.keyboardV2.init(i);
        const a = new Uint8Array(t),
          s = (e) => {
            void 0 !== e.percentage
              ? ((this.deviceInfo.updateProgress = e.percentage),
                (xe().upgrade.updateProgress = e.percentage),
                100 === e.percentage &&
                  ((this.deviceInfo.updateStatus = 2),
                  (xe().upgrade.updateStatus = 2)))
              : console.warn("回调数据中缺少 percentage 属性:", e);
          };
        (await this.keyboardV2.upgrade(a, s))
          ? (await this.keyboardV2.bootToApp(),
            (this.deviceInfo.updateStatus = 2),
            (this.deviceInfo.updateProgress = 100),
            (xe().upgrade.updateStatus = 2),
            (xe().upgrade.updateProgress = 100))
          : ((this.deviceInfo.updateStatus = 0),
            (this.deviceInfo.updateProgress = 0),
            (xe().upgrade.updateStatus = 0),
            (xe().upgrade.updateProgress = 0));
      } catch (i) {
        throw (
          this.isBootAuthorizationGestureError(i) &&
            (this.needsKeyboardV2BootAuthorization = !0),
          (this.deviceInfo.updateStatus = 0),
          (this.deviceInfo.updateProgress = 0),
          (xe().upgrade.updateStatus = 0),
          (xe().upgrade.updateProgress = 0),
          i
        );
      } finally {
        ((this.deviceInfo.updateStatus = 0),
          (this.deviceInfo.updateProgress = 0));
      }
  }
}