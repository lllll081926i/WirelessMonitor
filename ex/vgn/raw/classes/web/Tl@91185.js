class Tl {
  timerId = null;
  travelTestTimerId = null;
  startTime = null;
  keyboard;
  version = "1.0.7";
  listener;
  keyTypeMap;
  originKeyLayout;
  update = 0;
  suspendDeviceInfoSync = !1;
  isReportingRateRestart = !1;
  reportingRateReconnectResolver = null;
  isFactoryResetRestart = !1;
  factoryResetReconnectResolver = null;
  deviceInfo;
  constructor(e) {
    ((this.keyboard = e),
      (this.keyTypeMap = new Map()),
      (this.deviceInfo = {
        battery: null,
        baseInfo: {
          BoardID: 67305990,
          KeyboardLayout: 0,
          KeyType: 3,
          CustomerID: 4,
          ProductionId: 0,
          KeyboardRunMode: 0,
          KeyboardSN: "",
          firewareSpaceSize: "",
          appVersion: "",
          appBuildDate: "",
          versionString: "",
        },
        lightInfo: {
          open: !1,
          direction: !0,
          superResponse: !1,
          speed: 0,
          colors: [
            "#000000",
            "#000000",
            "#000000",
            "#000000",
            "#000000",
            "#000000",
            "#000000",
          ],
          mode: 0,
          luminance: 0,
          sleepDelay: 0,
          staticColor: 0,
          type: "static",
          chroma: !1,
        },
        keyInfo: [],
        fn1: [],
        fn2: [],
        fn3: [],
        fn4: [],
        level: 0,
        performanceModes: [],
        globalTouchTravel: 0,
        pressDead: 0,
        releaseDead: 0,
        touchMode: "single",
        advancedKeyMode: 0,
        calibrations: [],
        calibrationsTravels: 0,
        calibrationTimes: 0,
        testTravel: 0,
        testTravelStatus: 0,
        advancedKey: [],
        systemMode: 0,
        roex: 0,
        profile: 0,
        profileList: [
          { value: 0, name: "profileName.default1" },
          { value: 1, name: "profileName.default2" },
          { value: 2, name: "profileName.default3" },
          { value: 3, name: "profileName.default4" },
        ],
        customLighting: [],
        deviceOpen: !1,
        axisList: [],
        logoLighting: [],
        dynamicLight: El,
        sleepList: xl,
        info: { vid: 0, pid: 0 },
        productName: "",
        deviceId: "",
        flag: 1,
        operateMode: "sparkLinkUpdate.name1",
        globalTravelRange: {},
        precision: {},
        rateList: [],
        performance: {},
        groupsImage: "",
        manualPath: "",
        isWired: !0,
      }),
      this.getKeyboardInfo(this.deviceInfo.info),
      this.keyboard.on("usbChange", async (e) => {
        this.deviceInfo.flag;
        const t = e?.type,
          A = e?.device;
        A &&
          ("isUpgrading_connect" === t && (this.update = 1),
          "disconnect" === t &&
            7331 === A.vendorId &&
            518 === A.productId &&
            this.update);
      }));
  }
  syncDeviceInfo() {
    this.suspendDeviceInfoSync ||
      xe().setDeviceInfo(ee.cloneDeep(this.deviceInfo));
  }
  getKeyboardInfo(e) {
    ((this.deviceInfo.groupsImage = "https://cdn.vgnclub.com/guide/vgn-qq.png"),
      (this.deviceInfo.manualPath =
        "https://cdn.vgnclub.com/guide/vgn-flash-1-8.pdf"));
  }
  listenerOff() {
    this.keyboard.off("usbChange");
  }
  async deviceClose() {
    ((this.deviceInfo.deviceOpen = !1), this.syncDeviceInfo());
  }
  async setLevel(e) {
    ((this.deviceInfo.level = e), this.syncDeviceInfo());
  }
  async setDeviceAllData(e) {
    console.log("config", e);
    const t = e || {},
      A = [],
      i = t.performance || {},
      a = this.hasConfigTargetProfile(t),
      s = this.getConfigTargetProfile(t),
      n = this.deviceInfo.profile || 0,
      o = a && s !== n,
      r = o ? this.snapshotProfileRuntimeState() : null,
      l =
        this.hasOwn(t, "performance") &&
        (this.hasOwn(i, "sleepDelay") || this.hasOwn(i, "sleepTime")),
      c =
        this.hasOwn(i, "reportingRate") &&
        void 0 !== i.reportingRate &&
        null !== i.reportingRate,
      d = ["globalTouchTravel", "pressDead", "releaseDead"].some((e) =>
        this.hasOwn(t, e),
      ),
      g = Array.isArray(t.performanceModes),
      u = Ml.some((e) => Array.isArray(t[e])),
      h = Array.isArray(t.advancedKey);
    this.suspendDeviceInfoSync = !0;
    const b = async (e, t, i) => {
      if (t)
        try {
          if (!1 === (await i()))
            return void A.push({
              module: e,
              success: !1,
              error: "module returned false",
            });
          A.push({ module: e, success: !0 });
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
      return (
        o
          ? await this.switchProfileForConfigWrite(s)
          : (this.deviceInfo.profile = s),
        await b("systemMode", this.hasOwn(t, "systemMode"), async () => {
          await this.setSystemModeConfig(t.systemMode);
        }),
        await b("lightInfo", this.hasOwn(t, "lightInfo"), async () => {
          await this.setLightingConfig(t.lightInfo);
        }),
        this.hasOwn(t, "logoLighting")
          ? A.push({
              module: "logoLighting",
              success: !0,
              skipped: !0,
              error: "logoLighting is not implemented in SyServe",
            })
          : A.push({ module: "logoLighting", success: !0, skipped: !0 }),
        await b("performance", l, async () => {
          await this.setPerformanceConfig(i);
        }),
        await b("globalTravel", d, async () => {
          await this.setGlobalTravelConfig(t);
        }),
        await b("performanceModes", g, async () => {
          await this.setPerformanceModesConfig(t.performanceModes);
        }),
        await b("keyMatrix", u, async () => {
          await this.setKeyMatrixConfig({
            fn1: t.fn1,
            fn2: t.fn2,
            fn3: t.fn3,
            fn4: t.fn4,
          });
        }),
        await b("advancedKey", h, async () => {
          await this.setAdvancedKeysConfig(t.advancedKey);
        }),
        await b(
          "customLighting",
          this.hasOwn(t, "customLighting"),
          async () => {
            await this.setCustomLightingConfig(t.customLighting || []);
          },
        ),
        await b("macros", Array.isArray(t.macros), async () => {
          await this.setMacroConfig(t.macros || []);
        }),
        await this.refreshAppliedDeviceInfo(t),
        await b("reportingRate", c, async () => {
          await this.setReportingRate(Number(i.reportingRate));
        }),
        !0
      );
    } catch (m) {
      return (console.error("setDeviceAllData error:", m), !1);
    } finally {
      let e;
      if (o)
        try {
          await this.switchProfileForConfigWrite(n);
        } catch (m) {
          e = m;
        } finally {
          this.restoreProfileRuntimeState(r);
        }
      else this.deviceInfo.profile = s;
      if (((this.suspendDeviceInfoSync = !1), o || this.syncDeviceInfo(), e))
        throw (console.error("restoreProfileError:", e), e);
    }
  }
  async setLightingConfig(e) {
    if (!e) return !1;
    const t = {};
    (!1 === e.open ? (t.mode = -1) : void 0 !== e.mode && (t.mode = e.mode),
      void 0 !== e.speed && (t.speed = e.speed),
      void 0 !== e.luminance && (t.luminance = e.luminance),
      void 0 !== e.direction && (t.direction = e.direction),
      void 0 !== e.sleepDelay && (t.sleepDelay = e.sleepDelay));
    const A = this.pickNumber(e.staticColor, e.colorNumber),
      i =
        "string" == typeof e.color
          ? e.color
          : Array.isArray(e.colors) && void 0 !== A
            ? e.colors[A]
            : void 0;
    ("string" == typeof i && i && (t.color = i),
      Object.keys(t).length > 0 && (await this.setLighting(t)));
    const a = "static" === e.type || void 0 === e.mode || 0 === Number(e.mode);
    return (
      !1 !== e.open &&
        void 0 !== e.chroma &&
        a &&
        (await this.setLightChroma({ chroma: !!e.chroma })),
      !0
    );
  }
  async setPerformanceConfig(e) {
    if (!e) return !1;
    const t = this.hasOwn(e, "sleepDelay") ? e.sleepDelay : e.sleepTime;
    return (null != t && (await this.setLighting({ sleepDelay: t })), !0);
  }
  async setSystemModeConfig(e) {
    const t = this.pickNumber(e);
    if (void 0 === t) return !1;
    return !1 !== (await this.switchSystemMode(t));
  }
  async setGlobalTravelConfig(e) {
    const t = {};
    return (
      this.hasOwn(e, "globalTouchTravel") &&
        (t.globalTouchTravel = Number(e.globalTouchTravel)),
      this.hasOwn(e, "pressDead") && (t.pressDead = Number(e.pressDead)),
      this.hasOwn(e, "releaseDead") && (t.releaseDead = Number(e.releaseDead)),
      0 !== Object.keys(t).length && (await this.setDB(t))
    );
  }
  async setPerformanceModesConfig(e) {
    if (!Array.isArray(e)) return !1;
    for (const t of e) {
      const e = this.pickNumber(t?.keyValue, t?.key, t?.index);
      if (void 0 !== e) {
        if (void 0 !== t.singleTravel || void 0 !== t.rtFirstTouch) {
          const A = this.pickNumber(t.singleTravel, t.rtFirstTouch);
          if (void 0 !== A) {
            if (
              !1 ===
              (await this.setSingleTravel([e], A, t.touchMode || "single"))
            )
              throw new Error(`setSingleTravel failed: ${e}`);
          }
        }
        if (void 0 !== t.pressTravel) {
          if (!1 === (await this.setRtPressTravel([e], Number(t.pressTravel))))
            throw new Error(`setRtPressTravel failed: ${e}`);
        }
        if (void 0 !== t.releaseTravel) {
          if (
            !1 === (await this.setRtReleaseTravel([e], Number(t.releaseTravel)))
          )
            throw new Error(`setRtReleaseTravel failed: ${e}`);
        }
        if (void 0 !== t.pressDead) {
          if (!1 === (await this.setDp([e], Number(t.pressDead))))
            throw new Error(`setDp failed: ${e}`);
        }
        if (void 0 !== t.releaseDead) {
          if (!1 === (await this.setDr([e], Number(t.releaseDead))))
            throw new Error(`setDr failed: ${e}`);
        }
        if (void 0 !== t.axis) {
          if (!1 === (await this.setAxis([e], Number(t.axis))))
            throw new Error(`setAxis failed: ${e}`);
        }
        if (void 0 !== t.touchMode) {
          if (
            !1 ===
            (await this.setPerformanceMode([
              { keyValue: e, touchMode: t.touchMode },
            ]))
          )
            throw new Error(`setPerformanceMode failed: ${e}`);
        }
      }
    }
    return (this.syncDeviceInfo(), !0);
  }
  async setKeyMatrixConfig(e) {
    if (!Ml.some((t) => Array.isArray(e[t]))) return !1;
    await this.resetAdvancedKeyBindings();
    for (const t of Ml) {
      const A = e[t];
      if (!Array.isArray(A)) continue;
      const i = Ml.indexOf(t),
        a = [];
      for (const e of A) {
        const t = this.pickNumber(e?.key, e?.keyValue, e?.index);
        if (void 0 === t) continue;
        const A = this.getKeyMatrixHardwareValue(e, t),
          s = { key: t, layout: i, value: A };
        if (!1 === (await this.keyboard.setKey([s])))
          throw new Error(`setKey failed: ${t}`);
        a.push({ ...(ee.cloneDeep(e) || {}), key: t, layout: i, value: A });
      }
      this.deviceInfo[t] = a;
    }
    return ((this.deviceInfo.advancedKey = []), this.syncDeviceInfo(), !0);
  }
  async setAdvancedKeysConfig(e) {
    if (!Array.isArray(e)) return !1;
    const t = ee.cloneDeep(e),
      A = new Set(),
      i = new Set();
    await this.resetAdvancedKeyBindings();
    for (const a of t) {
      const e = `${a?.keyType || a?.type || ""}`.toUpperCase();
      if (e)
        if ("SOCD" === e) {
          const e = this.pickNumber(a.pos1, a.keyValue),
            t = this.pickNumber(a.pos2);
          if (void 0 === e || void 0 === t) continue;
          const i = this.getAdvancedPairKey(e, t);
          if (A.has(i)) continue;
          (A.add(i),
            await this.setSocd({
              ...a,
              pos1: e,
              pos2: t,
              key1: this.pickNumber(a.key1, e),
              key2: this.pickNumber(a.key2, t),
              type: a.type ?? 0,
              mode: a.mode ?? 0,
              delay: a.delay ?? 0,
            }));
        } else if ("DKS" === e) {
          const e = this.pickNumber(a.keyValue, a.key, a.index);
          if (void 0 === e) continue;
          await this.setDKs({ ...a, keyValue: e });
        } else if ("MPT" === e) {
          const e = this.pickNumber(a.keyValue, a.key, a.index);
          if (void 0 === e) continue;
          await this.setMpt({ ...a, keyValue: e });
        } else if ("MT" === e) {
          const e = this.pickNumber(a.keyValue, a.key, a.index);
          if (void 0 === e) continue;
          await this.setMt({ ...a, keyValue: e });
        } else if ("TGL" === e) {
          const e = this.pickNumber(a.keyValue, a.key, a.index);
          if (void 0 === e) continue;
          await this.setTGL({ ...a, keyValue: e });
        } else if ("END" === e) {
          const e = this.pickNumber(a.keyValue, a.key, a.index);
          if (void 0 === e) continue;
          await this.setEnd({ ...a, keyValue: e });
        } else i.add(e);
    }
    if (i.size > 0)
      throw new Error(
        `Unsupported advanced key type: ${Array.from(i).join(", ")}`,
      );
    return (this.syncDeviceInfo(), !0);
  }
  async setCustomLightingConfig(e) {
    if (!Array.isArray(e)) return !1;
    0 === this.deviceInfo.keyInfo.length && (await this.defKey());
    const t =
        e.length > 0
          ? e
          : this.deviceInfo.keyInfo.map((e) => ({
              keyValue: e.keyValue,
              r: 0,
              g: 0,
              b: 0,
            })),
      A = [];
    for (const i of t) {
      const e = this.pickNumber(i?.keyValue, i?.key, i?.index);
      if (void 0 === e) continue;
      const t = this.getRgbValue(i),
        a = { key: e, r: t.r, g: t.g, b: t.b };
      if (!1 === (await this.keyboard.setCustomLighting(a)))
        throw new Error(`setCustomLighting failed: ${e}`);
      A.push({
        ...(ee.cloneDeep(i) || {}),
        keyValue: e,
        r: a.r,
        g: a.g,
        b: a.b,
      });
    }
    return (
      await this.keyboard.saveCustomLighting(),
      (this.deviceInfo.customLighting = A),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setMacroConfig(e) {
    if (!Array.isArray(e)) return !1;
    let t = 0;
    for (const A of e) {
      const e = A?.params ?? A?.param ?? A?.keyParams ?? A,
        i = this.pickNumber(e?.index, e?.macroId, A?.index, A?.macroId, A?.id),
        a = this.pickNumber(e?.key, e?.keyValue, A?.key, A?.keyValue),
        s = void 0 === i ? null : this.getMacroConfigBinding(i);
      if (void 0 === a && !s) continue;
      const n = this.getMacroConfigPayload(A);
      if (!n) {
        t++;
        continue;
      }
      if (!1 === (await this.setMacro(n.params, n.macroData)))
        throw new Error(`setMacro failed: ${n.params.key}`);
    }
    if (t > 0)
      throw new Error(`Skipped ${t} macro item(s) without complete macro data`);
    return (this.syncDeviceInfo(), !0);
  }
  async getBaseInfo() {
    return (
      (this.deviceInfo.baseInfo = await this.keyboard.getBaseInfo()),
      (this.deviceInfo.baseInfo.latestVersion = "1.0.8"),
      (this.deviceInfo.baseInfo.appVersion =
        this.deviceInfo.baseInfo.appVersion.replace("App V", "")),
      this.deviceInfo.baseInfo && 4 == this.deviceInfo.baseInfo.KeyType
        ? (this.deviceInfo.rateList = kl)
        : (this.deviceInfo.rateList = Bl),
      this.deviceInfo.baseInfo
    );
  }
  async getProtocolVersion() {
    try {
      const e = await this.keyboard.getApi({
        type: "ORDER_TYPE_PROTOCOL_VERSION",
      });
      ((this.deviceInfo.flag = 0), (this.version = e));
    } catch (e) {
      console.error("获取协议版本失败:", e);
    }
  }
  async getDeviceInfo() {
    return { isWired: !0, battery: this.deviceInfo.battery };
  }
  async getDeviceAllData() {
    if (
      ((this.deviceInfo.advancedKey = []),
      await this.getProtocolVersion(),
      await this.defKey(),
      await this.getRtRange(),
      await this.getAxoSome(),
      await this.getLayoutKeyInfo(),
      await this.getBaseInfo(),
      await this.getLighting(),
      await this.getCustomLighting(),
      await this.getGlobalTouchTravel(),
      await this.getRateofReturn(),
      await this.getWinOrMac(),
      await this.getConfig(),
      this.deviceInfo.precision &&
        this.deviceInfo.axisList &&
        Array.isArray(this.deviceInfo.axisList))
    ) {
      const e = this.deviceInfo.axisList
          .map((e) => parseFloat(e.drive_range))
          .filter((e) => !isNaN(e)),
        t = e.length > 0 ? Math.min(...e) : null;
      this.deviceInfo.globalTravelRange = {
        minTouchTravel: this.deviceInfo.precision.minTouchTravel,
        precision: this.deviceInfo.precision.precision,
        maxTouchTravel: null !== t ? t : 0,
      };
    }
    (await this.getPerformanceMode(),
      (this.deviceInfo.deviceOpen = !0),
      this.keyboard.on("getCmd", async (e) => {
        e &&
          void 0 !== e.configID &&
          Number(e.configID) !== this.deviceInfo.profile &&
          (await this.delay(4e3),
          await this.getDeviceAllData(),
          xe().setDeviceInfo(this.deviceInfo));
      }),
      xe().setDeviceInfo(this.deviceInfo));
  }
  waitReportingRateReconnect(e = 12e3) {
    return new Promise((t) => {
      const A = window.setTimeout(() => {
        this.reportingRateReconnectResolver &&
          ((this.reportingRateReconnectResolver = null), t(!1));
      }, e);
      this.reportingRateReconnectResolver = (e) => {
        (window.clearTimeout(A), t(e));
      };
    });
  }
  waitFactoryResetReconnect(e = 12e3) {
    return new Promise((t) => {
      const A = window.setTimeout(() => {
        ((this.factoryResetReconnectResolver = null), t(!1));
      }, e);
      this.factoryResetReconnectResolver = (e) => {
        (window.clearTimeout(A), t(e));
      };
    });
  }
  async waitForAuthorizedDeviceReconnect(e, t = 1e4, A = 500) {
    const i = Date.now();
    for (; Date.now() - i < t;) {
      const t = (await navigator.hid.getDevices()).find(
        (t) =>
          t.vendorId === e.vendorId &&
          t.productId === e.productId &&
          t.collections?.some((e) => 1 === e.usage && 65440 === e.usagePage),
      );
      if (t)
        try {
          const A = new Ce({
              configs: [
                { vendorId: 9642, productId: 4097, usagePage: 65440, usage: 1 },
              ],
              usage: 1,
              usagePage: [65440],
            }),
            i = (await A.getDevices()).find(
              (t) =>
                t.vendorId === e.vendorId &&
                t.productId === e.productId &&
                t.collections?.some(
                  (e) => 1 === e.usage && 65440 === e.usagePage,
                ),
            );
          if (i) {
            const { id: e } = i,
              a = await A.init(e);
            if (a)
              return (
                (this.keyboard = A),
                (this.deviceInfo.deviceId = e),
                a.data || t
              );
          }
        } catch {}
      await this.delay(A);
    }
    return null;
  }
  async setReportingRate(e) {
    return (await this.keyboard.setRateOfReturn(e), !0);
  }
  async defKey() {
    const e = await this.keyboard.defKey();
    ((this.originKeyLayout = e), (this.deviceInfo.keyInfo = e.flat()));
  }
  async getLayoutKeyInfo() {
    0 === this.deviceInfo.keyInfo.length && (await this.defKey());
    const e = this.deviceInfo.keyInfo,
      t = [
        { layout: 0, key: "fn1" },
        { layout: 1, key: "fn2" },
        { layout: 2, key: "fn3" },
        { layout: 3, key: "fn4" },
      ];
    for (const { layout: i, key: a } of t) {
      const t = e.map((e) => ({ key: e.keyValue, layout: i })),
        s = [];
      for (const e of t)
        try {
          const t = (await this.keyboard.getLayoutKeyInfo([e])).map((e) => ({
            ...e,
            value: 1 === e.value ? 0 : e.value,
          }));
          s.push(...t);
        } catch (A) {}
      this.deviceInfo[a] = s;
    }
  }
  async isMacroDelete(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e,
    );
    let A = 0;
    (-1 !== t &&
      (A = 6 == this.deviceInfo.performanceModes[t].advancedKeyMode ? 1 : 0),
      1 === A &&
        (await this.deleteKey(e),
        (this.deviceInfo.performanceModes[t].advancedKeyMode = 0)));
    const i = this.deviceInfo.fn1.findIndex((t) => t.key === e);
    if (-1 !== i) {
      const {
        macroId: e,
        mode: t,
        num: A,
        delay: a,
        len: s,
        ...n
      } = this.deviceInfo.fn1[i];
      this.deviceInfo.fn1[i] = n;
    }
  }
  async setKey(e, t) {
    const A = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.key,
    );
    if (-1 !== A && 0 == e.layout) {
      const t = this.deviceInfo.performanceModes[A].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(t) && (await this.deleteHighLevelKey(e.key));
    }
    const i = await this.keyboard.setKey([e]);
    if (
      !Array.isArray(i) ||
      1 !== i.length ||
      i[0].key !== e.key ||
      i[0].layout !== e.layout
    )
      return !1;
    {
      let t;
      if (0 === e.layout) t = this.deviceInfo.fn1;
      else if (1 === e.layout) t = this.deviceInfo.fn2;
      else if (2 === e.layout) t = this.deviceInfo.fn3;
      else {
        if (3 !== e.layout) return !1;
        t = this.deviceInfo.fn4;
      }
      const A = t.findIndex((t) => t.key === e.key);
      -1 !== A && (t[A] = e);
    }
    return (this.syncDeviceInfo(), !0);
  }
  async clearAllKey() {
    const e = this.deviceInfo.systemMode;
    try {
      const e = this.deviceInfo.keyInfo;
      if (this.deviceInfo.performanceModes.length > 0)
        for (const A of this.deviceInfo.performanceModes)
          [1, 2, 4, 5, 6, 8].includes(A.advancedKeyMode) &&
            (await this.deleteHighLevelKey(A.keyValue));
      const t = [0, 1];
      for (const A of t) {
        const t = 0 === A ? "win" : "mac";
        (await this.keyboard.switchSystemMode(t), await this.delay(2e3));
        const i = 0 === A ? Rl : Sl;
        for (const A of e) {
          const { keyValue: e } = A;
          for (let t = 0; t <= 3; t++) {
            const A = i[e]?.[t]?.value ?? 0;
            await this.keyboard.setKey([{ key: e, layout: t, value: A }]);
          }
        }
      }
    } catch (t) {
      return (console.error("恢复默认按键失败", t), !1);
    } finally {
      await this.switchSystemMode(e);
    }
  }
  async closedLighting() {
    const e = await this.keyboard.closedLighting();
    this.deviceInfo.lightInfo &&
      e &&
      ((this.deviceInfo.lightInfo.open = !1), this.syncDeviceInfo());
  }
  async getLighting() {
    const e = await this.keyboard.getLighting();
    let t,
      A = !1;
    ((A = 7 === e.staticColor), (t = !1 === e.open ? -1 : e.mode));
    const i = { ...e, chroma: A, mode: t };
    ((this.deviceInfo.lightInfo = i),
      (this.deviceInfo.performance.sleepDelay = i.sleepDelay));
  }
  async setLighting(e) {
    const t = {
      open: !0,
      direction: !1,
      superResponse: !1,
      speed: 3,
      colors: [
        "#ff0000",
        "#00ff00",
        "#7f7f00",
        "#0000ff",
        "#7f007f",
        "#007f7f",
        "#ffffff",
      ],
      mode: 0,
      luminance: 4,
      sleepDelay: 0,
      staticColor: 0,
      type: "dynamic",
    };
    if (
      (null != e.sleepDelay &&
        ((this.deviceInfo.lightInfo.sleepDelay = e.sleepDelay),
        (this.deviceInfo.performance.sleepDelay = e.sleepDelay)),
      null != e.direction &&
        (this.deviceInfo.lightInfo.direction = e.direction),
      null != e.speed && (this.deviceInfo.lightInfo.speed = e.speed),
      null != e.luminance &&
        (this.deviceInfo.lightInfo.luminance = e.luminance),
      void 0 !== e.color &&
        ((this.deviceInfo.lightInfo.colors[3] = e.color),
        (this.deviceInfo.lightInfo.staticColor = 3),
        (this.deviceInfo.lightInfo.type = "static")),
      void 0 !== e.mode &&
        -1 != e.mode &&
        (0 == e.mode
          ? ((this.deviceInfo.lightInfo.mode = e.mode),
            (this.deviceInfo.lightInfo.type = "static"))
          : ((this.deviceInfo.lightInfo.mode = e.mode),
            (this.deviceInfo.lightInfo.type = "dynamic"))),
      void 0 !== e.mode && -1 == e.mode)
    )
      (await this.keyboard.closedLighting(),
        (this.deviceInfo.lightInfo.open = !1),
        (this.deviceInfo.lightInfo.mode = -1));
    else {
      const e = { ...t, ...(this.deviceInfo.lightInfo || {}), open: !0 };
      (await this.keyboard.setLighting(e),
        (e.chroma = 7 === e.staticColor),
        Object.assign(this.deviceInfo.lightInfo, e));
    }
    ((this.deviceInfo.performance.sleepDelay =
      this.deviceInfo.lightInfo.sleepDelay),
      this.syncDeviceInfo());
  }
  async setLightChroma(e) {
    1 == e.chroma
      ? ((this.deviceInfo.lightInfo.staticColor = 7),
        (this.deviceInfo.lightInfo.type = "static"),
        (this.deviceInfo.lightInfo.chroma = !0))
      : ((this.deviceInfo.lightInfo.staticColor = 3),
        (this.deviceInfo.lightInfo.type = "static"),
        (this.deviceInfo.lightInfo.chroma = !1));
    const t = { ...(this.deviceInfo.lightInfo || {}), open: !0 };
    return (await this.keyboard.setLighting(t), this.syncDeviceInfo(), !0);
  }
  async getCustomLighting() {
    try {
      const t = Array.from(
          new Set(this.deviceInfo.keyInfo.map((e) => e.keyValue)),
        ),
        A = [];
      for (const i of t)
        try {
          const e = await this.keyboard.getCustomLighting(i);
          if (e) {
            const t = { keyValue: e.key, r: e.R, g: e.G, b: e.B };
            A.push(t);
          }
        } catch (e) {}
      this.deviceInfo.customLighting = A;
    } catch (e) {
      this.deviceInfo.customLighting = [];
    }
  }
  async customSetLighting(e) {
    (Array.isArray(this.deviceInfo.customLighting) &&
      0 !== this.deviceInfo.customLighting.length) ||
      (await this.getCustomLighting());
    const t = { key: e.key, r: e.r, g: e.g, b: e.b };
    if (await this.keyboard.setCustomLighting(t)) {
      const e = this.deviceInfo.customLighting.findIndex(
        (e) => e.keyValue === t.key,
      );
      -1 !== e &&
        (this.deviceInfo.customLighting[e] = {
          ...this.deviceInfo.customLighting[e],
          r: t.r,
          g: t.g,
          b: t.b,
        });
    }
    return (
      await this.keyboard.saveCustomLighting(),
      this.syncDeviceInfo(),
      !0
    );
  }
  async resetCustomLighting() {
    const e = Array.from(
      new Set(this.deviceInfo.keyInfo.map((e) => e.keyValue)),
    );
    for (const A of e)
      try {
        const e = { key: A, r: 0, g: 0, b: 0 };
        await this.keyboard.setCustomLighting(e);
        await this.keyboard.saveCustomLighting();
      } catch (t) {}
    ((this.deviceInfo.customLighting = []), this.syncDeviceInfo());
  }
  async getLogoLighting() {
    await this.keyboard.getLogoLighting();
  }
  async setLogoLighting() {}
  async getGlobalTouchTravel() {
    const e = await this.keyboard.getGlobalTouchTravel();
    e &&
      ((this.deviceInfo.globalTouchTravel = e.globalTouchTravel),
      (this.deviceInfo.pressDead = e.pressDead),
      (this.deviceInfo.releaseDead = e.releaseDead));
  }
  async setDB(e) {
    const t = 0,
      A = 0,
      i = 0,
      a = {
        globalTouchTravel: this.deviceInfo.globalTouchTravel ?? t,
        pressDead: this.deviceInfo.pressDead ?? A,
        releaseDead: this.deviceInfo.releaseDead ?? i,
        ...e,
      };
    try {
      return (
        !!(await this.keyboard.setDB(a)) &&
        ((this.deviceInfo.globalTouchTravel = a.globalTouchTravel),
        (this.deviceInfo.pressDead = a.pressDead),
        (this.deviceInfo.releaseDead = a.releaseDead),
        this.syncDeviceInfo(),
        !0)
      );
    } catch (s) {
      return !1;
    }
  }
  async getPerformanceMode() {
    try {
      const t = Array.from(
          new Set(this.deviceInfo.keyInfo.map((e) => e.keyValue)),
        ),
        A = [];
      let i = 0.1;
      for (const a of t) {
        await this.delay(5);
        try {
          const e = await this.keyboard.getPerformanceMode(a);
          if (e) {
            const t = await this.getSingleTravel(a),
              s = await this.getRtTravel(a),
              n = await this.getDpDr(a);
            await this.delay(5);
            const o = await this.getAxis(a);
            let r = 0,
              l = 0;
            this.deviceInfo.precision &&
              ((r = this.deviceInfo.precision.minTouchTravel),
              (l = this.deviceInfo.precision.precision));
            let c = 3.3,
              d = null,
              g = null;
            if (
              this.deviceInfo.axisList &&
              Array.isArray(this.deviceInfo.axisList) &&
              null != o.axis
            ) {
              const e = this.deviceInfo.axisList.find(
                (e) => e.index === o.axis,
              );
              e &&
                ((c = parseFloat(e.drive_range) || 0),
                (d = e.axis_name),
                (g = e.axis_color));
            }
            const u = {
              keyValue: a,
              singleTravel: parseFloat(t),
              pressTravel: s.pressTravel,
              releaseTravel: s.releaseTravel,
              pressDead: n.pressDead,
              releaseDead: n.releaseDead,
              axis: o.axis,
              axisName: d,
              axisColor: g,
              touchMode:
                "global" == e.touchMode || "single" == e.touchMode
                  ? "single"
                  : "rt",
              advancedKeyMode: e.advancedKeyMode,
              minRTTouchTravel: r,
              minTouchTravel: i,
              precision: l,
              maxTouchTravel: c,
            };
            (A.push(u), await this.advancedKey(u.advancedKeyMode, a));
          }
        } catch (e) {}
      }
      this.deviceInfo.performanceModes = A;
    } catch (e) {
      this.deviceInfo.performanceModes = [];
    }
  }
  async advancedKey(e, t) {
    switch (e) {
      case 1:
        await this.getDksAll(t);
        break;
      case 2:
        await this.getMpt(t);
        break;
      case 3:
        await this.getMt(t);
        break;
      case 4:
        await this.getTGL(t);
        break;
      case 5:
        await this.getEnd(t);
        break;
      case 6:
        await this.getMacro(t);
        break;
      case 8:
        await this.getSocd(t);
    }
  }
  async setAdvancedKeyMode(e, t) {
    const A = this.deviceInfo.performanceModes.findIndex(
      (e) => e.keyValue === t,
    );
    -1 !== A &&
      ((this.deviceInfo.performanceModes[A].advancedKeyMode = e),
      this.syncDeviceInfo());
  }
  async setPerformanceMode(e) {
    for (const A of e)
      try {
        const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === A.keyValue,
          ),
          t =
            -1 !== e ? this.deviceInfo.performanceModes[e].advancedKeyMode : 0;
        if (
          !(await this.keyboard.setPerformanceMode(A.keyValue, A.touchMode, t))
        )
          return !1;
        -1 !== e &&
          ((this.deviceInfo.performanceModes[e] = {
            ...this.deviceInfo.performanceModes[e],
            touchMode: A.touchMode,
          }),
          this.syncDeviceInfo());
      } catch (t) {
        return !1;
      }
    return !0;
  }
  async resetDistance(e) {
    if (!Array.isArray(e) || 0 === e.length) return !1;
    await this.setSingleTravel(e, 2, "single");
  }
  async getSingleTravel(e) {
    return await this.keyboard.getSingleTravel(e, 3);
  }
  async getRtTravel(e) {
    return await this.keyboard.getRtTravel(e);
  }
  async getDpDr(e) {
    return await this.keyboard.getDpDr(e);
  }
  async getAxis(e) {
    return await this.keyboard.getAxis(e);
  }
  async setSingleTravel(e, t, A) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const i = 0 === t ? 0 : 3,
      a = e.map((e) => ({ keyValue: e, value: t, decimal: i, touchMode: A }));
    await this.setPerformanceMode(a);
    for (const n of a)
      try {
        const e = await this.keyboard.setSingleTravel(
          n.keyValue,
          n.value,
          n.decimal,
        );
        if (!e) return !1;
        {
          const t = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === n.keyValue,
          );
          -1 !== t &&
            (this.deviceInfo.performanceModes[t] = {
              ...this.deviceInfo.performanceModes[t],
              singleTravel: Number(e),
            });
        }
      } catch (s) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async setRtPressTravel(e, t) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const A = e.map((e) => ({ keyValue: e, value: t, touchMode: "rt" }));
    await this.setPerformanceMode(A);
    for (const a of A)
      try {
        if (!(await this.keyboard.setRtPressTravel(a.keyValue, a.value)))
          return !1;
        {
          const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === a.keyValue,
          );
          -1 !== e &&
            (this.deviceInfo.performanceModes[e] = {
              ...this.deviceInfo.performanceModes[e],
              pressTravel: a.value,
            });
        }
      } catch (i) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async setRtReleaseTravel(e, t) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const A = e.map((e) => ({ keyValue: e, value: t, touchMode: "rt" }));
    await this.setPerformanceMode(A);
    for (const a of A)
      try {
        if (!(await this.keyboard.setRtReleaseTravel(a.keyValue, a.value)))
          return !1;
        {
          const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === a.keyValue,
          );
          -1 !== e &&
            (this.deviceInfo.performanceModes[e] = {
              ...this.deviceInfo.performanceModes[e],
              releaseTravel: a.value,
            });
        }
      } catch (i) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async setDp(e, t) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const A = e.map((e) => ({ keyValue: e, value: t }));
    for (const a of A)
      try {
        if (!1 === (await this.keyboard.setDp(a.keyValue, a.value))) return !1;
        {
          const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === a.keyValue,
          );
          -1 !== e &&
            (this.deviceInfo.performanceModes[e] = {
              ...this.deviceInfo.performanceModes[e],
              pressDead: a.value,
            });
        }
      } catch (i) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async setDr(e, t) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const A = e.map((e) => ({ keyValue: e, value: t }));
    for (const a of A)
      try {
        if (!1 === (await this.keyboard.setDr(a.keyValue, a.value))) return !1;
        {
          const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === a.keyValue,
          );
          -1 !== e &&
            (this.deviceInfo.performanceModes[e] = {
              ...this.deviceInfo.performanceModes[e],
              releaseDead: a.value,
            });
        }
      } catch (i) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async setAxis(e, t) {
    if (!Array.isArray(e) || 0 === e.length || isNaN(t)) return !1;
    const A = e.map((e) => ({ keyValue: e, value: t }));
    for (const a of A)
      try {
        if (!(await this.keyboard.setAxis(a.keyValue, a.value))) return !1;
        {
          const e = this.deviceInfo.performanceModes.findIndex(
            (e) => e.keyValue === a.keyValue,
          );
          if (-1 !== e) {
            let t = null,
              A = null,
              i = null;
            if (
              this.deviceInfo.axisList &&
              Array.isArray(this.deviceInfo.axisList) &&
              null != a.value
            ) {
              const e = this.deviceInfo.axisList.find(
                (e) => e.index === a.value,
              );
              e && ((t = e.drive_range), (A = e.axis_name), (i = e.axis_color));
            }
            this.deviceInfo.performanceModes[e] = {
              ...this.deviceInfo.performanceModes[e],
              axis: a.value,
              driveRange: t,
              axisName: A,
              axisColor: i,
            };
          }
        }
      } catch (i) {
        return !1;
      }
    return (this.syncDeviceInfo(), !0);
  }
  async getRm6X21Travel() {
    try {
      const e = await this.keyboard.getRm6X21Travel(),
        t = e.travels,
        A = e.status;
      if (
        !Array.isArray(t) ||
        t.length < 6 ||
        !Array.isArray(A) ||
        A.length < 6
      )
        return;
      let i = [],
        a = [];
      this.originKeyLayout.forEach((e, s) => {
        e.forEach((e) => {
          const { location: s } = e,
            { row: n, col: o } = s;
          if (t[n] && A[n] && o < t[n].length && o < A[n].length) {
            const e = t[n][o],
              s = A[n][o];
            (i.push(e), a.push(s));
          }
        });
      });
      const s = Math.max(...i),
        n = Math.max(...a);
      xe().setDeviceInfo({
        ...this.deviceInfo,
        testTravel: s,
        testTravelStatus: n,
      });
    } catch (e) {}
  }
  async travelTestOpen() {
    this.travelTestTimerId = setInterval(async () => {
      await this.getRm6X21Travel();
    }, 50);
  }
  async travelTestClose() {
    return (
      this.travelTestTimerId &&
        (clearInterval(this.travelTestTimerId),
        (this.travelTestTimerId = null)),
      (this.deviceInfo.testTravel = 0),
      (this.deviceInfo.testTravelStatus = 0),
      this.syncDeviceInfo(),
      !0
    );
  }
  async calibrationStart() {
    return (await this.keyboard.calibrationStart(), !0);
  }
  async calibrationEnd() {
    return (
      this.keyTypeMap.clear(),
      await this.keyboard.calibrationEnd(),
      (this.deviceInfo.calibrations = 0),
      (this.deviceInfo.calibrationsTravels = 0),
      (this.deviceInfo.calibrationTimes = 0),
      !0
    );
  }
  async getRm6X21Calibration() {
    const e = await this.keyboard.getRm6X21Calibration(),
      t = e.calibrations,
      A = e.travels;
    if (Array.isArray(t) && 6 === t.length) {
      let e = [];
      this.originKeyLayout.forEach((i, a) => {
        i.forEach((i) => {
          const { keyValue: a, location: s } = i,
            { row: n, col: o } = s;
          if (t[n] && A[n] && o < t[n].length && o < A[n].length) {
            const i = t[n][o],
              s = A[n][o];
            s > 3 && this.keyTypeMap.set(a, 1);
            const r = this.keyTypeMap.get(a) || 0;
            e.push({ keyValue: a, value: 1e3 * i, travel: s, type: r });
          }
        });
      });
      const i = e.length > 0 ? Math.max(...e.map((e) => e.travel)) : 0;
      return (
        (this.deviceInfo.calibrations = e),
        (this.deviceInfo.calibrationsTravels = i),
        { calibrations: e, calibrationsTravels: i }
      );
    }
  }
  async getDks() {
    await this.keyboard.getDks(4, "Layout_DKS1");
  }
  async getDksAll(e) {
    try {
      const t = await this.keyboard.getDksTravel(e, "Layout_DB1"),
        A = await this.keyboard.getDksTravel(e, "Layout_DB3"),
        i = await this.keyboard.getDksAll(e),
        a = await this.keyboard.getTrpsAll(e),
        s = this.binaryToTriggerPoints(a.trps1),
        n = this.binaryToTriggerPoints(a.trps2),
        o = this.binaryToTriggerPoints(a.trps3),
        r = {
          keyType: "DKS",
          keyValue: e,
          db: t,
          db2: A,
          trps1: s,
          trps2: n,
          trps3: o,
          trps4: this.binaryToTriggerPoints(a.trps4),
          ...i,
        };
      this.deviceInfo.advancedKey.push(r);
    } catch (t) {}
  }
  decimalTo8BitBinary(e) {
    return (e >>> 0).toString(2).padStart(8, "0");
  }
  binaryToTriggerPoints(e) {
    const t = this.decimalTo8BitBinary(e);
    return [
      parseInt(t[7]),
      parseInt(t[6]),
      parseInt(t[5]),
      parseInt(t[3]),
      parseInt(t[2]),
      parseInt(t[1]),
      parseInt(t[0]),
    ];
  }
  triggerPointsToBinary(e) {
    if (7 !== e.length)
      throw new Error(`触发点数组必须是 7 位，当前为: ${e.length}`);
    if (!e.every((e) => 0 === e || 1 === e))
      throw new Error(`触发点数组值必须为 0 或 1，当前: ${e}`);
    const t = e[3];
    return `${e[6]}${e[5]}${e[4]}${t}${t}${e[2]}${e[1]}${e[0]}`;
  }
  triggerPointsToDecimal(e) {
    if (0 === e) e = [0, 0, 0, 0, 0, 0, 0];
    else if (!Array.isArray(e)) throw new Error("points 必须是数组或 0");
    const t = this.triggerPointsToBinary(e);
    return parseInt(t, 2);
  }
  async setDKs(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.keyValue,
    );
    if (-1 !== t) {
      const A = this.deviceInfo.performanceModes[t].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(A) &&
        (await this.deleteHighLevelKey(e.keyValue));
    }
    const A = this.triggerPointsToDecimal(e.trps1 ?? 0),
      i = this.triggerPointsToDecimal(e.trps2 ?? 0),
      a = this.triggerPointsToDecimal(e.trps3 ?? 0),
      s = this.triggerPointsToDecimal(e.trps4 ?? 0),
      n = {
        key: e.keyValue,
        dks: [e.dks1 ?? 0, e.dks2 ?? 0, e.dks3 ?? 0, e.dks4 ?? 0],
        trps: [A, i, a, s],
        dbs: [1e3 * e.db, 1e3 * e.db2],
      };
    if (await this.keyboard.setDks(n)) {
      const t = this.binaryToTriggerPoints(A),
        o = this.binaryToTriggerPoints(i),
        r = this.binaryToTriggerPoints(a),
        l = this.binaryToTriggerPoints(s),
        c = {
          keyType: "DKS",
          keyValue: e.keyValue,
          db: e.db,
          db2: e.db2,
          trps1: t,
          trps2: o,
          trps3: r,
          trps4: l,
          dks1: e.dks1 ?? 0,
          dks2: e.dks2 ?? 0,
          dks3: e.dks3 ?? 0,
          dks4: e.dks4 ?? 0,
        },
        d = this.deviceInfo.advancedKey.findIndex((e) => e.keyValue === n.key);
      return (
        -1 !== d && this.deviceInfo.advancedKey.splice(d, 1),
        this.deviceInfo.advancedKey.push(c),
        await this.setAdvancedKeyMode(1, n.key),
        this.syncDeviceInfo(),
        !0
      );
    }
    return !1;
  }
  async deleteHighLevelKey(e) {
    await this.deleteKey(e);
    const t = this.deviceInfo.advancedKey.findIndex((t) => t.keyValue === e);
    -1 !== t && this.deviceInfo.advancedKey.splice(t, 1);
    const A = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e,
    );
    return (
      -1 !== A && (this.deviceInfo.performanceModes[A].advancedKeyMode = 0),
      this.syncDeviceInfo(),
      !0
    );
  }
  async deleteKey(e) {
    await this.keyboard.deleteKey(e);
  }
  async getMpt(e) {
    try {
      const t = await this.keyboard.getMpt(e);
      if (t) {
        const A = {
          keyType: "MPT",
          keyValue: e,
          dks1: t.dks[0],
          dks2: t.dks[1],
          dks3: t.dks[2],
          dbs1: t.dbs[0],
          dbs2: t.dbs[1],
          dbs3: t.dbs[2],
        };
        this.deviceInfo.advancedKey.push(A);
      }
    } catch (t) {}
  }
  async setMpt(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.keyValue,
    );
    if (-1 !== t) {
      const A = this.deviceInfo.performanceModes[t].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(A) &&
        (await this.deleteHighLevelKey(e.keyValue));
    }
    const A = e.dbs1 ?? 0,
      i = e.dbs2 ?? 0,
      a = e.dbs3 ?? 0,
      s = {
        key: e.keyValue,
        dks: [e.dks1 ?? 0, e.dks2 ?? 0, e.dks3 ?? 0],
        dbs: [A, i, a],
      },
      n = await this.keyboard.setMpt(s),
      o = this.deviceInfo.advancedKey.findIndex((e) => e.keyValue === s.key),
      r = {
        keyType: "MPT",
        keyValue: s.key,
        dks1: s.dks[0],
        dks2: s.dks[1],
        dks3: s.dks[2],
        dbs1: s.dbs[0],
        dbs2: s.dbs[1],
        dbs3: s.dbs[2],
      };
    return (
      n &&
        (-1 !== o && this.deviceInfo.advancedKey.splice(o, 1),
        this.deviceInfo.advancedKey.push(r),
        await this.setAdvancedKeyMode(2, s.key)),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getMt(e) {
    try {
      const t = await this.keyboard.getMtorTgl(e),
        A = await this.keyboard.getDksAll(e);
      if (A) {
        const i = {
          keyType: "MT",
          keyValue: e,
          dks1: A.dks1,
          dks2: A.dks2,
          delay: t,
        };
        this.deviceInfo.advancedKey.push(i);
      }
    } catch (t) {}
  }
  async setMt(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.keyValue,
    );
    if (-1 !== t) {
      const A = this.deviceInfo.performanceModes[t].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(A) &&
        (await this.deleteHighLevelKey(e.keyValue));
    }
    const A = 0 === e.delay ? 0 : Math.floor(e.delay) / 10,
      i = { key: e.keyValue, dks: [e.dks1 ?? 0, e.dks2 ?? 0], delay: A },
      a = await this.keyboard.setMT(i),
      s = this.deviceInfo.advancedKey.findIndex((e) => e.keyValue === i.key),
      n = {
        keyType: "MT",
        keyValue: i.key,
        dks1: e.dks1,
        dks2: e.dks2,
        delay: 10 * A,
      };
    return (
      a &&
        (-1 !== s && this.deviceInfo.advancedKey.splice(s, 1),
        this.deviceInfo.advancedKey.push(n),
        await this.setAdvancedKeyMode(3, i.key)),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getTGL(e) {
    try {
      const t = await this.keyboard.getTGL(e);
      if (t) {
        const A = { keyType: "TGL", keyValue: e, dks: t.dks, delay: t.delay };
        this.deviceInfo.advancedKey.push(A);
      }
    } catch (t) {}
  }
  async setTGL(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.keyValue,
    );
    if (-1 !== t) {
      const A = this.deviceInfo.performanceModes[t].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(A) &&
        (await this.deleteHighLevelKey(e.keyValue));
    }
    const A = 0 === e.delay ? 0 : e.delay,
      i = { key: e.keyValue, dks: e.dks, delay: A },
      a = await this.keyboard.setTGL(i),
      s = this.deviceInfo.advancedKey.findIndex((e) => e.keyValue === i.key),
      n = { keyType: "TGL", keyValue: i.key, dks: i.dks, delay: A };
    return (
      a &&
        (-1 !== s && this.deviceInfo.advancedKey.splice(s, 1),
        this.deviceInfo.advancedKey.push(n),
        await this.setAdvancedKeyMode(4, i.key)),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getEnd(e) {
    try {
      const t = await this.keyboard.getEND(e);
      if (t) {
        const A = { keyType: "END", keyValue: e, ...t };
        this.deviceInfo.advancedKey.push(A);
      }
    } catch (t) {}
  }
  async setEnd(e) {
    const t = this.deviceInfo.performanceModes.findIndex(
      (t) => t.keyValue === e.keyValue,
    );
    if (-1 !== t) {
      const A = this.deviceInfo.performanceModes[t].advancedKeyMode;
      [1, 2, 4, 5, 6, 8].includes(A) &&
        (await this.deleteHighLevelKey(e.keyValue));
    }
    const A = { key: e.keyValue, dks: e.dks, delay: e.delay },
      i = await this.keyboard.setEND(A, this.version),
      a = this.deviceInfo.advancedKey.findIndex((e) => e.keyValue === A.key),
      s = { keyType: "END", keyValue: A.key, dks: A.dks, delay: A.delay };
    return (
      i &&
        (-1 !== a && this.deviceInfo.advancedKey.splice(a, 1),
        this.deviceInfo.advancedKey.push(s),
        await this.setAdvancedKeyMode(5, A.key)),
      this.syncDeviceInfo(),
      !0
    );
  }
  async getSocd(e) {
    try {
      const t = await this.keyboard.getSocd(e, this.version);
      if (t) {
        let A = 0;
        e == t.pos1 ? (A = 0) : e == t.pos2 && (A = 1);
        const i = { keyType: "SOCD", keyValue: e, direction: A, ...t };
        this.deviceInfo.advancedKey.push(i);
      }
    } catch (t) {}
  }
  async setSocd(e) {
    (e.del1 && 0 !== e.del1 && (await this.deleteHighLevelKey(e.del1)),
      e.del2 && 0 !== e.del2 && (await this.deleteHighLevelKey(e.del2)),
      await this.deleteHighLevelKey(e.pos1),
      await this.deleteHighLevelKey(e.pos2));
    const t = {
        pos1: e.pos1,
        pos2: e.pos2,
        key1: e.key1,
        key2: e.key2,
        type: e.type,
        mode: e.mode,
        delay: e.delay,
      },
      A = await this.keyboard.setSocd(t, this.version),
      i = { keyType: "SOCD", keyValue: e.pos1, direction: 0, ...t },
      a = { keyType: "SOCD", keyValue: e.pos2, direction: 1, ...t };
    if (A) {
      const A = this.deviceInfo.advancedKey.findIndex(
        (e) => e.keyValue === t.pos1,
      );
      (-1 !== A && this.deviceInfo.advancedKey.splice(A, 1),
        this.deviceInfo.advancedKey.push(i));
      const s = this.deviceInfo.advancedKey.findIndex(
        (e) => e.keyValue === t.pos2,
      );
      (-1 !== s && this.deviceInfo.advancedKey.splice(s, 1),
        this.deviceInfo.advancedKey.push(a),
        await this.setAdvancedKeyMode(8, e.pos1),
        await this.setAdvancedKeyMode(8, e.pos2));
    }
    return (this.syncDeviceInfo(), !0);
  }
  async getMacro(e) {
    try {
      const t = await this.keyboard.getMacro(e);
      if (t) {
        const A = this.deviceInfo.fn1,
          i = A.findIndex((t) => t.key === e);
        -1 !== i &&
          (A[i] = {
            ...A[i],
            value: A[i].key,
            macroId: t.id,
            delay: t.delay,
            mode: t.mode,
            num: t.num,
            len: t.len,
          });
      }
    } catch (t) {}
  }
  async setMacro(e, t) {
    const A = {
        key: e.key,
        index: e.index,
        len: 0,
        mode: e.mode,
        num: e.num,
        delay: e.delay,
      },
      i = Array.isArray(t) ? t : [],
      a = [];
    for (const d of i) {
      const e = Il(d);
      if (!e) {
        console.warn("Sparklink macro action key value not found:", d);
        continue;
      }
      const t = Number(d?.timeDifference ?? d?.delay ?? 0),
        A = Number(d?.keyStatus ?? d?.status);
      a.push({
        keyCode: e.keyCode,
        timeDifference: Number.isFinite(t) && t > 0 ? Math.floor(t) : 0,
        status: 1 === A ? 1 : 0,
      });
    }
    A.len = a.length;
    const s = this.deviceInfo.performanceModes,
      n = s.findIndex((e) => e.keyValue === A.key);
    let o = "global";
    if (-1 !== n) {
      const e = s[n];
      o = e.touchMode;
      const t = e.advancedKeyMode;
      [1, 2, 4, 5, 8].includes(t) && (await this.deleteHighLevelKey(A.key));
    }
    (await this.keyboard.setMacro(A, a, o), await this.delay(50));
    const r = await this.keyboard.getPerformanceMode(e.key);
    if (r && 6 !== r.advancedKeyMode) return !1;
    const l = this.deviceInfo.fn1,
      c = l.findIndex((e) => e.key === A.key);
    return (
      -1 !== c &&
        (l[c] = {
          ...l[c],
          value: l[c].key,
          macroId: A.index,
          mode: A.mode,
          num: A.num,
          delay: A.delay,
          len: a.length,
        }),
      await this.setAdvancedKeyMode(6, A.key),
      this.syncDeviceInfo(),
      !0
    );
  }
  async setDeviceProfile(e) {
    ((this.deviceInfo.flag = 1), this.keyboard.off("getCmd"));
    const t = await this.keyboard.switchConfig(e);
    return (
      await this.delay(3e3),
      t && ((this.deviceInfo.profile = e), await this.getDeviceAllData()),
      !0
    );
  }
  async factoryDataReset() {
    return (await this.keyboard.factoryDataReset(), !0);
  }
  async switchSystemMode(e) {
    const t = 0 === e ? "win" : "mac",
      A = await this.keyboard.switchSystemMode(t);
    return (
      (this.deviceInfo.systemMode = A),
      await this.delay(2e3),
      await this.getLayoutKeyInfo(),
      this.syncDeviceInfo(),
      A
    );
  }
  async delay(e) {
    return new Promise((t) => setTimeout(t, e));
  }
  async getRtRange() {
    const e = await this.keyboard.getApi({
      type: "ORDER_TYPE_PRECISION_STROKE",
    });
    return ((this.deviceInfo.precision = e), e);
  }
  async getRateofReturn() {
    const e = await this.keyboard.getApi({ type: "ORDER_TYPE_ROES" });
    this.deviceInfo.performance.reportingRate = e;
  }
  async getWinOrMac() {
    const e = await this.keyboard.getApi({
      type: "ORDER_TYPE_QUERY_WIN_MODEL",
    });
    this.deviceInfo.systemMode = "win" === e?.currentSystem ? 0 : 1;
  }
  async getConfig() {
    const e = await this.keyboard.getApi({
      type: "ORDER_TYPE_CONFIG",
      hArgs: [10],
    });
    e?.configID && (this.deviceInfo.profile = e.configID);
  }
  async getAxoSome() {
    const e = await this.keyboard.getApi({ type: "ORDER_TYPE_AXOSOME" });
    let t = [];
    if (!e)
      return (
        console.warn("getApi 返回 null 或 undefined"),
        (this.deviceInfo.axisList = t),
        t
      );
    if (e.hasAxisSetting) {
      const A = e.axisList.filter((e) => 0 !== e),
        i = ul;
      t = A.map((e, t) => {
        if (0 === e || 23 === e) return null;
        const A = i.find((t) => t.axis_id === e) || null;
        return A ? { ...A, doctrine_range_left: "0.005", index: t } : null;
      });
      const a = t.filter((e) => null !== e);
      return ((this.deviceInfo.axisList = a), a);
    }
    return t;
  }
  async toBoot() {
    return (
      (this.deviceInfo.flag = 1),
      await this.keyboard.toBoot(),
      await this.delay(3e3),
      (this.deviceInfo.flag = 1),
      !0
    );
  }
  hasOwn(e, t) {
    return Object.prototype.hasOwnProperty.call(e || {}, t);
  }
  getConfigErrorMessage(e) {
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
    this.deviceInfo.profile = e;
    const t = await this.keyboard.switchConfig(e);
    if ((await this.delay(3e3), !1 === t))
      throw new Error(`switchConfig failed: ${e}`);
    return t;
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
  getKeyMatrixHardwareValue(e, t) {
    return this.pickNumber(e?.value, e?.keycode, e?.code, t) ?? 0;
  }
  getMacroConfigBinding(e) {
    for (const [t, A] of Ml.entries()) {
      const i = this.deviceInfo[A];
      if (!Array.isArray(i)) continue;
      const a = i.find((t) => this.pickNumber(t?.macroId) === e),
        s = this.pickNumber(a?.key, a?.keyValue, a?.index);
      if (void 0 !== s) return { key: s, layout: t };
    }
    return null;
  }
  getAdvancedPairKey(e, t) {
    return [e, t].sort((e, t) => e - t).join("-");
  }
  async resetAdvancedKeyBindings() {
    const e = new Set(),
      t = Array.isArray(this.deviceInfo.advancedKey)
        ? this.deviceInfo.advancedKey
        : [],
      A = Array.isArray(this.deviceInfo.performanceModes)
        ? this.deviceInfo.performanceModes
        : [];
    for (const i of t) {
      if ("SOCD" === `${i?.keyType || ""}`.toUpperCase()) {
        const t = this.pickNumber(i.pos1, i.keyValue),
          A = this.pickNumber(i.pos2);
        (void 0 !== t && e.add(t), void 0 !== A && e.add(A));
      } else {
        const t = this.pickNumber(i?.keyValue, i?.key, i?.index);
        void 0 !== t && e.add(t);
      }
    }
    for (const i of A)
      if ([1, 2, 3, 4, 5, 6, 8].includes(Number(i?.advancedKeyMode))) {
        const t = this.pickNumber(i?.keyValue, i?.key);
        void 0 !== t && e.add(t);
      }
    for (const i of e) (await this.deleteHighLevelKey(i), await this.delay(50));
    this.deviceInfo.advancedKey = [];
  }
  getRgbValue(e) {
    if ("string" == typeof e?.color) {
      const t = e.color.replace("#", "").trim(),
        A =
          3 === t.length
            ? t
                .split("")
                .map((e) => e + e)
                .join("")
            : t;
      if (/^[0-9a-fA-F]{6}$/.test(A)) {
        const e = parseInt(A, 16);
        return { r: (e >> 16) & 255, g: (e >> 8) & 255, b: 255 & e };
      }
    }
    return {
      r: this.clampByte(e?.r ?? e?.color?.r),
      g: this.clampByte(e?.g ?? e?.color?.g),
      b: this.clampByte(e?.b ?? e?.color?.b),
    };
  }
  getMacroConfigPayload(e) {
    if (!e || "object" != typeof e) return null;
    const t = e.params ?? e.param ?? e.keyParams ?? e,
      A = e.macroData ?? e.macros ?? e.actions ?? e.data ?? e.content;
    if (!Array.isArray(A)) return null;
    const i = this.pickNumber(t?.index, t?.macroId, e.index, e.macroId, e.id);
    if (void 0 === i) return null;
    const a = this.getMacroConfigBinding(i),
      s = this.pickNumber(t?.key, t?.keyValue, e.key, e.keyValue, a?.key);
    return void 0 === s
      ? null
      : {
          params: {
            ...(ee.cloneDeep(t) || {}),
            key: s,
            index: i,
            layout: t?.layout ?? e.layout ?? a?.layout ?? 0,
            mode: t?.mode ?? e.mode ?? 0,
            num: t?.num ?? e.num ?? 1,
            delay: t?.delay ?? e.delay ?? 0,
          },
          macroData: A,
        };
  }
  async refreshAppliedDeviceInfo(e) {
    try {
      (this.hasOwn(e, "systemMode") && (await this.getWinOrMac()),
        (this.hasOwn(e, "lightInfo") ||
          this.hasOwn(e.performance || {}, "sleepDelay") ||
          this.hasOwn(e.performance || {}, "sleepTime")) &&
          (await this.getLighting()),
        ["globalTouchTravel", "pressDead", "releaseDead"].some((t) =>
          this.hasOwn(e, t),
        ) && (await this.getGlobalTouchTravel()),
        (Array.isArray(e.performanceModes) ||
          Array.isArray(e.advancedKey) ||
          Array.isArray(e.macros)) &&
          ((this.deviceInfo.advancedKey = []), await this.getPerformanceMode()),
        Ml.some((t) => Array.isArray(e[t])) && (await this.getLayoutKeyInfo()),
        this.hasOwn(e, "customLighting") && (await this.getCustomLighting()));
    } catch (t) {
      console.error("[SDK] refresh applied Sy config failed:", t);
    }
  }
  async updateBin(e, t) {
    try {
      if (!e || 0 === e.byteLength) throw new Error("Invalid firmware buffer");
      this.deviceInfo.flag = 1;
      const A = await this.keyboard.updateBin(e, t);
      return (
        (this.deviceInfo.flag = 1),
        A && ((this.deviceInfo.flag = 1), await this.delay(2e3)),
        (this.deviceInfo.flag = 1),
        A
      );
    } catch (A) {
      throw A;
    }
  }
  async validateBin() {
    return (await this.delay(1e3), !0);
  }
  async firmwareUpdate(e) {
    try {
      ((this.deviceInfo.updateStatus = 1),
        (this.deviceInfo.updateProgress = 0),
        xe().setDeviceInfoSingle("updateStatus", 1),
        xe().setDeviceInfoSingle("updateProgress", 0));
      await this.keyboard.toBoot();
      await this.delay(3e3);
      let t = !1;
      const A = (e) => {
          if (t) return;
          if (0 === e.current && this.deviceInfo.updateProgress > 0) return;
          const A = e.total > 0 ? Math.round((e.current / e.total) * 100) : 0;
          ((this.deviceInfo.updateProgress = A),
            xe().setDeviceInfoSingle("updateProgress", A));
        },
        i = await this.keyboard.updateBin(e, A);
      return (
        (t = !0),
        i?.success
          ? ((this.deviceInfo.updateStatus = 2),
            (this.deviceInfo.updateProgress = 100),
            xe().setDeviceInfoSingle("updateStatus", 2),
            xe().setDeviceInfoSingle("updateProgress", 100))
          : (console.error("固件升级失败:", i),
            (this.deviceInfo.updateStatus = 0),
            (this.deviceInfo.updateProgress = 0)),
        this.syncDeviceInfo(),
        i
      );
    } catch (t) {
      throw (
        console.error("固件升级失败:", t),
        (this.deviceInfo.updateStatus = 0),
        (this.deviceInfo.updateProgress = 0),
        t
      );
    } finally {
      ((this.deviceInfo.updateStatus = 0),
        (this.deviceInfo.updateProgress = 0));
    }
  }
  stopListener() {
    this.keyboard.off("usbChange");
  }
}