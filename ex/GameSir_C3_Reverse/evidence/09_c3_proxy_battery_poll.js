// 证据 09 · C3Proxy 的电量轮询与 loadProfile（官方原文）
// 来源: main.js (beautified) 行 27820-27960
// 关键: startBatteryPolling 间隔 6e4=60s；pollBattery 取 battery + usbConnected

    const t = n().getControllerByDeviceId(this.path);
    if (t && t.state) {
     const r = +e.profileNum,
      a = this.macroRecording ? this.macroRecording.keyName : "",
      n = {
       batteryLevel: t.state.batteryLevel,
       chargeState: t.state.chargeState,
       macroRecordState: !!this.macroRecording,
       recordKey: a
      };
     if ((t.state.macroRecordState !== n.macroRecordState || t.state.recordKey !== a) && c.default.dispatch("updateDeviceProperties", {
       deviceId: this.path,
       state: n
      }), 0 <= r && 4 >= r && t.currentProfileIndex !== (4 == r ? "Shift" : r + 1) && this.setCurrentProfileIndex(4 == r ? "Shift" : r + 1), !(0 !== e.action || 38 !== e.length || 0 > r || 4 < r)) {
      const t = 4 == r ? "Shift" : r + 1;
      return this.profileReportIndex !== t || null === this.profileChangeSum ? (this.profileReportIndex !== t && (this.profileReloadPending = !1, this.profileReloadTimer && clearTimeout(this.profileReloadTimer), this.profileReloadTimer = null), this.profileReportIndex = t, void(this.profileChangeSum = e.changeSum)) : void(this.profileChangeSum !== e.changeSum && (this.profileChangeSum = e.changeSum, this.profileReloadPending = !0, this.scheduleProfileReload()))
     }
    }
   }
  }
  scheduleProfileReload() {
   this.isDestroyed || this.isLoading || this.profileReloading || !this.profileReloadPending || (this.profileReloadTimer && clearTimeout(this.profileReloadTimer), this.profileReloadTimer = setTimeout(() => {
    this.profileReloadTimer = null, this.reloadChangedProfile()
   }, 300))
  }
  async reloadChangedProfile() {
   if (!(this.isDestroyed || this.isLoading || this.profileReloading) && this.profileReloadPending && this.profileService && null !== this.profileReportIndex) {
    const e = this.profileReportIndex,
     t = this.getProfile(e);
    if (t) {
     const r = JSON.stringify(t);
     this.profileReloadPending = !1, this.profileReloading = !0;
     try {
      l.info("[C3][Profile] configuration changed, reloading", this.path, {
       profileIndex: e,
       changeSum: this.profileChangeSum
      });
      const a = await this.profileService.readProfile(e, t);
      if (this.isDestroyed || this.profileReportIndex !== e) return;
      if (JSON.stringify(this.getProfile(e)) !== r || this.profileReloadPending) return void(this.profileReloadPending = !0);
      await c.default.dispatch("setDeviceProfile", {
       deviceId: this.path,
       profileIndex: e,
       profile: a
      }), f.emit(y.reqSyncProfile), d(a, t) || f.emit(y.promptMsg, "SyncedFromDevice")
     } catch (e) {
      l.error("[C3][Profile] configuration reload failed", this.path, e)
     } finally {
      this.profileReloading = !1, this.scheduleProfileReload()
     }
    }
   }
  }
  handleRgbReport(e) {
   this.lastRgbLeds = e.rgb.slice(0, 6).map(e => ({
    R: e.r,
    G: e.g,
    B: e.b
   })), c.default.dispatch("updateDeviceProperties", {
    deviceId: this.path,
    state: {
     rgbLeds: this.lastRgbLeds
    }
   })
  }
  startBatteryPolling() {
   this.stopBatteryPolling(), this.batteryPollTimer = setInterval(() => {
    this.pollBattery()
   }, 6e4)
  }
  stopBatteryPolling() {
   this.batteryPollTimer && clearInterval(this.batteryPollTimer), this.batteryPollTimer = null
  }
  async pollBattery() {
   const e = this.protocol;
   if (!(!e || !this.wapper || this.isDestroyed || this.isLoading || this.firmwareUpdating || this.batteryPollInFlight || this.calibrationTimer || this.fineCalibrationTimer || this.macroRecording || this.profileReloading)) {
    this.batteryPollInFlight = !0;
    try {
     const t = await e.getBaseInfo();
     if (this.isDestroyed || this.isLoading || this.firmwareUpdating || this.protocol !== e) return;
     const r = {
      batteryLevel: t.battery,
      chargeState: t.usbConnected ? 1 : 0
     };
     c.default.dispatch("updateDeviceProperties", {
      deviceId: this.path,
      state: r
     }), l.debug("[C3][Battery] polled", this.path, r)
    } catch (e) {
     this.isDestroyed || l.warn("[C3][Battery] poll failed", this.path, e)
    } finally {
     this.batteryPollInFlight = !1
    }
   }
  }
  async loadProfile(e) {
   if (!this.isLoading && !this.isDestroyed) {
    this.isLoading = !0, f.emit(y.setLoadingState, !0);
    try {
     const t = n();
     t.initialConfig(e, this.config), this.protocol = this.composition.createProtocol(e, {
      onInputReport: e => this.handleInputReport(e),
      onRgbReport: e => this.handleRgbReport(e),
      onMacroRecordReport: e => this.handleMacroRecordReport(e),
      onError: e => l.warn("[C3][HID] stream error", e)
     });
     const r = this.getProtocol();
     r.open(), this.profileService = this.composition.createProfileService(r);
     const a = await this.profileService.readAll();
     if (this.isDestroyed) return;
     v.forEach(r => {
      t.setProfile(e, "Shift" === r ? 5 : r, a.profiles[r])
     });
     const i = a.baseInfo,
      o = this.composition.formatFirmwareVersion(i.firmwareVersion),
      s = await this.composition.getDongleVersion(r, e);
     if (this.isDestroyed) return;
     if (l.info("[C3] firmware version", {
       deviceId: this.path,
       rawVersion: i.firmwareVersion,
       version: o,
       usbRelease: e.release,
       dongleVersion: s
      }), t.setFwVersion(e, {
       fwVersion: o,
       dongleVersion: s,
       deviceTypeId: null
      }), t.setProfileIndex(e, "Shift" === a.currentProfileIndex ? 5 : a.currentProfileIndex), this.wapper = t.getControllerByDeviceId(this.path), !this.wapper) throw new Error("C3 controller was not created for " + this.path);
     this.wapper.state = {
      chargeState: i.usbConnected ? 1 : 0,
      batteryLevel: i.battery || 0,
      mac: i.mac,
      id: i.deviceId,
      type: "Internal",
      macroRecordState: !1,
      recordKey: "",
      rgbLeds: this.lastRgbLeds
     }, this.wapper.profileLoadingState = {
      loading: !1
     }, this.setCurrentProfileIndex(a.currentProfileIndex), f.emit(y.deviceLoaded, this.wapper), await this.getProtocol().setRawReport(1).catch(e => l.debug("[C3] raw report enable failed", e instanceof Error ? e.message : e + "")), this.isDestroyed || this.startBatteryPolling()
    } catch (e) {
