class So {
  device;
  deviceInfo;
  keyboard;
  keyData;
  supportsDisplay;
  isExpectedRestart = !1;
  disconnectHandler = this.handleDisconnect.bind(this);
  suspendDeviceInfoSync = !1;
  constructor(e, t = !1, A = !1) {
    ((this.device = e), (this.suspendDeviceInfoSync = A));
    const i = t ? { connectType: ae.Wireless8K } : void 0;
    this.keyboard = new se(this.device, i);
    const a = this.device.productId;
    let s = !0,
      n = !0;
    [8203, 10755, 10762, 8220].includes(a)
      ? ((s = !1), (n = !1))
      : [8204, 10756].includes(a) && (n = !1);
    let o = yo;
    8203 === a ||
    10755 === a ||
    10762 === a ||
    8220 === a ||
    8213 === a ||
    10758 === a ||
    8216 === a ||
    10760 === a
      ? (o = vo)
      : (8204 !== a && 10756 !== a) || (o = yo);
    const r = [8213, 10758].includes(a),
      l = [8216, 10760].includes(a),
      c =
        10755 === a || 10756 === a || 10758 === a || 10762 === a || 10760 === a;
    ((this.keyData = l ? Io : r ? Do : Eo),
      (this.supportsDisplay = [8203, 10755, 8204, 10756, 10762, 8220].includes(
        a,
      )));
    const d = this.supportsDisplay
        ? [8220, 10762].includes(a)
          ? "VGN V98Pro V4 TIMI"
          : "VGN V98Pro V4"
        : r
          ? "VGN V87Pro V2"
          : l
            ? "VGN V108Pro"
            : this.device.productName,
      g = this.supportsDisplay
        ? "https://cdn.vgnclub.com/guide/vgn-v98ProV4.pdf"
        : r
          ? "https://cdn.vgnclub.com/guide/vgn-v87ProV2.pdf"
          : "";
    ((this.deviceInfo = {
      battery: null,
      baseInfo: { appVersion: "V1.0.0" },
      fn1: [],
      fn2: [],
      fn3: [],
      isWired: !c,
      dongle: c,
      deviceOpen: !1,
      productName: d,
      sleepList: fo,
      debounceModeList: po,
      info: { vid: this.device.vendorId, pid: this.device.productId },
      support: { mainLight: !0, decorateLight: s, logoLight: n },
      macros: [],
      performance: { osMode: !1 },
      profile: 0,
      profileList: [
        { value: 0, name: "profileName.default1" },
        { value: 1, name: "profileName.default2" },
        { value: 2, name: "profileName.default3" },
      ],
      level: 0,
      lightInfo: {
        mode: 0,
        chroma: !1,
        speed: 0,
        luminance: 0,
        direction: !1,
        staticColor: 0,
        dynamicColor: "#FF0000",
      },
      logoLight: {
        mode: 0,
        color: "#000000",
        chroma: !1,
        luminance: 4,
        speed: 1,
      },
      decorateLight: {
        mode: 0,
        color: "#000000",
        chroma: !1,
        luminance: 4,
        speed: 1,
      },
      dynamicLight: r ? ho : uo,
      decorateDynamicLight: bo,
      logoDynamicLight: mo,
      customLighting: [],
      displayProfile: { width: 0, height: 0 },
      advancedKey: [],
      rateList: o,
      dynamicImage: { fps: 0, frames: [], time: 0 },
      staticImage: [],
      gifFrames: { fps: 0, frames: [], time: 0 },
      isSleep: !1,
      groupsImage: "https://cdn.vgnclub.com/guide/vgn-qq.png",
      manualPath: g,
    }),
      this.initEventListeners(),
      navigator.hid.addEventListener("disconnect", this.disconnectHandler));
  }
  initEventListeners() {
    (this.keyboard.on("battery-change", (e) => {
      (this.setBattery(e), this.syncDeviceInfo());
    }),
      this.keyboard.on("system-change", async (e) => {
        this.deviceInfo.performance.osMode = e === ne.MacOS;
        try {
          (await this.fetchAllFnLayers(), await this.getAdvancedKey());
        } catch (t) {
          console.error("[SDK Event] 系统切换后重载数据失败:", t);
        }
        this.syncDeviceInfo();
      }),
      this.keyboard.on("function-status-change", async (e) => {
        ((this.deviceInfo.performance.lockWin = e.winKeyLocked),
          this.syncDeviceInfo());
      }),
      this.keyboard.on("profile-change", (e) => {
        ((this.deviceInfo.profile = e), this.syncDeviceInfo());
      }),
      this.keyboard.on("device-dongle-connect-change", (e) => {
        (e
          ? ((this.deviceInfo.deviceOpen = !0), (this.deviceInfo.isSleep = !1))
          : ((this.deviceInfo.deviceOpen = !1), (this.deviceInfo.isSleep = !0)),
          this.syncDeviceInfo());
      }),
      this.keyboard.on("lighting-effect-change", (e) => {
        let t;
        if (
          (e.lightType === oe.Main
            ? (t = this.deviceInfo.lightInfo)
            : e.lightType === oe.Side
              ? (t = this.deviceInfo.decorateLight)
              : e.lightType === oe.Logo && (t = this.deviceInfo.logoLight),
          t)
        ) {
          switch (e.changeType) {
            case "effectId":
              t.mode = e.effectId;
              break;
            case "brightness":
              t.luminance = Math.round(e.brightness / 5);
              break;
            case "speed":
              t.speed = e.speed;
              break;
            case "color":
              if (((t.chroma = 7 === e.colorIndex), 7 !== e.colorIndex)) {
                const A = this.rgbToHex(e.color);
                e.lightType === oe.Main ? (t.staticColor = A) : (t.color = A);
              }
          }
          this.syncDeviceInfo();
        }
      }));
  }
  handleDisconnect(e) {
    const t = e.device;
    t.vendorId !== this.deviceInfo.info.vid ||
      t.productId !== this.deviceInfo.info.pid ||
      this.isExpectedRestart ||
      xe().disconnectDevice();
  }
  syncDeviceInfo() {
    this.suspendDeviceInfoSync ||
      xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  setBattery(e) {
    const t = "number" == typeof e ? e : e?.level;
    this.deviceInfo.battery = Number.isFinite(Number(t)) ? Number(t) : null;
  }
  async setDeviceAllData(e) {
    const t = e || {},
      A = [],
      i = t.performance || {},
      a = this.hasConfigTargetProfile(t),
      s = this.getConfigTargetProfile(t),
      n = this.deviceInfo.profile || 0,
      o = a && s !== n,
      r = o ? this.snapshotProfileRuntimeState() : null;
    this.suspendDeviceInfoSync = !0;
    const l = async (e, t, i) => {
      if (t)
        try {
          (await i(), A.push({ module: e, success: !0 }));
        } catch (a) {
          A.push({
            module: e,
            success: !1,
            error: this.getConfigErrorMessage(a),
          });
        }
      else A.push({ module: e, success: !0, skipped: !0 });
    };
    try {
      (o && (await this.switchProfileForConfigWrite(s)),
        (this.deviceInfo.profile = s),
        await l("lightInfo", this.hasOwn(t, "lightInfo"), async () => {
          await this.setLightingConfig(t.lightInfo, 0);
        }),
        await l(
          "decorateLight",
          this.hasOwn(t, "decorateLight") &&
            !!this.deviceInfo.support.decorateLight,
          async () => {
            await this.setLightingConfig(t.decorateLight, 1);
          },
        ),
        await l(
          "logoLight",
          this.hasOwn(t, "logoLight") && !!this.deviceInfo.support.logoLight,
          async () => {
            await this.setLightingConfig(t.logoLight, 2);
          },
        ),
        await l("performance", this.hasOwn(t, "performance"), async () => {
          await this.setPerformanceConfig(i);
        }),
        await l(
          "keyMatrix",
          xo.some((e) => this.hasOwn(t, e)),
          async () => {
            await this.setKeyMatrixConfig({
              fn1: t.fn1,
              fn2: t.fn2,
              fn3: t.fn3,
            });
          },
        ),
        await l("advancedKey", this.hasOwn(t, "advancedKey"), async () => {
          await this.setAdvancedKeysConfig(t.advancedKey || []);
        }),
        await l(
          "customLighting",
          this.hasOwn(t, "customLighting"),
          async () => {
            await this.setCustomLightingConfig(t.customLighting || []);
          },
        ),
        await l("macros", this.hasOwn(t, "macros"), async () => {
          await this.setMacroConfig(t.macros || []);
        }),
        await l(
          "staticImage",
          this.supportsDisplay && this.hasOwn(t, "staticImage"),
          async () => {
            await this.setStaticImageConfig(t.staticImage || []);
          },
        ),
        await l(
          "dynamicImage",
          this.supportsDisplay && this.hasOwn(t, "dynamicImage"),
          async () => {
            await this.setDynamicImageConfig(t.dynamicImage || {});
          },
        ));
      const e =
        this.hasOwn(i, "reportingRate") &&
        void 0 !== i.reportingRate &&
        null !== i.reportingRate;
      return (
        await this.refreshAppliedDeviceInfo(t),
        await l("reportingRate", e, async () => {
          await this.setReportingRate(i.reportingRate);
        }),
        { success: A.every((e) => e.success), results: A }
      );
    } finally {
      if (o)
        try {
          await this.switchProfileForConfigWrite(n);
        } finally {
          this.restoreProfileRuntimeState(r);
        }
      else this.deviceInfo.profile = s;
      ((this.suspendDeviceInfoSync = !1), o || this.syncDeviceInfo());
    }
  }
  async setLightingConfig(e, t = 0) {
    e &&
      (await this.setLighting({
        lightType: t,
        mode: e.mode,
        speed: e.speed,
        luminance: e.luminance,
        color: e.staticColor || e.color,
        colorIndex: void 0 === e.chroma ? e.colorIndex : e.chroma ? 7 : 0,
      }));
  }
  async setPerformanceConfig(e) {
    e &&
      (this.hasOwn(e, "osMode") && (await this.setOsMode(!!e.osMode)),
      this.hasOwn(e, "lockWin") && (await this.setLockWin(!!e.lockWin)),
      this.hasOwn(e, "sleepDelay")
        ? await this.setDormancy(e.sleepDelay)
        : this.hasOwn(e, "sleepTime") && (await this.setDormancy(e.sleepTime)),
      this.hasOwn(e, "debounceMode") &&
        (await this.setDebounceMode(e.debounceMode)),
      this.hasOwn(e, "keyShake")
        ? await this.keyShake(e.keyShake)
        : this.hasOwn(e, "debounceTime") &&
          (await this.keyShake(e.debounceTime)),
      this.hasOwn(e, "lowPower") && (await this.setLowPower(!!e.lowPower)));
  }
  async setKeyMatrixConfig(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      A = [];
    (await this.resetAdvancedKeyBindings(),
      xo.forEach((i) => {
        const a = e[i];
        if (!Array.isArray(a)) return;
        const s = this.ensureByKeyLayer(i, a),
          n = s.map((e) => ({
            id: e.index,
            keycode: this.getKeyMatrixHardwareValue(e),
          }));
        (A.push(
          this.keyboard.remapping.setKeymaps({
            layer: this.getByLayerType(i),
            system: t,
            keycaps: n,
          }),
        ),
          (this.deviceInfo[i] = s));
      }),
      await Promise.all(A),
      (this.deviceInfo.advancedKey = []),
      this.syncDeviceInfo());
  }
  async setAdvancedKeysConfig(e) {
    const t = Array.isArray(e) ? ee.cloneDeep(e) : [],
      A = new Set(),
      i = new Set();
    await this.resetAdvancedKeyBindings();
    for (const a of t) {
      const e = `${a?.keyType || a?.type || ""}`.toUpperCase();
      if (e)
        if ("SOCD" === e) {
          const e = this.pickNumber(a.key1Index, a.keyIndex),
            t = this.pickNumber(a.key2Index);
          if (void 0 === e || void 0 === t) continue;
          const i = this.getAdvancedPairKey(e, t);
          if (A.has(i)) continue;
          A.add(i);
          const s = this.pickNumber(
              a.key1,
              a.pos1,
              a.keyValue,
              this.getBaseKeyInfo(e).keyValue,
            ),
            n = this.pickNumber(
              a.key2,
              a.pos2,
              this.getBaseKeyInfo(t).keyValue,
            );
          if (void 0 === s || void 0 === n) continue;
          await this.setSocd({ mode: a.mode ?? 0, key1: s, key2: n });
        } else if ("MT" === e) {
          const e = this.pickNumber(a.keyIndex, a.index),
            t = this.pickNumber(a.dks1, a.holdKeycode, a.key1),
            A = this.pickNumber(a.dks2, a.clickKeycode, a.key2);
          if (void 0 === e || void 0 === t || void 0 === A) continue;
          await this.setMt({ keyIndex: e, dks1: t, dks2: A, delay: a.delay });
        } else if ("TGL" === e) {
          const e = this.pickNumber(a.keyIndex, a.index),
            t = this.pickNumber(a.dks, a.keycode, a.value);
          if (void 0 === e || void 0 === t) continue;
          await this.setTGL({ keyIndex: e, dks: t, delay: a.delay });
        } else if ("END" === e) {
          const e = this.pickNumber(a.keyIndex, a.index),
            t = this.pickNumber(a.dks, a.keycode, a.value);
          if (void 0 === e || void 0 === t) continue;
          await this.setEnd({ keyIndex: e, dks: t });
        } else i.add(e);
    }
    if (i.size > 0)
      throw new Error(
        `Unsupported advanced key type: ${Array.from(i).join(", ")}`,
      );
  }
  async setCustomLightingConfig(e) {
    const t =
        Array.isArray(e) && e.length > 0
          ? e
          : this.keyData.map((e) => ({
              index: e.index,
              name: e.name,
              keyValue: e.value,
              r: 0,
              g: 0,
              b: 0,
            })),
      A = t
        .map((e) => {
          const t = this.pickNumber(e.index, e.id);
          return void 0 === t
            ? null
            : {
                id: t,
                color: {
                  r: this.clampByte(e.r ?? e.color?.r),
                  g: this.clampByte(e.g ?? e.color?.g),
                  b: this.clampByte(e.b ?? e.color?.b),
                },
              };
        })
        .filter(Boolean);
    0 !== A.length &&
      (await this.keyboard.lighting.setCustomMainLight(A),
      (this.deviceInfo.customLighting = t.map((e, t) => {
        const A = this.keyData.find((t) => t.index === (e.index ?? e.id));
        return {
          ...e,
          index: e.index ?? e.id ?? t,
          name: e.name ?? A?.name,
          keyValue: e.keyValue ?? A?.value,
          r: this.clampByte(e.r ?? e.color?.r),
          g: this.clampByte(e.g ?? e.color?.g),
          b: this.clampByte(e.b ?? e.color?.b),
        };
      })),
      this.syncDeviceInfo());
  }
  async setMacroConfig(e) {
    (await this.setMacro(e || []),
      (this.deviceInfo.macros = ee.cloneDeep(e || [])),
      this.syncDeviceInfo());
  }
  async setStaticImageConfig(e, t = 0) {
    if (!this.supportsDisplay) return;
    if (!Array.isArray(e) || 0 === e.length) return;
    if (!(await this.writeStaticImagePixelData(e, t)))
      throw new Error("write static image failed");
  }
  async setDynamicImageConfig(e, t = 0) {
    if (!this.supportsDisplay) return;
    if (!e || !Array.isArray(e.frames) || 0 === e.frames.length) return;
    if (!(await this.writeDynamicImagePixelData(e, t)))
      throw new Error("write dynamic image failed");
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async getDeviceInfo() {
    const e = await this.keyboard.getBatteryStatus();
    return (
      this.setBattery(e),
      { isWired: this.deviceInfo.isWired, battery: this.deviceInfo.battery }
    );
  }
  async getDeviceAllData() {
    const e = await this.keyboard.getFirmwareVersion(),
      t = await this.keyboard.getOsMode(),
      A = await this.keyboard.getWinKeyLock(),
      i = await this.keyboard.getBatteryStatus(),
      a = await this.keyboard.getSleepTime(),
      s = await this.keyboard.getDebounceMode(),
      n = await this.keyboard.getDebounceTime(),
      o = await this.keyboard.profile.getProfile(),
      r = await this.keyboard.getLowPowerModeEnabled(),
      l = await this.keyboard.getPollingRate();
    ((this.deviceInfo.profile = o),
      (this.deviceInfo.performance.reportingRate = l),
      (this.deviceInfo.performance.debounceMode = s),
      (this.deviceInfo.performance.keyShake = n),
      (this.deviceInfo.performance.sleepDelay = a),
      this.setBattery(i),
      (this.deviceInfo.performance.lockWin = A),
      (this.deviceInfo.performance.osMode = t === ne.MacOS),
      (this.deviceInfo.performance.lowPower = r));
    const c = e.rawValue.toString(16).padStart(4, "0");
    (parseInt(c.slice(0, 2), 16),
      parseInt(c.slice(2, 3), 16),
      parseInt(c.slice(3, 4), 16));
    const d = `${parseInt(c.slice(0, 2), 16)}.${parseInt(c.slice(2, 3), 16)}.${parseInt(c.slice(3, 4), 16)}`,
      g = [8213, 10758].includes(this.deviceInfo.info.pid),
      u = [8204, 10756].includes(this.deviceInfo.info.pid);
    if (
      ((this.deviceInfo.baseInfo.appVersion =
        (g && "19.2.0" === d) || (u && "16.2.0" === d) ? "1.1.3" : d),
      await this.fetchAllFnLayers(),
      await this.getAdvancedKey(),
      await this.getCustomKeyColors(),
      this.supportsDisplay)
    ) {
      const e = await this.keyboard.display.getProfile();
      ((this.deviceInfo.displayProfile.width = e.displaySize.w),
        (this.deviceInfo.displayProfile.height = e.displaySize.h),
        await this.readDynamicImagePixelData());
    }
    (await this.getLighting(), this.syncDeviceInfo());
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async factoryDataReset() {
    const e = this.deviceInfo.dongle;
    try {
      await this.keyboard.resetKeyboard();
    } catch (A) {
      const t = A instanceof Error ? A.message : String(A),
        i = /(命令超时|command timeout|disconnect|device.*closed)/i.test(t);
      if (!this.deviceInfo.dongle && i) return !0;
      if (!e || !i) return (console.error("[SDK] 恢复出厂设置失败:", A), !1);
    }
    if (!e) return !0;
    let t;
    for (let i = 0; i < 3; i++) {
      await this.delay(1e3);
      try {
        return (await this.getDeviceAllData(), !0);
      } catch (A) {
        t = A;
      }
    }
    return (console.error("[SDK] 无线恢复出厂设置后设备未恢复:", t), !1);
  }
  async setOsMode(e) {
    const t = e ? ne.MacOS : ne.Windows;
    try {
      (await this.keyboard.changeOsMode(t),
        (this.deviceInfo.performance.osMode = e),
        await this.fetchAllFnLayers(),
        await this.getAdvancedKey(),
        this.syncDeviceInfo());
    } catch (A) {
      console.error("[SDK] 软件切换系统模式失败:", A);
    }
  }
  async setLockWin(e) {
    (await this.keyboard.setWinKeyLock(e),
      (this.deviceInfo.performance.lockWin = e),
      this.syncDeviceInfo());
  }
  async setDormancy(e) {
    (await this.keyboard.setSleepTime(e),
      (this.deviceInfo.performance.sleepDelay = e),
      this.syncDeviceInfo());
  }
  async setDebounceMode(e) {
    (await this.keyboard.setDebounceMode(e),
      (this.deviceInfo.performance.debounceMode = e),
      this.syncDeviceInfo());
  }
  async keyShake(e) {
    (await this.keyboard.setDebounceTime(e),
      (this.deviceInfo.performance.keyShake = e),
      this.syncDeviceInfo());
  }
  async setLowPower(e) {
    (await this.keyboard.setLowPowerModeEnabled(e),
      (this.deviceInfo.performance.lowPower = e),
      this.syncDeviceInfo());
  }
  async setDeviceProfile(e) {
    (await this.keyboard.profile.changeProfile(e),
      await this.delay(2e3),
      await this.getDeviceAllData());
  }
  async getProfileName(e) {
    await this.keyboard.profile.getProfileName(e);
  }
  async setProfileName() {}
  async fetchAllFnLayers() {
    const e = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      t = this.keyData.map((e) => e.index),
      [A, i, a] = await Promise.all([
        this.keyboard.remapping.getKeymaps({
          layer: re.Normal,
          system: e,
          ids: t,
        }),
        this.keyboard.remapping.getKeymaps({
          layer: re.Fn1,
          system: e,
          ids: t,
        }),
        this.keyboard.remapping.getKeymaps({
          layer: re.Fn2,
          system: e,
          ids: t,
        }),
      ]);
    ((this.deviceInfo.advancedKey = this.deviceInfo.advancedKey.filter(
      (e) => "COMB" !== e.keyType,
    )),
      (this.deviceInfo.fn1 = this.formatLayerData(A, re.Normal)),
      (this.deviceInfo.fn2 = this.formatLayerData(i, re.Fn1)),
      (this.deviceInfo.fn3 = this.formatLayerData(a, re.Fn2)));
  }
  decodeComboKeycode(e) {
    if (
      "number" != typeof e ||
      !Number.isInteger(e) ||
      e <= 0 ||
      e > 4294967295
    )
      return null;
    const t = e >>> 0,
      A = (t >>> 16) & 255,
      i = (t >>> 8) & 255,
      a = 255 & t;
    if (0 !== ((t >>> 24) & 255) || 0 === A || (0 === a && 0 === i))
      return null;
    const s = [];
    for (let n = 0; n < 8; n++) A & (1 << n) && s.push(224 + n);
    return { modifiers: s, values: [a, i].filter((e) => 0 !== e) };
  }
  formatLayerData(e, t) {
    return this.keyData.map((t) => {
      const A = e.find((e) => e.id === t.index),
        i = A ? A.keycode : t.value,
        a = { index: t.index, key: t.value, name: t.name, value: i };
      if (i && this.keyboard.macro.isMacroKeycode(i)) {
        const e = this.keyboard.macro.decodeMacroKeycode(i);
        e &&
          ((a.macroId = e.index),
          (a.mode = e.loopType),
          (a.num = e.loopCount),
          (a.value = t.value));
      }
      return a;
    });
  }
  async clearAllKey() {
    const e = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows;
    (await Promise.all([
      this.keyboard.remapping.resetKeymaps({ layer: re.Normal, system: e }),
      this.keyboard.remapping.resetKeymaps({ layer: re.Fn1, system: e }),
      this.keyboard.remapping.resetKeymaps({ layer: re.Fn2, system: e }),
    ]),
      await this.fetchAllFnLayers(),
      (this.deviceInfo.advancedKey = []),
      this.syncDeviceInfo());
  }
  async setKey(e) {
    this.deviceInfo.performance.osMode;
    const { key: t, layout: A, value: i, macroId: a, mode: s, num: n } = e,
      o = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows;
    if (A === re.Normal) {
      const e = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === t || e.key1Index === t || e.key2Index === t,
      );
      e && (await this.deleteHighLevelKey(e.keyIndex));
    }
    let r,
      l = i;
    switch (
      (null != a && (l = this.keyboard.macro.encodeMacroKeycode(a, s, n || 0)),
      await this.keyboard.remapping.setKeymap({
        layer: A,
        system: o,
        id: t,
        keycode: l,
      }),
      A)
    ) {
      case re.Normal:
        r = this.deviceInfo.fn1;
        break;
      case re.Fn1:
        r = this.deviceInfo.fn2;
        break;
      case re.Fn2:
        r = this.deviceInfo.fn3;
    }
    if (r) {
      const e = r.find((e) => e.index === t);
      if (e)
        if (((e.value = l), null != a)) {
          ((e.macroId = a), (e.mode = s), (e.num = n || 0));
          const A = this.keyData.find((e) => e.index === t);
          e.value = A ? A.value : l;
        } else (delete e.macroId, delete e.mode, delete e.num);
    }
    return (this.syncDeviceInfo(), !0);
  }
  async setComb(e) {
    const t = e?.key ?? e?.keyIndex,
      A = e?.layout ?? e?.level ?? this.deviceInfo.level,
      i = e?.modifiers,
      a = e?.value ?? e?.dks;
    if (!Number.isInteger(t) || !this.keyData.some((e) => e.index === t))
      throw new RangeError("key must be a valid physical key index");
    if (!Number.isInteger(A) || A < re.Normal || A > re.Fn2)
      throw new RangeError("layout must be a valid LayerType");
    if (!Array.isArray(i) || 0 === i.length)
      throw new RangeError("modifiers must contain at least one modifier");
    const s = (e, t) => {
        const A = "object" == typeof e && null !== e ? e.valueBy2 : e;
        if (!Number.isInteger(A))
          throw new TypeError(`${t} must be an integer valueBy2`);
        return A;
      },
      n = {
        224: 65536,
        225: 131072,
        226: 262144,
        227: 524288,
        228: 1048576,
        229: 2097152,
        230: 4194304,
        231: 8388608,
      },
      o = new Map(Object.entries(n).map(([e, t]) => [t, Number(e)]));
    let r = 0;
    const l = [];
    i.forEach((e, t) => {
      const A = s(e, `modifiers[${t}]`),
        i = n[A] ?? A,
        a = o.get(i);
      if (void 0 === a)
        throw new RangeError(`modifiers[${t}] is not a modifier valueBy2`);
      ((r |= i), l.includes(a) || l.push(a));
    });
    const c = (Array.isArray(a) ? a : [a])
      .filter((e) => null != e)
      .map((e, t) => s(e, `value[${t}]`));
    if (c.length < 1 || c.length > 2)
      throw new RangeError(
        "value must contain one or two key valueBy2 entries",
      );
    c.forEach((e, t) => {
      if (e <= 0 || e > 255)
        throw new RangeError(`value[${t}] must be a single-byte HID valueBy2`);
    });
    const d = c[0],
      g = (r | ((c[1] ?? 0) << 8) | d) >>> 0,
      u = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      h = this.deviceInfo.advancedKey.find(
        (e) => e.keyIndex === t && e.level === A,
      );
    (A === re.Normal &&
      h &&
      "COMB" !== h.keyType &&
      (await this.deleteHighLevelKey(h.keyIndex)),
      await this.keyboard.remapping.setKeymap({
        layer: A,
        system: u,
        id: t,
        keycode: g,
      }));
    const b = A === re.Fn1 ? "fn2" : A === re.Fn2 ? "fn3" : "fn1",
      m = this.deviceInfo[b],
      f = m?.find((e) => e.index === t),
      p = this.keyData.find((e) => e.index === t),
      y = {
        keyIndex: t,
        name: f?.name ?? p.name,
        level: A,
        layerName: b,
        keyType: "COMB",
        keyValue: f?.key ?? p.value,
        modifiers: l,
        dks: c,
      },
      v = this.deviceInfo.advancedKey.findIndex(
        (e) => e.keyIndex === t && e.level === A,
      );
    return (
      -1 === v
        ? this.deviceInfo.advancedKey.push(y)
        : this.deviceInfo.advancedKey.splice(v, 1, y),
      f &&
        ((f.value = f.key ?? p.value),
        delete f.macroId,
        delete f.mode,
        delete f.num),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setLighting(e) {
    const { lightType: t = 0, mode: A, speed: i, luminance: a, color: s } = e;
    let n, o;
    0 === t
      ? ((n = oe.Main), (o = this.deviceInfo.lightInfo))
      : 1 === t
        ? ((n = oe.Side), (o = this.deviceInfo.decorateLight))
        : ((n = oe.Logo), (o = this.deviceInfo.logoLight));
    let r = 0;
    r = void 0 !== e.colorIndex ? e.colorIndex : o.chroma ? 7 : 0;
    const l = o.staticColor || "#000000",
      c = this.hexToRgb(s || l);
    let d = 0;
    const g = 0 === t ? 5 : 1;
    (void 0 !== a
      ? ((d = a * g), d > 20 && (d = 20))
      : ((d = o.luminance * g), d > 20 && (d = 20)),
      19 === A && (r = 0));
    const u = {
      id: void 0 !== A ? A : o.mode,
      colorIndex: r,
      color: c,
      brightness: d,
      speed: void 0 !== i ? i : o.speed,
    };
    try {
      (await this.keyboard.lighting.setEffect(n, u),
        0 === t
          ? ((this.deviceInfo.lightInfo.mode = u.id),
            (this.deviceInfo.lightInfo.speed = u.speed),
            void 0 !== a && (this.deviceInfo.lightInfo.luminance = a),
            s && (this.deviceInfo.lightInfo.staticColor = s),
            (this.deviceInfo.lightInfo.chroma = 7 === u.colorIndex))
          : 1 === t
            ? ((this.deviceInfo.decorateLight.mode = u.id),
              (this.deviceInfo.decorateLight.speed = u.speed),
              void 0 !== a && (this.deviceInfo.decorateLight.luminance = a),
              s && (this.deviceInfo.decorateLight.staticColor = s),
              (this.deviceInfo.decorateLight.chroma = 7 === u.colorIndex))
            : 2 === t &&
              ((this.deviceInfo.logoLight.mode = u.id),
              (this.deviceInfo.logoLight.speed = u.speed),
              void 0 !== a && (this.deviceInfo.logoLight.luminance = a),
              s && (this.deviceInfo.logoLight.staticColor = s),
              (this.deviceInfo.logoLight.chroma = 7 === u.colorIndex)),
        this.syncDeviceInfo());
    } catch (h) {
      console.error("[SDK] 灯效设置失败:", h);
    }
  }
  hexToRgb(e) {
    const t = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(e);
    return t
      ? { r: parseInt(t[1], 16), g: parseInt(t[2], 16), b: parseInt(t[3], 16) }
      : { r: 0, g: 0, b: 0 };
  }
  async setLightChroma(e) {
    const { lightType: t, chroma: A } = e,
      i = A ? 7 : 0;
    await this.setLighting({ lightType: t, colorIndex: i });
  }
  async getLighting() {
    const e = [this.keyboard.lighting.getEffect(oe.Main)];
    (this.deviceInfo.support.decorateLight
      ? e.push(this.keyboard.lighting.getEffect(oe.Side))
      : e.push(Promise.resolve(null)),
      this.deviceInfo.support.logoLight
        ? e.push(this.keyboard.lighting.getEffect(oe.Logo))
        : e.push(Promise.resolve(null)));
    const [t, A, i] = await Promise.all(e);
    (t &&
      ((this.deviceInfo.lightInfo.mode = t.id),
      (this.deviceInfo.lightInfo.speed = t.speed),
      (this.deviceInfo.lightInfo.luminance = Math.round(t.brightness / 5)),
      (this.deviceInfo.lightInfo.staticColor = this.rgbToHex(t.color)),
      (this.deviceInfo.lightInfo.chroma = 7 == t.colorIndex)),
      A &&
        this.deviceInfo.support.decorateLight &&
        ((this.deviceInfo.decorateLight.mode = A.id),
        (this.deviceInfo.decorateLight.speed = A.speed),
        (this.deviceInfo.decorateLight.luminance = A.brightness),
        (this.deviceInfo.decorateLight.staticColor = this.rgbToHex(A.color)),
        (this.deviceInfo.decorateLight.chroma = 7 == A.colorIndex)),
      i &&
        this.deviceInfo.support.logoLight &&
        ((this.deviceInfo.logoLight.mode = i.id),
        (this.deviceInfo.logoLight.speed = i.speed),
        (this.deviceInfo.logoLight.luminance = i.brightness),
        (this.deviceInfo.logoLight.staticColor = this.rgbToHex(i.color)),
        (this.deviceInfo.logoLight.chroma = 7 == i.colorIndex)));
  }
  rgbToHex(e) {
    if (!e) return "#000000";
    let t = 0,
      A = 0,
      i = 0;
    Array.isArray(e)
      ? ([t, A, i] = e)
      : "object" == typeof e &&
        ((t = e.r || 0), (A = e.g || 0), (i = e.b || 0));
    const a = (e) =>
      Math.max(0, Math.min(255, e)).toString(16).padStart(2, "0").toUpperCase();
    return `#${a(t)}${a(A)}${a(i)}`;
  }
  async getCustomKeyColors() {
    const e = this.keyData.map((e) => e.index),
      t = await this.keyboard.lighting.getCustomMainLight(e);
    this.deviceInfo.customLighting = this.deviceInfo.fn1.map((e) => {
      const A = t.find((t) => t.id === e.index),
        i = A?.color?.r || 0,
        a = A?.color?.g || 0,
        s = A?.color?.b || 0;
      return {
        index: e.index,
        name: e.name,
        keyValue: e.key,
        r: i,
        g: a,
        b: s,
      };
    });
  }
  async customSetLighting(e) {
    const { index: t, r: A, g: i, b: a } = e,
      s = [{ id: t, color: { r: A, g: i, b: a } }];
    if (
      (await this.keyboard.lighting.setCustomMainLight(s),
      this.deviceInfo.customLighting)
    ) {
      const e = this.deviceInfo.customLighting.find((e) => e.index === t);
      e && ((e.r = A), (e.g = i), (e.b = a));
    }
    this.syncDeviceInfo();
  }
  async resetCustomLighting() {
    try {
      if (
        !this.deviceInfo.customLighting ||
        0 === this.deviceInfo.customLighting.length
      )
        return void console.warn("[SDK] 没有需要重置的自定义按键灯效数据");
      const e = this.deviceInfo.customLighting.map((e) => ({
        id: e.index,
        color: { r: 0, g: 0, b: 0 },
      }));
      (await this.keyboard.lighting.setCustomMainLight(e),
        this.deviceInfo.customLighting.forEach((e) => {
          ((e.r = 0), (e.g = 0), (e.b = 0));
        }),
        this.syncDeviceInfo());
    } catch (e) {
      console.error("[SDK] 重置所有自定义按键灯效失败:", e);
    }
  }
  async setMacro(e, t) {
    try {
      const t = (Array.isArray(e) ? e : [e]).map((e, t) => {
        if (!e) return { name: `Macro ${t + 1}`, actions: [] };
        const A = e.macrolist || e.Events || e.content || e.actions || [],
          i = Array.isArray(A) ? A : [],
          a = [];
        for (const n of i) {
          const e = Co(n);
          if (!e) {
            console.warn("ByKeyboard macro action key value not found:", n);
            continue;
          }
          const t = Number(n?.keyStatus ?? n?.status);
          a.push({
            event: n,
            type: 1 === t ? ce.Down : ce.Up,
            code: e.code,
            device: "mouse" === e.device ? le.Mouse : le.Keyboard,
          });
        }
        const s = a.map((e, t, A) => {
          let i = Number(e.event?.delay ?? e.event?.timeDifference ?? 0);
          return (
            (!Number.isFinite(i) || i < 0) && (i = 0),
            (i = Math.floor(i)),
            (i < 1 || t === A.length - 1) && (i = Math.max(i, 1)),
            { type: e.type, code: e.code, delay: i, device: e.device }
          );
        });
        return { name: e.name || e.macroName || `Macro ${t + 1}`, actions: s };
      });
      return !1 !== (await this.keyboard.macro.setMacros(t));
    } catch (A) {
      return (console.error("[SDK] 设置宏失败:", A), !1);
    }
  }
  async getMacros() {
    await this.keyboard.macro.getMacros();
  }
  async getMacroMaxStorageSize() {
    await this.keyboard.macro.getMacroMaxStorageSize();
  }
  async checkLightingSupported() {
    await this.keyboard.lighting.checkLightingSupported();
  }
  async getPixelDataFromImage() {
    await this.keyboard.display.getPixelDataFromImage();
  }
  async readStaticImagePixelData() {
    try {
      const e = await this.keyboard.display.readStaticImagePixelData(0);
      if (e && e.data) {
        const t = e.data,
          A = 49,
          i = [];
        for (let e = 0; e < A; e++)
          i.push({ index: e, r: t[3 * e], g: t[3 * e + 1], b: t[3 * e + 2] });
        this.deviceInfo.staticImage = i;
      } else this.deviceInfo.staticImage = [];
    } catch (e) {
      (console.error("[SDK] 读取静态图失败:", e),
        (this.deviceInfo.staticImage = []));
    }
  }
  async writeStaticImagePixelData(e, t = 0) {
    try {
      const A = 7,
        i = 7,
        a = A * i;
      if (!e || 0 === e.length)
        return (console.warn("[SDK] 静态图数据为空，取消写入"), !1);
      const s = new Uint8ClampedArray(3 * a);
      e.forEach((e, t) => {
        const A = void 0 !== e.index ? e.index : t;
        A >= 0 &&
          A < a &&
          ((s[3 * A] = e.r || 0),
          (s[3 * A + 1] = e.g || 0),
          (s[3 * A + 2] = e.b || 0));
      });
      const n = { width: A, height: i, bitDepth: 24, data: s };
      return (
        await this.keyboard.display.writeStaticImagePixelData(t, n),
        (this.deviceInfo.staticImage = e),
        this.syncDeviceInfo(),
        !0
      );
    } catch (A) {
      return (console.error("[SDK] 写入静态图失败:", A), !1);
    }
  }
  async writeStaticImageToMatrix(e, t) {
    try {
      const A = 7,
        i = 7,
        a = A * i,
        s = new Image(),
        n = URL.createObjectURL(t);
      ((s.src = n),
        await new Promise((e, t) => {
          ((s.onload = e), (s.onerror = t));
        }));
      const o = document.createElement("canvas");
      ((o.width = A), (o.height = i));
      const r = o.getContext("2d");
      if (!r) throw new Error("无法创建 Canvas 绘图上下文");
      (r.drawImage(s, 0, 0, A, i), URL.revokeObjectURL(n));
      const l = r.getImageData(0, 0, A, i).data,
        c = new Uint8ClampedArray(3 * a);
      for (let e = 0; e < a; e++)
        ((c[3 * e] = l[4 * e]),
          (c[3 * e + 1] = l[4 * e + 1]),
          (c[3 * e + 2] = l[4 * e + 2]));
      const d = { width: A, height: i, bitDepth: 24, data: c };
      return (await this.keyboard.display.writeStaticImagePixelData(e, d), !0);
    } catch (A) {
      return (console.error("[SDK] 写入点阵屏失败:", A), !1);
    }
  }
  async uploadGifToDynamic(e) {
    try {
      if (!e.name.toLowerCase().endsWith(".gif"))
        throw new Error("只能上传 .gif 文件");
      const t = await this.gifToFrames(e);
      if (0 === t.length) throw new Error("GIF 解析失败，没有找到任何帧");
      let A = 0;
      t.forEach((e) => {
        const t = e.delay || 10;
        A += 10 * t;
      });
      const i = A / t.length;
      let a = Math.round(1e3 / i);
      (a < 1 && (a = 1), a > 60 && (a = 60));
      const s = await Promise.all(
        t.map((e) => this.resizeImageDataTo7x7(e.imageData, e.width, e.height)),
      );
      return { frames: s, fps: a, time: Number((1e3 / a).toFixed(2)) };
    } catch (t) {
      return (console.error("[ByKeyboardServe] GIF 处理失败:", t), !1);
    }
  }
  async gifToFrames(e) {
    const t = await e.arrayBuffer(),
      A = new Uint8Array(t),
      i = new _.GifReader(A),
      a = i.numFrames(),
      s = i.width,
      n = i.height,
      o = new Uint8ClampedArray(s * n * 4),
      r = new Uint8ClampedArray(s * n * 4);
    let l = null;
    const c = [];
    for (let d = 0; d < a; d++) {
      const e = i.frameInfo(d);
      if (l) {
        const e = l.disposal;
        if (2 === e)
          for (let t = 0; t < l.height; t++)
            for (let e = 0; e < l.width; e++) {
              const A = 4 * ((l.y + t) * s + (l.x + e));
              ((o[A] = 0), (o[A + 1] = 0), (o[A + 2] = 0), (o[A + 3] = 0));
            }
        else 3 === e && o.set(r);
      }
      (3 === e.disposal && r.set(o), i.decodeAndBlitFrameRGBA(d, o));
      const t = new Uint8ClampedArray(o),
        A = new ImageData(t, s, n);
      (c.push({
        index: d,
        imageData: A,
        width: s,
        height: n,
        delay: e.delay || 100,
      }),
        (l = e));
    }
    return c;
  }
  async resizeImageDataTo7x7(e, t, A) {
    const i = [],
      a = e.data;
    for (let s = 0; s < 7; s++)
      for (let e = 0; e < 7; e++) {
        const n = Math.floor((e + 0.5) * (t / 7)),
          o = 4 * (Math.floor((s + 0.5) * (A / 7)) * t + n),
          r = a[o],
          l = a[o + 1],
          c = a[o + 2],
          d = 7 * s + e;
        a[o + 3] < 127
          ? i.push({ index: d, r: 0, g: 0, b: 0 })
          : i.push({ index: d, r: r, g: l, b: c });
      }
    return i;
  }
  async readDynamicImagePixelData() {
    const e = await this.keyboard.display.readDynamicImagePixelData(0);
    if (e && e.frames) {
      const t = [],
        A = 49;
      (e.frames.forEach((e, i) => {
        const a = [];
        for (let t = 0; t < A; t++)
          a.push({ index: t, r: e[3 * t], g: e[3 * t + 1], b: e[3 * t + 2] });
        t.push(a);
      }),
        (this.deviceInfo.dynamicImage = {
          fps: e.fps,
          frames: t,
          time: Number((1e3 / e.fps).toFixed(2)),
        }));
    } else this.deviceInfo.dynamicImage = [];
  }
  async writeDynamicImagePixelData(e, t = 0) {
    try {
      const A = 7,
        i = 7,
        a = A * i,
        { fps: s = 24, frames: n = [] } = e;
      if (!n || 0 === n.length)
        return (console.warn("[SDK] 动图帧数据为空，取消写入"), !1);
      const o = n.map((e) => {
          const t = new Uint8ClampedArray(3 * a);
          return (
            e.forEach((e, A) => {
              const i = void 0 !== e.index ? e.index : A;
              i >= 0 &&
                i < a &&
                ((t[3 * i] = e.r || 0),
                (t[3 * i + 1] = e.g || 0),
                (t[3 * i + 2] = e.b || 0));
            }),
            t
          );
        }),
        r = {
          fileSize: o.reduce((e, t) => e + t.length, 0),
          width: A,
          height: i,
          bitDepth: 24,
          frameCount: o.length,
          fps: s,
          frames: o,
        };
      let l = !1;
      return (
        await this.keyboard.display.writeDynamicImagePixelData(t, r, (e) => {
          100 !== Math.round(100 * e) ||
            l ||
            ((l = !0),
            (this.deviceInfo.dynamicImage = {
              fps: s,
              frames: n,
              time: Number((1e3 / s).toFixed(2)),
            }),
            this.syncDeviceInfo());
        }),
        !0
      );
    } catch (A) {
      return (console.error("[SDK] 写入自定义动图失败:", A), !1);
    }
  }
  async destroy() {
    (navigator.hid.removeEventListener("disconnect", this.disconnectHandler),
      await this.keyboard.destroy());
  }
  async getAdvancedKey() {
    this.deviceInfo.advancedKey = [];
    const e = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      t = re.Normal;
    try {
      const A = await this.keyboard.advancedKey.getAdvancedKeys({
          layer: t,
          system: e,
        }),
        i = [de.TGL, de.MT, de.SOCD, de.END],
        a = A.filter((e) => i.includes(e.type));
      this.translateToLegacyAdvancedKeys(a, t);
    } catch (A) {
      console.error("[SDK] 获取高级键失败:", A);
    }
  }
  translateToLegacyAdvancedKeys(e, t) {
    let A = "normal";
    (t === re.Fn1 && (A = "fn1"),
      t === re.Fn2 && (A = "fn2"),
      t === re.Tap && (A = "tap"));
    const i = (e) => {
        const t = this.deviceInfo.fn1.find((t) => t.index === e);
        return { name: t ? t.name : `Key${e}`, keyValue: t ? t.key : 0 };
      },
      a = new Set();
    e.forEach((e) => {
      if (e.type === de.SOCD) {
        const t = e.ids[0],
          s = e.ids[1],
          n = [t, s].sort((e, t) => e - t),
          o = `${n[0]}-${n[1]}`;
        if (a.has(o)) return;
        a.add(o);
        const r = i(t),
          l = i(s),
          c = e.responseMode,
          d = { 1: 0, 3: 1, 4: 2, 0: 3 },
          g = void 0 !== d[c] ? d[c] : 0;
        this.deviceInfo.advancedKey.push({
          keyType: "SOCD",
          layerName: A,
          level: 0,
          mode: g,
          keyIndex: t,
          name: r.name,
          keyValue: r.keyValue,
          key1Index: t,
          key2Index: s,
          key1: r.keyValue,
          key2: l.keyValue,
          pos1: r.keyValue,
          pos2: l.keyValue,
        });
        let u = g;
        (1 === g ? (u = 2) : 2 === g && (u = 1),
          this.deviceInfo.advancedKey.push({
            keyType: "SOCD",
            layerName: A,
            level: 0,
            mode: u,
            keyIndex: s,
            name: l.name,
            keyValue: l.keyValue,
            key1Index: s,
            key2Index: t,
            key1: l.keyValue,
            key2: r.keyValue,
            pos1: l.keyValue,
            pos2: r.keyValue,
          }));
      } else if (e.type === de.MT) {
        const t = i(e.id);
        this.deviceInfo.advancedKey.push({
          keyType: "MT",
          layerName: A,
          level: 0,
          keyIndex: e.id,
          name: t.name,
          keyValue: t.keyValue,
          delay: e.delay || 310,
          dks1: e.holdKeycode,
          dks2: e.clickKeycode,
          key1Index: e.clickKeycode,
          key2Index: e.holdKeycode,
        });
      } else if (e.type === de.TGL) {
        const t = i(e.id);
        this.deviceInfo.advancedKey.push({
          keyType: "TGL",
          layerName: A,
          level: 0,
          keyIndex: e.id,
          delay: e.delay ?? 100,
          name: t.name,
          keyValue: t.keyValue,
          dks: e.keycode,
        });
      } else if (e.type === de.END) {
        const t = i(e.id);
        this.deviceInfo.advancedKey.push({
          keyType: "END",
          layerName: A,
          level: 0,
          keyIndex: e.id,
          name: t.name,
          keyValue: t.keyValue,
          dks: e.keycode,
        });
      }
    });
  }
  async setTGL(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      { keyIndex: A, dks: i, delay: a = 100 } = e;
    this.deviceInfo.advancedKey.find((e) => e.keyIndex === A) &&
      (await this.deleteHighLevelKey(A), await this.delay(100));
    const s = this.deviceInfo.fn1.find((e) => e.index === A);
    s &&
      void 0 !== s.macroId &&
      (await this.setKey({ key: A, layout: re.Normal, value: s.key }),
      await this.delay(100));
    const n = {
      layer: re.Normal,
      system: t,
      type: de.TGL,
      id: A,
      keycode: i,
      delay: a,
    };
    try {
      await this.keyboard.advancedKey.setAdvancedKey(n);
      const e = this.getBaseKeyInfo(A),
        t = {
          keyType: "TGL",
          layerName: "normal",
          level: 0,
          mode: 0,
          keyIndex: A,
          name: e.name,
          delay: a,
          keyValue: e.keyValue,
          dks: i,
        },
        s = this.deviceInfo.advancedKey.findIndex((e) => e.keyIndex === A);
      (-1 !== s && this.deviceInfo.advancedKey.splice(s, 1),
        this.deviceInfo.advancedKey.push(t),
        this.syncDeviceInfo());
    } catch (o) {
      console.error("[SDK] TGL 设置失败:", o);
    }
  }
  async setMt(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      { keyIndex: A, dks1: i, dks2: a, delay: s } = e;
    this.deviceInfo.advancedKey.find((e) => e.keyIndex === A) &&
      (await this.deleteHighLevelKey(A), await this.delay(100));
    const n = this.deviceInfo.fn1.find((e) => e.index === A);
    n &&
      void 0 !== n.macroId &&
      (await this.setKey({ key: A, layout: re.Normal, value: n.key }),
      await this.delay(100));
    const o = {
      layer: re.Normal,
      system: t,
      type: de.MT,
      id: A,
      clickKeycode: a,
      holdKeycode: i,
      delay: s || 310,
    };
    try {
      await this.keyboard.advancedKey.setAdvancedKey(o);
      const e = this.getBaseKeyInfo(A),
        t = {
          keyType: "MT",
          layerName: "normal",
          level: 0,
          keyIndex: A,
          name: e.name,
          keyValue: e.keyValue,
          delay: s || 310,
          dks1: i,
          dks2: a,
        },
        n = this.deviceInfo.advancedKey.findIndex((e) => e.keyIndex === A);
      (-1 !== n && this.deviceInfo.advancedKey.splice(n, 1),
        this.deviceInfo.advancedKey.push(t),
        this.syncDeviceInfo());
    } catch (r) {
      console.error("[SDK] MT 设置失败:", r);
    }
  }
  async setSocd(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      { mode: A, key1: i, key2: a } = e;
    if (void 0 === i || void 0 === a) return;
    const s = wo[i]?.index,
      n = wo[a]?.index;
    if (void 0 === s || void 0 === n)
      return void console.error(
        `[SDK] 无法匹配按键索引，请检查传值: key1=${i}, key2=${a}`,
      );
    const o = { 0: 1, 1: 3, 2: 4, 3: 0 },
      r = void 0 !== o[A] ? o[A] : A,
      l = [s, n];
    for (const g of l) {
      this.deviceInfo.advancedKey.find((e) => e.keyIndex === g) &&
        (await this.deleteHighLevelKey(g), await this.delay(100));
      const e = this.deviceInfo.fn1.find((e) => e.index === g);
      e &&
        void 0 !== e.macroId &&
        (await this.setKey({ key: g, layout: re.Normal, value: e.key }),
        await this.delay(100));
    }
    const c = {
      layer: re.Normal,
      system: t,
      type: de.SOCD,
      ids: [s, n],
      responseMode: r,
    };
    try {
      await this.keyboard.advancedKey.setAdvancedKey(c);
      const e = this.getBaseKeyInfo(s),
        t = this.getBaseKeyInfo(n),
        o = {
          keyType: "SOCD",
          layerName: "normal",
          level: 0,
          mode: A,
          keyIndex: s,
          name: e.name,
          keyValue: e.keyValue,
          key1Index: s,
          key2Index: n,
          key1: e.keyValue,
          key2: t.keyValue,
          pos1: e.keyValue,
          pos2: t.keyValue,
        };
      let r = A;
      1 === A ? (r = 2) : 2 === A && (r = 1);
      const l = {
          keyType: "SOCD",
          layerName: "normal",
          level: 0,
          mode: r,
          keyIndex: n,
          name: t.name,
          keyValue: t.keyValue,
          key1Index: n,
          key2Index: s,
          key1: t.keyValue,
          key2: e.keyValue,
          pos1: t.keyValue,
          pos2: e.keyValue,
        },
        d = this.deviceInfo.advancedKey.findIndex((e) => e.keyIndex === i);
      (-1 !== d && this.deviceInfo.advancedKey.splice(d, 1),
        this.deviceInfo.advancedKey.push(o));
      const g = this.deviceInfo.advancedKey.findIndex((e) => e.keyIndex === a);
      (-1 !== g && this.deviceInfo.advancedKey.splice(g, 1),
        this.deviceInfo.advancedKey.push(l),
        this.syncDeviceInfo());
    } catch (d) {
      console.error("[SDK] SOCD 设置失败:", d);
    }
  }
  async setEnd(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      { keyIndex: A, dks: i } = e;
    this.deviceInfo.advancedKey.find((e) => e.keyIndex === A) &&
      (await this.deleteHighLevelKey(A), await this.delay(100));
    const a = this.deviceInfo.fn1.find((e) => e.index === A);
    a &&
      void 0 !== a.macroId &&
      (await this.setKey({ key: A, layout: re.Normal, value: a.key }),
      await this.delay(100));
    const s = { layer: re.Normal, system: t, type: de.END, id: A, keycode: i };
    try {
      await this.keyboard.advancedKey.setAdvancedKey(s);
      const e = this.getBaseKeyInfo(A),
        t = {
          keyType: "END",
          level: 0,
          keyIndex: A,
          name: e.name,
          keyValue: e.keyValue,
          dks: i,
        },
        a = this.deviceInfo.advancedKey.findIndex((e) => e.keyIndex === A);
      (-1 !== a && this.deviceInfo.advancedKey.splice(a, 1),
        this.deviceInfo.advancedKey.push(t),
        this.syncDeviceInfo());
    } catch (n) {
      console.error("[SDK] END 设置失败:", n);
    }
  }
  async setReportingRate(e) {
    const t = this.deviceInfo.dongle,
      A = Number(this.deviceInfo.performance?.reportingRate),
      i = Number(e);
    t && A !== i && (0 === A) != (0 === i) && (Xe().isDisabledJump = !0);
    try {
      await this.keyboard.setPollingRate(e);
    } catch (a) {
      const e = a instanceof Error ? a.message : String(a),
        A = /(命令超时|command timeout|disconnect|device.*closed)/i.test(e);
      if (!this.deviceInfo.dongle && A) return !0;
      if (!t || !A) return (console.error("[SDK] 设置回报率失败:", a), !1);
    }
    return (
      (this.deviceInfo.performance.reportingRate = e),
      this.syncDeviceInfo(),
      !0
    );
  }
  getBaseKeyInfo(e) {
    const t = this.deviceInfo.fn1.find((t) => t.index === e);
    return { name: t ? t.name : `Key${e}`, keyValue: t ? t.key : 0 };
  }
  async deleteHighLevelKey(e) {
    const t = this.deviceInfo.performance.osMode ? ne.MacOS : ne.Windows,
      A = this.deviceInfo.advancedKey.find((t) => t.keyIndex === e);
    if (!A)
      return void console.warn(
        `[SDK] 未找到物理索引为 ${e} 的高级键配置，可能已被删除`,
      );
    let i = { layer: re.Normal, system: t };
    if ("SOCD" === A.keyType) {
      i.type = de.SOCD;
      const e = A.key1Index > A.key2Index;
      i.ids = e ? [A.key2Index, A.key1Index] : [A.key1Index, A.key2Index];
      let t = A.mode;
      (e && (3 === t ? (t = 4) : 4 === t && (t = 3)), (i.responseMode = t));
    } else
      "MT" === A.keyType
        ? ((i.type = de.MT),
          (i.id = e),
          (i.clickKeycode = A.dks1 || 0),
          (i.holdKeycode = A.dks2 || 0))
        : "TGL" === A.keyType
          ? ((i.type = de.TGL), (i.id = e), (i.keycode = A.dks || 0))
          : "END" === A.keyType &&
            ((i.type = de.END), (i.id = e), (i.keycode = A.dks || 0));
    try {
      if (
        (await this.keyboard.advancedKey.deleteAdvancedKey(i),
        "SOCD" === A.keyType)
      ) {
        const e = A.key1Index,
          t = A.key2Index,
          i = this.deviceInfo.advancedKey.findIndex((t) => t.keyIndex === e);
        -1 !== i && this.deviceInfo.advancedKey.splice(i, 1);
        const a = this.deviceInfo.advancedKey.findIndex(
          (e) => e.keyIndex === t,
        );
        -1 !== a && this.deviceInfo.advancedKey.splice(a, 1);
      } else {
        const t = this.deviceInfo.advancedKey.findIndex(
          (t) => t.keyIndex === e,
        );
        -1 !== t && this.deviceInfo.advancedKey.splice(t, 1);
      }
      this.syncDeviceInfo();
    } catch (a) {
      console.error("[SDK] 高级键删除失败:", a);
    }
  }
  hasOwn(e, t) {
    return !!e && Object.prototype.hasOwnProperty.call(e, t);
  }
  getConfigErrorMessage(e) {
    if (!e) return "unknown error";
    if (e instanceof Error) return e.message;
    if ("string" == typeof e) return e;
    try {
      return JSON.stringify(e);
    } catch {
      return String(e);
    }
  }
  hasConfigTargetProfile(e) {
    return (
      this.hasOwn(e, "profile") ||
      this.hasOwn(e, "profileIndex") ||
      this.hasOwn(e, "targetProfile")
    );
  }
  getConfigTargetProfile(e) {
    const t = Math.max(
      0,
      Math.min(3, Math.trunc(Number(this.deviceInfo.profile || 0))),
    );
    if (!this.hasConfigTargetProfile(e)) return t;
    const A = Number(
      this.hasOwn(e, "profile")
        ? e.profile
        : this.hasOwn(e, "profileIndex")
          ? e.profileIndex
          : e.targetProfile,
    );
    return Number.isFinite(A) ? Math.max(0, Math.min(3, Math.trunc(A))) : t;
  }
  snapshotProfileRuntimeState() {
    return { deviceInfo: ee.cloneDeep(this.deviceInfo) };
  }
  restoreProfileRuntimeState(e) {
    e && (this.deviceInfo = e.deviceInfo);
  }
  async switchProfileForConfigWrite(e) {
    (await this.keyboard.profile.changeProfile(e),
      (this.deviceInfo.profile = e),
      await this.delay(2e3));
  }
  pickNumber(...e) {
    for (const t of e) {
      if ("number" == typeof t && Number.isFinite(t)) return t;
      if ("string" == typeof t && "" !== t.trim()) {
        const e = Number(t);
        if (Number.isFinite(e)) return e;
      }
    }
  }
  clampByte(e) {
    const t = this.pickNumber(e) ?? 0;
    return Math.max(0, Math.min(255, Math.round(t)));
  }
  getByLayerType(e) {
    return "fn2" === e ? re.Fn1 : "fn3" === e ? re.Fn2 : re.Normal;
  }
  ensureByKeyLayer(e, t) {
    const A = this.deviceInfo[e] || [];
    return this.keyData.map((e) => {
      const i = t.find((t) => t && t.index === e.index),
        a = A.find((t) => t && t.index === e.index),
        s = ee.cloneDeep(i || a || {});
      return (
        (s.index = e.index),
        (s.key = s.key ?? e.value),
        (s.name = s.name ?? e.name),
        (s.value = s.value ?? s.key ?? e.value),
        s
      );
    });
  }
  getKeyMatrixHardwareValue(e) {
    return e && void 0 !== e.macroId && null !== e.macroId
      ? this.keyboard.macro.encodeMacroKeycode(e.macroId, e.mode, e.num || 0)
      : (this.pickNumber(e?.value, e?.key, e?.keyValue) ?? 0);
  }
  getAdvancedPairKey(e, t) {
    return [e, t].sort((e, t) => e - t).join("-");
  }
  async resetAdvancedKeyBindings() {
    try {
      await this.getAdvancedKey();
    } catch (A) {
      console.error("[SDK] refresh advanced keys before reset failed:", A);
    }
    const e = Array.isArray(this.deviceInfo.advancedKey)
        ? [...this.deviceInfo.advancedKey]
        : [],
      t = new Set();
    for (const i of e) {
      if (!i) continue;
      if ("SOCD" === i.keyType) {
        const e = this.pickNumber(i.key1Index, i.keyIndex),
          A = this.pickNumber(i.key2Index);
        if (void 0 === e || void 0 === A) continue;
        const a = this.getAdvancedPairKey(e, A);
        if (t.has(a)) continue;
        t.add(a);
      }
      const e = this.pickNumber(i.keyIndex);
      void 0 !== e && (await this.deleteHighLevelKey(e), await this.delay(50));
    }
    this.deviceInfo.advancedKey = [];
  }
  async refreshAppliedDeviceInfo(e) {
    try {
      (xo.some((t) => this.hasOwn(e, t)) && (await this.fetchAllFnLayers()),
        (this.hasOwn(e, "lightInfo") ||
          this.hasOwn(e, "decorateLight") ||
          this.hasOwn(e, "logoLight")) &&
          (await this.getLighting()),
        this.hasOwn(e, "advancedKey") && (await this.getAdvancedKey()),
        this.hasOwn(e, "customLighting") && (await this.getCustomKeyColors()),
        this.supportsDisplay &&
          this.hasOwn(e, "staticImage") &&
          (await this.readStaticImagePixelData()),
        this.supportsDisplay &&
          this.hasOwn(e, "dynamicImage") &&
          (await this.readDynamicImagePixelData()));
    } catch (t) {
      console.error("[SDK] refresh applied by-keyboard config failed:", t);
    }
    this.syncDeviceInfo();
  }
  async getLedBeads() {
    try {
      const e = this.keyData.map((e) => e.index);
      if (!e || 0 === e.length)
        return (
          console.error("[SDK] 键位数据为空，无法获取按键 ID 列表！"),
          []
        );
      const t = 10,
        A = [];
      for (let a = 0; a < e.length; a += t) A.push(e.slice(a, a + t));
      let i = [];
      for (let a = 0; a < A.length; a++) {
        const e = A[a],
          t = await this.keyboard.lighting.getLedBeads(e);
        t && t.length > 0 && (i = i.concat(t));
      }
    } catch (e) {
      return (console.error("[SDK] 获取灯珠映射关系失败:", e), []);
    }
  }
  async updateRGBWithLedBeads(e) {
    try {
      if (!e || 0 === e.length) return;
      const t = e.map((e) => ({
        row: void 0 !== e.row ? e.row : e.y,
        col: void 0 !== e.col ? e.col : e.x,
        color: { r: e.r, g: e.g, b: e.b },
      }));
      this.deviceInfo.dongle
        ? await this.keyboard.lighting.updateRGBWithLedBeadsByWireless(t)
        : await this.keyboard.lighting.updateRGBWithLedBeads(t);
    } catch (t) {
      console.error("[SDK] 实时更新灯珠颜色失败:", t);
    }
  }
  async updateLedBeadColors(e) {
    try {
      if (!e || 0 === e.length) return;
      const t = e.map((e) => ({
        row: void 0 !== e.row ? e.row : e.y,
        col: void 0 !== e.col ? e.col : e.x,
        color: { r: e.r, g: e.g, b: e.b },
      }));
      this.deviceInfo.dongle
        ? await this.keyboard.lighting.updateLedBeadColorsByWireless(t)
        : await this.keyboard.lighting.updateLedBeadColors(t);
    } catch (t) {
      console.error("[SDK] 实时更新灯珠颜色失败:", t);
    }
  }
}