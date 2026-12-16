# AZZOR AZ50 配置工具（Rust + Tessera 重写版）

原版 `CBMouse.exe` 是 MFC 静态链接的 32 位程序（2.28 MB），还要带上整个 `images/`、`device/` 目录才能运行。
本工程用 **Rust** 从零重写：界面基于 [Tessera](https://github.com/tessera-ui/tessera) 4.0 的 **Material 3 Expressive** 组件（`tessera-ui 4.0.0` / `tessera-components 4.1.0`），协议层逐函数对照 `CBMouse.exe` 反汇编结果实现，最终只交付一个免安装的 `AZZOR.exe`（Windows 11 x64）。

![设备概览](docs/screenshots/01-device.png)

| 页面 | 预览 |
|---|---|
| 灵敏度 DPI | ![DPI](docs/screenshots/02-dpi.png) |
| 灯效 | ![灯效](docs/screenshots/03-lighting.png) |
| 按键功能 | ![按键](docs/screenshots/04-buttons.png) |
| 宏编辑器 | ![宏](docs/screenshots/05-macros.png) |
| 高级设置 | ![高级](docs/screenshots/06-advanced.png) |
| 浅色主题 | ![浅色](docs/screenshots/07-light-theme.png) |

> 截图由 Linux 预览构建（同一份 Rust 源码 + Tessera；软件 Vulkan 渲染）实机操作截取。Windows 上使用系统的微软雅黑字体与 GPU 渲染。

## 功能

| 页面 | 内容 | 对应命令 |
|---|---|---|
| 设备 | 每 2 秒自动读取电量 / 充电 / 固件 / 传感器 / 当前 DPI 档位 / 在线状态 / 连接通道，支持手动刷新与自动重连 | `0x30` |
| DPI | 5 档 200–12000（步进 100）、启用档数、当前档、5 组指示色（默认配色与原版 `MS.ini` 一致） | `0x05` `0x06` |
| 灯效 | 8 种模式、速度、主色/副色、快速配色、实时预览 | `0x08` |
| 按键 | 6 个按键（左/右/中/后侧/前侧/DPI）改键，含宏绑定 | `0x04` |
| 宏 | 10 个宏槽位，录入按键/插入延时/删除/单独下发 | `0x0E` |
| 高级 | 回报率 125–1000 Hz、去抖 4–20 ms、LOD 1/2 mm、休眠/移动关灯/移动唤醒、涟漪/直线修正/运动同步/省电、恢复出厂 | `0x07` `0x0A` `0x09` `0x0B` `0x0C` `0x10`–`0x13` `0x0F` |

* 设置自动保存到 `%APPDATA%\AZZOR\settings.ini`，下次启动自动载入。
* **改动即生效**：每个可编辑项单独防抖 1 秒，到期后只下发该项对应的协议命令，不重发其它设置；连续拖动只合并同一项。未连接时改动会进入待下发队列，重连后只补发这些改动项。
* 后台单线程独占 HID：连接后自动连接并在后台每 2 秒轮询 `0x30` 刷新状态快照，仅界面状态变化时重绘；断线每 3 秒静默重连。
* 恢复出厂发送 `0x0F [0xFF]` 并回写默认配置（仅此显式操作会调用原版顺序的全量 `apply_all`）。
* 外观与主题：支持**跟随系统明暗主题**（Windows 读取 `AppsUseLightTheme` 注册表项）、手动切换浅色/深色，以及 6 套 Material 配色预设（蔚蓝 / 青翠 / 紫罗兰 / 玫瑰 / 琥珀 / 石墨）；偏好保存在 `%APPDATA%\AZZOR\appearance.ini`。系统主题轮询运行在 UI 调度任务中，切换系统主题后无需鼠标操作即可自动重绘。

## 使用

1. 运行 `AZZOR.exe`（Win11 x64，绿色免安装）。
2. 插上鼠标（有线或 2.4G 接收器），程序会自动连接；也可点左下角「连接设备」。
3. 直接修改任意设置项，界面提示「等待 1 秒自动应用」，1 秒后只把该项写入鼠标并回读设备状态。

## 从源码构建与测试

**Windows（推荐，与 CI 相同）：**

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
cargo clippy --release --target x86_64-pc-windows-msvc -- -D warnings
# 产物：target\x86_64-pc-windows-msvc\release\AZZOR.exe
# 自检：$env:AZZOR_SELFTEST=1; .\target\x86_64-pc-windows-msvc\release\AZZOR.exe
```

**Linux 源码预览构建（仅开发用）：**

```bash
rustup target add x86_64-unknown-linux-gnu
cargo build --target x86_64-unknown-linux-gnu
# 运行需要 Vulkan 驱动；无 GPU 时可用 mesa 的 lavapipe（libvulkan_lvp.so）
AZZOR_SELFTEST=1 ./target/x86_64-unknown-linux-gnu/debug/AZZOR
```

`build.rs` 在 MSVC 下自动定位 `rc.exe` 编译 `app.rc`（图标 + 版本信息），GNU 工具链用 `windres`；资源工具缺失时只跳过资源不阻断构建。

## HID 枚举与连接（对照原版 `FindOurDevice` / `0x17260` / `0x17320`）

* 原版用 `SetupDiGetClassDevsW(HID GUID)` 枚举**全部** HID 接口并记录 `VID/PID/UsagePage/Usage/F,I,O 报告长度`，不会用 `InputReportByteLength >= 33` 预过滤；本版同样枚举全部接口，再在连接阶段筛选 `VID 088D / PID 052E·052F`。
* 修正了 x64 下的关键 FFI 错误：`SP_DEVICE_INTERFACE_DETAIL_DATA_W.cbSize` 在 64 位必须为 **8**（32 位为 6），之前硬编码 6 会导致 `SetupDiGetDeviceInterfaceDetailW` 对每个接口都失败，从而使界面提示“未找到设备”。`DevicePath` 在两种位宽下都紧跟 DWORD 偏移 4。
* 修正 `HIDP_CAPS` 中 10 个 `Number*` 字段为 `USHORT`（与 Win32 头文件及原版偏移 `0x2E/0x34/0x3A/0x3C` 一致）。
* 复合设备下多个 HID 集合共享同一 VID/PID时，优先尝试 vendor-defined 集合（`UsagePage >= 0xFF00`）及带 33 字节报告（优先 Feature Report）的接口，再依次握手所有匹配接口。
* 通信日志会列出枚举到的每个 HID 接口（`id / usagePage / usage / F,I,O`）以及“打开接口失败 / 握手失败”的具体路径，便于真机排查。

## 逆向得到的协议（已按原版逐字节核对）

设备是 vendor-defined HID 集合，**原版只使用 Feature Report**（`HidD_SetFeature` / `HidD_GetFeature`），报文固定 33 字节，Report ID `0x0F`。

### 发送（`CDevSprime::SEND`, RVA `0x5A600`）

```
[0]=0x0F  [1]=0  [2]=cmd  [3]=0  [4]=seq(自增)  [5]=(param<<4)|(sub&0xF)
[6]=len(≤26)  [7..7+len]=payload  [余]=0
```

* `HidD_SetFeature` 后等 **25 ms**（`0x30` 查询等 15 ms），再轮询 `GetFeature` 最多 3 次。
* 应答 `[3]=status`：`0` 成功（数据自 `[7]` 起 26 字节）；`1` 忙，等 100 ms 重试；`2` 设备离线；其它为错误。
* `apply_all`（`CDevDM::ApplySetting`, `0x58C50`）顺序：按键（宏键先下发宏）→ DPI → 档位色 → 灯效 → 回报率 → 去抖 → 休眠 → 移动唤醒 → `0x10` 涟漪 → `0x11` 直线修正 → `0x12` 运动同步 → `0x13` 省电 → 静默高度；新逻辑仅「恢复出厂」使用全量下发，日常修改由 `SettingItem` 单项路由（`Link::apply_item`）只发对应命令。
* **DPI 硬件码**：原版 `0x05` 写入的不是原始 DPI 数值，而是 `MS.ini` 传感器支持表的 16 位硬件码。AZ50 的传感器 `0x3311` 为 `DPIRANGE=200,12000,100,1,1`，硬件码 `code=(dpi-200)/100+1`（800→7、1600→15、3200→31、6400→63、12000→119）；传感器 `0x3325` 为 59 个离散值的 1-based 位置。本版按设备 `0x30` 回报的传感器码选择映射（未知时默认 `0x3311`），修正了此前直接写入数值导致 DPI 对不上的问题。

### 命令表

| cmd | 含义 | payload |
|---|---|---|
| `0x04` | 单键映射（`SetKey`, `0x58220`） | `[矩阵序号(0 起), hw24 & 0xFF, hw24>>8, hw24>>16]`，共 4B |
| `0x05` | DPI | `[((当前档+1 min 档数)<<4 \| 档数&0xF), (1<<档数)-1, 硬件码 低,高 ×档数]`，共 18B；硬件码见上方说明 |
| `0x06` | DPI 指示色 | 始终发送：有效档数 × RGB 连续排列，共 24B（其余补 0）；默认与原版 `MS.ini` 的 `DpiColor` 一致 |
| `0x07` | 回报率 | 125→8, 250→4, 500→2, 1000→1, 2000→0x10, 4000→0x20 |
| `0x08` | 灯效 | `[nMode, (nLight&0xF)\|(nSpeed<<4), 参数…]`；模式 1 多 1 字节 0；2=数量+RGB；3=单 RGB；6=固定 7 色(21B)；7=2 色(6B)；4/5 无参数 |
| `0x09` | 静默高度 | `[LodHW, 0]`（LOD 1/2 → 硬件值 2/3） |
| `0x0A` | 去抖 | `[4..20 偶数毫秒]` |
| `0x0B` | 休眠 | `[休眠分钟, 移动时关灯]` |
| `0x0C` | 移动唤醒 | `[0/1]` |
| `0x0E` | 宏数据（`AccessData`, `0x5A8F0`） | 每包 ≤26B；`sub`=总包数，`param`=包序号；数据流 = `[bufferID(1..10)] + 680B 宏缓冲` |
| `0x0F` | 恢复出厂 | `[0xFF]` |
| `0x10`–`0x13` | 涟漪 / 直线修正 / 运动同步 / 省电 | `[0/1]` |
| `0x30` | 设备信息（`GetDeviceInfo`, `0x5A4A0`） | 应答 `[0..4]="M156"`、`[4..6]` 固件 LE、`[8]` 传感器码（0x11→3325 / 0x25→3311 / 0x35→3335 / 0x95→3395）、`[9]` 高 4 位为 1-based 当前 DPI 档位、`[11]` 电量%、`[12]` 状态字节、`[14]` 在线标志 |

### 按键功能编码（`type << 24 | code`）

按键结构里的 `dwFunID` 经 `CDevSprime::keyinfo_to_hardware_code`（`0x5AB50`）转换成 24 位硬件矩阵码，才能下发给鼠标：

| 类型 | code | 含义 | 硬件码 |
|---|---|---|---|
| 1 鼠标 | `0x11/0x12/0x13` | 左/中/右键 | `0x120 / 0x420 / 0x220` |
| | `0x14 / 0x15` | 前进 / 后退 | `0x1020 / 0x820` |
| | `0x19 / 0x1A` | 滚轮上 / 下 | `0x130 / 0xFF30` |
| 4 多媒体 | `0x21`–`0x2A`, `0x30`–`0x39` | 播放器/播放暂停/停止/上下曲/音量±/静音/亮度±、邮件/计算器/资源管理器/搜索/主页/后退/前进/停止/刷新/收藏 | 见 `model.rs::key_hw_value`（逐项对照反汇编跳转表） |
| 5 宏 | 低 24 位=宏 ID | 绑定宏 | `(动作数<<16) \| ((0x20 \| bufferID)<<8) \| 0xA0` |
| 6 高级 | `0x43/0x48/0x51/0x52/0x54/0x55/0x56/0x57/0x5A` | 撤销/保存/关闭窗口/锁定电脑/运行程序/显示桌面/放大/缩小/切换窗口 | 见 `model.rs` |
| 8 特殊 | `0xA2 / 0xAA / 0xAB / 0xAC` | 禁用 / DPI 循环 / DPI 增加 / DPI 降低 | `0x70 / 0x150 / 0x370 / 0x270` |

默认 6 键（对应原版 `MS.ini` 的 `KeyCount=6`，矩阵序号 0..5）：左键、右键、中键、后退（`0x15`）、前进（`0x14`）、DPI 循环（`0xAA`）。

## 代码结构与规范

```
azzor/
├─ Cargo.toml / Cargo.lock     # tessera-ui 4.0.0 / tessera-components 4.1.0 / tessera-foundation 0.1.1
├─ build.rs / app.rc / icon.ico# 图标与版本资源（MSVC rc.exe / GNU windres）
├─ .github/workflows/build.yml # CI：Windows x64 clippy -D warnings → release 构建 -D warnings → 资源校验 → 自检 → 产物
├─ docs/screenshots/           # 实机运行截图
├─ src/
│  ├─ main.rs                  # 入口：AZZOR_SELFTEST=1 跑无窗口自检；否则启动 Tessera 窗口（Windows 下调整初始窗口 1180×800）
│  ├─ hid.rs                   # Windows HID 枚举（x64 cbSize/完整 HIDP_CAPS）+ Feature/Interrupt 收发/握手
│  ├─ hid_linux.rs             # Linux 预览构建用的空桩，保证同一份 UI 可编译运行
│  ├─ device.rs                # 高层协议：纯函数 payload 编码 + Link 命令封装 + 单项 apply_item
│  ├─ status.rs                # 共享状态模型 Info / Transport 与 0x30 应答解析
│  ├─ service.rs               # 独占 HID 的后台 worker：自动连接/2s 轮询/3s 重连/请求队列/事件快照
│  ├─ model.rs                 # 设置模型、SettingItem、DPI 硬件码、按键功能表、INI 持久化（含 v1→v2 迁移）
│  ├─ selftest.rs              # 131 项无硬件自检（协议编码/DPI 硬件码/状态解析/持久化/主题/HID 布局）
│  ├─ ini.rs / fileio.rs / util.rs / png.rs / asset.rs
│  ├─ sys.rs                   # 极简 Win32 FFI（user32/kernel32/hid/setupapi）
│  └─ ui/
│     ├─ app.rs                # 应用壳：导航抽屉 + 顶栏 + 页面路由
│     ├─ state.rs              # UiState / Runtime、1 秒防抖单项自动下发、离线队列、状态任务
│     ├─ theme.rs              # 系统/手动明暗主题、6 套配色预设、appearance.ini、UI 任务轮询
│     ├─ widgets.rs            # 通用组件：section / kv_row / 鼠标图解码
│     └─ page_*.rs             # 六个页面，只负责布局
```

* `cargo build` 与 `cargo clippy -- -D warnings` 在 Linux 与 Windows 目标上均为 **0 警告**；CI 以 `-D warnings` 强制。
* 所有协议编码都是纯函数（`Link::dpi_payload_for`、`Link::led_payload`、`key_hw_value`、`Link::macro_packets` 等），由 `selftest.rs` 逐字节断言；自检结束会恢复用户原有 `settings.ini`。
* 参考同类开源鼠标驱动（X-Battery、OpenLogi、incott-driver-desktop、libratbag/piper 等）的架构：HID I/O 固定在后台 worker，UI 只消费快照；修改即自动写入并按项路由，写后回读状态校验。
* 复用逻辑集中在 `device.rs` / `model.rs` / `ui/widgets.rs`，页面文件不包含协议与文件 IO。

## 已知边界

* 协议字节布局来自对原版 `CBMouse.exe` 的逐指令反汇编，并由 131 项无硬件自检与 Windows CI 回归。HID 枚举已改为与原版一致的全量枚举 + x64 正确布局；若真机仍无法连接，请打开程序内「通信日志」查看枚举到的 HID 接口与失败原因。
* 宏的 680 字节缓冲布局（48 字节头 + 158×4 字节动作记录）沿用前期逆向推断；`0x0E` 的发送方式（`[bufferID]` 前缀 + 26 字节分包）已与原版 `SetMacro` / `AccessData` 对齐。
* 原版灯效模式编号到界面文案的映射（`effect → nMode`）按模式分支顺序对应；`MS.ini` 的 `light` 字段在默认配置中为 0/1，本版用「非关闭模式 = 1」下发。