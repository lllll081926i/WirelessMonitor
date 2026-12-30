; 无线设备电量 —— Inno Setup 安装脚本
;
; 构建：
;   iscc /DAppVersion=0.1.0 installer\WirelessMonitor.iss
;
; 产物：installer\Output\WirelessMonitor-<版本>-x64-Setup.exe
;
; 说明：按用户安装（PrivilegesRequired=lowest），不需要管理员权限。

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#ifndef BinaryDir
  #define BinaryDir "..\target\release"
#endif

#define AppName "WirelessMonitor"
#define AppNameEn "Wireless Monitor"
#define AppExe "WirelessMonitor.exe"
#define SettingsExe "WirelessMonitorSettings.exe"
#define AppPublisher "Wireless Monitor contributors"
#define AppUrl "https://github.com/lllll081926i/WirelessMonitor"

[Setup]
AppId={{8F3C1A52-7B4E-4C9D-9F21-5A6E3D8B0C71}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
DefaultDirName={autopf}\{#AppNameEn}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=Output
OutputBaseFilename=WirelessMonitor-{#AppVersion}-x64-Setup
SetupIconFile=..\res\app.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "chinesesimplified"; MessagesFile: "compiler:Default.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "开机自动启动"; GroupDescription: "附加选项："; Flags: checkedonce
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "附加选项："; Flags: unchecked

[Dirs]
Name: "{app}\plugins"

[Files]
Source: "{#BinaryDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinaryDir}\{#SettingsExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; DestName: "README.md"; Flags: ignoreversion isreadme
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\*"; DestDir: "{app}\docs"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "..\examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{group}\卸载 {#AppName}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "立即启动 {#AppName}"; Flags: nowait postinstall skipifsilent

[Registry]
; 与程序自己的「开机自动启动」菜单项写同一个位置，保证只有一份真相
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; \
    ValueName: "WirelessMonitor"; ValueData: """{app}\{#AppExe}"""; \
    Flags: uninsdeletevalue; Tasks: autostart

[UninstallRun]
; 卸载前先让正在运行的实例退出
Filename: "{app}\{#AppExe}"; Parameters: "--quit"; Flags: runhidden; RunOnceId: "QuitApp"

[UninstallDelete]
; 卸载时清掉运行时生成的本地配置
Type: files; Name: "{app}\WirelessMonitor.cfg"

[Code]
// 安装前若已有旧版本在运行，先退出，避免文件占用
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{app}\{#AppExe}'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := '';
end;
