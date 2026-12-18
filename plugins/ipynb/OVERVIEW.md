# ipynb Notebook

Open a workspace `.ipynb` file to read, edit and run a UTF-8 nbformat 4 notebook. Winc starts the plugin when you open the first notebook. Reading and editing do not start a kernel.

## Requirements

| Program   | Platform | Used for                                    |
| --------- | -------- | ------------------------------------------- |
| `python3` | All      | The default kernel                          |

Install Python, then run `python3 -m pip install ipykernel` with the `python3` that Winc finds on
`PATH`. Other kernels work when their kernelspec is installed. If you use a virtual environment,
start Winc from a shell where it is active. For SSH workspaces, kernels run on the computer
running Winc.

After you turn the plugin on, approve its command and its access to workspace files. Open a
notebook, or use **Open With** to switch between the notebook page and the text editor.

## Work with a notebook

- Type directly in code and raw cells. Use **Edit** and **Preview** for Markdown. Winc handles undo and redo in the editor. Finish composing text with your input method before saving or closing the tab.
- On supported versions of Winc, double-click a Markdown cell to edit it.
- Use the current cell’s toolbar to move, insert or delete cells. Older versions of Winc
  put these actions in **More**. Undo a deletion before the next structural edit.
  Changing type asks for confirmation if it would remove output, an execution count or attachments.
  Append cells with **+ Code** or **+ Markdown** at the end.
- The ▶ button queues one cell. **Run and advance** selects the next cell immediately and adds
  a code cell at the end if needed. Shift+Enter and Cmd+Enter (Ctrl+Enter outside macOS) also
  advance. Winc can focus the next editor or reveal a Markdown preview. On older versions,
  click the editor to move the caret. Submitting Markdown returns to preview.
- Code prompts show the execution count, [ ] for unrun cells or [*] while queued or running.
  The card border marks the current cell. Saving after an edit during execution keeps the new code
  alongside the previous code’s output. Rerun to bring them into line.
- **Run all** queues every code cell except those running or waiting. Cells that have already
  finished run again. If a cell fails, the queue stops. Use **Show cell** to find the failure.
  Waiting cells keep their earlier results after a failure, **Interrupt** or **Restart**.
  **Restart** also clears variables and disconnects live widgets.
- Select the kernel name to choose another local kernel for this tab. The file’s kernel
  metadata stays intact. SSH notebooks run locally without automatic access to remote files.
- Answer prompts below the running cell’s output. The page shows your reply unless it is a
  password. Only output produced by the kernel is saved, including any reply your code prints.
- Use Winc’s **Save**, **Save As** and discard controls. A conflicting write leaves edits pending. Unchanged file ranges keep their original bytes. Save after execution finishes to include the final outputs.
- Winc displays Markdown, LaTeX, ANSI text and errors, images, SVG, simple HTML tables, supported Plotly and Vega-Lite charts, frame animations and live ipywidgets. Hold Shift and use the mouse wheel to scroll a wide table sideways.

**Only run code you trust.** A kernel has your account’s permissions. The browser button for saved HTML shows escaped source with scripts blocked. For HTML produced by a live execution, the button opens the actual page, which can run scripts and load external resources. Opening a notebook alone never launches the browser.

## Chinese text and figures

Winc uses installed fonts to lay out Chinese and English together. Choose a code font with Chinese glyphs. The plugin sends pandas HTML tables as individual cells. For printed tables it enables East Asian width when it imports pandas in a fresh Python kernel.

At Python kernel start and restart, the plugin checks for optional matplotlib and pandas installations. With the default matplotlib font families, it tries the following fonts in order. The change affects only that kernel. You can set your own font in a cell.

| System | Font order |
| --- | --- |
| macOS | PingFang SC, Hiragino Sans GB, Songti SC |
| Windows | Microsoft YaHei, SimSun, DengXian |
| Linux | Noto Sans CJK SC, Source Han Sans SC, WenQuanYi Micro Hei |

If labels appear as boxes, install a listed font, restart the kernel and rerun the plotting cell. Existing images keep their original lettering.

## Limits and recovery

- Winc limits reads and writes to **16 MiB**, including chunked transfers. An oversized file opens with an error and cannot be saved from that tab. Clear large outputs or split the notebook in Jupyter before reopening it. If a run takes the file over the limit, clear large outputs before saving. For invalid JSON, open the file as text and repair the syntax or restore a backup.
- On supported versions, scrolling near the end loads more cells until the page is full.
  Use **Previous**, **Next** or **Go to cell** to change pages.
- Tall outputs scroll inside the cell. On supported versions, output ending in stdout or stderr
  follows new lines. Scroll up to pause following and return to the bottom to resume.
  Charts, tables and errors open at the top.
  Some saved media starts collapsed. Text over 2,000 lines or the page budget shows the last
  40 lines. Older versions fold after 40 lines. **Show all** expands retained text within page
  limits. **More** offers **Copy output** for all retained plain text, including folded lines.
- Source over 100,000 characters or containing unsupported controls is protected from truncated edits. Use the text editor for those cells. Preview limits leave stored outputs intact.
- Each live stream keeps up to 32,768 characters, dropping earlier lines first. Only retained
  results are saved. Execution retains up to 128 outputs and 12 MiB per cell, with 16 MiB
  shared across live collectors. Winc limits bitmaps to 3,000,000 bytes and 16 million pixels,
  SVG to 2 MiB and animations to 500 frames.
- Live widgets require their kernel. Saved widget state is not replayed. Unsupported or
  oversized outputs can show a fallback or a limit notice.


## 中文

在工作区中打开 `.ipynb` 文件，即可阅读、编辑和运行采用 UTF-8 编码的 nbformat 4 笔记本。首次打开笔记本时，Winc 会启动插件。阅读和编辑笔记本不会启动内核。

### 运行环境

| 程序      | 平台     | 用途                     |
| --------- | -------- | ------------------------ |
| `python3` | 全部     | 默认内核                 |

请安装 Python，然后用 Winc 在 `PATH` 中找到的 `python3` 运行
`python3 -m pip install ipykernel`。安装了对应 kernelspec 的其他内核也可以使用。
使用虚拟环境时，请在已激活该环境的终端中启动 Winc。SSH 工作区中的笔记本也使用运行 Winc 的
这台电脑上的内核。

启用插件后，请允许它运行其程序并访问工作区文件。打开笔记本即可使用，也可以通过「打开方式」在
笔记本页面和文本编辑器之间切换。

### 使用笔记本

- 代码和原始文本单元格可以直接编辑。Markdown 单元格可在「编辑」和「预览」之间切换。Winc 支持在编辑框内撤销和重做。使用输入法时，请先确认候选文字，再保存或关闭标签页。
- 在支持此功能的 Winc 版本中，双击 Markdown 单元格即可编辑。
- 使用当前单元格的工具栏移动、插入或删除单元格。旧版 Winc 在「更多」中提供这些操作。
  下次调整结构前可撤销删除。
  若切换类型会清除输出、执行计数或附件，需先确认。可在末尾添加代码或 Markdown 单元格。
- 单击 ▶ 将当前单元格加入运行队列。选择「运行并选中下一格」后，会立即选中下一格。
  若已到达末尾，会自动添加代码单元格。按 Shift+Enter 或 Cmd+Enter
  （非 macOS 系统为 Ctrl+Enter）也可执行此操作。Winc 会将光标移至下一格或显示
  Markdown 预览。使用旧版时，请单击编辑框放置光标。
  提交 Markdown 后会返回预览。
- 代码单元格的提示符显示执行计数。未运行时显示 [ ]，排队或运行时显示 [*]。
  卡片边框标明当前单元格。
  运行期间修改代码，保存时会保留新代码和原输出。重新运行即可更新结果。
- 「运行全部」会跳过正在运行或排队的代码单元格，已运行完的单元格会再次运行。
  任一单元格运行失败时，队列停止。单击「查看单元格」定位错误。
  运行失败、「中断」或「重启」都会取消等待中的任务，保留这些单元格的原有输出。
  「重启」还会清除变量并断开交互控件的连接。
- 单击内核名称选择本地内核。选择仅对当前标签页生效，不会更改文件中的内核元数据。
  SSH 工作区的内核也在本机运行，无法自动访问远程文件。
- 内核请求输入时，请在运行中单元格的输出下方作答。提交后会显示回答，密码除外。
  只有内核生成的输出会写入笔记本。如果代码打印了回答，保存的输出中会包含这些内容。
- 使用 Winc 的「保存」「另存为」和「放弃更改」功能。若写入时发生冲突，修改会保留在当前标签页中。未更改的文件区段保留原始字节。请在运行结束后保存，以包含最终输出。
- Winc 可显示 Markdown、LaTeX、带 ANSI 颜色的文本和错误、图片、SVG、简单的 HTML 表格、部分 Plotly 和 Vega-Lite 图表、逐帧动画及运行中的 ipywidgets 控件。按住 Shift 滚动鼠标滚轮可横向浏览宽表格。

**仅运行您信任的代码。** 内核拥有当前用户的权限。对于文件中保存的 HTML，浏览器按钮只会显示转义后的源码，并禁止运行脚本。对于本次运行生成的 HTML，该按钮会打开实际网页，其中的脚本可能运行并加载外部资源。仅打开笔记本不会启动浏览器。

### 中文显示与绘图

Winc 使用已安装的字体排版中英文混合内容。请选择包含中文字形的代码字体。插件会将 pandas 的 HTML 表格按单元格交给 Winc 排版。在新启动的 Python 内核中，插件导入 pandas 时会启用东亚字符宽度计算，使打印的表格也能对齐。

启动或重启 Python 内核时，插件会检查是否安装了 matplotlib 和 pandas。这两个库均为可选项。如果 matplotlib 仍使用默认字体设置，插件会按下表顺序查找可用字体。设置只对当前内核生效，也可以在单元格中自行指定字体。

| 系统 | 字体查找顺序 |
| --- | --- |
| macOS | PingFang SC、Hiragino Sans GB、Songti SC |
| Windows | Microsoft YaHei、SimSun、DengXian |
| Linux | Noto Sans CJK SC、Source Han Sans SC、WenQuanYi Micro Hei |

如果中文标签显示为方框，请安装表中列出的任一适用字体，重启内核，再重新运行绘图单元格。已有图片中的文字不会随字体设置改变。

### 使用限制与故障处理

- Winc 允许读写的文件最大为 **16 MiB**，分块传输也受此限制。打开超限文件时，页面会显示错误，无法从该标签页保存文件。请先在 Jupyter 中清除较大的输出或拆分笔记本，再重新打开。如果运行结果使文件超出上限，请先清除较大的输出再保存。若 JSON 格式有误，请以文本方式打开文件并修正语法，或从备份恢复。
- 在支持自动加载的版本中，滚动到接近页尾时会继续加载单元格，直到页面容量用尽。
  可使用「上一页」「下一页」或「转到单元格」翻页。
- 较高的输出可在单元格内滚动。在支持自动跟随的版本中，若最后一项为标准输出或标准错误，
  输出区会跟随新增的行。向上滚动可暂停跟随，回到底部后恢复。图表、表格和异常信息从顶部显示。
  部分已保存的媒体输出默认折叠。文本超过 2,000 行或页面容量时，默认显示最后 40 行。
  旧版在超过 40 行时折叠。
  单击「显示全部」可在页面容量内展开保留的文本。在「更多」中选择「复制输出」可复制
  所有保留的纯文本，包括已折叠的行。
- 源码超过 100,000 个字符或含不支持的控制字符时，插件会禁止直接编辑，以免保存截断后的内容。此时请使用文本编辑器。预览限制不会删改文件中已有的输出。
- 每项实时文本流最多保留 32,768 个字符，优先丢弃较早的完整行。
  每个单元格最多保留 128 项运行输出，数据上限为 12 MiB。实时输出收集器共用 16 MiB。
  仅保存保留的结果。单张位图上限为 3,000,000 字节和 1,600 万像素，
  单个 SVG 最大为 2 MiB，动画最多包含 500 帧。
- 交互控件需要连接内核。重新打开文件时不会恢复已保存的控件状态。
  超出显示限制或暂不支持的内容会显示替代内容或提示。
