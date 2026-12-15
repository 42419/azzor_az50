# AZZOR AZ50 配置工具（Rust 重写版）

原版 `CBMouse.exe` 是 MFC 静态链接的 2.28 MB 程序，还要带上整个 `images/`、`device/` 目录才能跑。
本工程用 **纯 Rust + Win32 API** 从零重写，**零第三方 crate 依赖**，单个 `AZZOR.exe` 即可运行。

| | 原版 | 本版 |
|---|---|---|
| 体积 | 2.28 MB | **0.55 MB**（576,000 字节，MSVC 发布构建） |
| 依赖 | MFC / GDI+ / 一堆 DLL | 仅系统 DLL（user32/gdi32/msimg32/hid/setupapi/dwmapi） |
| 运行内存 | MFC + GDI+ 全量加载 | 仅一张位图 + 一块后台缓冲 |
| 安装 | 需整个目录 + images + device 配置 | 单文件，绿色免安装 |

## 功能

| 页面 | 内容 | 对应协议命令 |
|---|---|---|
| 设备 | 电量 / 充电 / 固件 / 连接方式 / 当前配置 / 一键重连 | `0x30` |
| DPI | 5 档 200–12000（步进 100）、启用档数、当前档、5 组指示色 | `0x05` `0x06` |
| 灯效 | 8 种模式、速度、主色/副色、快速配色、实时预览 | `0x08` |
| 按键 | 6 个按键（左/右/中/后侧/前侧/DPI）改键，鼠标图示点选 | `0x01` |
| 宏 | 10 个宏槽位，录制按键/插入延时/删除/下发 | `0x0E` |
| 高级 | 回报率 125–1000 Hz、去抖 4–20 ms、LOD 1/2 mm、涟漪/直线修正/运动同步/省电 | `0x07` `0x09` `0x0A` `0x10`–`0x13` |

* 设置自动保存到 `%APPDATA%\AZZOR\settings.ini`，下次启动自动载入。
* 点击「应用到鼠标」才会写入设备；「恢复默认」为出厂值并可一键下发（`0x0F`）。
* 全部界面自绘（GDI 双缓冲 + DWM 深色标题栏 + 圆角），125%/150% DPI 缩放自适应。

## 使用

1. 双击 `AZZOR.exe`（Win10/11 x64，无需安装）。
2. 插上鼠标（有线或 2.4G 接收器），标题栏下方状态卡会显示「已连接」。
3. 改完点右上角「应用到鼠标」。

未连接时也能改设置，连上后按「应用到鼠标」一次写入。

## 从源码构建

**Windows（推荐，与 CI 相同）：**

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
# 产物：target\x86_64-pc-windows-msvc\release\AZZOR.exe
```

**Linux 交叉编译（wine 下验证用）：**

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64   # Debian/Ubuntu
cargo build --release
# 产物：target/x86_64-pc-windows-gnu/release/AZZOR.exe
```

`build.rs` 按目标自动选择资源编译器：MSVC 用 `rc.exe`（`.res` 直接交给链接器），GNU 用 `windres`（COFF 对象）；工具缺失时跳过资源，不影响功能。

**质量检查：**

```bash
cargo clippy --release -- -D warnings   # 0 警告
AZZOR_SELFTEST=1 ./target/x86_64-pc-windows-msvc/release/AZZOR.exe   # 58 项自检
```

## 代码规范与质量门禁

* `cargo build --release` 与 `cargo clippy --release -- -D warnings` 均为 **0 警告**；CI 中构建和 clippy 都以 `-D warnings` 强制。
* 分层清晰：`sys.rs` 只放 Win32 FFI；`hid.rs/device.rs` 负责传输与协议；`model.rs` 负责数据模型；`ui/` 负责界面。
* 可复用工具独立成模块：`util.rs`（颜色混合/RGB 通道常量/十六进制色值）、`ini.rs`（带分区的 INI 读写）、`fileio.rs`（`%APPDATA%` 文本文件）。
* 界面公共控件全部收拢在 `ui/widgets.rs`（按钮、选项、滑块、开关、RGB 通道滑块、滚动区域），六个页面各自一个文件，只描述布局。
* 协议编码全部是纯函数（`Link::dpi_payload` 等），`selftest.rs` 无需硬件即可逐字节校验，并用合成点击驱动真实界面走一遍。
* 数字格式化不再依赖浮点 `{:.*}`（以前会因此拉入 128 位软除法 `__udivti3`），回报间隔用整数运算显示。

## 逆向得到的协议（供参考/排错）

设备是 vendor-defined HID 集合（Usage Page `0xFF02`，Usage `0`），33 字节报文。原版同时实现了两套编码：

**A. Feature Report（Report ID `0x0F`）**
```
发送 [0]=0x0F [1]=0 [2]=cmd [3]=0 [4]=seq [5]=sub&0x0F|(param<<4) [6]=len(≤26) [7..]=payload
接收 [3]=status(0 成功 / 1、2 忙 / 其它 错误)，数据自 [8]
```
`HidD_GetFeature` 前必须先把首字节置 `0x0F`。

**B. 中断端点（WriteFile/ReadFile，33 字节）**
```
发送 [0]=cmd [1]=0 [2]=sub [3]=len(≤27) [4..30]=payload [31]=payload 校验和
接收 [0]=cmd 回显 [1]=status，数据自 [2]
```

程序启动时自动探测两种通道，用 `0x30` 读设备信息校验 `Identify = "M156"` 后锁定。

**命令表**

| cmd | 含义 | payload |
|---|---|---|
| `0x01` | 按键映射 | `[键序号, fnID 低, 中, 高]`，fnID = `类型<<24 \| 码` |
| `0x05` | DPI | `[(当前档+1)<<4 \| 档数, (1<<档数)-1, DPI 低,高 ×5]` 共 18B |
| `0x06` | DPI 指示色 | 8 组 RGB，共 24B |
| `0x07` | 回报率 | 125→8, 250→4, 500→2, 1000→1, 2000→0x10, 4000→0x20 |
| `0x08` | 灯效 | `[模式, 速度<<4 \| 开关, 参数…]`（模式 6 = 7 色，模式 3/7 = 2 色） |
| `0x09` | 静默高度 | `[LOD 硬件值(2/3), 0]` |
| `0x0A` | 去抖 | `[ms]` |
| `0x0B` | 休眠 | `[分钟, 0]` |
| `0x0E` | 宏数据分包 | `[槽位, 偏移低, 偏移高, 数据…]` |
| `0x0F` | 恢复出厂 | `[0xFF]` |
| `0x10`–`0x13` | 涟漪 / 直线修正 / 运动同步 / 省电 | `[0/1]` |
| `0x30` | 设备信息 | 返回 `[0..3]="M156" [4..5]=固件 [8]=充电 [9]=电量 [10]=在线` |

**按键 fnID**（`类型<<24 | 码`）

* 类型 1 鼠标：`0x11` 左 `0x12` 中 `0x13` 右 `0x14` 前进 `0x15` 后退 `0x16/0x17` 双击 `0x18/0x19` 滚轮
* 类型 4 多媒体：`0x21`–`0x30`（播放器/播放暂停/停止/上下曲/音量±/静音/主页/资源管理器/计算器/任务视图/邮件/收藏/亮度±）
* 类型 5 宏：低 16 位为宏 ID
* 类型 6 高级：`0x43` 关闭窗口 `0x44` 锁屏 `0x45` 运行 `0x46/0x47` 放大缩小 `0x48` 显示桌面 `0x49` 切换窗口 `0x4A` 撤销 `0x4B` 保存
* 类型 8 特殊：`0xAA` DPI 循环 `0xAB/0xAC` DPI± `0xA2` 禁用

## 已知不确定性

静态分析无法替代真机验证，以下三点是按反汇编推断的，若某个功能下发无反应可优先怀疑这里：

1. **灯效 `0x08` 的字节序**：反汇编里 payload 基址有两种读法（差一个字节）。程序实现了两种编码，先试 A，失败自动回退 B，并把成功的那种记住。
2. **宏的 680 字节布局**：48 字节头 + 158 × 4 字节动作（类型/键码/延时 16 位）为推断值，原版真正序列化在虚函数 `[vt+0x70]` 里，未能完全还原。
3. **灯效模式编号**与界面文案的对应关系来自 `ms_led*.png` 资源和模式分支数量，个别模式名可能与原版叫法不同。

其余命令（DPI、DPI 色、回报率、去抖、LOD、按键、恢复出厂、设备信息）的 payload 结构均与反汇编逐字节对齐。

## 目录

```
azzor/
├─ Cargo.toml          # 零依赖，opt-level=z + LTO + panic=abort + strip
├─ build.rs            # 按目标用 rc.exe / windres 编译 app.rc（图标/版本号）
├─ app.rc / icon.ico   # 资源
├─ .github/workflows/build.yml  # CI：clippy -D warnings → 构建 -D warnings → 自检 → 上传 exe 与日志
├─ src/
│  ├─ main.rs          # 入口：AZZOR_SELFTEST=1 跑自检，否则启动窗口
│  ├─ window.rs        # 窗口注册、消息循环、双缓冲绘制、定时器、鼠标/键盘消息
│  ├─ sys.rs           # 手写 Win32 FFI（无 windows crate）
│  ├─ draw.rs          # GDI 绘图封装（Canvas / Rect / Fonts）
│  ├─ util.rs          # 颜色运算、RGB 通道常量、色值格式化
│  ├─ theme.rs         # 深色主题色板
│  ├─ ini.rs           # 带分区的 INI 读写（避免同名 key 跨分区冲突）
│  ├─ fileio.rs        # %APPDATA% 文本文件读写
│  ├─ hid.rs           # 设备枚举 + 双通道传输 + 握手
│  ├─ device.rs        # 协议编码 / 命令封装 / 应用全部设置
│  ├─ model.rs         # 设置模型、功能表、持久化
│  ├─ png.rs           # 自带 DEFLATE + PNG 解码（用于内嵌产品图）
│  ├─ bitmap.rs        # DIB + 软件重采样 + AlphaBlend
│  ├─ selftest.rs      # 无窗口自检（58 项）
│  ├─ assets/mouse.png # 内嵌鼠标渲染图（源自原版 thumbnail.png，2x 重采样）
│  └─ ui/
│     ├─ mod.rs        # App 状态、布局常量、两栏分列、页面调度
│     ├─ widgets.rs    # 按钮 / 选项 / 滑块 / 开关 / RGB 滑块 / 滚动条
│     ├─ chrome.rs     # 侧栏导航、标题栏、Toast、恢复默认对话框
│     ├─ mouse_view.rs # 鼠标预览与按键热区
│     ├─ page_device.rs / page_dpi.rs / page_lighting.rs
│     └─ page_buttons.rs / page_macros.rs / page_advanced.rs
└─ preview/            # 仅开发用：Linux 端 SVG 渲染后端（不参与构建）
```
