
class JmServe {
  deviceInfo;
  //设备信息
  device;
  //设备对象
  reportId = 8;
  flashData = new Uint8Array(8192).fill(0);
  receivedData = new Uint8Array(0);
  visit = false;
  //浏览模式，有USB连接过程，但是没有USB数据收发
  getBatteryFlag = false;
  //是否需要获取电量
  driverOnlineFlag = false;
  //驱动是否在线
  sendingFlag = false;
  pairTimerID = null;
  //查询配对状态定时器
  pairResult = {
    pairStatus: 0,
    pairLeftTime: 20,
  };
  //配对结果
  getFlashTimerID = 0;
  //获取设备超时定时器
  getFlashTimerTickCount = 0;
  onlineTimerID = 0;
  //查询是否在线定时器
  //发送HID Buffer定时器
  sendHIDBufferTimerID = 0;
  //发送HID Buffer超时
  sendHIDBufferTimerTimeOut = false;
  batteryTimerID = 0;
  //查询电池定时器
  flashEndAddress = 0;
  getPairResultTimeCount = 0;
  seriesMid = {
    y2: [2, 3, 4, 5],
    f2: [1, 6, 7, 8, 9, 10, 11, 12],
    y2master: [17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 55, 56],
    f2master: [
      28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 46, 71, 72, 73, 74, 75,
      76,
    ],
    d3: [40, 41, 42, 43, 44, 45, 47, 48],
    f1se: [13, 14, 15, 16],
    f1v2: [49, 50, 51, 52, 53, 54, 67],
    y2gt: [62, 63],
    d3gt: [57, 58, 59, 60, 61],
    f2gt: [64, 65, 66],
    // 'f2turbo':[71,72,73,74,75,76],
    d3mini: [68, 69, 70],
    plt: [57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 71, 72, 73, 74, 75, 76],
  };
  constructor(device) {
    this.device = device;
    this.deviceInfo = {
      groupsImage: "",
      deviceOpen: false,
      // 设备是否打开
      connectState: DeviceConectState.Disconnected,
      // 连接状态
      online: false,
      // 设备在不在线
      devpt: "",
      // 设备类型
      addr: [],
      // 设备地址
      info: {
        cid: 1,
        // 设备的CID，MID
        mid: 1,
        type: 1,
        // 设备类型 0:dongle_1K, 1:dongle_4K, 2:有线_1K  3:有线_4K
        vid: this.device.vendorId,
        pid: this.device.productId,
      },
      manualPath: "",
      pairCID: 0,
      pairStatus: 1,
      type: "mouse",
      // 当前设备类型：
      isWired: false,
      // 设备是有线还是无线
      maxReportRate: 1e3,
      // 该设备最大报告率
      supportPair: true,
      battery: {
        level: 20,
        // 电量百分比
        charging: false,
        // 0：没充电 1：充电中
        voltage: 3728,
        // 电池电压
      },
      batteryOptimizeInit: false,
      batteryOptimize: false,
      // 是否开启电池优化
      version: {
        dongle: "",
        // 接收器版本
        device: "--",
        // 设备版本
      },
      dongleRGBBar: {
        mode: 2,
        color: "#000",
        speed: 3,
        brightness: 3,
        time: 1,
        state: false,
      },
      supportChangeProfile: false,
      // 是否可以切换报告率
      profile: 0,
      // 设备当前选择的配置
      isRestoring: false,
      // 是否正在恢复出厂设置
      serveProvider: "jm",
      showOfflineDialog: false,
      // 设备不在线的时候显示是否需要显示不在线窗体
      // 鼠标配置
      mouseCfg: {
        dpiMin: 50,
        dpiMax: 26e3,
        dpiStep: 50,
        reportRate: 1,
        // 回报率
        maxDpiStage: 4,
        // 最大DPI
        enableMaxDpi: 8,
        dpiIsXy: true,
        currentDpi: 2,
        // 当前DPI
        xSpindown: 0,
        //
        ySpindown: 0,
        //
        debounceTime: 8,
        // 按键防抖时间
        wheelDebounceTime: 0,
        // 滚轮防抖时间
        supportLongDistance: true,
        // 是否支持远距离模式
        longDistance: false,
        // 远距离模式
        defaultLongDistance: false,
        // 默认远距离模式，恢复出厂设置的时候需要下传USB
        angleTune: 0,
        // senson 角度
        angleTuneState: 0,
        // senson 角度状态，off：关，on：开
        // sensor的配置
        sensor: {
          cfg: {
            // 读取sensor.json中当前sensor的配置，包括range,value(可能没有)
            range: [
              {
                min: 50,
                max: 26e3,
                step: 50,
                DPIex: 0,
              },
              {
                min: 26100,
                max: 52e3,
                step: 100,
                DPIex: 17,
              },
            ],
          },
          type: "3395",
          // sensor型号
          lod: 1,
          // lod参数
          motionSync: false,
          // motionSync
          angle: false,
          // 直线修正
          ripple: false,
          // 波纹控制
          performanceState: 0,
          // 火力全开状态
          performance: 6,
          // 火力全开时间
          sensorMode: 0,
          // sensor模式
          frPowerModel: 0,
          // 低功耗模式
          fps20k: 0,
          // 20K帧率
        },
        // DPI的配置
        dpis: [
          {
            value: 400,
            // DPI值
            color: "#ff0000",
            // DPI颜色
            x: 0,
            y: 0,
          },
          {
            x: 0,
            y: 0,
            value: 800,
            color: "#0000FF",
          },
          {
            x: 0,
            y: 0,
            value: 1600,
            color: "#00ff00",
          },
          {
            x: 0,
            y: 0,
            value: 3200,
            color: "#ffff00",
          },
          {
            x: 0,
            y: 0,
            value: 6400,
            color: "#00ffff",
          },
          {
            x: 0,
            y: 0,
            value: 8e3,
            color: "#ff00ff",
          },
          {
            x: 0,
            y: 0,
            value: 200,
            color: "#795548",
          },
          {
            x: 0,
            y: 0,
            value: 200,
            color: "#8bc34a",
          },
        ],
        // DPI灯效配置
        dpiEffect: {
          mode: 1,
          // 1.常亮；2.呼吸
          state: true,
          // DPI灯效开关，off：关，on：开
          brightness: 3,
          // 亮度
          speed: 3,
          // 速度
        },
        // 灯光灯效配置
        lightEffect: {
          mode: 2,
          brightness: 3,
          // 亮度
          speed: 3,
          // 速度
          color: "#ff0000",
          // 装饰灯颜色
          state: true,
          // DPI灯效开关，off：关，on：开
          movingOffState: false,
          // 移动时关闭指示灯
        },
        sleepTime: 3,
        // 休眠时间和放停时关闭装饰灯
        keysCount: 6,
        // 鼠标的按键个数
        // 按键配置，类型，键值  类型参考interface MouseKeyFunction
        keys: [
          {
            value: ["1", "0x01"],
            // 左键
          },
          {
            value: ["1", "0x02"],
            // 右键
          },
          {
            value: ["1", "0x04"],
            // 中键
          },
          {
            value: ["1", "0x10"],
            // 前进
          },
          {
            value: ["1", "0x08"],
            // 后退
          },
          {
            value: ["2", "0x01"],
            // dpi 循环
          },
        ],
        shortCutKey: [],
        macros: [],
      },
      isSleep: false,
      lodState: true,
      moveSyncState: true,
      straightLineState: true,
      wavyLineState: true,
      modeState: true,
      angleValueState: false,
      delayModeState: false,
      dpilockState: false,
      frPowerState: false,
      sliderLodState: false,
      fps20kState: false,
      dpilightState: false,
      wheelDebounceState: true,
    };
  }
  //设置设备配置
  async setDeviceProfile(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag) {
      let data = [];
      data.push(value);
      await this.sendCommandWithValue(Command.SetCurrentConfig, data);
      if (this.visit == false) {
        await this.readMouseFlash();
        this.deviceInfo.connectState = DeviceConectState.Connected;
      }
    }
    return flag;
  }
  //设置eeprom内容（长度>=2）
  async setDeviceEepromArray(address, value) {
    let data = Uint8Array.of(
      7,
      0,
      address >> 8,
      address & 255,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    let result = false;
    let cnt = value.length % 10;
    cnt =
      cnt > 0
        ? Math.floor(value.length / 10) + 1
        : Math.floor(value.length / 10);
    for (let i = 0; i < cnt; i++) {
      let add = address + i * 10;
      let len = (i + 1) * 10 > value.length ? value.length - i * 10 : 10;
      data[0] = 7;
      data[1] = 0;
      data[2] = add >> 8;
      data[3] = add & 255;
      data[4] = len;
      for (let j = 0; j < 10; j++) {
        if (j < len) data[5 + j] = value[j + i * 10];
        else data[5 + j] = 0;
      }
      data[15] = this.getCrc(data) - this.reportId;
      result = await this.sendHidBuffer(data);
      if (result == false) {
        break;
      }
    }
    if (result) {
      for (let i = 0; i < value.length; i++) {
        this.flashData[i + address] = value[i];
      }
      await this.updateMouseInfo();
    }
  }
  //写鼠标flash内容
  async writeMouseFlash(buffer) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag) {
      this.getBatteryFlag = false;
      this.deviceInfo.connectState = DeviceConectState.Connecting;
      let value = [];
      value.length = 256;
      for (let i = 0; i < 256; i++) {
        value[i] = buffer[i];
      }
      await this.setDeviceEepromArray(0, value);
      if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
        let sensor3955Value = [];
        sensor3955Value.length = 48;
        for (let i = 0; i < 48; i++) {
          sensor3955Value[i] = buffer[i + MouseEepromAddr.Sensor3955DPI];
        }
        await this.setDeviceEepromArray(
          MouseEepromAddr.Sensor3955DPI,
          sensor3955Value,
        );
      }
      this.updateMouseInfo();
      this.deviceInfo.mouseCfg.shortCutKey = [];
      this.deviceInfo.mouseCfg.macros = [];
      for (let i = 0; i < this.deviceInfo.mouseCfg.keysCount; i++) {
        let addr = i * 4 + 96;
        let tmp = (buffer[addr + 1] << 8) + buffer[addr + 2];
        let keyValue = [
          buffer[addr].toString(16),
          "0x" + tmp.toString(16).padStart(4, "0"),
        ];
        this.deviceInfo.mouseCfg.keys[i] = keyValue;
        let same = true;
        let address = 0;
        for (let k = 0; k < 2; k++) {
          same = true;
          if (k == 0) {
            value.length = 32;
            address = MouseEepromAddr.ShortcutKey;
          } else {
            value.length = 384;
            address = MouseEepromAddr.Macro;
          }
          address += i * value.length;
          for (let j = 0; j < value.length; j++) {
            value[j] = buffer[address + j];
            if (this.flashData[address + j] != value[j]) {
              same = false;
            }
          }
          if (same == false) {
            await this.setDeviceEepromArray(address, value);
          }
        }
        let shortCut = {
          isMedia: false,
          contexts: [],
        };
        const keyValueInt = parseInt(keyValue[0], 16);
        if (keyValueInt == MouseKeyFunction.ShortcutKey) {
          shortCut = this.updateMouseShortcutKey(i);
        }
        this.deviceInfo.mouseCfg.shortCutKey.push(shortCut);
        let macro = {
          name: "",
          contexts: [],
          cycleTimes: buffer[addr + 2],
        };
        if (keyValueInt == MouseKeyFunction.Macro) {
          let tmpmacro = this.updateMouseMacro(i);
          macro.name = tmpmacro?.name || "";
          macro.contexts = tmpmacro?.contexts || [];
        }
        this.deviceInfo.mouseCfg.macros.push(macro);
      }
      this.deviceInfo.connectState = DeviceConectState.Connected;
      this.getBatteryFlag = true;
    }
    return flag;
  }
  //设置eeprom内容（长度==1）
  async setDeviceEepromValue(address, value) {
    let data = Uint8Array.of(
      7,
      0,
      address >> 8,
      address & 255,
      2,
      8,
      77,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    data[5] = value;
    data[6] = 85 - value;
    let crc = this.getCrc(data);
    data[15] = crc - this.reportId;
    if (await this.sendHidBuffer(data)) {
      this.flashData[address] = value;
      this.flashData[address + 1] = data[6];
      await this.updateMouseInfo();
    }
  }
  //设备进入对码模式
  async setDeviceEnterPairMode() {
    let data = Uint8Array.of(
      Command.DongleEnterPair,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    let crc = 0;
    data[4] = 2;
    data[5] = 0;
    data[6] = 0;
    data[7] = 118;
    crc = this.getCrc(data);
    data[15] = crc - this.reportId;
    await this.sendHidBuffer(data);
  }
  //设备恢复出厂设置
  async deviceRestore() {
    let flag = await this.getDeviceOnlineWithDialog();
    if (this.visit) return;
    if (flag) {
      this.deviceInfo.isRestoring = true;
      this.getBatteryFlag = false;
      let cnt = 0;
      let data = Uint8Array.of(
        Command.ClearSetting,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        239,
      );
      let crc = this.getCrc(data);
      data[15] = crc - this.reportId;
      await this.device.sendReport(this.reportId, data);
      do {
        await this.sleep(300);
        cnt++;
      } while (this.deviceInfo.isRestoring && cnt < 4);
      if (!this.deviceInfo.isRestoring) {
        await this.readMouseFlash();
        await this.getDeviceProfile();
        if (
          typeof this.deviceInfo.mouseCfg.defaultLongDistance != "undefined"
        ) {
          if (
            this.deviceInfo.isWired == false &&
            this.deviceInfo.mouseCfg.supportLongDistance
          ) {
            await this.setDeviceLongDistance(
              this.deviceInfo.mouseCfg.defaultLongDistance ? 1 : 0,
            );
            this.deviceInfo.mouseCfg.longDistance =
              this.deviceInfo.mouseCfg.defaultLongDistance;
          }
        }
        this.deviceInfo.connectState = DeviceConectState.Connected;
      }
      this.getBatteryFlag = true;
    }
  }
  //获取设备信息
  //return 设备cid，mid和类型
  async getDeviceInfo() {
    let value = [];
    let min = 0;
    let max = 255;
    value[0] = Math.floor(Math.random() * (max - min + 1)) + min;
    value[1] = Math.floor(Math.random() * (max - min + 1)) + min;
    value[2] = Math.floor(Math.random() * (max - min + 1)) + min;
    value[3] = Math.floor(Math.random() * (max - min + 1)) + min;
    value[4] = 0;
    value[5] = 0;
    value[6] = 0;
    value[7] = 0;
    let info = {};
    if (await this.sendCommandWithValue(Command.EncryptionData, value)) {
      info = {
        cid: this.deviceInfo.info.cid,
        //设备的CID，MID
        mid: this.deviceInfo.info.mid,
        type: this.deviceInfo.info.type,
        //设备类型 0:dongle_1K, 1:dongle_4K, 2:有线_1K  3:有线_8K 4:dongle_2K 5:dongle_8K
      };
    }
    return info;
  }
  //读USB设备上传的数据
  readHidBuffer() {
    if (!this.device) {
      return;
    }
    this.device.oninputreport = async (event) => {
      if (event.reportId === this.reportId) {
        this.receivedData = new Uint8Array(event.data.buffer);
        let command = this.receivedData[0];
        if (this.receivedData[1] == 0) {
          switch (command) {
            //获取设备的cid,mid和设备类型
            case Command.EncryptionData:
              this.deviceInfo.info.cid = this.receivedData[9];
              this.deviceInfo.info.mid = this.receivedData[10];
              this.deviceInfo.info.type = this.receivedData[11];
              if (
                this.deviceInfo.info.cid == 118 &&
                this.deviceInfo.info.mid > 16 &&
                ![25, 26, 27].includes(this.deviceInfo.info.mid)
              ) {
                this.deviceInfo.fps20kState = true;
              }
              if (this.deviceInfo.info.type == 2) {
                this.deviceInfo.isWired = true;
                this.deviceInfo.maxReportRate = 1e3;
              } else if (this.deviceInfo.info.type == 3) {
                this.deviceInfo.isWired = true;
                this.deviceInfo.maxReportRate = 8e3;
              } else {
                this.deviceInfo.isWired = false;
                if (this.deviceInfo.info.type == 0) {
                  this.deviceInfo.maxReportRate = 1e3;
                } else if (this.deviceInfo.info.type == 1) {
                  this.deviceInfo.maxReportRate = 4e3;
                } else if (this.deviceInfo.info.type == 4) {
                  this.deviceInfo.maxReportRate = 2e3;
                } else if (this.deviceInfo.info.type == 5) {
                  this.deviceInfo.maxReportRate = 8e3;
                }
              }
              if (
                this.deviceInfo.info.cid == 109 ||
                this.deviceInfo.info.cid == 118
              ) {
                const allHighDpiMids = [
                  1, 2, 3, 6, 7, 8, 21, 22, 23, 24, 32, 33, 34, 35, 38, 39, 40,
                  41, 42, 46, 48, 56, 75, 76,
                ];
                const mid = this.deviceInfo.info.mid;
                if (allHighDpiMids.includes(mid)) {
                  this.deviceInfo.mouseCfg.dpiMax = 42e3;
                  this.deviceInfo.mouseCfg.sensor.type = "3950";
                  this.deviceInfo.angleValueState = false;
                  this.deviceInfo.mouseCfg.sensor.cfg.range =
                    MsSensorCfgRange[
                      this.deviceInfo.mouseCfg.sensor.type
                    ].range;
                }
                const allMiddleDPiMids = [
                  4, 5, 9, 10, 11, 12, 17, 18, 19, 20, 25, 26, 27, 28, 29, 30,
                  31, 36, 37, 43, 44, 45, 47, 55,
                ];
                if (allMiddleDPiMids.includes(mid)) {
                  this.deviceInfo.mouseCfg.dpiMax = 36e3;
                  this.deviceInfo.mouseCfg.sensor.cfg.range =
                    MsSensorCfgRange[
                      this.deviceInfo.mouseCfg.sensor.type
                    ].range;
                }
                if (this.seriesMid.plt.includes(mid)) {
                  this.deviceInfo.devpt = "54L";
                }
              }
              if (this.deviceInfo.info.cid == 2) {
                this.deviceInfo.dpilightState = true;
                this.deviceInfo.manualPath =
                  "https://cdn.vgnclub.com/vgn/driver/F1/蜻蜓f1说明书_0413.pdf";
              }
              if (this.deviceInfo.info.cid == 118) {
                this.deviceInfo.groupsImage =
                  "https://cdn.vgnclub.com/guide/vgn-qq.png";
                if (this.seriesMid.y2.includes(this.deviceInfo.info.mid)) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/%E9%A3%9E%E9%BE%99Y2%E8%AF%B4%E6%98%8E%E4%B9%A6.pdf";
                } else if (
                  this.seriesMid.f2.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/vgn/driver/F2/蜻蜓F2说明书-电子版.pdf";
                } else if (
                  this.seriesMid.f2master.includes(this.deviceInfo.info.mid) ||
                  this.seriesMid.f2gt.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF2Master.pdf";
                } else if (
                  this.seriesMid.y2master.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyY2Master.pdf";
                } else if (
                  this.seriesMid.d3.includes(this.deviceInfo.info.mid) ||
                  this.seriesMid.d3gt.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonfly3.pdf";
                } else if (
                  this.seriesMid.y2gt.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyY2Series.pdf";
                } else if (
                  this.seriesMid.d3mini.includes(this.deviceInfo.info.mid)
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonfly3Mini.pdf";
                }
              }
              if (
                this.deviceInfo.info.pid == 64337 ||
                this.deviceInfo.info.pid == 64336 ||
                this.deviceInfo.info.pid == 62737 ||
                this.deviceInfo.info.pid == 4152 ||
                this.deviceInfo.info.pid == 6706 ||
                this.deviceInfo.info.pid == 4153 ||
                this.deviceInfo.info.pid == 6707
              ) {
                this.deviceInfo.maxReportRate = 1e3;
                this.deviceInfo.mouseCfg.dpiMax = 12e3;
                this.deviceInfo.mouseCfg.sensor.type = "3311";
                this.deviceInfo.mouseCfg.dpiIsXy = false;
                this.deviceInfo.angleValueState = false;
                this.deviceInfo.lodState = false;
                this.deviceInfo.fps20kState = false;
                this.deviceInfo.mouseCfg.sensor.cfg.values =
                  MsSensorCfgRange[this.deviceInfo.mouseCfg.sensor.type].values;
                this.deviceInfo.mouseCfg.sensor.cfg.range =
                  MsSensorCfgRange[this.deviceInfo.mouseCfg.sensor.type].range;
                if (
                  this.deviceInfo.info.pid == 4152 ||
                  this.deviceInfo.info.pid == 6706
                ) {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF1V2SE.pdf";
                } else {
                  this.deviceInfo.manualPath =
                    "https://cdn.vgnclub.com/guide/vgn-dragonflyF1SE.pdf";
                }
              }
              const pid3955 = [4125, 6682, 4148, 6703, 4146, 4141, 4150, 6705];
              if (pid3955.includes(this.deviceInfo.info.pid)) {
                this.deviceInfo.angleValueState = true;
                this.deviceInfo.maxReportRate = 8e3;
                this.deviceInfo.mouseCfg.dpiMax = 5e4;
                this.deviceInfo.mouseCfg.dpiMin = 1;
                this.deviceInfo.mouseCfg.enableMaxDpi = 6;
                this.deviceInfo.mouseCfg.dpiStep = 1;
                this.deviceInfo.dpilockState = true;
                this.deviceInfo.mouseCfg.sensor.type = "3955";
                this.deviceInfo.devpt = "54L";
                this.deviceInfo.frPowerState = true;
                this.deviceInfo.sliderLodState = true;
                this.deviceInfo.fps20kState = true;
                this.deviceInfo.wheelDebounceState = true;
                this.deviceInfo.mouseCfg.sensor.cfg.range =
                  MsSensorCfgRange[this.deviceInfo.mouseCfg.sensor.type].range;
              }
              break;
            //驱动状态
            case Command.PCDriverStatus:
              break;
            //设备是否在线
            case Command.DeviceOnLine:
              this.deviceInfo.online = this.receivedData[5] > 0;
              this.deviceInfo.addr.length = 3;
              this.deviceInfo.addr[2] = this.receivedData[6];
              this.deviceInfo.addr[1] = this.receivedData[7];
              this.deviceInfo.addr[0] = this.receivedData[8];
              break;
            //电池电量
            case Command.BatteryLevel:
              this.deviceInfo.battery.level = this.receivedData[5];
              this.deviceInfo.battery.charging = this.receivedData[6] == 1;
              this.deviceInfo.battery.voltage =
                (this.receivedData[7] << 8) + this.receivedData[8];
              if (this.deviceInfo.batteryOptimize == false) {
                if (this.deviceInfo.batteryOptimizeInit == false)
                  Battery.batteryHandleInit(
                    this.deviceInfo.addr,
                    this.deviceInfo.battery,
                  );
                this.deviceInfo.batteryOptimizeInit = true;
                Battery.setDisplayLevel(this.deviceInfo.battery);
                this.deviceInfo.battery.level = Battery.getDisplayLevel();
                this.deviceInfo.batteryOptimize = true;
              } else {
                Battery.setDisplayLevel(this.deviceInfo.battery);
                this.deviceInfo.battery.level = Battery.getDisplayLevel();
              }
              break;
            //设备进入对码模式
            case Command.DongleEnterPair:
              this.getBatteryFlag = false;
              this.getPairResultTimeCount = 0;
              if (this.pairTimerID == null) {
                this.pairTimerID = setInterval(
                  this.getDevicePairResult.bind(this),
                  1e3,
                );
              }
              break;
            case Command.GetPairState:
              this.pairResult.pairStatus = this.receivedData[5];
              this.pairResult.pairLeftTime = this.receivedData[6];
              if (
                this.pairResult.pairStatus == DevicePairResult.Fail ||
                this.pairResult.pairStatus == DevicePairResult.Success
              ) {
                this.deviceInfo.pairStatus = this.pairResult.pairStatus;
                if (this.deviceInfo.connectState == DeviceConectState.Connected)
                  this.getBatteryFlag = true;
                if (this.pairTimerID) {
                  window.clearInterval(this.pairTimerID);
                  this.pairTimerID = null;
                }
              }
              useHIDStore().setDeviceInfoSingle(
                "pairStatus",
                this.pairResult.pairStatus,
              );
              break;
            case Command.WriteFlashData: {
              (this.receivedData[3] << 8) + this.receivedData[4];
              this.receivedData[4];
              this.receivedData[5];
              break;
            }
            case Command.ReadFlashData: {
              let addr = (this.receivedData[2] << 8) + this.receivedData[3];
              let len = this.receivedData[4];
              for (let i = 0; i < len; i++) {
                this.flashData[addr + i] = this.receivedData[5 + i];
              }
              if (
                (addr == MouseEepromAddr.ReportRate && len == 2) ||
                (addr == MouseEepromAddr.CurrentDPI && len == 2) ||
                (addr == MouseEepromAddr.DPIEffectMode && len == 8) ||
                (addr == MouseEepromAddr.Light && len == 7)
              ) {
                this.updateMouseInfo();
              }
              break;
            }
            case Command.ClearSetting:
              this.deviceInfo.isRestoring = false;
              break;
            case Command.SetDongleRGBBarMode:
            case Command.GetDongleRGBBarMode:
              this.deviceInfo.dongleRGBBar.mode = this.receivedData[5];
              this.deviceInfo.dongleRGBBar.color =
                UserConvert.Buffer_To_Colorhex(this.receivedData, 6);
              this.deviceInfo.dongleRGBBar.speed = this.receivedData[9];
              this.deviceInfo.dongleRGBBar.brightness = this.receivedData[10];
              this.deviceInfo.dongleRGBBar.time = this.receivedData[11];
              this.deviceInfo.dongleRGBBar.state =
                this.deviceInfo.dongleRGBBar.mode != 0;
              break;
            case Command.StatusChanged: {
              let value = this.receivedData[5];
              if ((value & 1) == 1) {
                await this.getMsCurrentDPI();
              }
              if ((value & 2) == 2) {
                await this.getMsReportRate();
              }
              if ((value & 4) == 4) {
                await this.readMouseFlash();
                await this.getDeviceProfile();
              }
              if ((value & 8) == 8) {
                await this.getMsDPILightEffect();
              }
              if ((value & 32) == 32) {
                await this.getMsLight();
              }
              if ((value & 64) == 64) {
                await this.getDeviceBattery();
              }
              break;
            }
            case Command.GetCurrentConfig:
              this.deviceInfo.supportChangeProfile = true;
              this.deviceInfo.profile = this.receivedData[5];
              break;
            case Command.SetCurrentConfig:
              break;
            case Command.ReadVersionID: {
              let version =
                this.receivedData[5].toString() +
                "" +
                this.receivedData[6].toString(16).padStart(2, "0");
              this.deviceInfo.version.device = version;
              break;
            }
            case Command.SetLongRangeMode:
              break;
            case Command.GetLongRangeMode:
              this.deviceInfo.mouseCfg.supportLongDistance = true;
              this.deviceInfo.mouseCfg.longDistance = this.receivedData[5] == 1;
              this.deviceInfo.mouseCfg.sensor.frPowerModel =
                this.receivedData[5];
              break;
            case Command.GetDongleVersion: {
              let version =
                this.receivedData[5].toString() +
                "" +
                this.receivedData[6].toString(16).padStart(2, "0");
              this.deviceInfo.version.dongle = version;
              break;
            }
          }
          if (
            command !== Command.DongleEnterPair &&
            command !== Command.GetPairState
          ) {
            useHIDStore().setDeviceInfo(this.deviceInfo);
          }
        } else if (this.receivedData[1] == 1) {
          switch (command) {
            //不支持远距离模式
            case Command.GetLongRangeMode:
              this.deviceInfo.mouseCfg.supportLongDistance = false;
              break;
            case Command.GetCurrentConfig:
              this.deviceInfo.supportChangeProfile = false;
              break;
          }
        }
        this.sendingFlag = false;
      }
    };
  }
  //获取鼠标装饰灯
  async getMsLight() {
    await this.getDeviceEepromBuffer(MouseEepromAddr.Light, 7);
  }
  //获取DPI灯效
  async getMsDPILightEffect() {
    await this.getDeviceEepromBuffer(MouseEepromAddr.DPIEffectMode, 8);
  }
  //获取鼠标当前DPI档位
  async getMsCurrentDPI() {
    await this.getDeviceEepromBuffer(MouseEepromAddr.CurrentDPI, 2);
  }
  //获取鼠标报告率
  async getMsReportRate() {
    await this.getDeviceEepromBuffer(MouseEepromAddr.ReportRate, 2);
  }
  //获取设备在不在线
  //return true：设备在线
  //       false：设备不在线
  async getDeviceOnline() {
    await this.sendCommand(Command.DeviceOnLine);
    const isOnline = this.receivedData[5] === 1;
    this.deviceInfo.isSleep = !isOnline;
    useHIDStore().setDeviceInfo(this.deviceInfo);
    return isOnline;
  }
  //获取设备电池电量
  async getDeviceBattery() {
    if (this.getBatteryFlag) {
      if (await this.getDeviceOnline()) {
        await this.sendCommand(Command.BatteryLevel);
      } else {
        this.getBatteryFlag = false;
        this.deviceInfo.batteryOptimize = false;
        clearInterval(this.onlineTimerID);
        this.onlineTimerID = setInterval(
          this.getOnlineInterval.bind(this),
          1500,
        );
      }
    }
  }
  sendHIDBufferElapsed() {
    this.sendHIDBufferTimerTimeOut = true;
  }
  sendHIDBufferTimeout(count) {
    clearInterval(this.sendHIDBufferTimerID);
    this.sendHIDBufferTimerTimeOut = false;
    this.sendHIDBufferTimerID = setInterval(
      this.sendHIDBufferElapsed.bind(this),
      count,
    );
  }
  getFlashTimeTick() {
    this.getFlashTimerTickCount++;
    if (this.getFlashTimerTickCount >= 10) {
      if (this.deviceInfo.connectState == DeviceConectState.Connecting) {
        this.deviceClose();
      }
    }
  }
  //驱动断开设备，如驱动关闭
  async deviceClose() {
    if (typeof this.driverOnlineFlag != "undefined") {
      if (this.driverOnlineFlag) await this.setPCSate(0);
    }
    this.handleExit();
    if (this.visit == false) {
      if (typeof this.device != "undefined") this.device?.close();
    }
  }
  //下发驱动在线命令，暂时不用
  async setPCSate(value) {
    let arr = [];
    arr[0] = value;
    await this.sendCommandWithValue(Command.PCDriverStatus, arr);
  }
  //获取设备当前配置
  async getDeviceProfile() {
    await this.sendCommand(Command.GetCurrentConfig);
  }
  //获取设备版本（不是接收器的）
  async getDeviceVersion() {
    await this.sendCommand(Command.ReadVersionID);
  }
  //获取设备在不在线，如果不在线需要弹窗提示
  //return true：设备在线
  //       false：设备不在线
  async getDeviceOnlineWithDialog() {
    await this.sendCommand(Command.DeviceOnLine);
    const isOnline = this.receivedData[5] === 1;
    if (isOnline) {
      this.deviceInfo.isSleep = false;
    } else {
      this.deviceInfo.online = false;
      this.deviceInfo.isSleep = true;
      this.deviceInfo.showOfflineDialog = true;
    }
    useHIDStore().setDeviceInfo(this.deviceInfo);
    return isOnline;
  }
  //设置设备远距离模式，数据长度是10个
  async setDeviceLongDistance(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      this.deviceInfo.mouseCfg.longDistance = value == 1;
      this.deviceInfo.mouseCfg.sensor.frPowerModel = value;
      let data = new Uint8Array(10);
      data[0] = value;
      await this.sendCommandWithValue(Command.SetLongRangeMode, data);
    }
    return flag;
  }
  //获取设备远距离模式
  async getDeviceLongDistance() {
    await this.sendCommand(Command.GetLongRangeMode);
  }
  async getDongleVersion() {
    await this.sendCommand(Command.GetDongleVersion);
  }
  //鼠标不在线时定时获取在不在线定时器
  async getOnlineInterval() {
    let flag = await this.getDeviceOnline();
    if (flag) {
      clearInterval(this.onlineTimerID);
      this.getFlashTimerTickCount = 0;
      this.getFlashTimerID = setInterval(this.getFlashTimeTick.bind(this), 1e3);
      try {
        await this.readMouseFlash();
        this.getBatteryFlag = true;
        await this.getDeviceBattery();
        await this.getDeviceProfile();
        await this.getDeviceVersion();
        await this.getDongleVersion();
        await this.getDeviceDongleRGBBar();
        if (
          typeof this.deviceInfo.mouseCfg.defaultLongDistance != "undefined"
        ) {
          if (this.deviceInfo.isWired) {
            this.deviceInfo.mouseCfg.supportLongDistance = false;
          } else {
            await this.getDeviceLongDistance();
          }
        } else {
          this.deviceInfo.mouseCfg.supportLongDistance = false;
        }
        this.deviceInfo.connectState = DeviceConectState.Connected;
        if (this.getFlashTimerID) {
          clearInterval(this.getFlashTimerID);
        }
      } catch (error) {
        this.deviceClose();
        return flag;
      }
    }
    return flag;
  }
  //读取鼠标的flash内容
  readFlashPromise = null;
  // prevent concurrent flash reads (setDeviceProfile + StatusChanged 0x04 would interleave receivedData)
  async readMouseFlash() {
    if (this.readFlashPromise) return this.readFlashPromise;
    this.readFlashPromise = this._readMouseFlash().finally(() => {
      this.readFlashPromise = null;
    });
    return this.readFlashPromise;
  }
  async _readMouseFlash() {
    this.deviceInfo.connectState = DeviceConectState.Connecting;
    this.flashData.fill(255);
    let data = Uint8Array.of(8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239);
    let add = 0;
    do {
      let result = true;
      data[2] = add >> 8;
      data[3] = add & 255;
      data[4] = 10;
      let crc = this.getCrc(data);
      data[15] = crc - this.reportId;
      await this.sendHidBuffer(data);
      for (let i = 0; i < 5; i++) {
        if (data[i] !== this.receivedData[i]) {
          result = false;
          break;
        }
      }
      if (result) {
        for (let j = 0; j < 10; j++) {
          this.flashData[add + j] = this.receivedData[j + 5];
        }
        add += 10;
      } else {
        console.error("read fail", add);
        return;
      }
    } while (add < 256);
    if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
      await this.readDeviceFlash(
        MouseEepromAddr.Sensor3955DPI,
        MouseEepromAddr.Sensor3955DPI + 6 * 8,
      );
    }
    await this.updateMouseInfo();
    await this.getMouseFunctionKeys();
  }
  //获取eeprom数据
  async getDeviceEepromBuffer(address, length) {
    let data = Uint8Array.of(
      8,
      0,
      address >> 8,
      address & 255,
      length,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    let crc = 0;
    crc = this.getCrc(data);
    data[15] = crc - this.reportId;
    await this.sendHidBuffer(data);
  }
  //获取鼠标快捷键：index为按键索引
  async getMsShortcutKey(index) {
    await this.getDeviceEepromBuffer(
      MouseEepromAddr.ShortcutKey + index * 32,
      10,
    );
    let count = this.flashData[MouseEepromAddr.ShortcutKey + index * 32];
    if (count > 2) {
      let start = 10;
      let end = count * 3 + 2;
      do {
        let len = end - start > 10 ? 10 : end - start;
        await this.getDeviceEepromBuffer(
          MouseEepromAddr.ShortcutKey + index * 32 + start,
          len,
        );
        start += 10;
      } while (start < end);
    }
  }
  //更新鼠标快捷键
  updateMouseShortcutKey(index) {
    let shortCut = {
      isMedia: false,
      contexts: [],
    };
    let addr = MouseEepromAddr.ShortcutKey + 32 * index;
    let count = this.flashData[addr];
    let contexts = [];
    for (let i = 0; i < count / 2; i++) {
      let type = this.flashData[addr + i * 3 + 1] & 15;
      let value =
        (this.flashData[addr + i * 3 + 3] << 8) +
        this.flashData[addr + i * 3 + 2];
      let context = {
        type,
        value,
      };
      contexts.push(context);
    }
    if (contexts.length == 1) {
      if (contexts[0].type == 2) {
        shortCut.isMedia = true;
        let contextNew = {
          type: contexts[0].type,
          value:
            "0x" +
            contexts[0].value.toString(16).padStart(4, "0").toUpperCase(),
        };
        shortCut.contexts.push(contextNew);
      }
    }
    if (shortCut.isMedia == false) {
      shortCut.contexts = contexts;
    }
    return shortCut;
  }
  //获取鼠标按键功能
  async getMouseFunctionKeys() {
    if (this.deviceInfo.connectState == DeviceConectState.Connecting) {
      this.deviceInfo.mouseCfg.shortCutKey = [];
      this.deviceInfo.mouseCfg.macros = [];
      for (let i = 0; i < this.deviceInfo.mouseCfg.keysCount; i++) {
        let addr = i * 4 + 96;
        let tmp = (this.flashData[addr + 1] << 8) + this.flashData[addr + 2];
        let value = [
          this.flashData[addr].toString(16),
          "0x" + tmp.toString(16).padStart(4, "0"),
        ];
        this.deviceInfo.mouseCfg.keys[i] = value;
        let shortCut = {
          isMedia: false,
          contexts: [],
        };
        if (this.flashData[addr] == MouseKeyFunction.ShortcutKey) {
          await this.getMsShortcutKey(i);
          shortCut = this.updateMouseShortcutKey(i);
        }
        this.deviceInfo.mouseCfg.shortCutKey.push(shortCut);
        let macro = {
          name: "",
          contexts: [],
          cycleTimes: this.flashData[addr + 2],
        };
        if (this.flashData[addr] == MouseKeyFunction.Macro) {
          await this.getMsMacro(i);
          let tmpmacro = this.updateMouseMacro(i);
          macro.name = tmpmacro?.name || "";
          macro.contexts = tmpmacro?.contexts || [];
        }
        this.deviceInfo.mouseCfg.macros.push(macro);
      }
      clearInterval(this.batteryTimerID);
      this.batteryTimerID = setInterval(this.getDeviceBattery.bind(this), 5e3);
      useHIDStore().setDeviceInfo(this.deviceInfo);
    }
  }
  //更新鼠标宏
  updateMouseMacro(index) {
    let addr = MouseEepromAddr.Macro + 384 * index;
    let nameLen = this.flashData[addr];
    let contextLen = this.flashData[addr + 31];
    if (nameLen <= 30 && nameLen > 0 && contextLen <= 70) {
      let names = new Uint8Array(nameLen);
      for (let i = 0; i < nameLen; i++) {
        names[i] = this.flashData[addr + 1 + i];
      }
      let name = UserConvert.UTF8_To_String(names);
      let contexts = [];
      for (let i = 0; i < contextLen; i++) {
        let tmp = this.flashData[addr + 32 + i * 5];
        let status = tmp >> 6;
        status = status === 2 ? 0 : 1;
        let type = tmp & 15;
        let value =
          (this.flashData[addr + 32 + i * 5 + 2] << 8) +
          this.flashData[addr + 32 + i * 5 + 1];
        let delay =
          (this.flashData[addr + 32 + i * 5 + 3] << 8) +
          this.flashData[addr + 32 + i * 5 + 4];
        let context = {
          status,
          type,
          value,
          delay,
        };
        contexts.push(context);
      }
      return {
        name,
        contexts,
      };
    }
    return null;
  }
  //获取鼠标宏名称
  async getMsMacroName(index) {
    let addr = MouseEepromAddr.Macro + index * 384;
    await this.getDeviceEepromBuffer(addr, 10);
    let count = this.flashData[addr] + 1;
    if (count > 10) {
      let start = 10;
      let end = count;
      do {
        let len = end - start > 10 ? 10 : end - start;
        await this.getDeviceEepromBuffer(addr + start, len);
        start += 10;
      } while (start < end);
    }
  }
  //获取鼠标宏数据
  async getMsMacroContext(index) {
    let addr = MouseEepromAddr.Macro + index * 384 + 31;
    await this.getDeviceEepromBuffer(addr, 10);
    let count = this.flashData[addr];
    if (count > 2) {
      let start = 10;
      let end = count * 5 + 2;
      do {
        let len = end - start > 10 ? 10 : end - start;
        await this.getDeviceEepromBuffer(addr + start, len);
        start += 10;
      } while (start < end);
    }
  }
  //获取鼠标宏
  async getMsMacro(index) {
    await this.getMsMacroName(index);
    await this.getMsMacroContext(index);
  }
  //设置为Visit模式之后将不会下发和读取USBS数据
  setVisitMode(flag) {
    this.visit = flag;
  }
  setDriverOnline(flag) {
    this.driverOnlineFlag = flag;
  }
  setPairCID(value) {
    this.deviceInfo.pairCID = value;
  }
  //获取设备对码结果
  async getDevicePairResult() {
    this.getPairResultTimeCount++;
    let result = await this.sendCommand(Command.GetPairState);
    if (result === false || this.getPairResultTimeCount >= 20) {
      this.getBatteryFlag = true;
      this.pairResult.pairStatus = DevicePairResult.Fail;
      if (this.pairTimerID) {
        window.clearInterval(this.pairTimerID);
        this.pairTimerID = null;
      }
    }
  }
  //Crc校验
  getCrc(value) {
    let crc = 0;
    for (let i = 0; i < value.length - 1; i++) {
      crc += value[i];
    }
    crc = crc & 255;
    crc = 85 - crc;
    return crc;
  }
  //下发不带数据的驱动命令
  async sendCommand(com) {
    let data = Uint8Array.of(
      com,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    let crc = this.getCrc(data);
    data[15] = crc - this.reportId;
    return await this.sendHidBuffer(data);
  }
  //下发带数据的驱动命令
  async sendCommandWithValue(com, value) {
    let data = Uint8Array.of(
      com,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      0,
      239,
    );
    let crc = 0;
    data[4] = value.length;
    for (let i = 0; i < value.length; i++) {
      data[5 + i] = value[i];
    }
    crc = this.getCrc(data);
    data[15] = crc - this.reportId;
    let result = await this.sendHidBuffer(data);
    return result;
  }
  //下发USB数据
  //data：长度16的byte数组
  async sendHidBuffer(data) {
    let result = false;
    if (this.visit) {
      return this.visit;
    }
    for (let i = 0; i < 5; i++) {
      let cnt = 0;
      result = true;
      this.sendingFlag = true;
      try {
        await this.device.sendReport(this.reportId, data);
      } catch (error) {
        if (this.device && !this.device.opened) {
          await this.device.open();
        }
      }
      do {
        await this.sleep(5);
        cnt++;
      } while (this.sendingFlag && cnt < 40);
      let len = 3;
      if (data[0] == 8) {
        len = 5;
      }
      for (let j = 0; j < len; j++) {
        if (this.receivedData[1] === 1) {
          result = true;
          break;
        }
        if (data[j] !== this.receivedData[j]) {
          result = false;
          break;
        }
      }
      if (result == true) break;
      else {
        await this.sleep(10);
      }
    }
    return result;
  }
  sleep(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }
  //设备连接
  async deviceConnect() {
    if ((await this.getOnlineInterval()) == false) {
      this.onlineTimerID = setInterval(this.getOnlineInterval.bind(this), 1500);
      await this.getDongleVersion();
    }
  }
  // //回连设备
  // async deviceReconnect() {
  //     const devices = await navigator.hid.getDevices();
  //     if (devices.length > 0) {
  //         for (let temp of devices) {
  //             if (temp.collections.length > 2) {
  //                 this.device = temp;
  //                 await this.deviceConnect();
  //                 break;
  //             }
  //         }
  //     }
  // }
  //设备退出
  handleExit() {
    if (this.pairTimerID) {
      clearInterval(this.pairTimerID);
    }
    if (this.batteryTimerID) {
      clearInterval(this.batteryTimerID);
    }
    if (this.onlineTimerID) {
      clearInterval(this.onlineTimerID);
    }
    if (this.getFlashTimerID) {
      clearInterval(this.getFlashTimerID);
    }
    Battery.batteryHandleExit();
    this.deviceInfo.batteryOptimize = false;
    this.deviceInfo.batteryOptimizeInit = false;
    this.deviceInfo.deviceOpen = false;
  }
  //更新鼠标信息
  async updateMouseInfo() {
    this.deviceInfo.mouseCfg.reportRate = UserConvert.FlashData_To_ReportRate(
      this.flashData[0],
    );
    if (this.deviceInfo.mouseCfg.reportRate > this.deviceInfo.maxReportRate) {
      this.deviceInfo.mouseCfg.reportRate = this.deviceInfo.maxReportRate;
    }
    this.deviceInfo.mouseCfg.sensor.lod = this.flashData[MouseEepromAddr.LOD];
    if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
      this.deviceInfo.mouseCfg.sensor.lodHeight =
        LODHeightMap[this.flashData[MouseEepromAddr.LOD]];
    }
    this.updateMouseDpi();
    this.deviceInfo.mouseCfg.maxDpiStage =
      this.flashData[MouseEepromAddr.maxDpiStage];
    this.deviceInfo.mouseCfg.currentDpi =
      this.flashData[MouseEepromAddr.CurrentDPI];
    this.deviceInfo.mouseCfg.dpiEffect.mode =
      this.flashData[MouseEepromAddr.DPIEffectMode];
    this.deviceInfo.mouseCfg.dpiEffect.brightness =
      this.dPILightBrightnessToIndex(
        this.flashData[MouseEepromAddr.DPIEffectBrightness],
      );
    this.deviceInfo.mouseCfg.dpiEffect.speed =
      this.flashData[MouseEepromAddr.DPIEffectSpeed];
    this.deviceInfo.mouseCfg.dpiEffect.state =
      this.flashData[MouseEepromAddr.DPIEffectState] == 1 ? true : false;
    this.deviceInfo.mouseCfg.lightEffect.mode =
      this.flashData[MouseEepromAddr.Light];
    this.deviceInfo.mouseCfg.lightEffect.color = UserConvert.Buffer_To_Color(
      this.flashData,
      161,
    );
    this.deviceInfo.mouseCfg.lightEffect.speed =
      this.flashData[164] > 9 ? 9 : this.flashData[164];
    this.deviceInfo.mouseCfg.lightEffect.brightness =
      this.flashData[165] > 9 ? 9 : this.flashData[165];
    this.deviceInfo.mouseCfg.lightEffect.state =
      this.flashData[167] == 1 ? true : false;
    this.deviceInfo.mouseCfg.lightEffect.movingOffState =
      this.flashData[MouseEepromAddr.MovingOffLight] == 1;
    this.deviceInfo.mouseCfg.sleepTime =
      this.flashData[MouseEepromAddr.SleepTime];
    this.deviceInfo.mouseCfg.debounceTime =
      this.flashData[MouseEepromAddr.DebounceTime];
    if (
      ((this.flashData[MouseEepromAddr.WheelDebounceTime] +
        this.flashData[MouseEepromAddr.WheelDebounceTime + 1]) &
        255) ==
      85
    ) {
      this.deviceInfo.mouseCfg.wheelDebounceTime =
        this.flashData[MouseEepromAddr.WheelDebounceTime];
    }
    this.deviceInfo.mouseCfg.sensor.motionSync =
      this.flashData[MouseEepromAddr.MotionSync] == 1;
    this.deviceInfo.mouseCfg.sensor.performance =
      this.flashData[MouseEepromAddr.Performance];
    this.deviceInfo.mouseCfg.sensor.angle =
      this.flashData[MouseEepromAddr.Angle] == 1;
    this.deviceInfo.mouseCfg.sensor.ripple =
      this.flashData[MouseEepromAddr.Ripple] == 1;
    if (
      ((this.flashData[MouseEepromAddr.AngleTune] +
        this.flashData[MouseEepromAddr.AngleTune + 1]) &
        255) ==
        85 &&
      ((this.flashData[MouseEepromAddr.AngleTuneState] +
        this.flashData[MouseEepromAddr.AngleTuneState + 1]) &
        255) ==
        85
    ) {
      this.deviceInfo.angleValueState = true;
      if (
        this.deviceInfo.info.mid <= 16 ||
        [25, 26, 27, 67, 77, 78, 68, 69, 70, 77, 78, 79].includes(
          this.deviceInfo.info.mid,
        )
      ) {
        this.deviceInfo.angleValueState = false;
      }
      let temp = this.flashData[MouseEepromAddr.AngleTune];
      if (this.flashData[MouseEepromAddr.AngleTune] >= 128) {
        temp -= 256;
      }
      this.deviceInfo.mouseCfg.angleTune = temp;
      this.deviceInfo.mouseCfg.angleTuneState =
        this.flashData[MouseEepromAddr.AngleTuneState];
    } else {
      this.deviceInfo.angleValueState = false;
    }
    if (
      ((this.flashData[MouseEepromAddr.SensorFPS20K] +
        this.flashData[MouseEepromAddr.SensorFPS20K + 1]) &
        255) ==
      85
    ) {
      this.deviceInfo.mouseCfg.sensor.fps20k =
        this.flashData[MouseEepromAddr.SensorFPS20K];
    }
    this.deviceInfo.mouseCfg.sensor.performanceState =
      this.flashData[MouseEepromAddr.PerformanceState];
    this.deviceInfo.mouseCfg.sensor.sensorMode =
      this.flashData[MouseEepromAddr.SensorMode];
    useHIDStore().deviceInfo = this.deviceInfo;
  }
  updateMouseDpi() {
    for (let i = 0; i < this.deviceInfo.mouseCfg.enableMaxDpi; i++) {
      let addr =
        this.deviceInfo.mouseCfg.sensor.type == "3955"
          ? i * 6 + MouseEepromAddr.Sensor3955DPI
          : i * 4 + MouseEepromAddr.DPIValue;
      let shift = this.deviceInfo.mouseCfg.sensor.type == "3955" ? 4 : 2;
      let val = 0;
      let ex = this.flashData[addr + shift] & 3;
      let high = this.flashData[addr + shift] & 12;
      high >>= 2;
      if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
        val =
          this.flashData[addr] + (this.flashData[addr + 1] << 8) + (high << 16);
      } else val = this.flashData[addr] + (high << 8);
      this.deviceInfo.mouseCfg.dpis[i].x = this.deviceInfo.mouseCfg.dpis[
        i
      ].value = this.eepromValueToDpi(val, ex);
      ex = this.flashData[addr + shift] & 48;
      ex >>= 4;
      high = this.flashData[addr + shift] & 192;
      high >>= 6;
      if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
        val =
          this.flashData[addr + 2] +
          (this.flashData[addr + 3] << 8) +
          (high << 16);
      } else val = this.flashData[addr + 1] + (high << 8);
      this.deviceInfo.mouseCfg.dpis[i].y = this.eepromValueToDpi(val, ex);
      if (this.deviceInfo.mouseCfg.sensor.type != "3955") {
        this.deviceInfo.mouseCfg.dpis[i].color = UserConvert.Buffer_To_Colorhex(
          this.flashData,
          i * 4 + MouseEepromAddr.DPIValue + 32,
        );
      }
    }
  }
  dPILightBrightnessToIndex(value) {
    let index = 0;
    if (value % 30 == 0) {
      index = value / 30 + 1;
    } else {
      switch (value) {
        case 16:
          index = 1;
          break;
        case 128:
          index = 5;
          break;
        case 230:
          index = 9;
          break;
        case 255:
          index = 10;
          break;
        default:
          index = 5;
          break;
      }
    }
    return index;
  }
  //value值为报告率值，例如500Hz value=500
  async setMsReportRate(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let reportRate = 1;
      if (value <= 1e3) {
        reportRate = 1e3 / value;
      } else {
        reportRate = (value / 2e3) * 16;
      }
      await this.setDeviceEepromValue(MouseEepromAddr.ReportRate, reportRate);
    }
    return flag;
  }
  //设置最大DPI值
  async setMsMaxDPI(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.maxDpiStage, value);
    return flag;
  }
  //设置鼠标当前DPI档位，0-maxDPI-1
  async setMsCurrentDPI(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.CurrentDPI, value);
    return flag;
  }
  async setMsXSpindown(value) {
    await this.setDeviceEepromValue(6, value);
  }
  async setMsYSpindown(value) {
    await this.setDeviceEepromValue(8, value);
  }
  //设置DPI值，index为哪一个档，value为dpi颜色值（格式rgb（255,0,0））
  async setMsDPIColor(index, color) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let addr = MouseEepromAddr.DPIColor + index * 4;
      let data = UserConvert.Colorhex_To_Buffer(color);
      let value = Uint8Array.of(data[0], data[1], data[2], 0);
      value[3] = this.getCrc(value);
      await this.setDeviceEepromArray(addr, value);
    }
    return flag;
  }
  //设置DPI灯效模式
  async setMsDPILightMode(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      await this.setDeviceEepromValue(MouseEepromAddr.DPIEffectMode, value);
      if (this.deviceInfo.mouseCfg.dpiEffect.state == false) {
        this.deviceInfo.mouseCfg.dpiEffect.state = true;
        await this.setDeviceEepromValue(MouseEepromAddr.DPIEffectState, 1);
      }
    }
    return flag;
  }
  //设置DPI灯效亮度（仅呼吸模式）
  async setMsDPILightBrightness(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let bri = this.indexToDPILightBrightness(value);
      await this.setDeviceEepromValue(MouseEepromAddr.DPIEffectBrightness, bri);
    }
    return flag;
  }
  /// <summary>
  /// DPI亮度值切换
  /// </summary>
  /// <param name="index"></param>
  /// <returns></returns>
  indexToDPILightBrightness(index) {
    let value = 0;
    switch (index) {
      case 1:
        value = 16;
        break;
      case 2:
      case 3:
      case 4:
      case 6:
      case 7:
      case 8:
        value = 30 * (index - 1);
        break;
      case 5:
        value = 128;
        break;
      case 9:
        value = 230;
        break;
      case 10:
        value = 255;
        break;
      default:
        value = 128;
        break;
    }
    return value;
  }
  //设置DPI灯效速度（仅常亮模式）
  async setMsDPILightSpeed(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.DPIEffectSpeed, value);
    return flag;
  }
  //关闭DPI灯效
  async setMsDPILightOff() {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      this.deviceInfo.mouseCfg.dpiEffect.state = this.off;
      await this.setDeviceEepromValue(MouseEepromAddr.DPIEffectState, 0);
    }
    return flag;
  }
  async setRGBColor(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromArray(84, value);
  }
  async setRGBEffect(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromValue(88, value);
  }
  async setRGBSpeed(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromValue(90, value);
  }
  async setRGBBri(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromValue(92, value);
  }
  async setMsLightPowerSave(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromValue(94, value);
    return flag;
  }
  //设置鼠标装饰灯
  async setMsLight() {
    let value = Uint8Array.of(0, 0, 0, 0, 0, 0, 0);
    value[0] = this.deviceInfo.mouseCfg.lightEffect.mode;
    let color = UserConvert.Color_To_Buffer(
      this.deviceInfo.mouseCfg.lightEffect.color,
    );
    value[1] = color[0];
    value[2] = color[1];
    value[3] = color[2];
    value[4] = this.deviceInfo.mouseCfg.lightEffect.speed;
    value[5] = this.deviceInfo.mouseCfg.lightEffect.brightness;
    value[6] = this.getCrc(value);
    await this.setDeviceEepromArray(MouseEepromAddr.Light, value);
  }
  //设置鼠标装饰灯颜色
  async setMsLightColor(color) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      this.deviceInfo.mouseCfg.lightEffect.color = UserConvert.Buffer_To_Color(
        color,
        0,
      );
      await this.setMsLight();
    }
    return flag;
  }
  //设置鼠标装饰灯模式
  async setMsLightMode(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      if (value == 0) {
        if (this.deviceInfo.mouseCfg.lightEffect.state == true) {
          await this.setDeviceEepromValue(167, 0);
          this.deviceInfo.mouseCfg.lightEffect.state = false;
        }
      } else {
        if (this.deviceInfo.mouseCfg.lightEffect.state == false) {
          await this.setDeviceEepromValue(167, 1);
          this.deviceInfo.mouseCfg.lightEffect.state = true;
        }
        this.deviceInfo.mouseCfg.lightEffect.mode = value;
        await this.setMsLight();
      }
    }
    return flag;
  }
  //设置鼠标装饰灯亮度
  async setMsLightBrightness(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      this.deviceInfo.mouseCfg.lightEffect.brightness = value;
      await this.setMsLight();
    }
    return flag;
  }
  //设置鼠标装饰灯速度
  async setMsLightSpeed(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      this.deviceInfo.mouseCfg.lightEffect.speed = value;
      await this.setMsLight();
    }
    return flag;
  }
  //设置鼠标LOD值
  async setMsLOD(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
      value = LOD3955Map[value];
    }
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.LOD, value);
    return flag;
  }
  // 鼠标滚轮防抖延迟（范围:10-100）
  async setMsWheelDebounceTime(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      const normalizedValue = Number.isFinite(value) ? Math.round(value) : 10;
      const debounceTime = Math.min(100, Math.max(10, normalizedValue));
      await this.setDeviceEepromValue(
        MouseEepromAddr.WheelDebounceTime,
        debounceTime,
      );
    }
    return flag;
  }
  //设置鼠标按键消抖时间
  async setMsDebounceTime(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.DebounceTime, value);
    return flag;
  }
  //设置鼠标motionsync
  async setMsMotionSync(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.MotionSync, value);
    return flag;
  }
  async setMsLightOffTime(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.SleepTime, value);
    return flag;
  }
  //设置鼠标直线修正
  async setMsAngle(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.Angle, value);
    return flag;
  }
  //设置鼠标波纹控制
  async setMsRipple(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.Ripple, value);
    return flag;
  }
  //设置鼠标移动关装饰灯状态
  async setMsMovingOffState(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.MovingOffLight, value);
    return flag;
  }
  //设置鼠标火力全开状态
  async setMsPerformanceState(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      await this.setDeviceEepromValue(MouseEepromAddr.PerformanceState, value);
    }
    return flag;
  }
  async setMsSensorFPS20K(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      await this.setDeviceEepromValue(MouseEepromAddr.SensorFPS20K, value);
      this.deviceInfo.mouseCfg.sensor.fps20k = value;
    }
    return flag;
  }
  //设置鼠标无线射频功率
  async setMsRfPower(value) {
    return await this.setDeviceLongDistance(value);
  }
  //设置鼠标火力全开时间
  async setMsPerformanceTime(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.Performance, value);
    return flag;
  }
  //设置鼠标Sensor模式  0 lp 1 hp 2 code mode
  async setMsSensorMode(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true)
      await this.setDeviceEepromValue(MouseEepromAddr.SensorMode, value);
    return flag;
  }
  //设置鼠标按键功能：index为按键索引,左键0,右键1
  async setMsKeyFunction(index, keyFunction) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let addr = MouseEepromAddr.KeyFunction + index * 4;
      let data = Uint8Array.of(8, 0, 0, 0);
      data[0] = keyFunction.type;
      data[1] = keyFunction.param >> 8;
      data[2] = keyFunction.param & 255;
      data[3] = this.getCrc(data);
      await this.setDeviceEepromArray(addr, data);
      let keyValue = [
        keyFunction.type.toString(16),
        "0x" + keyFunction.param.toString(16).padStart(4, "0"),
      ];
      this.deviceInfo.mouseCfg.keys[index] = keyValue;
      await this.getMouseFunctionKeys();
    }
    return flag;
  }
  async setMsKeyFunctionProfile(index, keyFunction) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let addr = MouseEepromAddr.KeyFunction + index * 4;
      let data = Uint8Array.of(8, 0, 0, 0);
      data[0] = keyFunction.type;
      data[1] = keyFunction.param & 255;
      data[3] = this.getCrc(data);
      await this.setDeviceEepromArray(addr, data);
      let keyValue = [
        keyFunction.type.toString(16),
        "0x" + keyFunction.param.toString(16).padStart(4, "0"),
      ];
      this.deviceInfo.mouseCfg.keys[index] = keyValue;
    }
    return flag;
  }
  //设置鼠标多媒体按键：index为按键索引，value为键值
  async setMsMultimedia(index, multimedia) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let addr = MouseEepromAddr.ShortcutKey + index * 32;
      let value = [];
      let data = UserConvert.String_To_Hex(multimedia);
      let cnt = 0;
      value[cnt++] = 2;
      value[cnt++] = 130;
      value[cnt++] = data & 255;
      value[cnt++] = data >> 8;
      value[cnt++] = 66;
      value[cnt++] = data & 255;
      value[cnt++] = data >> 8;
      value[cnt] = 0;
      value[cnt] = this.getCrc(value);
      await this.setDeviceEepromArray(addr, value);
      let shortCut = {
        isMedia: true,
        contexts: [],
      };
      shortCut = this.updateMouseShortcutKey(index);
      this.deviceInfo.mouseCfg.shortCutKey[index] = shortCut;
    }
    return flag;
  }
  //设置鼠标快捷键：index为按键索引，shortCut为快捷键数组（例如[LCtrl,A]）
  async setMsShortcutKey(index, shortCut) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let addr = MouseEepromAddr.ShortcutKey + index * 32;
      let value = [];
      let cnt = shortCut.length;
      value.push(cnt * 2);
      for (let i = 0; i < cnt; i++) {
        let tmp = shortCut[i];
        value.push(tmp.type | 128);
        value.push(tmp.value & 255);
        value.push((tmp.value >> 8) & 255);
      }
      for (let i = 0; i < cnt; i++) {
        let tmp = shortCut[cnt - 1 - i];
        value.push(tmp.type | 64);
        value.push(tmp.value & 255);
        value.push((tmp.value >> 8) & 255);
      }
      value.push(0);
      value[value.length - 1] = this.getCrc(value);
      await this.setDeviceEepromArray(addr, value);
      let shortCutNew = {
        isMedia: true,
        contexts: [],
      };
      shortCutNew = this.updateMouseShortcutKey(index);
      this.deviceInfo.mouseCfg.shortCutKey[index] = shortCutNew;
    }
    return flag;
  }
  //设置鼠标宏名称：index为鼠标按键索引，name为字符串，字符串转换的utf-8数组必须小于30
  async setMsMacroName(index, name) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let nameArray = UserConvert.String_To_UTF8(name);
      let value = new Uint8Array(30 + 1);
      value.fill(255);
      value[0] = nameArray.length;
      for (let i = 0; i < nameArray.length; i++) {
        value[i + 1] = nameArray[i];
      }
      let addr = MouseEepromAddr.Macro + index * 384;
      await this.setDeviceEepromArray(addr, value);
      this.deviceInfo.mouseCfg.macros[index].name = name;
    }
    return flag;
  }
  //设置鼠标宏：index为按键索引，contexts为数组
  async setMsMacroContext(index, contexts) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let value = [];
      value[0] = contexts.length;
      for (let i = 0; i < contexts.length; i++) {
        let status = 0;
        switch (contexts[i].status) {
          case 0:
            status = 2;
            break;
          case 1:
            status = 1;
            break;
        }
        let para = (status << 6) + contexts[i].type;
        value.push(para);
        para = contexts[i].value & 255;
        value.push(para);
        para = contexts[i].value >> 8;
        value.push(para);
        para = contexts[i].delay >> 8;
        value.push(para);
        para = contexts[i].delay & 255;
        value.push(para);
      }
      value.push(0);
      value[value.length - 1] = this.getCrc(value);
      let addr = MouseEepromAddr.Macro + index * 384 + 31;
      await this.setDeviceEepromArray(addr, value);
      this.deviceInfo.mouseCfg.macros[index].contexts = contexts;
    }
    return flag;
  }
  //设置鼠标宏：index为索引，macro = {name：name，contexts：contexts}
  async setMsMacro(index, macro) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) {
      let name = macro.name;
      let contexts = macro.contexts;
      let nameArray = UserConvert.String_To_UTF8(name);
      let value = new Uint8Array(33 + contexts.length * 5);
      value.fill(255);
      value[0] = nameArray.length;
      for (let i = 0; i < nameArray.length; i++) {
        value[i + 1] = nameArray[i];
      }
      value[31] = contexts.length;
      let tmp = [];
      for (let i = 0; i < contexts.length; i++) {
        let status = 0;
        switch (contexts[i].status) {
          case 0:
            status = 2;
            break;
          case 1:
            status = 1;
            break;
        }
        switch (contexts[i].value) {
          case 256:
            contexts[i].value = 1;
            break;
          case 512:
            contexts[i].value = 2;
            break;
          case 1024:
            contexts[i].value = 4;
            break;
          case 2048:
            contexts[i].value = 8;
            break;
          case 4096:
            contexts[i].value = 16;
            break;
        }
        let para = (status << 6) + contexts[i].type;
        tmp.push(para);
        para = contexts[i].value & 255;
        tmp.push(para);
        para = contexts[i].value >> 8;
        tmp.push(para);
        para = contexts[i].delay >> 8;
        tmp.push(para);
        para = contexts[i].delay & 255;
        tmp.push(para);
      }
      tmp.push(0);
      tmp[tmp.length - 1] = this.getCrc(tmp) - contexts.length;
      for (let i = 0; i < tmp.length; i++) {
        value[32 + i] = tmp[i];
      }
      let addr = MouseEepromAddr.Macro + index * 384;
      await this.setDeviceEepromArray(addr, value);
      this.deviceInfo.mouseCfg.macros[index].name = name;
      this.deviceInfo.mouseCfg.macros[index].contexts = contexts;
    }
    return flag;
  }
  //恢复鼠标宏数据：index为索引
  async restoreMsMacro(index) {
    let flag = await this.getDeviceOnline();
    if (flag) {
      let value = new Uint8Array(384);
      let macro = {
        name: "",
        contexts: [],
        cycleTimes: 1,
      };
      this.deviceInfo.mouseCfg.macros[index] = macro;
      let addr = MouseEepromAddr.Macro + index * 384;
      await this.setDeviceEepromArray(addr, value);
    }
  }
  //保留：暂时没用上
  async setMsRFTXTime(value) {
    let flag = await this.getDeviceOnlineWithDialog();
    if (flag == true) await this.setDeviceEepromValue(187, value);
    return flag;
  }
  async setDeviceDongleRGBBar(
    mode,
    speed = 8,
    brightness = 9,
    colorStr = "#000000",
  ) {
    let data = new Uint8Array(10);
    data[0] = mode;
    let color = UserConvert.Colorhex_To_Buffer(colorStr);
    data[1] = color[0];
    data[2] = color[1];
    data[3] = color[2];
    data[4] = speed;
    data[5] = brightness;
    data[6] = 0;
    await this.sendCommandWithValue(Command.SetDongleRGBBarMode, data);
    await this.getDeviceDongleRGBBar();
  }
  async getDeviceDongleRGBBar() {
    await this.sendCommand(Command.GetDongleRGBBarMode);
  }
  /**
   * 支持4个profile
   * @returns 鼠标profile配置
   */
  getProfiles() {
    return [
      {
        label: "板载配置1",
        value: 1,
        dpi: {},
        macro: [],
      },
      {
        label: "板载配置2",
        value: 2,
        dpi: {},
        macro: [],
      },
      {
        label: "板载配置3",
        value: 3,
        dpi: {},
        macro: [],
      },
    ];
  }
  dpiToEepromValue(value) {
    let val = 0;
    let dpiEx = 0;
    let div = 1;
    let index;
    if (
      typeof this.deviceInfo.mouseCfg.sensor.cfg.office !== "undefined" &&
      this.deviceInfo.mouseCfg.sensor.cfg.office !== null
    ) {
      let found = false;
      for (
        index = 0;
        index < this.deviceInfo.mouseCfg.sensor.cfg.office.length;
        index++
      ) {
        if (value == this.deviceInfo.mouseCfg.sensor.cfg.office[index]) {
          val = index;
          found = true;
          break;
        }
      }
      if (found == false) {
        for (
          index = 0;
          index < this.deviceInfo.mouseCfg.sensor.cfg.office.length;
          index++
        ) {
          if (value == this.deviceInfo.mouseCfg.sensor.cfg.office[index] * 2) {
            val = index;
            dpiEx = 17;
            found = true;
            break;
          }
        }
      }
    } else {
      for (
        index = this.deviceInfo.mouseCfg.sensor.cfg.range.length - 1;
        index >= 0;
        index--
      ) {
        if (value >= this.deviceInfo.mouseCfg.sensor.cfg.range[index].min) {
          break;
        }
      }
      dpiEx = this.deviceInfo.mouseCfg.sensor.cfg.range[index].DPIex;
      if (index == 3) {
        div = 4;
      } else if (index == 1 || index == 2) {
        div = 2;
      }
      if (this.deviceInfo.mouseCfg.sensor.type == "OM76" && dpiEx == 34)
        div = 10;
      else if (this.deviceInfo.mouseCfg.sensor.type == "OM76" && dpiEx == 51)
        div = 20;
      val = value / div;
      if (
        typeof this.deviceInfo.mouseCfg.sensor.cfg.values !== "undefined" &&
        this.deviceInfo.mouseCfg.sensor.cfg.values !== null
      ) {
        if (this.deviceInfo.mouseCfg.sensor.type == "3315") {
          let doubleFlag = (dpiEx & 1) == 1;
          let step100Flag = (dpiEx & 2) == 2;
          val = value / (doubleFlag ? 2 : 1);
          index =
            (val -
              this.deviceInfo.mouseCfg.sensor.cfg.range[step100Flag ? 1 : 0]
                .min) /
            this.deviceInfo.mouseCfg.sensor.cfg.range[step100Flag ? 1 : 0].step;
          val =
            this.deviceInfo.mouseCfg.sensor.cfg.values[step100Flag ? 1 : 0][
              index
            ];
        } else {
          index =
            (val - this.deviceInfo.mouseCfg.sensor.cfg.range[0].min) /
            this.deviceInfo.mouseCfg.sensor.cfg.range[0].step;
          val = this.deviceInfo.mouseCfg.sensor.cfg.values[index];
        }
      } else {
        val = val / this.deviceInfo.mouseCfg.sensor.cfg.range[0].step;
        if (
          (this.deviceInfo.mouseCfg.sensor.type == "OM76" && value > 1e4) ||
          this.deviceInfo.mouseCfg.sensor.type == "S312"
        )
          val -= 0;
        else val -= 1;
      }
    }
    let temp = {
      val,
      dpiEx,
    };
    return temp;
  }
  eepromValueToDpi(val, dpiEx) {
    let value = val;
    let doubleFlag = (dpiEx & 1) == 1;
    let step100Flag = (dpiEx & 2) == 2;
    let index = 0;
    if (
      typeof this.deviceInfo.mouseCfg.sensor.cfg.office !== "undefined" &&
      this.deviceInfo.mouseCfg.sensor.cfg.office !== null
    ) {
      for (
        index = 0;
        index < this.deviceInfo.mouseCfg.sensor.cfg.office.length;
        index++
      ) {
        if (index == val) {
          value = this.deviceInfo.mouseCfg.sensor.cfg.office[index];
          break;
        }
      }
    } else {
      if (
        typeof this.deviceInfo.mouseCfg.sensor.cfg.values !== "undefined" &&
        this.deviceInfo.mouseCfg.sensor.cfg.values !== null
      ) {
        if (this.deviceInfo.mouseCfg.sensor.type == "3315") {
          for (
            index = 0;
            index <
            this.deviceInfo.mouseCfg.sensor.cfg.values[step100Flag ? 1 : 0]
              .length;
            index++
          ) {
            if (
              this.deviceInfo.mouseCfg.sensor.cfg.values[step100Flag ? 1 : 0][
                index
              ] == value
            ) {
              break;
            }
          }
        } else {
          for (
            index = 0;
            index < this.deviceInfo.mouseCfg.sensor.cfg.values.length;
            index++
          ) {
            if (this.deviceInfo.mouseCfg.sensor.cfg.values[index] == value) {
              break;
            }
          }
        }
        if (this.deviceInfo.mouseCfg.sensor.type == "3315" && step100Flag) {
          value =
            index * this.deviceInfo.mouseCfg.sensor.cfg.range[1].step +
            this.deviceInfo.mouseCfg.sensor.cfg.range[1].min;
        } else {
          value =
            index * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step +
            this.deviceInfo.mouseCfg.sensor.cfg.range[0].min;
        }
      } else {
        if (this.deviceInfo.mouseCfg.sensor.type == "OM76")
          value =
            value * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step +
            (step100Flag == false
              ? this.deviceInfo.mouseCfg.sensor.cfg.range[0].min
              : 0);
        else if (this.deviceInfo.mouseCfg.sensor.type == "S312")
          value = value * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step;
        else
          value =
            (value + 1) * this.deviceInfo.mouseCfg.sensor.cfg.range[0].step;
      }
    }
    if (doubleFlag) {
      value *= 2;
    }
    if (step100Flag) {
      if (this.deviceInfo.mouseCfg.sensor.type == "OM76") value *= 10;
      else if (this.deviceInfo.mouseCfg.sensor.type == "3315") value = value;
      else value *= 2;
    }
    return value;
  }
  //设置DPI值，index为哪一个档，value为dpi值
  async setMsDPIValue(index, value) {
    let flag = await this.getDeviceOnline();
    if (flag == true) {
      if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
        let addr = MouseEepromAddr.Sensor3955DPI + index * 6;
        let data = Uint8Array.of(0, 0, 0, 0, 0, 0);
        let temp = this.dpiToEepromValue(value);
        data[0] = temp.val;
        data[1] = temp.val >> 8;
        data[2] = temp.val;
        data[3] = temp.val >> 8;
        let high = 0;
        high = temp.val >> 16;
        data[4] = (high << 2) | (high << 6) | temp.dpiEx | (temp.dpiEx << 4);
        data[4] |= temp.dpiEx;
        data[5] = this.getCrc(data);
        await this.setDeviceEepromArray(addr, data);
        if (!this.deviceInfo.mouseCfg.dpis[index]) {
          this.deviceInfo.mouseCfg.dpis[index] = {
            value: 0,
            x: 0,
            y: 0,
            color: "#fd7e00",
          };
        }
        this.deviceInfo.mouseCfg.dpis[index].value = value;
      } else {
        let addr = MouseEepromAddr.DPIValue + index * 4;
        let data = Uint8Array.of(0, 0, 0, 0);
        let temp = this.dpiToEepromValue(value);
        data[0] = temp.val;
        let high = 0;
        data[1] = temp.val;
        high = temp.val >> 8;
        data[2] = (high << 2) | (high << 6) | temp.dpiEx | (temp.dpiEx << 4);
        data[3] = this.getCrc(data);
        await this.setDeviceEepromArray(addr, data);
        if (!this.deviceInfo.mouseCfg.dpis[index]) {
          this.deviceInfo.mouseCfg.dpis[index] = {
            value: 0,
            x: 0,
            y: 0,
            color: "#fd7e00",
          };
        }
        this.deviceInfo.mouseCfg.dpis[index].x =
          this.deviceInfo.mouseCfg.dpis[index].y =
          this.deviceInfo.mouseCfg.dpis[index].value =
            value;
      }
    }
    return flag;
  }
  //设置DPI值，index为哪一个档，valueX为X的dpi值，valueY为Y的dpi值
  async setDpiXYValue(index, valueX, valueY) {
    let flag = await this.getDeviceOnline();
    if (flag == true) {
      if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
        let addr = MouseEepromAddr.Sensor3955DPI + index * 6;
        let data = Uint8Array.of(0, 0, 0, 0, 0, 0);
        let x = this.dpiToEepromValue(valueX);
        let y = this.dpiToEepromValue(valueY);
        data[0] = x.val;
        data[1] = x.val >> 8;
        data[2] = y.val;
        data[3] = y.val >> 8;
        let highX = x.val >> 16;
        let highY = y.val >> 16;
        data[4] = (highX << 2) | (highY << 6) | x.dpiEx | (y.dpiEx << 4);
        data[5] = this.getCrc(data);
        await this.setDeviceEepromArray(addr, data);
        this.deviceInfo.mouseCfg.dpis[index].x = this.deviceInfo.mouseCfg.dpis[
          index
        ].value = valueX;
        this.deviceInfo.mouseCfg.dpis[index].y = valueY;
      } else {
        let addr = MouseEepromAddr.DPIValue + index * 4;
        let data = Uint8Array.of(0, 0, 0, 0);
        let x = this.dpiToEepromValue(valueX);
        let y = this.dpiToEepromValue(valueY);
        data[0] = x.val;
        data[1] = y.val;
        let highX = x.val >> 8;
        let highY = y.val >> 8;
        data[2] = (highX << 2) | (highY << 6) | x.dpiEx | (y.dpiEx << 4);
        data[3] = this.getCrc(data);
        await this.setDeviceEepromArray(addr, data);
        this.deviceInfo.mouseCfg.dpis[index].x = this.deviceInfo.mouseCfg.dpis[
          index
        ].value = valueX;
        this.deviceInfo.mouseCfg.dpis[index].y = valueY;
      }
    }
    return flag;
  }
  async updateDeviceParam() {
    this.deviceInfo.connectState = DeviceConectState.Connecting;
    this.flashData.fill(255);
    await this.readDeviceFlash(0, 256);
    if (this.deviceInfo.mouseCfg.sensor.type == "3955") {
      await this.readDeviceFlash(
        MouseEepromAddr.Sensor3955DPI,
        MouseEepromAddr.Sensor3955DPI + 6 * 8,
      );
    }
    let flashCRC = 0;
    let endFFFlash = 0;
    for (let i = 0; i < 256; i++) {
      if (this.flashData[i] != 255) {
        endFFFlash = i;
      }
    }
    for (let i = 0; i < 256; i++) {
      if (this.flashData[i] == 255) {
        if (flashCRC == 0) {
          if (i >= endFFFlash) {
            this.flashEndAddress = endFFFlash;
            break;
          }
        }
      }
      flashCRC += this.flashData[i];
      if ((flashCRC & 255) == 85) {
        flashCRC = 0;
      }
    }
    await this.updateMouseInfo();
    await this.getMouseFunctionKeys();
  }
  async readDeviceFlash(start, end) {
    let result = false;
    let data = Uint8Array.of(8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 239);
    let add = start;
    let current = -1;
    let errorCount = 0;
    while (add < end) {
      if (add != current) {
        try {
          this.sendingFlag = true;
          data[2] = add >> 8;
          data[3] = add & 255;
          let len = end - add > 10 ? 10 : end - add;
          data[4] = len;
          let crc = this.getCrc(data);
          data[15] = crc - this.reportId;
          await this.device.sendReport(this.reportId, data);
          this.sendHIDBufferTimeout(200);
          current = add;
        } catch (e) {
          console.error(e);
          break;
        }
      }
      if (this.sendingFlag == false) {
        this.getFlashTimerTickCount = 0;
        let check = true;
        for (let i = 0; i < 5; i++) {
          if (data[i] !== this.receivedData[i]) {
            check = false;
            break;
          }
        }
        if (check) {
          errorCount = 0;
          add += 10;
        } else {
          errorCount++;
          if (errorCount >= 5) {
            result = false;
            console.log("Read_Device_Flash error count max");
            break;
          } else {
            current = -1;
          }
        }
      } else if (this.sendHIDBufferTimerTimeOut) {
        errorCount++;
        if (errorCount >= 5) {
          result = false;
          console.log("Read_Device_Flash error count max");
          break;
        } else {
          current = -1;
        }
      }
      await this.sleep(1);
    }
    return result;
  }
  getReportRate() {
    return ReportRateOptions;
  }
  getLod() {
    return LODOptions[this.deviceInfo.mouseCfg.sensor.type]
      ? LODOptions[this.deviceInfo.mouseCfg.sensor.type]
      : LODOptions[3950];
  }
  getSleeptime() {
    return SleepTimeOptions;
  }
  async setSensorAngleTune(value) {
    let temp = value;
    if (value < 0) {
      temp += 256;
    }
    this.deviceInfo.mouseCfg.angleTune = value;
    await this.setDeviceEepromValue(MouseEepromAddr.AngleTune, temp);
  }
  async setSensorAngleTuneState(value) {
    this.deviceInfo.mouseCfg.angleTuneState = value;
    await this.setDeviceEepromValue(MouseEepromAddr.AngleTuneState, value);
  }
}