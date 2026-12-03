
class Mupgrade {
  device = null;
  headerSize = 8192;
  maxCmdLength = 64;
  reportId = 8;
  fileData = null;
  receivedData = null;
  isWire = true;
  canUpgrade = false;
  upgradeSucc = 0;
  progress = 0;
  slaveAddress = 0;
  fileStart = 0;
  progressInterval = null;
  upgradeStep = 2;
  // 单芯片直接2 主从第一次为1
  mustSlave = false;
  //是否需要主从升级
  deviceInfo;
  constructor() {
    this.deviceInfo = {
      updateStatus: 0,
      // 0 失败  1 进行中    2完成
      updateProgress: 0,
      canUpgrade: false,
    };
  }
  //查找正常设备
  async findDevice(vid, pid) {
    const devices = await navigator.hid.requestDevice({
      filters: [{ vendorId: vid, productId: pid }],
    });
    let ret = false;
    if (devices.length == 0) {
      return ret;
    }
    for (let device of devices) {
      for (let collection of device.collections) {
        if (
          collection.featureReports.length > 0 &&
          collection.featureReports[0].reportId === 6
        ) {
          this.isWire = !device.productName.includes("Receiver");
          this.device = device;
          ret = true;
          break;
        }
      }
      for (let collection of device.collections) {
        if (
          collection.inputReports.length === 1 &&
          collection.outputReports.length === 1
        ) {
          this.device = device;
          ret = true;
          break;
        }
      }
    }
    if (!this.device.opened) {
      await this.device.open();
    }
    return ret;
  }
  async setFileData(filedata) {
    this.fileData = filedata;
    this.slaveAddress = this.readUInt32LE(this.fileData, 12);
  }
  async isBootMode(vid, pid) {
    const vpid = this.bootVidPid()[0];
    const isEqual = vid == vpid.vendorId && pid == vpid.productId;
    if (isEqual) {
      return this.upgradeStep == 1 ? false : true;
    } else {
      return false;
    }
  }
  // 校验文件头（异步方法）
  async validateHeader() {
    if (!this.fileData) {
      return false;
    }
    const headerBuffer = this.getFileDataSlice(0, this.headerSize, true);
    const headCRC = this.readUInt32LE(this.fileData, 0);
    const calculatedCRC = this.getHeaderCRC(headerBuffer);
    if (headCRC !== calculatedCRC) {
      return false;
    }
    return true;
  }
  //验证固件
  async validateBin(filedata) {
    await this.setFileData(filedata);
    await this.delay(50);
    if (this.slaveAddress > 0) {
      this.mustSlave = true;
      this.upgradeStep = 1;
    }
    return await this.validateHeader();
  }
  //固件升级
  async firmwareUpdate(vid, pid) {
    this.canUpgrade = false;
    await this.findDevice(vid, pid);
    const isBoot = await this.isBootMode(vid, pid);
    if (!isBoot) {
      try {
        await this.enterBoot();
      } catch (error) {
        console.log("[升级] 进入升级模式失败", error);
        return false;
      }
    }
    const selDevice = await this.findFwDevice(true);
    console.log("selDevice", selDevice);
    if (!selDevice) {
      useHIDStore().setDeviceInfoSingle("updateStatus", 0);
      return false;
    }
    this.readHidBuffer();
    try {
      await this.prepareBoot();
    } catch (error) {
      console.log("[升级] 固件擦除失败", error);
      return false;
    }
    for (let i = 0; i < 20; i++) {
      if (this.canUpgrade) {
        break;
      }
      await this.delay(300);
    }
    if (!this.canUpgrade) {
      console.log("[升级] 升级失败，未进入升级模式");
      return false;
    }
    try {
      this.deviceFwUpgrade();
    } catch (error) {
      console.log("[升级] 升级失败。");
      return false;
    }
  }
  setSlaveUpgrade() {
    if (this.slaveAddress > 0) {
      this.fileStart = this.slaveAddress;
    }
  }
  async setDevice(device) {
    this.device = device;
  }
  getFileDataSlice(offset, length, isMaster = false) {
    let start = isMaster ? 0 : this.fileStart;
    return this.fileData.slice(start + offset, start + offset + length);
  }
  bootVidPid(isMaster = false) {
    const bootInputEndPoint = this.getFileDataSlice(151, 64, isMaster);
    const str = this.hexToString(bootInputEndPoint);
    return this.matchVidPid(str);
  }
  normalVidPid(isMaster = false) {
    const normalInputEndPoint = this.getFileDataSlice(279, 64, isMaster);
    const str = this.hexToString(normalInputEndPoint);
    return this.matchVidPid(str);
  }
  hexToString(data) {
    let resultString = "";
    for (let i = 0; i < data.length; i++) {
      if (data[i] !== 0) {
        resultString += String.fromCharCode(data[i]);
      }
    }
    return resultString;
  }
  matchVidPid(str) {
    const vidMatch = str.match(/vid_([^&]+)/);
    const pidMatch = str.match(/pid_([^&]+)/);
    return [
      {
        vendorId: parseInt(vidMatch[1], 16),
        productId: parseInt(pidMatch[1], 16),
      },
    ];
  }
  async findFwDevice(isBoot = false) {
    const devices = await navigator.hid.requestDevice({
      filters: isBoot ? this.bootVidPid() : [],
    });
    console.log("vv", this.bootVidPid());
    let ret = false;
    if (devices.length == 0) {
      return ret;
    }
    for (let device of devices) {
      for (let collection of device.collections) {
        if (
          collection.featureReports.length > 0 &&
          collection.featureReports[0].reportId === 6
        ) {
          this.device = device;
          ret = true;
          break;
        }
      }
      for (let collection of device.collections) {
        if (
          collection.inputReports.length === 1 &&
          collection.outputReports.length === 1
        ) {
          this.device = device;
          ret = true;
          break;
        }
      }
    }
    if (!this.device.opened) {
      await this.device.open();
    }
    return ret;
  }
  async readBinFile(url) {
    try {
      const response = await fetch(url);
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      const buffer = await response.arrayBuffer();
      this.fileData = new Uint8Array(buffer);
      return this.fileData;
    } catch (error) {
      console.error("Error occurred while fetching the file:", error);
      throw error;
    }
  }
  // 进入升级模式（异步方法）
  async enterBoot() {
    if (!this.fileData) throw new Error("文件未加载");
    const resetCmd = this.getFileDataSlice(407, 64);
    try {
      await this.sendCommand(
        resetCmd.slice(2, 2 + resetCmd[0]),
        resetCmd[1] > 0,
      );
    } catch (err) {
      console.log("[升级] 发送复位命令失败", err);
      throw err;
    }
    await this.delay(4e3);
  }
  // 预升级准备（异步方法）
  async prepareBoot() {
    if (!this.fileData) throw new Error("文件未加载");
    const prepareCmd = this.getFileDataSlice(471, 64);
    try {
      await this.sendCommand(
        prepareCmd.slice(2, 2 + prepareCmd[0]),
        prepareCmd[1] > 0,
      );
    } catch (err) {
      console.log("[升级] 发送准备下载命令失败", err.message);
      throw err;
    }
  }
  // 执行固件升级（异步方法）
  async deviceFwUpgrade() {
    if (!this.fileData) throw new Error("文件未加载");
    const fwLength = this.readUInt32LE(this.fileData, 8, this.fileStart);
    const dataCmd = this.getFileDataSlice(535, 64);
    const dataCmdLength = dataCmd[0];
    const dataCmdIsFeature = dataCmd[1] > 0;
    let address =
      (dataCmd[7] << 24) | (dataCmd[8] << 16) | (dataCmd[9] << 8) | dataCmd[10];
    const totalPackets = Math.ceil(fwLength / 32);
    let offset = 8192;
    const packet = new Uint8Array(49).fill(255);
    packet.fill(0, 0, 17);
    packet[0] = dataCmd[2];
    packet[1] = 177;
    for (let i = 0; i < totalPackets; i++) {
      const remaining = fwLength - i * 32;
      const size = remaining >= 32 ? 32 : remaining;
      packet[2] = remaining <= 32 ? 193 : 192;
      packet[3] = size;
      packet[4] = 0;
      packet[5] = (address >> 24) & 255;
      packet[6] = (address >> 16) & 255;
      packet[7] = (address >> 8) & 255;
      packet[8] = address & 255;
      packet.set(this.getFileDataSlice(offset, size), 17);
      try {
        await this.sendCommand(
          packet.slice(0, dataCmdLength),
          dataCmdIsFeature,
        );
      } catch (err) {
        console.log(`[升级] 固件数据包发送失败，包 ${i + 1}:`, err);
        throw err;
      }
      offset += size;
      address += size;
      await this.delay(13);
    }
  }
  // 公共命令发送方法
  async sendCommand(buffer, isFeature) {
    try {
      if (isFeature) {
        if (!this.device?.opened) {
          await this.device?.open();
        }
        await this.device.sendFeatureReport(
          buffer[0],
          buffer.slice(1, buffer.length),
        );
      } else {
        await this.device.sendReport(buffer[0], buffer.slice(1, buffer.length));
      }
    } catch (err) {
      throw new Error(`命令发送失败: ${err.message}`);
    }
  }
  // 延迟方法（保持原有实现）
  delay(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }
  // 头部CRC计算（静态方法）
  getHeaderCRC(header) {
    const headLength = this.readUInt32LE(header, 4);
    if (headLength > header.length) {
      console.error("文件头长度超过读取到的数据长度");
      return 0;
    }
    let crc = 0;
    for (let i = 8; i < headLength; i++) {
      crc += header[i];
    }
    return (1431655765 - crc) >>> 0;
  }
  // 读取32位小端整数（静态方法）
  readUInt32LE(buffer, offset = 0, start = 0) {
    offset += start;
    if (!buffer || offset < 0 || offset + 4 > buffer.length) {
      return null;
    }
    return (
      (buffer[offset] << 0) |
      (buffer[offset + 1] << 8) |
      (buffer[offset + 2] << 16) |
      (buffer[offset + 3] << 24)
    );
  }
  readHidBuffer() {
    if (!this.device) {
      return;
    }
    this.device.oninputreport = async (event) => {
      this.receivedData = new Uint8Array(event.data.buffer);
      const clearProgressInterval = () => {
        if (this.progressInterval) {
          clearInterval(this.progressInterval);
          this.progressInterval = null;
          console.log("Progress interval cleared");
        }
      };
      if (
        this.receivedData[0] == 91 &&
        this.receivedData[1] == 181 &&
        this.receivedData[3] == 1
      ) {
        this.canUpgrade = true;
        this.deviceInfo.canUpgrade = true;
        useHIDStore().setDeviceInfoSingle("canUpgrade", true);
        this.deviceInfo.updateStatus = 1;
        useHIDStore().setDeviceInfoSingle("updateStatus", 1);
        this.deviceInfo.updateProgress = 0;
        useHIDStore().setDeviceInfoSingle("updateProgress", 0);
        if (this.isWire) {
          const duration = 12e4;
          const increment = 99 / (duration / 99);
          let currentProgress = 0;
          clearProgressInterval();
          this.progressInterval = setInterval(() => {
            currentProgress += increment;
            if (currentProgress >= 99) {
              currentProgress = 99;
              this.deviceInfo.updateProgress = 99;
              useHIDStore().setDeviceInfoSingle("updateProgress", 99);
            } else {
              this.deviceInfo.updateProgress = Math.round(currentProgress);
              useHIDStore().setDeviceInfoSingle(
                "updateProgress",
                Math.round(currentProgress),
              );
            }
          }, 100);
        }
      }
      if (
        this.receivedData[0] == 91 &&
        this.receivedData[1] == 181 &&
        this.receivedData[2] == 136
      ) {
        clearProgressInterval();
        if (this.upgradeStep == 2) {
          this.upgradeSucc = 1;
          clearProgressInterval();
          useHIDStore().setDeviceInfoSingle("updateStatus", 2);
          useHIDStore().setDeviceInfoSingle("updateProgress", 100);
        } else {
          this.upgradeStep = 2;
        }
      }
      if (
        this.receivedData[0] == 91 &&
        this.receivedData[1] == 181 &&
        this.receivedData[2] == 3
      ) {
        this.progress = this.receivedData[3];
        this.deviceInfo.updateProgress = this.receivedData[3];
        useHIDStore().setDeviceInfoSingle(
          "updateProgress",
          this.receivedData[3],
        );
      }
      if (this.receivedData[0] == 90 && this.receivedData[1] == 165) {
        this.upgradeSucc = 2;
        clearProgressInterval();
        useHIDStore().setDeviceInfoSingle("updateStatus", 0);
      }
    };
  }
}