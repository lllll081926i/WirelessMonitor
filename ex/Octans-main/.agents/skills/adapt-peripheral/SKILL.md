---
name: adapt-peripheral
description: Reverse-engineer and add or fix wireless peripheral battery support (2.4G HID, wired USB, Bluetooth, or gamepad) in Octans on Windows, with live hardware verification, unit tests, and PR-ready quality checks.
---

# Adapting a Wireless Peripheral in Octans

Use this workflow when adding support for a new wireless mouse, keyboard, headset, earbuds, or gamepad—or fixing detection, charging status, or reconnect issues—on a real Windows machine with the device connected.

---

## 1. Environment & Live Diagnostics First

Never start reverse-engineering blindly. First verify the build toolchain and inspect what Windows actually exposes for the connected device.

### 1.1 Build Octans
Octans uses LLVM-MinGW UCRT (`clang` / `clang++`) via `build.ps1`:
```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```
If `clang.exe` is missing, install LLVM-MinGW UCRT:
```powershell
winget install MartinStorsjo.LLVM-MinGW.UCRT
```

### 1.2 Probe the Connected Device
Connect the peripheral (test **2.4G dongle** first, then **wired USB** and/or **Bluetooth** if applicable) and run:
```powershell
.\build\octans-cli.exe probe --dump --raw
.\build\octans-cli.exe list --debug
.\build\octans-cli.exe discover
```
Record from the output:
- `VID:PID` for each mode (2.4G receiver, wired USB, 4K/8K dongle, Bluetooth).
- Every HID collection: `MI_xx` (`interface_num`), `UsagePage:Usage`, `IN`/`OUT`/`FEAT` byte lengths, `PROD` string, `&colXX`, and whether it is system-exclusive (`is_system_exclusive`).
- Whether `list --debug` **already matches** an existing row (e.g., wrong collection, wrong variant, or a wildcard collision).
- Search `engine/prototable.h` for the same `VID` or common ODM platform:
  - Compx (`0x3554` / `0x248A`), Sinowealth (`0x258A`), Bytech / EVision (`0x320F` / `0x372E` / `0x3554`), ATK / Nordic (`0x373B`), Rapoo (`0x24AE`), Logitech (`0x046D`), Razer (`0x1532`), ASUS (`0x0B05`), etc.

### 1.3 Fast Prototyping with `devices.ini` (Optional)
Before writing C code, you can quickly test simple request/response hypotheses without recompiling:
```powershell
.\build\octans-cli.exe test-rule .\my_test.ini
```
See `engine/user_rules.h` / `engine/user_rules.c` for INI syntax (supports built-in templates and custom hex requests, checksums, and response offsets). Never commit temporary `.ini` files.

---

## 2. Evidence-First Reverse Engineering Playbook

> **Golden Rule**: Work in a temporary scratch folder **outside the git repository** (e.g., `$env:TEMP\octans-re\`). Never place downloaded installers, unpacked binaries, or captures inside the repo. Never guess bytes blindly when official driver evidence is available.

Follow this evidence hierarchy in order:

### Tier 1 — Official Local Windows Desktop Driver (Strongly Preferred)
This is the highest-confidence source and reveals both 2.4G and wired PIDs, exact Win32 HID APIs, and legacy firmware quirks.
1. Check if the vendor driver is already installed locally (`C:\Program Files\`, `C:\Program Files (x86)\`, `%LOCALAPPDATA%`, `%APPDATA%`), or download the official Windows driver installer into `$env:TEMP\octans-re\`.
2. Unpack according to installer/runtime type:
   - **NSIS / 7z / Zip / CAB**: `7z x installer.exe -o"$env:TEMP\octans-re\out"`
   - **MSI**: `msiexec /a installer.msi /qb TARGETDIR="$env:TEMP\octans-re\out"`
   - **Inno Setup**: `innoextract` or `innounp`
   - **InstallShield**: `unshield` or `/extract_all`
   - **Electron (`resources\app.asar`)**: `npx asar extract app.asar unpacked` — inspect JS bundles for `hid`, `node-hid`, `sendReport`, `sendFeatureReport`, `getFeatureReport`, `battery`, `power`, `charge`, and device PID tables.
   - **.NET / C# (`*.dll` / `*.exe`)**: decompile with `ilspycmd` — search for `HidD_SetFeature`, `HidD_GetFeature`, `HidD_SetOutputReport`, `HidD_GetInputReport`, `WriteFile`, `ReadFile`, `GetBattery`, `GetPower`, or embedded JSON/XML device configs.
   - **Native C++ / Qt / Vendor SDK DLL (`hidapi.dll`, `*Device.dll`, `*Serve*.dll`)**:
     - Inspect bundled `.json` / `.xml` / `.ini` / `.cfg` device tables first (many drivers map `VID:PID` to a named protocol family in plain text).
     - Search binaries with `strings` / `llvm-objdump` / Ghidra / Python PE scripts for `Battery`, `GetPower`, `Electricity`, `Charge`, `HidD_`, `hid_write`, `hid_send_feature_report`, then inspect the builder/parser functions around those references.

### Tier 2 — Official WebHID Configurator (Great for Modern Mice/Keyboards; Inspect Source)
Many brands ship WebHID drivers (`hub.<brand>.com`, `<brand>.pro`, VIA/QMK portals, etc.).
1. Fetch and read the **actual production JS bundle and device JSON config** (`cfg.json`, `devices.json`, chunk JS). Search for `navigator.hid`, `sendReport`, `sendFeatureReport`, `receiveFeatureReport`, `inputreport`, checksum helpers, and battery/charging parsing.
2. **Critical WebHID vs. Win32 differences**:
   - WebHID passes `reportId` as a separate parameter (`device.sendReport(reportId, data)`), whereas Win32 HID prepends `buf[0] = reportId`!
   - WebHID sites frequently omit wired PIDs, 1K/4K/8K dongle variants, or legacy revisions. Always verify against `octans-cli probe --dump --raw` on the real hardware.

### Tier 3 — Live Traffic Capture & Passive Listen (When Driver Is Obfuscated/Absent)
1. **USBPcap + Wireshark**:
   - Close vendor software -> start USBPcap capture -> open vendor software -> wait for battery % to render -> stop capture.
   - Filter `usb.transfer_type == 0x02` (`SET_REPORT` `bRequest == 0x09` / `GET_REPORT` `bRequest == 0x01`; `wValue` high byte = report type, low byte = Report ID) and `usb.transfer_type == 0x01` (Interrupt IN/OUT).
   - **Differential capture**: Capture once while discharging (e.g., 75%), once while plugged in charging, and once after battery drops 1–5% (or power off). The changing bytes immediately pinpoint battery %, charging flag, and offline/sleep states.
2. **HID API Hook**: If the vendor driver uses `hidapi.dll`, logging `hid_write`, `hid_read_timeout`, `hid_send_feature_report`, and `hid_get_feature_report` dumps the exact unencrypted HID frames directly.
3. **Passive Listen (`TX_LISTEN`)**: Before sending unknown active commands, try reading Input reports passively on vendor collections (`UP >= 0xFF00`) for 5–10 seconds—many devices push periodic battery heartbeats or push on wake/click with zero host writes.

### Mandatory 9-Point Protocol Contract
Before editing C code, confirm every item below from your evidence:
1. **VID:PID matrix**: 2.4G dongle PID(s), wired USB PID(s), 4K/8K dongle PID(s), hardware revisions.
2. **Target HID collection**: `UsagePage`, `Usage`, `MI_xx`, and actual `input_len` / `output_len` / `feature_len`.
3. **Win32 transport API**:
   - `TX_OUTPUT_INTR` (`WriteFile` first, fallback `HidD_SetOutputReport`) + `ReadFile`
   - `TX_OUTPUT_REPORT` (`HidD_SetOutputReport` first, fallback `WriteFile`) + `ReadFile` (or `HidD_GetInputReport`)
   - `TX_FEATURE` (`HidD_SetFeature` -> `Sleep` -> `HidD_GetFeature`)
   - `TX_LISTEN` (passive `ReadFile`, zero writes)
4. **Report ID & exact packet length**: `buf[0]` Report ID and exact total length matching `dev.output_len` / `dev.feature_len`.
5. **Request frame & checksum**: exact header/command bytes and checksum algorithm (check existing helpers in `engine/frame.h`: `octans_crc_xor`, `octans_crc_compx`, `octans_crc_sum_range`, `octans_crc16_ccitt_false`).
6. **Strict response validation**: exact header/command/echo bytes so unrelated telemetry frames are never misparsed.
7. **Battery decoding**: direct `0..100`, stepped (`*5`, `*10`, `0..4`), `0..255` scaled, or millivolts (`voltage_mv` -> curve).
8. **All power states**: `OCTANS_PWR_DISCHARGING`, `OCTANS_PWR_CHARGING`, `OCTANS_PWR_FULL`, `out->asleep = 1` (`OCTANS_PWR_SLEEPING`), `out->offline = 1` (`OCTANS_PWR_OFFLINE`), and **busy/pending** status (must reject/retry—never display as `0%`!).
9. **Read-only safety**: verify the query command has zero side effects (no reset, no re-pairing, no DPI/RGB/mode changes).

---

## 3. Battle-Tested Windows HID & Octans Pitfalls

These traps have caused real bugs across 80+ brands—check every one:

1. **Report ID & `HidP_GetCaps` Length Offset (`N` vs `N+1`)**:
   - Windows `HidP_GetCaps` (`dev.input_len`, `dev.output_len`, `dev.feature_len`) normally includes the 1-byte Report ID, **but** some descriptors report `32` or `64` while Win32 calls expect `33` or `65` (with Report ID at `buf[0]`), or vice versa.
   - Always check `octans-cli probe --dump --raw` and guard lengths properly (e.g., `dev.output_len >= 32` when a 33-byte report with ID `0xBA` reports `output_len=32`, or check `buf[0] == report_id` vs unprefixed payload in parsers).
2. **Never Use Raw Win32 HID Handles Directly**:
   - Always use `octans_hid_open()` and helpers in `core/hid_dev.h` (`octans_hid_write_output_intr`, `octans_hid_write_output`, `octans_hid_set_feature`, `octans_hid_get_feature`, `octans_hid_get_input_report`, `octans_hid_read_input`, `octans_hid_drain`, `octans_hid_close`).
   - Octans separates `h_write`, overlapped `h_out`, and overlapped `h_read` with `CancelIoEx` timeout cleanup to prevent hangs and crashes on flaky USB/2.4G firmware.
   - System-exclusive collections (`0x01:0x01`, `0x01:0x02`, `0x01:0x06`, `0x01:0x07`, `0x0D`) have `info->is_system_exclusive == 1` and only allow `dwDesiredAccess = 0` Feature access.
3. **Dangerous Cross-Vendor Command Collisions (Shared OEM VIDs)**:
   - VIDs like `0x3554`, `0x320F`, `0x372E`, `0x258A`, `0x248A`, `0x373B`, `0x04F3` are shared across many brands.
   - **Real incident**: Sending AULA's `[0x0D, 0x01]` query to a `320F`/`372E` EVision keyboard (e.g., KZZI) triggers `reset_device` and drops the 2.4G link!
   - **Rules**:
     - Place **exact `VID:PID` entries before `0xFFFF` wildcards** in `engine/prototable.h`.
     - Place **zero-write / passive-read protocols before active-write fallbacks** (e.g., Rapoo Gen-2 Report `0x07` before Gen-1 `0xBA`).
     - Note `engine/engine.c` runs a **two-pass scan** (Pass 0 = exact PIDs across all interfaces, Pass 1 = wildcard PIDs) to prevent wildcard probes from hitting sibling collections before exact PIDs match.
     - If a wildcard row is unavoidable, add strict guards in `octans_proto_matches_iface()` (`usage_page`, `usage`, report lengths, `product` substring, or `&colXX`).
4. **2.4G Dongle vs. Wired Firmware Differences**:
   - Wired firmware often ignores zeroed length bytes, while 2.4G dongles silently drop the packet unless the length byte is exact (e.g., EVision `0x1A` requires `req[4] = 0x06`).
   - Wired PIDs may expose a **different** `Usage` than the 2.4G receiver (e.g., Rapoo VT9 Air wired `24AE:4400` uses `0xFF00:0x000E`, whereas 2.4G uses `0xFF00:0x0002`).
   - Mark wired-only rows with `OCTANS_CONN_WIRED` and `PROTO_F_WIRED`.
5. **Cross-Collection Trigger (Split Feature + Input Sibling)**:
   - Some receivers (e.g., EWEADN X23 Pro yuandaxin `04F3:026F`) deliver the Input push on one collection while the trigger (`GetFeature` / `SetFeature`) lives on a **sibling** collection sharing the same `info->group_key`.
   - Use `octans_proto_query_iface_ex(..., ifaces, iface_count, ...)` to find the sibling without re-enumerating, and **open the Input reader handle BEFORE firing the trigger** (Windows HID discards pushes received when no reader handle is open).
6. **Drain Queued Packets & Retry Busy Responses**:
   - Set `PROTO_F_DRAIN_FIRST` (or call `octans_hid_drain(&dev, 8)`) so stale input packets don't mask the battery reply.
   - For `SetFeature` + `GetFeature` polling, sleep `20–100 ms` and retry 3–4 times while the device reports "busy"; bail out immediately on "offline" or invalid header.
7. **Bluetooth Devices (`core/bluetooth.c`)**:
   - If a Bluetooth peripheral is missing or shows stale battery, inspect `octans-cli probe --dump` and `core/bluetooth.c`:
     - Verify MAC parsing (`octans_bt_extract_mac`) handles both `DEV_<MAC>` (BLE) and `&<MAC>_` (Classic HFP), while rejecting BT SIG Base UUID `00805f9b34fb`.
     - Keep `inst_id` buffers `>= 256` `wchar_t`.
     - Verify `octans_bt_is_live_connected()` so powered-off devices never show stale Windows cached battery.

---

## 4. Integrating into Octans Codebase

### Step A — Check If an Existing Protocol Variant Fits
Before adding a new variant, check whether the device uses an existing `VAR_*` in `engine/prototable.h` and `engine/family_request.c` (such as `VAR_COMPX_A_OUTPUT`, `VAR_ATK_54L15_64B`, `VAR_ATK_52840_17B`, `VAR_KB_MCHOSE_BY`, `VAR_KB_ATK_EVISION`, `VAR_SINO_65B`, etc.).
- If yes: add only the `OCTANS_PROTO(...)` row(s) in `engine/prototable.h` and matching unit tests in `tests/test_engine.c`!

### Step B — Adding a New Protocol Variant (Minimal & Compact C11)
1. **`engine/prototable.h`**:
   - Add `VAR_<GROUP>_<NAME>` to `enum octans_proto_variant`.
   - Add `OCTANS_PROTO("Brand", "Model Name", vid, pid, up, u, mi, kind, conn, fam, var, tx, rid, rlen, rhead, curve, flags)`.
   - Keep `brand` and `name` as **ASCII `const char *`** (never wide literals).
   - Remember `OCTANS_PROTO` XOR-obfuscates `vid`, `pid`, `usage_page`, `usage`, and `report_id` at compile time (`engine/proto_obf.h`) — always decode with `octans_dec16` / `octans_dec8` when reading from `proto_entry_t`.
2. **`engine/family_request.h`**:
   - Declare pure, hardware-independent builder/parser functions (`octans_proto_build_<name>`, `octans_proto_parse_<name>`).
3. **`engine/family_request.c`**:
   - Implement the pure builder and parser (zero Win32 calls inside parsers).
   - Reuse compact helpers (`hid_write_intr_or_out`, `hid_query_out_parse`, `hid_query_feat_parse`, `octans_crc_*`) to save code size.
   - Add any special interface guard in `octans_proto_matches_iface()`.
   - Hook live execution into `run_feature_or_output_live()`, `run_passive_listen_live()`, or a dedicated runner invoked from `octans_proto_query_iface_ex()`.
4. **`tests/test_engine.c`**:
   - Add a dedicated test function and call it in `main()`:
     - Positive + negative `octans_proto_matches_iface()` tests (confirm zero collision with existing devices on the same VID).
     - Builder frame & checksum verification.
     - Parser tests using **real hardware/driver frames**: discharging, charging, full (if distinct), sleeping/offline, and invalid/busy frame rejection.
5. **`docs/当前已支持外设清单.md`** (optional for PRs):
   - Add your model and mark it as hardware-verified (`实机验证`).
   - **Do NOT** edit release metadata (`include/octans_version.h`, `installer/octans.iss`, `latest.json`) in a contributor PR—maintainers bump versions on release.

---

## 5. Mandatory Verification & PR Checklist

### 5.1 Hard Architecture & Footprint Gates
Run the full build and verification script:
```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```
All of the following MUST pass (enforced automatically by `build.ps1`):
- Pure C11 in `core/` and `engine/` with `-std=c11 -Wall -Wextra -Werror` (zero warnings, no C++, no UI headers).
- **100% of unit test assertions** in `build\test_engine.exe` pass.
- **Hard binary size caps**:
  - `build\Octans.exe <= 409,600 bytes (400 KB)` *(headroom is tight—keep parsers compact and reuse helpers!)*.
  - `build\octans-cli.exe <= 307,200 bytes (300 KB)`.
- **Zero forbidden static DLL imports**: no `ws2_32`, `winhttp`, `wininet`, `d3d11`, `dxgi`, `dcomp`, `libstdc++`, `libgcc_s`, or `tdh.dll`.

### 5.2 Real Hardware Verification Matrix
Close the official vendor driver completely (to prove standalone operation), then test:
```powershell
.\build\octans-cli.exe list --debug
.\build\octans-cli.exe list --json
```
Verify every state on your real device:
- [ ] **Accuracy**: Battery % matches the official vendor driver (within expected rounding).
- [ ] **Charging / Full**: Plugging in the USB cable updates state to `Charging` (and `Full` at 100% if supported); unplugging returns to `Discharging`.
- [ ] **Sleep / Power Off**: Turning off the peripheral reports `Offline`/`Sleeping` or cleanly disappears (never stuck on fake `0%` or `100%`).
- [ ] **Hotplug & Reconnect**: Unplugging/replugging the 2.4G dongle or power-cycling the device recovers cleanly with zero hang or disconnect.
- [ ] **Wired Mode** (if applicable): Plugging in via USB cable shows `Wired` and accurate battery without duplicate entries.
- [ ] **Tray UI Smoke Test**: Run `.\build\Octans.exe` briefly and confirm the device card name, icon kind, battery %, and tray pinning behave properly.

### 5.3 Clean PR Hygiene
- Run `git status` and confirm NO temporary reverse-engineering files, installers, USB dumps, or local `devices.ini` are staged.
- In your PR description, include:
  1. Brand, exact model, and tested mode(s) (`2.4G` / `Wired` / `BT`).
  2. Evidence source (official desktop driver binary / official WebHID JS / USBPcap capture + real hardware verification).
  3. Sanitized `.\build\octans-cli.exe list --json` output and `build.ps1` verification summary (binary sizes + unit test assertion count).
