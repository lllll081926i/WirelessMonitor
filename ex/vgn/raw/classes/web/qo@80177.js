class qo {
  device = null;
  fileData = null;
  metadata = null;
  masterImage = null;
  slaveImage = null;
  fileStart = 0;
  currentPhase = "single";
  receivedData = null;
  canUpgrade = !1;
  phaseCompleted = !1;
  bootTransitionStarted = !1;
  progressTimer = null;
  responseDevices = [];
  runningPromise = null;
  needsMasterBootAuthorization = !1;
  deviceInfo = {
    updateStatus: 1,
    updateProgress: 0,
    isWired: !0,
    canUpgrade: !1,
  };
  async findDevice(e, t) {
    const A = await this.findAuthorizedDevice({ vendorId: e, productId: t });
    return (
      !!A &&
      (await this.openDevice(A),
      (this.device = A),
      (this.deviceInfo.isWired = !A.productName
        .toLowerCase()
        .includes("receiver")),
      !0)
    );
  }
  async validateBin(e) {
    if (!e) return !1;
    const t = this.toUint8Array(e);
    try {
      const e = (function (e) {
        const t = Wo(e),
          A = { offset: 0, metadata: t };
        if (0 === t.slaveAddress) return { master: A, slave: null };
        const i = t.slaveAddress,
          a = Wo(e, i);
        if (i + Mo + a.firmwareLength > e.length)
          throw new Error("从芯片固件数据不完整");
        return { master: A, slave: { offset: i, metadata: a } };
      })(t);
      return (
        (this.fileData = t),
        (this.masterImage = e.master),
        (this.slaveImage = e.slave),
        this.selectFirmwareImage(e.master, "single"),
        !0
      );
    } catch (A) {
      return (console.error("[鼠标升级] 固件解析失败", A), !1);
    }
  }
  firmwareUpdate(...e) {
    const t = this.parseFirmwareUpdateArgs(e);
    if (this.runningPromise) return this.runningPromise;
    if (this.needsMasterBootAuthorization) {
      const e = this.requireMetadata().bootDevice;
      let t;
      try {
        t = Oo().requestDevice({ filters: [e] });
      } catch {
        t = Promise.reject(new Xo());
      }
      return (
        (this.runningPromise = this.resumeMasterUpgrade(t).finally(() => {
          this.runningPromise = null;
        })),
        this.runningPromise
      );
    }
    return (
      (this.runningPromise = this.runFirmwareUpdate(t).finally(() => {
        this.runningPromise = null;
      })),
      this.runningPromise
    );
  }
  async runFirmwareUpdate(e) {
    if (!(await this.validateBin(e.buffer)))
      throw new Error("固件文件验证失败");
    return this.slaveImage
      ? this.runDualChipUpgrade(e)
      : this.runSingleChipUpgrade(e);
  }
  async runSingleChipUpgrade(e) {
    const t = this.requireMasterImage(),
      A =
        ((i = t.metadata),
        (a = e.vid),
        (s = e.pid),
        a === i.bootDevice.vendorId && s === i.bootDevice.productId
          ? "boot"
          : a === i.normalDevice.vendorId && s === i.normalDevice.productId
            ? "normal"
            : null);
    var i, a, s;
    if (!A) throw new Error("固件与当前鼠标 VID/PID 不匹配");
    try {
      return (
        this.selectFirmwareImage(t, "single"),
        await this.upgradeCurrentImage(A, t.metadata.normalDevice),
        !0
      );
    } catch (n) {
      return this.handleUpgradeFailure(n);
    }
  }
  async runDualChipUpgrade(e) {
    const t = this.requireMasterImage(),
      A = this.requireSlaveImage(),
      i = { vendorId: e.vid, productId: e.pid };
    try {
      (this.selectFirmwareImage(A, "slave"),
        (this.bootTransitionStarted = !1),
        await this.upgradeCurrentImage("normal", i),
        (this.device = null));
      const e = await this.waitForOpenableAuthorizedDevice(i, 1e4);
      if (!e) throw new Error("从芯片升级后设备未重新枚举");
      ((this.device = e),
        this.selectFirmwareImage(t, "master"),
        (this.bootTransitionStarted = !1));
      const a = this.matchesDeviceFilter(e, t.metadata.bootDevice)
        ? "boot"
        : "normal";
      return (await this.upgradeCurrentImage(a, i), !0);
    } catch (a) {
      if (a instanceof Xo) throw a;
      return this.handleUpgradeFailure(a);
    }
  }
  async resumeMasterUpgrade(e) {
    const t = this.requireMetadata().bootDevice;
    let A;
    try {
      A = await e;
    } catch {
      throw ((this.needsMasterBootAuthorization = !0), new Xo());
    }
    const i = this.selectDevice(A, t);
    if (!i) throw ((this.needsMasterBootAuthorization = !0), new Xo());
    this.needsMasterBootAuthorization = !1;
    try {
      return (
        await this.upgradeCurrentImage(
          "boot",
          this.requireMetadata().normalDevice,
          "deferred",
          i,
        ),
        !0
      );
    } catch (a) {
      return this.handleUpgradeFailure(a);
    }
  }
  async upgradeCurrentImage(
    e,
    t,
    A = (function (e) {
      return "master" === e ? "deferred" : "automatic";
    })(this.currentPhase),
    i = null,
  ) {
    ((this.phaseCompleted = !1),
      (this.canUpgrade = !1),
      (this.deviceInfo.canUpgrade = !1));
    const a = "master" === this.currentPhase && "deferred" === A && !i;
    a || this.setUpgradeState(1, Ko(this.currentPhase, 0));
    let s = i;
    if (
      (s ||
        "slave" === this.currentPhase ||
        (s = await this.findOpenableAuthorizedDevice(
          this.requireMetadata().bootDevice,
        )),
      !s && !this.bootTransitionStarted && "normal" === e)
    ) {
      const e = this.device ?? (await this.findOpenableAuthorizedDevice(t));
      if (!e) throw new Error("未找到正常模式鼠标");
      ((this.device = e),
        await this.enterBoot(),
        (this.bootTransitionStarted = !0),
        (this.device = null),
        await this.delay(3e3));
    }
    if (
      !s &&
      "deferred" === A &&
      ((s = await this.findOpenableAuthorizedDevice(
        this.requireMetadata().bootDevice,
      )),
      !s)
    )
      throw ((this.needsMasterBootAuthorization = !0), new Xo());
    if (
      (s ||
        (s = await this.getAuthorizedBootDevice(
          this.requireMetadata().bootDevice,
        )),
      !s)
    )
      throw new Error("未授权升级模式鼠标");
    (a && this.setUpgradeState(1, Ko(this.currentPhase, 0)),
      (this.device = s),
      await this.openDevice(s));
    const n = await this.findOpenableAuthorizedDevices(
      this.requireMetadata().bootDevice,
    );
    (n.includes(s) || n.unshift(s),
      this.readHidBuffer(n),
      await this.prepareBoot());
    if (!(await this.waitFor(() => this.canUpgrade, 6e3)))
      throw new Error("鼠标未进入可升级状态");
    (this.deviceInfo.isWired && this.startProgressTimer(),
      await this.deviceFwUpgrade());
    if (
      !(await this.waitFor(
        () => 0 === this.deviceInfo.updateStatus || this.phaseCompleted,
        18e4,
      )) ||
      !this.phaseCompleted
    )
      throw new Error("等待鼠标返回升级完成状态超时");
    (this.clearResponseListeners(), (this.bootTransitionStarted = !1));
  }
  selectFirmwareImage(e, t) {
    ((this.metadata = e.metadata),
      (this.fileStart = e.offset),
      (this.currentPhase = t),
      (this.phaseCompleted = !1),
      (this.receivedData = null));
  }
  requireMasterImage() {
    if (!this.masterImage) throw new Error("主芯片固件尚未验证");
    return this.masterImage;
  }
  requireSlaveImage() {
    if (!this.slaveImage) throw new Error("从芯片固件不存在");
    return this.slaveImage;
  }
  handleUpgradeFailure(e) {
    return (
      this.clearProgressTimer(),
      this.clearResponseListeners(),
      (this.bootTransitionStarted = !1),
      (this.needsMasterBootAuthorization = !1),
      this.setUpgradeState(0, 0),
      console.error("[鼠标升级] 固件升级失败", e),
      !1
    );
  }
  parseFirmwareUpdateArgs(e) {
    if (1 === e.length) {
      const t = this.requireMetadata();
      return {
        vid: t.normalDevice.vendorId,
        pid: t.normalDevice.productId,
        buffer: e[0],
      };
    }
    return { vid: Number(e[0]), pid: Number(e[1]), buffer: e[2] };
  }
  requireMetadata() {
    if (!this.metadata) throw new Error("固件文件尚未验证");
    return this.metadata;
  }
  toUint8Array(e) {
    return e instanceof Uint8Array ? e : new Uint8Array(e);
  }
  async enterBoot() {
    const e = this.getFileDataSlice(jo, 64);
    await this.sendCommand(e.slice(2, 2 + (e[0] ?? 0)), (e[1] ?? 0) > 0);
  }
  async prepareBoot() {
    const e = this.getFileDataSlice(Yo, 64);
    await this.sendCommand(e.slice(2, 2 + (e[0] ?? 0)), (e[1] ?? 0) > 0);
  }
  async deviceFwUpgrade() {
    const e = this.requireMetadata(),
      t = this.getFileDataSlice(Zo, 64),
      A = t[0] ?? 0,
      i = (t[1] ?? 0) > 0;
    let a =
        ((t[7] ?? 0) << 24) |
        ((t[8] ?? 0) << 16) |
        ((t[9] ?? 0) << 8) |
        (t[10] ?? 0),
      s = Mo;
    const n = Math.ceil(e.firmwareLength / 32),
      o = new Uint8Array(49).fill(255);
    (o.fill(0, 0, 17), (o[0] = t[2] ?? 0), (o[1] = 177));
    for (let r = 0; r < n; r++) {
      const t = e.firmwareLength - 32 * r,
        l = Math.min(t, 32);
      ((o[2] = t <= 32 ? 193 : 192),
        (o[3] = l),
        (o[4] = 0),
        (o[5] = (a >>> 24) & 255),
        (o[6] = (a >>> 16) & 255),
        (o[7] = (a >>> 8) & 255),
        (o[8] = 255 & a),
        o.fill(255, 17),
        o.set(this.getFileDataSlice(s, l), 17),
        await this.sendCommand(o.slice(0, A), i),
        "single" === this.currentPhase
          ? await this.waitForPacketAck(o)
          : await this.delay(14),
        this.deviceInfo.isWired && this.setUpgradeProgress(No(r + 1, n)),
        (s += l),
        (a += l));
    }
  }
  async waitForPacketAck(e) {
    for (
      let t = 0;
      t < 5 &&
      (!this.receivedData ||
        e[6] !== this.receivedData[5] ||
        e[7] !== this.receivedData[6] ||
        e[8] !== this.receivedData[7]);
      t++
    )
      await this.delay(3);
    await this.delay(5);
  }
  async sendCommand(e, t) {
    if (!this.device) throw new Error("HID 设备未打开");
    (await this.openDevice(this.device),
      t
        ? await this.device.sendFeatureReport(e[0] ?? 0, e.slice(1))
        : await this.device.sendReport(e[0] ?? 0, e.slice(1)));
  }
  readHidBuffer(e) {
    (this.clearResponseListeners(),
      (this.responseDevices = (function (e) {
        const t = e.filter((e) =>
          e.collections.some((e) => (e.inputReports?.length ?? 0) > 0),
        );
        return t.length > 0 ? t : e;
      })(e)));
    const t = (e) => {
      const t = new Uint8Array(e.data.buffer);
      ((this.receivedData = t),
        91 === t[0] &&
          181 === t[1] &&
          (1 === t[3] &&
            ((this.canUpgrade = !0),
            (this.deviceInfo.canUpgrade = !0),
            this.setUpgradeState(1, Ko(this.currentPhase, 0))),
          3 === t[2] && this.setUpgradeProgress(t[3] ?? 0),
          136 === t[2] &&
            (this.clearProgressTimer(),
            (this.phaseCompleted = !0),
            "slave" === this.currentPhase
              ? this.setUpgradeState(1, 99)
              : this.setUpgradeState(2, 100),
            this.clearResponseListeners())),
        90 === t[0] &&
          165 === t[1] &&
          (this.clearProgressTimer(),
          this.setUpgradeState(0, 0),
          this.clearResponseListeners()));
    };
    for (const A of this.responseDevices) A.oninputreport = t;
  }
  clearResponseListeners() {
    for (const e of this.responseDevices) e.oninputreport = null;
    this.responseDevices = [];
  }
  getFileDataSlice(e, t) {
    if (!this.fileData) throw new Error("固件文件尚未加载");
    return this.fileData.slice(this.fileStart + e, this.fileStart + e + t);
  }
  matchesDeviceFilter(e, t) {
    return e.vendorId === t.vendorId && e.productId === t.productId;
  }
  async findAuthorizedDevices(e) {
    return (await Oo().getDevices()).filter(
      (t) => t.vendorId === e.vendorId && t.productId === e.productId,
    );
  }
  async findAuthorizedDevice(e) {
    return this.selectDevice(await this.findAuthorizedDevices(e), e);
  }
  async findOpenableAuthorizedDevices(e) {
    const t = await this.findAuthorizedDevices(e),
      A = [];
    for (const i of t)
      try {
        (await this.openDevice(i), A.push(i));
      } catch {}
    return A;
  }
  async findOpenableAuthorizedDevice(e) {
    const t = await this.findAuthorizedDevice(e);
    if (!t) return null;
    try {
      return (await this.openDevice(t), t);
    } catch {
      return null;
    }
  }
  async waitForOpenableAuthorizedDevice(e, t) {
    const A = Date.now();
    for (; Date.now() - A < t;) {
      const t = await this.findOpenableAuthorizedDevice(e);
      if (t) return t;
      await this.delay(250);
    }
    return null;
  }
  async getAuthorizedBootDevice(e) {
    const t = await this.findOpenableAuthorizedDevice(e);
    if (t) return t;
    const A = await Oo().requestDevice({ filters: [e] }),
      i = this.selectDevice(A, e);
    return i ? (await this.openDevice(i), i) : null;
  }
  selectDevice(e, t) {
    const A = e.filter(
      (e) => e.vendorId === t.vendorId && e.productId === t.productId,
    );
    return (
      A.find(Lo) ??
      A.find((e) =>
        e.collections.some(
          (e) =>
            (e.inputReports?.length ?? 0) > 0 &&
            (e.outputReports?.length ?? 0) > 0,
        ),
      ) ??
      A[0] ??
      null
    );
  }
  async openDevice(e) {
    e.opened || (await e.open());
  }
  setUpgradeState(e, t) {
    ((this.deviceInfo.updateStatus = e), (this.deviceInfo.updateProgress = t));
    const A = xe().upgrade;
    ((A.updateStatus = e), (A.updateProgress = t));
  }
  setUpgradeProgress(e) {
    const t = Ko(this.currentPhase, e);
    this.setAbsoluteUpgradeProgress(t);
  }
  setAbsoluteUpgradeProgress(e) {
    const t = Math.max(
      this.deviceInfo.updateProgress,
      Math.min(99, Math.round(e)),
    );
    ((this.deviceInfo.updateProgress = t), (xe().upgrade.updateProgress = t));
  }
  startProgressTimer() {
    this.clearProgressTimer();
    this.progressTimer = setInterval(() => {
      1 === this.deviceInfo.updateStatus
        ? this.setAbsoluteUpgradeProgress(
            Math.min(99, this.deviceInfo.updateProgress + 1),
          )
        : this.clearProgressTimer();
    }, 1200);
  }
  clearProgressTimer() {
    this.progressTimer &&
      (clearInterval(this.progressTimer), (this.progressTimer = null));
  }
  async waitFor(e, t) {
    const A = Date.now();
    for (; Date.now() - A < t;) {
      if (e()) return !0;
      await this.delay(100);
    }
    return e();
  }
  delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
}