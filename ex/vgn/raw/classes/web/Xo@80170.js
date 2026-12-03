class Xo extends Error {
  code = Jo;
  constructor() {
    (super("主芯片 Boot 设备尚未授权"),
      (this.name = "MasterBootAuthorizationRequiredError"));
  }
}