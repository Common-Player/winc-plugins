# Typst Live Preview

Open a UTF-8 `.typ` file and choose **Split** to see the typeset pages beside the source.
An untitled document set to Typst also works. The preview follows unsaved edits. If a line
such as `#let title =` is incomplete, Winc can show the error beside the last successful preview.

This plugin needs Winc's proposed preview placement and document view protocol version 1.
The current Winc page parser cannot register this preview, even when the version requirement
in the manifest is met. You can run the self-test without Winc.

If the preview does not start, check `plugin.json`. The supplied manifest runs only on macOS.
If `bin/macos/winc-typst` is missing or cannot run, follow the [macOS build steps](#macos).
On Windows or Linux, follow the [local build steps](#build-a-local-copy) for your system.
They also update the executable path, platform and process permission.

## Requirements

The executable includes Typst 0.15.1 and its embedded fonts. You do not need the Typst CLI.
The plugin never downloads programs, packages or fonts. Build it on the computer that will run it.

| Platform | Build tools | Chinese fonts in order of preference |
| --- | --- | --- |
| macOS | Run `xcode-select --install`, then `brew install rust` | PingFang SC, Hiragino Sans GB, Songti SC |
| Windows | Install Visual Studio Build Tools with Desktop development with C++, then run `winget install Rustlang.Rustup` and `rustup default stable-msvc` | Microsoft YaHei, SimSun, DengXian |
| Linux | On Debian or Ubuntu run `sudo apt install build-essential`, then install stable Rust with [rustup](https://rustup.rs/) | Noto Sans CJK SC, Source Han Sans SC, WenQuanYi Micro Hei |

## Fonts and paper

For ordinary text the preview tries Libertinus Serif, then the installed families listed above,
then Typst's own fallback fonts. An explicit `#set text(font: ...)` takes precedence. Keep the same
fonts on computers that need matching line breaks. If Winc reports a missing font, install one
from the table and restart the plugin. On Debian or Ubuntu, `sudo apt install fonts-noto-cjk`
provides Noto Sans CJK SC.

A4 is the default. Use `#set page("us-letter")` for Letter or `#set page("a4")` for A4.
Typst reads the system date and local time zone. The document controls how dates and numbers
appear. This example sets the document language to Chinese.

```typst
#set page("a4")
#set text(lang: "zh")

= 城市交通月报
本月，地铁与公交的换乘时间缩短了。数据来自 Winc 2026。
```

## Build a local copy

Run the commands for your platform in a fresh copy of the `typst` folder. The offline build
needs all packages in `Cargo.lock` in your Cargo cache. Keep the executable on a volume that
permits execution. Winc accepts one literal `main.command`. The supplied manifest targets macOS.
The Linux and Windows steps also update the launch command and process permission.

Replace `report.typ` with a local document. These commands use Cargo's default `target` directory.

### macOS

```sh
cargo build --release --offline --locked
mkdir -p bin/macos
install -m 755 target/release/winc-typst bin/macos/winc-typst
bin/macos/winc-typst --selftest report.typ
```

### Windows PowerShell

```powershell
cargo build --release --offline --locked
New-Item -ItemType Directory -Force bin/windows
Copy-Item target/release/winc-typst.exe bin/windows/
$manifest = Get-Content -Raw plugin.json
$manifest = $manifest.Replace('macos', 'windows').Replace('/winc-typst"', '/winc-typst.exe"')
[IO.File]::WriteAllText((Resolve-Path plugin.json).Path, $manifest)
.\bin\windows\winc-typst.exe --selftest report.typ
```

### Linux

```sh
cargo build --release --offline --locked
mkdir -p bin/linux
install -m 755 target/release/winc-typst bin/linux/winc-typst
sed -i 's/macos/linux/g' plugin.json
bin/linux/winc-typst --selftest report.typ
```

### Self-test results

Winc passes the interface language to the plugin. For the command line, the self-test checks
`LC_ALL`, `LC_MESSAGES`, then `LANG`. Set `LANG=zh_CN.UTF-8` for Simplified Chinese if the other two
are unset.

The self-test compiles the file, compares first-page tiles with a full-page render and checks
layout, text and bitmap replies from a fresh plugin process. Tile time is the mean across all
first-page tiles, including partial tiles. The comparison counts differing pixels and reports
how many touch internal tile edges. Peak heap measures Rust allocations during the direct
check. Memory-mapped font files count towards the worker limit but are outside the Rust heap.

## Working with a project

- Allow the packaged process and workspace file access. The plugin runs a separate copy of its
  executable to render each active snapshot.
- Keep includes, data and images under the source file's directory. The plugin requests files
  from Winc and uses synchronised text for open buffers it follows. Untitled documents have
  no project directory. SSH documents are unsupported.
- Install packages separately in Typst's local data or cache directories. Missing versions
  produce diagnostics. Compiler messages keep Typst's wording. Editing an included file alone
  does not trigger a new layout.
- Winc handles zoom, selection, Find and opening links. The plugin supplies text, cluster
  positions, URLs and page destinations. A source jump can land at the start of a Typst span.
  Generated content, package code and blank areas can have no source destination.

## Known limits

- Edit and save the source in Winc. The live preview is read-only and cannot export annotated PDFs.
- The plugin tracks up to 64 source buffers, each at most 16 MiB and together at most 64 MiB.
  Each compile allows 128 further file loads, up to 16 MiB each and 32 MiB in total.
  Winc must release obsolete snapshots. Up to four snapshots can remain mounted.
- One engine operation runs at a time. Each renderer has a 384 MiB budget for Rust heap and
  mapped font data. Layout has 30 seconds, tile and layer requests five seconds and navigation
  one second. If a renderer exceeds its budget, reopen the preview to rebuild the snapshot.
- A document can have up to 4,096 pages. Each page allows 16 million image pixels at the
  requested scale. File tiles are at most 512 × 512 pixels and need an empty file in a private
  temporary directory. Inline tiles are at most 256 × 256 pixels. Embedded images and oversized
  SVG responses need a raster request. Transformed or clipped edges can differ slightly from a
  full-page render.
- A page can provide 256 KiB of text, 65,536 glyphs and 4,096 links. Replies split at run
  boundaries to fit 512 KiB. A larger single run can prevent selection geometry from loading.
  Reading order and line breaks come from positioned text and source spans. Mixed directions,
  overlapping frames, clipping and complex columns can affect copying and selection.

## 中文

打开以 UTF-8 编码保存的 `.typ` 文件，选择分栏显示，即可在源文件旁查看排版效果。
也可以将未命名文档的语言设为 Typst。预览会随编辑更新，无需先保存。
如果 `#let title =` 这样的语句还没写完，Winc 可以保留上一次编译成功的页面，并显示错误位置。

本插件需要 Winc 支持拟议中的预览位置和文档视图协议第 1 版。
即使 Winc 版本符合插件清单的要求，当前的页面解析器仍无法注册此预览。无需启动 Winc 即可运行自检。

若预览无法启动，请检查 `plugin.json`。随附的清单仅适用于 macOS。
若缺少 `bin/macos/winc-typst` 或该文件无法执行，请按下文的 macOS 步骤编译并安装。
在 Windows 或 Linux 上，请按对应系统的步骤编译，并更新清单中的程序路径、平台和进程权限。

### 所需程序

可执行文件已包含 Typst 0.15.1 和内置字体，无需安装 Typst 命令行工具。
插件不会下载程序、软件包或字体。请在运行插件的计算机上编译。

| 平台 | 编译工具 | 中文字体（按优先顺序排列） |
| --- | --- | --- |
| macOS | 依次执行 `xcode-select --install` 和 `brew install rust` | PingFang SC、Hiragino Sans GB、Songti SC |
| Windows | 安装 Visual Studio 生成工具并选择使用 C++ 的桌面开发工作负载，然后依次执行 `winget install Rustlang.Rustup` 和 `rustup default stable-msvc` | Microsoft YaHei、SimSun、DengXian |
| Linux | 在 Debian 或 Ubuntu 上执行 `sudo apt install build-essential`，然后使用 [rustup](https://rustup.rs/) 安装稳定版 Rust | Noto Sans CJK SC、Source Han Sans SC、WenQuanYi Micro Hei |

### 字体和纸张

预览正文时，插件先使用 Libertinus Serif，缺少的字符依次采用上表中已安装的字体，最后由 Typst 自动选择其他字体。
如果文档通过 `#set text(font: ...)` 指定了字体，则优先采用文档设置。
要在不同计算机上保持一致的换行位置，请安装相同的字体。
如果 Winc 提示缺少字体，请安装上表中适用于本机的任一字体并重启插件。
在 Debian 或 Ubuntu 上，可执行 `sudo apt install fonts-noto-cjk` 安装 Noto Sans CJK SC。

默认纸张为 A4。使用 `#set page("us-letter")` 可改为美式信纸，使用 `#set page("a4")` 可恢复为 A4。
Typst 读取系统日期和本地时区，日期与数字的显示格式由文档控制。以下示例将文档语言设为中文。

```typst
#set page("a4")
#set text(lang: "zh")

= 城市交通月报
本月，地铁与公交的换乘时间缩短了。数据来自 Winc 2026。
```

### 在本机编译

请使用未经修改的 `typst` 文件夹，在其中执行适用于本机的命令。
离线编译前，Cargo 缓存中须已有 `Cargo.lock` 列出的全部依赖包。
请将可执行文件放在允许运行程序的磁盘上。Winc 的 `main.command` 只接受一条固定命令。
随附的插件清单适用于 macOS，以下 Windows 和 Linux 命令还会更新启动命令和进程权限。

请将 `report.typ` 换成本地文档的路径。以下命令使用 Cargo 默认的 `target` 目录。

#### macOS

```sh
cargo build --release --offline --locked
mkdir -p bin/macos
install -m 755 target/release/winc-typst bin/macos/winc-typst
bin/macos/winc-typst --selftest report.typ
```

#### Windows PowerShell

```powershell
cargo build --release --offline --locked
New-Item -ItemType Directory -Force bin/windows
Copy-Item target/release/winc-typst.exe bin/windows/
$manifest = Get-Content -Raw plugin.json
$manifest = $manifest.Replace('macos', 'windows').Replace('/winc-typst"', '/winc-typst.exe"')
[IO.File]::WriteAllText((Resolve-Path plugin.json).Path, $manifest)
.\bin\windows\winc-typst.exe --selftest report.typ
```

#### Linux

```sh
cargo build --release --offline --locked
mkdir -p bin/linux
install -m 755 target/release/winc-typst bin/linux/winc-typst
sed -i 's/macos/linux/g' plugin.json
bin/linux/winc-typst --selftest report.typ
```

#### 自检结果

Winc 会将界面语言传给插件。命令行自检按顺序读取 `LC_ALL`、`LC_MESSAGES` 和 `LANG`。
如果前两项未设置，可设置 `LANG=zh_CN.UTF-8` 以显示简体中文。

自检会编译文档，将首页各分块与整页渲染结果进行比较，再启动新的插件进程，核对排版、文本和位图响应。
平均分块耗时包含首页边缘不足整块的部分。像素比较结果列出不同的像素总数，以及其中位于内部分块边缘的像素数。
堆内存峰值统计直接自检期间 Rust 分配的堆内存。映射到内存的字体文件计入渲染进程的内存限额，不计入 Rust 堆内存。

### 使用项目文件

- 请允许插件启动随附的可执行文件并访问工作区文件。每个正在使用的快照都由单独的进程渲染。
- 请将引用的文件、数据和图片放在源文件所在目录或其子目录下。插件通过 Winc 读取文件。
  对于已打开且正在同步的文件，插件使用编辑器中的文本。未命名文档没有项目目录，暂不支持 SSH 远程文档。
- 请将所需软件包另行安装到 Typst 的本地数据目录或缓存目录。缺少指定版本时，预览会显示诊断信息。
  编译器消息保留 Typst 原文。仅修改被引用的文件不会触发重新排版。
- Winc 负责缩放、文本选择、查找和打开链接。插件提供文本、字符簇位置、网址和页内跳转目标。
  跳转到源文件时，光标可能落在对应代码片段的开头。自动生成的内容、软件包代码和空白区域可能没有对应的源码位置。

### 已知限制

- 请在 Winc 中编辑并保存源文件。实时预览为只读，暂不支持导出带标注的 PDF。
- 最多同步 64 个源文件缓冲区，每个不超过 16 MiB，合计不超过 64 MiB。
  每次编译最多额外读取 128 次文件，每次不超过 16 MiB，合计不超过 32 MiB。
  最多同时保留 4 个快照，Winc 需要及时释放旧快照。
- 渲染引擎一次只处理一个操作。每个渲染进程的 Rust 堆内存与字体映射合计不得超过 384 MiB。
  排版限时 30 秒，分块和图层请求限时 5 秒，导航限时 1 秒。超出限制后，请重新打开预览以生成新快照。
- 每份文档最多 4,096 页。按请求的缩放比例计算，每页图片合计不得超过 1,600 万像素。
  通过文件传输的分块最大为 512 × 512 像素，需要在私有临时目录中提供空文件。内联分块最大为 256 × 256 像素。
  页面含有嵌入图片或 SVG 响应过大时，需改为请求位图。经过变换或裁剪的边缘可能与整页渲染结果略有差异。
- 每页最多提供 256 KiB 文本、65,536 个字形和 4,096 个链接。单次响应上限为 512 KiB，超出时按文本段拆分。
  单个文本段过大时，可能无法获取选区位置。阅读顺序和换行位置根据排版坐标与源码位置确定。
  文字方向混排、框架重叠、裁剪和复杂分栏可能影响复制与选择。
