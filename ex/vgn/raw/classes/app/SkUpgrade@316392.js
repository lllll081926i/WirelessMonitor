
class SkUpgrade {
  deviceInfo;
  keyboard;
  keyboardV2;
  vid;
  pid;
  constructor() {
    this.deviceInfo = {
      updateStatus: 1,
      // 0 失败  1 进行中    2完成
      updateProgress: 0,
      isWired: true,
    };
  }
  async validateBin() {
    await this.delay(1e3);
    return true;
  }
  async delay(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }
  async findDevice(vid, pid) {
    useHIDStore().setDeviceInfoSingle("isWired", true);
    this.vid = vid;
    this.pid = pid;
    if (
      (this.vid == 9642 && this.pid == 4097) ||
      (this.vid == 7331 && this.pid == 518)
    ) {
      this.keyboard = new ei$1({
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
      const keyboards = await this.keyboard.getDevices();
      const targetDevice = keyboards.find(
        (device) =>
          device.vendorId === this.vid && device.productId === this.pid,
      );
      if (!targetDevice) {
        return false;
      }
      const { id } = targetDevice;
      await this.keyboard.init(id);
    } else if (
      (this.vid == 7334 && this.pid == 260) ||
      (this.vid == 7334 && this.pid == 259) ||
      (this.vid == 7334 && this.pid == 261) ||
      (this.vid == 14621 && this.pid == 8194)
    ) {
      this.keyboardV2 = new Qs({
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
      const keyboards = await this.keyboardV2.getDevices();
      const targetDevice = keyboards.find(
        (device) =>
          device.vendorId === this.vid && device.productId === this.pid,
      );
      if (!targetDevice) {
        return false;
      }
      console.log("targetDevice", targetDevice);
      const { id } = targetDevice;
      await this.keyboardV2.init(id);
    }
  }
  //固件升级
  async firmwareUpdate(buffer) {
    if (
      (this.vid == 9642 && this.pid == 4097) ||
      (this.vid == 7331 && this.pid == 518)
    ) {
      const arrayBuffer = buffer instanceof Uint8Array ? buffer.buffer : buffer;
      try {
        if (this.vid == 9642 && this.pid == 4097) {
          this.deviceInfo.updateStatus = 1;
          this.deviceInfo.updateProgress = 0;
          useHIDStore().upgrade.updateStatus = 1;
          useHIDStore().upgrade.updateProgress = 0;
          const bootResult = await this.keyboard.toBoot();
          await this.delay(5e3);
          const ServiceKeyboard = new ei$1({
            configs: [
              { vendorId: 9642, productId: 518, usagePage: 65440, usage: 1 },
            ],
            usage: 1,
            usagePage: 65440,
          });
          const keyboards = await ServiceKeyboard.getDevices();
          const { id } = keyboards[0];
          const result = await ServiceKeyboard.init(id);
          this.keyboard = ServiceKeyboard;
        }
        useHIDStore().upgrade.updateStatus = 1;
        useHIDStore().upgrade.updateProgress = 0;
        let isComplete = false;
        const progressCallback = (data) => {
          if (isComplete) return;
          if (data.current === 0 && this.deviceInfo.updateProgress > 0) {
            console.log("忽略无效进度数据:", data);
            return;
          }
          const percentage =
            data.total > 0 ? Math.round((data.current / data.total) * 100) : 0;
          console.log(
            `固件升级进度: ${data.current}/${data.total} (${percentage}%)`,
          );
          this.deviceInfo.updateProgress = percentage;
          useHIDStore().upgrade.updateProgress = percentage;
        };
        const updateResult = await this.keyboard.updateBin(
          arrayBuffer,
          progressCallback,
        );
        isComplete = true;
        if (updateResult?.success) {
          this.deviceInfo.updateStatus = 2;
          this.deviceInfo.updateProgress = 100;
          useHIDStore().upgrade.updateStatus = 2;
          useHIDStore().upgrade.updateProgress = 100;
        } else {
          console.error("固件升级失败:", updateResult);
          this.deviceInfo.updateStatus = 0;
          this.deviceInfo.updateProgress = 0;
        }
        return updateResult;
      } catch (error) {
        console.error("固件升级失败:", error);
        this.deviceInfo.updateStatus = 0;
        this.deviceInfo.updateProgress = 0;
        throw error;
      } finally {
        this.deviceInfo.updateStatus = 0;
        this.deviceInfo.updateProgress = 0;
      }
    } else if (
      (this.vid == 7334 && this.pid == 260) ||
      (this.vid == 7334 && this.pid == 259) ||
      (this.vid == 7334 && this.pid == 261) ||
      (this.vid == 14621 && this.pid == 8194)
    ) {
      try {
        this.deviceInfo.updateStatus = 1;
        this.deviceInfo.updateProgress = 0;
        useHIDStore().upgrade.updateStatus = 1;
        useHIDStore().upgrade.updateProgress = 0;
        const bootResult = await this.keyboardV2.appToBoot();
        if (!bootResult) {
          throw new Error("无法切换到 Bootloader 模式");
        }
        this.keyboardV2.on("usbChange", async (data) => {
          const type = data.type;
          const device = data.device;
          if (type === "connect") {
            const targetCollection = device.collections.find(
              (collection) =>
                collection.usage === 1 && collection.usagePage === 65456,
            );
            if (targetCollection) {
              const keyboard = await this.keyboardV2.getDevices();
              let targetDevice = keyboard.find(
                (device2) =>
                  device2.vendorId === this.vid &&
                  device2.productId === this.pid,
              );
              if (!targetDevice) {
                targetDevice = keyboard.find(
                  (device2) =>
                    device2.vendorId === 7334 && device2.productId === 1332,
                );
              }
              if (!targetDevice) {
                return false;
              }
              const { id } = targetDevice;
              const result2 = await this.keyboardV2.init(id);
            }
          }
        });
        await this.delay(6e3);
        if (!buffer || buffer.byteLength === 0) {
          console.error("固件 buffer 无效或为空，大小:", buffer?.byteLength);
          throw new Error("无效固件 buffer");
        }
        const firmwareData = new Uint8Array(buffer);
        const progressCallback = (data) => {
          if (data.percentage !== void 0) {
            this.deviceInfo.updateProgress = data.percentage;
            useHIDStore().upgrade.updateProgress = data.percentage;
            if (data.percentage === 100) {
              this.deviceInfo.updateStatus = 2;
              useHIDStore().upgrade.updateStatus = 2;
            }
          } else {
            console.warn("回调数据中缺少 percentage 属性:", data);
          }
        };
        const result = await this.keyboardV2.upgrade(
          firmwareData,
          progressCallback,
        );
        if (result) {
          await this.keyboardV2.bootToApp();
          this.deviceInfo.updateStatus = 2;
          this.deviceInfo.updateProgress = 100;
          useHIDStore().upgrade.updateStatus = 2;
          useHIDStore().upgrade.updateProgress = 100;
        } else {
          this.deviceInfo.updateStatus = 0;
          this.deviceInfo.updateProgress = 0;
          useHIDStore().upgrade.updateStatus = 0;
          useHIDStore().upgrade.updateProgress = 0;
        }
      } catch (error) {
        this.deviceInfo.updateStatus = 0;
        this.deviceInfo.updateProgress = 0;
        useHIDStore().upgrade.updateStatus = 0;
        useHIDStore().upgrade.updateProgress = 0;
        throw error;
      } finally {
        this.deviceInfo.updateStatus = 0;
        this.deviceInfo.updateProgress = 0;
      }
    }
  }
}