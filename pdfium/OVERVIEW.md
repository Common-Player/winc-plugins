# Better PDF

Read, search and annotate PDFs in Winc. Once approved, the plugin opens `*.pdf`
files by default. Use **Open With** to switch to Winc PDF Preview.

The manifest requires Winc `>=0.3.602`. The document view, annotation tools and
staged saves are still in development in Winc. Until a build supports document
view version 1, use the built-in preview.

## Requirements

The plugin runs the native program `.winc-bin/winc-pdfium` (`winc-pdfium.exe` on Windows)
on the computer running Winc, including for SSH projects. It loads the PDFium library
from the same folder and needs no Python. The plugin does not download software or fonts.

| Platform | PDFium library in `.winc-bin` | Chinese fonts in order of preference |
| -------- | ----------------------------- | ------------------------------------ |
| macOS | `libpdfium.dylib` | PingFang SC, Hiragino Sans GB, Songti SC |
| Windows | `pdfium.dll` | Microsoft YaHei, SimSun, DengXian |
| Linux | `libpdfium.so`. On Debian or Ubuntu, run `sudo apt install fonts-noto-cjk` for the font. | Noto Sans CJK SC, Source Han Sans SC, WenQuanYi Micro Hei |

Restart the plugin after installing a font.

## Reading and editing

Winc requests tiles at display resolution. Page sizes come from the PDF, including
A4 and Letter. Select, copy and find text using the PDF's text layer. Click a link
to jump to a page or open a web or email address. Winc handles the link.

Use the pen, highlighter, line, arrow, rectangle, ellipse or text tool. The eraser
removes a whole annotation. Undo and Redo follow the annotation history.

For a mixed Chinese and English text box, the plugin chooses the first listed
embeddable font that covers the whole box. It keeps both scripts on one baseline
and wraps opening and closing punctuation with the adjacent text. If the text
does not fit, enlarge the box or reduce the font size. ASCII boxes use Helvetica.

**Save** and **Save As** write ink and stamp annotations to a temporary PDF.
The plugin embeds a subset of the selected font, so the saved stamp can be
read on a computer without that font. Editing the text again requires a suitable
local font. Winc replaces the destination and confirms the save. **Revert**
reloads the file to discard changes. A failed save or revert preserves your edits.

## Limits and checks

- Only recognised plugin annotations are editable. Other annotations stay in the
  PDF. PDFium rewrites changed files. Keep the original for archival use.
- Signed and encrypted PDFs that open are read-only. No OCR, password prompt,
  form editing, JavaScript or launch actions.
- Find searches page text. Text boxes are separate annotations. Reading order,
  vertical columns and mixed writing directions depend on the PDF's character
  mapping and layout. Characters missing from all supported fonts are rejected.
- Limits per file are 256 MiB, 4,096 pages, 4 MiB of annotations and 128 history
  entries within 8 MiB. A page can contain 64 million image pixels, 256 KiB of
  text and 65,536 clusters. Each text box allows 10,000 characters and 128 lines.

Run `.winc-bin/winc-pdfium --selftest` with a listed font installed. Append a PDF path
to time its first page. Use `.winc-bin\winc-pdfium.exe` on Windows. Editing checks use
disposable copies. The check was run on macOS with PDFium 159.

## 中文

在 Winc 中阅读、搜索和标注 PDF 文件。授权后，插件默认打开 `*.pdf` 文件。
如需切换回 Winc PDF 预览，请使用**打开方式**。

插件清单要求 Winc 版本为 `>=0.3.602`。Winc 的文档视图、标注工具和分阶段保存
功能仍在开发中。在 Winc 支持第 1 版文档视图之前，请使用内置预览。

### 安装要求

插件在运行 Winc 的计算机上运行原生程序 `.winc-bin/winc-pdfium`（Windows 上为
`winc-pdfium.exe`）。通过 SSH 打开项目时同样如此。程序从同一文件夹加载 PDFium
库，不需要 Python。插件不会自行下载软件或字体。

| 系统 | `.winc-bin` 中的 PDFium 库 | 中文字体，按选用顺序排列 |
| ---- | -------------------------- | ------------------------ |
| macOS | `libpdfium.dylib` | PingFang SC、Hiragino Sans GB、Songti SC |
| Windows | `pdfium.dll` | Microsoft YaHei、SimSun、DengXian |
| Linux | `libpdfium.so`。在 Debian 或 Ubuntu 上，可运行 `sudo apt install fonts-noto-cjk` 安装字体。 | Noto Sans CJK SC、Source Han Sans SC、WenQuanYi Micro Hei |

安装字体后，请重启插件。

### 阅读与编辑

Winc 按显示分辨率请求图块，保留 PDF 原有的页面尺寸，包括 A4 和 Letter。
可利用 PDF 文本层选择、复制和查找文字。单击链接后，Winc 会跳转到指定页面、
打开网页或调用邮件程序。

可使用画笔、荧光笔、直线、箭头、矩形、椭圆和文本工具。橡皮擦会删除整条标注。
可按标注历史记录撤销和重做操作。

中英文混排时，插件按表中顺序选择首个允许嵌入且能显示整段文字的字体。中英文
共用一条基线，换行时左括号跟随后文，逗号、句号和右括号等紧跟前文。如果文字
超出文本框，请扩大文本框或缩小字号。仅含 ASCII 字符的文本框使用 Helvetica。

选择**保存**或**另存为**时，插件会将墨迹和图章标注写入临时 PDF，并嵌入所用
字体的子集。即使其他计算机没有安装该字体，也能显示保存的图章。再次编辑文字时，
本机需要安装合适的字体。Winc 负责替换目标文件并确认保存。如需放弃更改，请选择
**还原**重新读取文件。保存或还原失败时，未保存的更改仍会保留。

### 限制与自检

- 只能编辑插件识别的标注，其他标注会保留在 PDF 中。保存修改时，PDFium 会重写
  文件。如需存档，请保留原件。
- 能够打开的已签名或已加密 PDF 仅供阅读。不支持文字识别、密码输入、表单编辑、
  JavaScript 或启动外部程序。
- 查找范围为页面正文，文本框属于单独的标注。阅读顺序、竖排分栏和多种书写方向
  混排时的选择效果取决于 PDF 的字符映射和版式。所有受支持字体均缺少的字符无法添加。
- 每个文件上限为 256 MiB、4,096 页，标注上限为 4 MiB。历史记录最多保留 128 次
  操作，占用不超过 8 MiB。单页图像上限为 6,400 万像素，文本上限为 256 KiB、
  65,536 个字形簇。每个文本框最多容纳 10,000 个字符、128 行。

安装表中任一字体后，运行 `.winc-bin/winc-pdfium --selftest` 即可自检。追加 PDF 路径可
测量该文件首页的处理时间。Windows 请使用 `.winc-bin\winc-pdfium.exe`。编辑检查仅使用临时副本。
已在 macOS 上使用 PDFium 159 运行自检。
