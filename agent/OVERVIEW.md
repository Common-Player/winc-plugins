# Agent

A chat in a panel beside the editor for coding agents that speak the
[Agent Client Protocol](https://agentclientprotocol.com): Claude Code, Codex, Gemini CLI and the
other agents of the Agent Client Protocol registry, or a command of your own. The agent reads and searches your project, runs its tools and
commands, and changes files. Review the changes under the chat and choose which to keep or reject.

Hover over the status dot right of the agent button to check the connection or over the agent
button to see the chat title.
The agent button shows the icon and name of the agent with a down arrow. Choose it to open the
picker. It has the heading **Choose an agent** with a close button at the right end, a search box
and one row for each agent. The search box has the focus, so type a name to search. **Up** and
**Down** move the highlighted row and wrap around at the ends, **Enter** switches to the
highlighted agent and **Escape** returns to the chat. Choosing a row switches to that agent too.
Each row has the icon and the name of the agent, a muted line under the name and a check at the
right end for the current agent. The muted line says **Current** for the current agent,
**Downloads on first use** when the program of the agent is not in the cache of the plugin yet,
and **Needs Node.js** when the agent is an npm package that is not installed and `npm` is not on
the `PATH`. Rows that need no remark keep a blank line, so all rows have the same height. For a
folder on an SSH host only **Current** shows, because the agents are cached on the host.
**Custom** stays below a separator with a line that says what it does. The search matches the
names, and **No matching agents** shows when none does. Switching ends the previous agent’s
process. Choose the close button, press **Escape** in the search box or choose the agent button
again to return to the chat without switching.

The **New chat** and **History** buttons stay in place in every state. They are dimmed while they
do not apply, and **History** says why while the agent replies. When a reply is running or messages
are queued, **New chat**, switching the agent and opening a chat from the history first ask in
the chat whether to stop and start over, with **Stop and start a new chat**, **Stop and switch to**
the agent or **Stop and open this chat**, and **Cancel**. Otherwise they act at once.

The agent starts when the panel opens and again when you pick another agent. The icon of the
agent, large and faded, in the colour of its brand, stays behind the chat in every state: empty,
with messages, while the agent works, when it asks you to sign in and when it fails. Agents
without a known brand colour get a neutral grey. The picker, the history and the setup view of
the custom agent do not show it. While the chat is empty, the panel shows only the sentence
**Ask a question or describe a change.** It makes room while something shows above the input, such
as the list of commands, a confirmation or the changed files. Type a message and press **Enter** or choose
**Send**. **Shift+Enter** starts a new line. **Stop** ends a reply and **New chat** opens a new
session. Open or close the panel with the
button at the right end of the status bar. The panel sits on the right of the editor, and you can
drag its edge to resize it.

While the agent is not running, the chat says **Send a message to reconnect** with a
**Reconnect** button. If the agent program ends or cannot start, the chat says **Couldn’t connect
to** the agent with a short reason and a **Reconnect** button. The whole text is under **Show
details**, and the status dot tells the reason on hover. Sending the next message starts the agent
again before it is sent. If the agent starts again while the chat shows an earlier conversation,
the chat adds a notice that the agent starts a new chat and cannot see the messages above.

## Messages and commands

While the agent has not sent anything yet, between its tool calls and whenever it goes quiet during
a reply, the chat ends with a **Thinking** line with moving dots. It disappears as soon as text or
a tool call arrives. Thoughts of the agent keep their own collapsible entry. While a thought is the
last entry and still streaming, its title is **Thinking** with moving dots in place of the line,
and afterwards it reads **Thought**. The working line sits above any queued messages, so the
queue stays last.

The input stays enabled while the agent works, and its placeholder reads **Queue a follow-up…**.
A message sent with **Enter** during a reply joins the queue and appears in the chat as **Queued,
sends after this reply**, with a **Stop and send** link and a **Remove** link. **Stop and send**
stops the current reply, waits for it to end and sends that message. When a reply ends normally,
the queued messages are sent one at a time in order. **Stop** ends the reply with the notice
**Reply stopped.** and sends nothing, and the messages that are left show that they are paused,
each with a **Send now** link. Queued messages are dropped when you start a new chat or switch
agents.

Tool calls that have details show a right or down arrow before their icon. Choose the title or
an icon to open or close the details. They show the full path of each changed file with its
**Diff** button, the full command and the end of its output, which says **Last 4 lines** when the
output is longer, and how many more diffs are not shown when there are more than five.

When the agent offers commands, the placeholder of the input mentions `/`. Typing `/` at the start
of the input lists the matching commands above the input, those that start with the typed text
first. The list is a card of limited height that scrolls. Each command is one row that you can
choose anywhere, with its name and below it its whole description in muted text. The first match
is highlighted when the list opens and whenever the typed text changes. While the list shows,
**Up** and **Down** move the highlight and wrap around at the ends, and the highlighted row stays
in view. **Tab** or **Enter** replaces the input with `/` and the highlighted command followed by
a space, as choosing the row does, and **Enter** does not send. **Escape** closes the list until
you change the input. While the list is hidden, **Enter** sends the message. When more commands
match than are listed, the list ends with **Type more to narrow the results**.

## Images

Images that the agent sends, in a message or on a tool call, appear in the chat in the order they
arrive, between the text around them, and also when a past chat is loaded. Tool call images sit
below the tool row. PNG, JPEG, GIF, WebP and SVG images are drawn at their own size, scaled down to
the width of the panel. Other types and images over 3 MB (2 MB for SVG) are replaced by a muted
line such as **Image not shown: too large**. Winc keeps the images under a name and the page
refers to that name. A chat holds up to 32 MB of images, and when a new image does not fit the
oldest ones are dropped and show **Image not shown: image limit reached**. Images are also freed
when a new chat starts, when you switch agents, and when no message or tool call shows them any
more.

When the agent says it accepts images, an attach button appears left of the dropdowns beside
**Send**. There are four ways to attach an image. Paste an image from the clipboard into the
input. Drag image files from the file manager or the file tree onto the input. Choose the attach
button to open the file chooser for PNG, JPEG, GIF and WebP files, where several files can be
chosen. Or right-click an image file in the file tree, or its tab, and choose **Attach to Agent
chat**. PNG, JPEG, GIF and WebP files up to 3 MB are accepted, up to 5 for one message. A file
that is not an image of these types or is larger than 3 MB gets a short notice, and the other
files are still attached. A thumbnail with a remove button shows above the input. **Send** sends
the text and the images together, and an image alone is enough. Images in a queued message show on
the queued card. The images you send show inside your message in the chat, below its text.
Agents that do not accept images get no attach button, and the menu entry says so in a notice.

## Chat history

The history button in the top bar, available while the agent is ready and idle, replaces the chat
with the heading **Chat history**, a **Back to chat** button and the past chats of the current
agent and folder, newest first. They are grouped under **Today**, **Yesterday** and **Earlier**
by the local calendar day. Each shows its title in full, wrapped when it is long, with how long ago
it was in muted text, and the open chat is marked **Current chat**. Without chats the view says
that there are no chats yet for this agent in this folder. The list comes from the agent when it
can list its sessions. Otherwise it holds the chats
this plugin started, up to 50 for each agent, which are kept with their id, title, time, agent and
folder in the `.winc-agents` folder. A title is the one of the agent or the first message.

Choose a chat to load it. An agent that can load sessions replays the messages into the chat, and
a muted separator **Resumed:** with the title closes the replay. The block of context that the
plugin adds to each message is left out of the replayed text. An
agent that can only resume sessions continues the chat without showing the earlier messages and
says so. If the agent can do neither, the view shows the first message with a note that this agent
cannot resume chats and a **Back to history** button. If the agent cannot open the chat, the chat
starts empty with the notice **Couldn’t reopen this chat. Started a new chat instead.** Replayed
file changes are shown on their tool calls but are not added to the list of changes under the
chat. **New chat** always opens a fresh session.

## SSH workspaces

When the workspace is a folder on an SSH host, the agent runs on that host in that folder, so it
sees the project files and the tools there. The plugin starts the local `ssh` program for the host
as Winc shows it, which is an entry of `~/.ssh/config` or `user@host`, with an optional `:port`.
It never asks for a password or a host key and reuses the connection that Winc keeps open for the
folder when your settings leave connection sharing unset. The panel shows **Connecting to** the
host while it starts. Hosts must run Linux or macOS. For a Windows host the panel says that agents
cannot run there.

Agents are installed on the host, in `~/.cache/winc-agent/agents`, once for each version. A program
from the registry is downloaded there with `curl`, checked with `sha256sum` or `shasum` and
unpacked with `unzip` or `tar`, using the build for the system that `uname` reports. An npm
package is installed there with `npm` and starts without network access. A custom command runs on
the host as well. API key files are read on this machine, and the key reaches the agent through the
standard input of the connection, not through a command line. Programs on the host are found with
the `PATH` of its login shell.

File reads of the agent use the files on the host, so the unsaved text of open documents is
included. Winc applies writes through the editor to folders on this machine only, so a request of
the agent to write a file on the host fails with an error and changes nothing. Agents that edit
the files themselves on the host work as usual. Winc lists the changes of local files only, so
for a host the plugin keeps its own list from the diffs that the agent reports on its tool calls.
**Diff** compares the reported texts with the file on the host. **Keep** removes a row. **Reject**
removes a file that the agent created with `rm` on the host when it has not changed since. It
cannot write the earlier text of an edited file back, so for those files **Reject** shows an error
and leaves the file and the row in place. Commands of the agent run in terminal tabs that start
`ssh` and run the command in the folder on the host. If the connection to the host is lost or
stalls, the agent ends and the chat shows the error with a **Reconnect** button.

## Agents and sign in

The agent does the signing in. After it starts, it may list sign in methods. The chat then shows
the heading **Sign in to** the agent, one line and the methods as buttons, and the placeholder of
the input and the status dot say that signing in starts the chat.

- An agent method, such as signing in with a ChatGPT or Google account, is started by the agent,
  usually in your browser. Wait for it to finish.
- A terminal method shows the exact command. Choose **Run in terminal** to run it in a Winc
  terminal. When the command ends, the plugin starts the agent again. While it runs, the chat
  says to complete the sign in in the terminal. If the terminal cannot be opened, the error
  appears in the chat.

The list holds every agent of the registry that is published as a program or as an npm package,
except entries marked legacy. Popular agents appear first, followed by the rest in alphabetical
order. **Custom** stays below the list even when you search or scroll.
Agents that need `uvx`, such as fast-agent and
minion-code, are not listed. The plugin keeps the last registry in its own folder, so the list
appears at once and works offline, and it loads the registry and the icons again in the
background. Without a registry and without a network, the list holds Claude Code, Codex, Gemini
CLI and Custom.

| Agent | How it starts | Subscription | API billing |
| ----- | ------------- | ------------ | ----------- |
| Claude Code | The program from the registry. Where none exists for your system, such as Windows, the npm package | The Claude sign in method | The Anthropic Console method, or an Anthropic API key file |
| Codex | The npm package | The ChatGPT method | An OpenAI API key file and the API key method |
| Gemini CLI | The npm package | The Google sign in method | A Gemini API key file and the API key method |
| Other agents of the registry | The program or the npm package of the registry | The sign in methods of the agent | Up to the agent |
| Custom | The command saved in the panel | Up to the agent | Up to the agent |

### Custom agent

Choose **Custom** to run a command of your own. It must speak the Agent Client Protocol on standard
input and output. While no command is saved, the picker offers **Set up custom agent…** and the
panel shows a setup view with a **Command** box, an **Arguments** box and the hint that takes one
argument per line and that the command must speak ACP. **Save and connect**, which starts the
agent, stays dimmed while the command is empty. The composer stays disabled until a command is
saved. The command and arguments are kept in the `.winc-agents` folder inside the plugin folder.
Once a command is saved, the chat shows it as a muted line, and a chat that is not running shows
an edit button next to it that brings the setup view back. The Custom entry of the picker has an
**Edit command** button for a saved command, also while the agent runs. Saving a new command then
reconnects the agent and ends the current chat, as the note says, and **Cancel** leaves the
setup view.

### API keys

The plugin never stores a key. In the settings, choose a file that holds only the key. The plugin
reads the file each time it starts the agent and hands the key over in an environment variable of
the agent process: `ANTHROPIC_API_KEY` for Claude Code, `CODEX_API_KEY` for Codex and
`GEMINI_API_KEY` for Gemini CLI. Without a key file for Claude Code, `ANTHROPIC_API_KEY` is set to
empty, so a key from the environment is not used by accident. Plugin settings marked secret are not
available to code plugins, which is why the key is read from a file.

## Installing agents

The plugin loads the list of agents from `cdn.agentclientprotocol.com` in the background, at most
once a day, and downloads the icon of each agent into the `icons` folder inside `.winc-agents`.
The first time an agent that is a program starts, the plugin downloads the program with `curl`, checks
its SHA-256 against the list with `shasum`, `sha256sum` or `certutil`, and unpacks it with `tar`.
The program is kept in the `.winc-agents` folder inside the plugin folder, together with the list
and the choices the plugin remembers. Agents published as an npm package are installed once with `npm install` into their own folder
inside `.winc-agents`, and the panel says so while it downloads. They start from that folder
without `npx` and without network access, and a newer version replaces the older one. A plugin
update replaces the plugin folder, so the next start may download the agent again.

## Model and mode

Compact dropdowns beside **Send** set the model, thinking level and mode the agent offers, in that
order. They form one group on the left of the line with **Send**, or **Stop** during a reply, at
the right. Each shows only its current value, with the names of the agent in full, and hovering
over it shows its name and value, such as Mode: Manual. The menus open upwards. A dropdown is
left out when the agent offers no choice for it. In a narrow panel the line may wrap. When the
agent refuses a change, the chat says which setting failed. The
plugin remembers your choices for each agent and applies them in the next session and again when
you load a past chat.

## Permissions and file changes

When the agent asks for permission, a card asks **Allow** the agent to do what the tool call
says, such as edit a file. For an edit it lists each file with its added and removed lines and a
**Preview changes** button that opens the texts of the tool call, never the file on disk.
**Allow once** is the main button, **Deny** sits next to it, and the option that allows for the
whole session is a link below with the wording of the agent. An option of a kind this plugin does
not know keeps the label of the agent and a neutral look. While a request waits, the status dot
says that the agent waits for your approval.

When an agent writes through Winc in a folder on this machine, the editor saves the change as one
undo step and creates any missing files and folders. Some agents write files themselves and report a diff on a tool call.
Both appear in the same list under the chat. A single changed file is one row with its name, its added and
removed lines and the **Diff**, **Keep** and **Reject** buttons. Several files show **N files
changed**. Choose it to show one row per file. A row uses as much of the path as it takes to tell
files with the same name apart. The changes belong to the files in the folder, so the list stays
when you start a new chat, open a past chat or switch agents, and it is cleared when the folder
changes. A tool diff counts when the tool call finishes, so a file waiting for
permission or a denied edit is not listed. The plugin treats the texts of a tool diff as parts of
the file, not as the whole file.

Shell edits such as `sed -i` stay untracked when the agent reports no diff.

- **Diff** opens the text from before the agent first changed the file and the text now, side by
  side in a tab. For a file the agent created, the left side is empty. For a change tracked only
  through tool diffs, the earlier text is rebuilt by undoing the reported edits in the current
  text. If they no longer fit, the tab shows the reported texts instead.
- **Keep** accepts the file and removes it from the list.
- **Reject** puts the file back as it was before the agent changed it. A file the agent created is
  moved to the trash or deleted if no trash command is available. For a change tracked only
  through tool diffs, the plugin rebuilds the earlier text by undoing the reported edits in the
  current text. If an edit no longer fits the text, or a created file differs in the saved or
  unsaved text, the plugin leaves the file in place and warns you.
- **Keep all** and **Reject all** sit below the rows of several files and do the same for every
  file in the list. **Reject all** first asks, in the list, whether to reject the changes to that
  many files. Rejecting never restores a file over later edits: when the text of a file that
  Winc tracks no longer matches what the agent last wrote through the plugin, the file is left in
  place with a notice.

File requests through the plugin are limited to the workspace and include unsaved text in open
documents. Each message also tells the agent the active file and the selection range, but not
the contents.

## Terminals

Commands sent through the plugin run in Winc terminals. Each opens a tab in the terminal panel,
behind the tab you are in, and the tool call in the chat shows the command and the end of its
output. The agent can read the output, wait for the command, stop it and release the terminal.
Terminals that the agent no longer needs are released when the chat ends. A command that is still
running then stops, and its tab stays open.

The command line of the agent runs in `sh -c`, or in PowerShell on Windows, in the workspace folder
or in a folder inside it. Winc does not allow a command to set `PATH` or `HOME`, so the plugin leaves
these two out of the variables the agent asks for. The terminal module of Winc has to be turned on.
If a terminal cannot be opened, the error appears in the chat and the agent gets an error too.

For a folder on an SSH host, Winc can only open a terminal on this machine. The terminal then runs
`ssh` with the command, so the command runs in the folder on the host and the tab shows its output.

## Settings

| Setting | Meaning |
| ------- | ------- |
| Anthropic API key file | A file with an Anthropic API key for Claude Code. |
| OpenAI API key file | A file with an OpenAI API key for Codex. |
| Gemini API key file | A file with a Gemini API key for Gemini CLI. |

## Requirements

- `curl` and `tar` on the `PATH`, and `shasum`, `sha256sum` or `certutil` to check downloads.
  macOS, Windows 10 and later, and most Linux systems include them.
- Node.js with `npm` for Codex, Gemini CLI and Claude Code on systems without a download of it.
  Install it from [nodejs.org](https://nodejs.org/en/download).
- A workspace folder, on this machine or on an SSH host. A host needs Linux or macOS, `sh`, `curl`
  and `tar` or `unzip` to download agents and `npm` for agents published as npm packages. This
  machine needs `ssh` for hosts.
- The terminal module of Winc, for the commands of the agent and for the sign in commands.
- A Winc that reports capabilities revision 35 for the clickable rows, 36 for the keys of the
  command list and the picker, and 37 for pasting and dropping images and the file chooser. An
  older Winc keeps links in the command list, buttons in the picker, no keys, a dialog for the
  path of an image in place of the file chooser, and no paste or drop.

The plugin starts the agent programs and `npm` itself, so it asks for the permission to start
programs. It also asks for the permission to change files in the workspace. The agents run commands
and change files on your behalf under your account, so connect only agents you trust. What you type, and the files the agent reads, go to the service of the
agent.

The plugin runs as the native program `.winc-bin/winc-agent` (`.exe` on Windows) in the plugin
folder. To build it, run `cargo build --release` and copy `winc-agent` from `target/release` into
`.winc-bin`.

## 中文

在编辑器旁的面板中与支持 [Agent Client Protocol](https://agentclientprotocol.com) 的编程智能体对话：
Claude Code、Codex、Gemini CLI 和注册表中的其他智能体，或您自己的命令。智能体会读取和搜索项目、运行工具和命令，
并修改文件。您可以在对话下方审阅修改，选择保留或拒绝。

将鼠标悬停在智能体按钮右侧的状态点上可查看连接状态，悬停在智能体按钮上可查看对话标题。
智能体按钮显示智能体的图标和名称，后面带有向下的箭头。点击它会打开列表，列表带有标题**选择智能体**、右端的关闭按钮、
搜索框和每个智能体一行。搜索框已获得焦点，输入名称即可搜索。**上**和**下**键移动高亮行，到两端时循环，
**Enter** 切换到高亮的智能体，**Escape** 返回对话。点击某一行同样会切换到该智能体。
每一行显示智能体的图标和名称，名称下方有一行淡色文字，当前智能体的右端有对勾。淡色文字对当前智能体写**当前**，
智能体的程序还不在插件缓存中时写**首次使用时下载**，智能体以 npm 包提供、尚未安装且 `PATH` 中没有 `npm` 时写**需要 Node.js**。
无需说明的行保留一个空行，所以所有行的高度相同。对于 SSH 主机上的文件夹只显示**当前**，因为智能体缓存在主机上。
**自定义**位于分隔线下方，并带有一行说明它的作用。搜索按名称匹配，没有匹配时显示**没有匹配的智能体**。
切换时，原来的智能体程序会退出。点击关闭按钮、在搜索框中按 **Escape** 或再次点击智能体按钮可直接返回对话。

**新对话**和**历史记录**按钮在任何状态下位置都不变。它们不适用时会变灰，智能体回复期间**历史记录**会说明原因。
回复正在进行或有消息在排队时，**新对话**、切换智能体和从历史记录打开对话会先在对话中询问是否停止并重新开始，
选项为**停止并开始新对话**、**停止并切换到**该智能体或**停止并打开此对话**，以及**取消**。否则它们会立即执行。

面板打开时以及切换智能体后，智能体会自动启动。智能体的图标较大且颜色淡化，使用该智能体的品牌色，
在任何状态下都留在对话的背后：对话为空、有消息、智能体工作中、需要登录和出错时都是如此。没有已知品牌色的智能体使用中性灰。
列表、历史记录和自定义智能体的设置界面不显示它。对话为空时，面板只显示一句话**您可以提问或描述要做的修改。**输入框上方出现命令列表、确认或修改的文件时，这句话会让出位置。
输入消息后按 **Enter** 或选择**发送**，
**Shift+Enter** 换行。**停止**可结束当前回复，**新对话**会打开新的会话。
用状态栏右端的按钮打开或关闭面板。面板位于编辑器右侧，拖动它的边缘可以调整宽度。

智能体未运行时，对话中会显示**发送消息即可重新连接**和**重新连接**按钮。如果智能体程序退出或无法启动，
对话中会显示**无法连接**该智能体、一条简短的原因和**重新连接**按钮，完整的文字在**显示详情**下，
将鼠标悬停在状态点上也可查看原因。此时发送下一条消息，会先重新启动智能体，再发送消息。
如果智能体在对话仍显示之前的内容时重新启动，对话中会加上一条说明：智能体开始了新对话，看不到上面的消息。

### 消息与命令

智能体尚未发出任何内容时、两次工具调用之间，以及回复过程中智能体暂时没有输出时，对话末尾会显示带动态省略号的
**思考中**。文本或工具调用一出现，它就会消失。智能体的思考内容仍使用原来的可折叠条目。思考内容作为最后一项仍在输出时，它的标题会代替该行显示带动态省略号的**思考中**，
结束后标题仍为**思考中**，不再带省略号。思考行位于排队的消息之上，队列始终排在最后。

智能体工作时输入框保持可用，占位文字为**排队发送后续消息…**。回复期间按 **Enter** 发送的消息会进入队列，
并在对话中显示为**已排队，将在本次回复结束后发送**，带有**停止并发送**和**移除**链接。
**停止并发送**会停止当前回复，等它结束后发送该消息。回复正常结束后，队列中的消息会按顺序逐条发送。**停止**结束回复并提示**回复已停止。**，
不发送任何消息，剩下的消息会显示为已暂停，每条带有**立即发送**链接。
开始新对话或切换智能体时，队列中的消息会被丢弃。

有详情的工具调用在图标前显示向右或向下的箭头。点击标题或图标可展开或收起详情。详情会显示每个修改文件的完整路径和它的**查看差异**按钮、
完整的命令和输出的末尾部分，输出较长时会标明**最后 4 行**，差异多于五处时会说明另有多少处未显示。

智能体提供命令时，输入框的占位文字会提示 `/`。在输入框开头输入 `/`，输入框上方会列出匹配的命令，以输入内容开头的命令排在前面。
列表是高度有限、可滚动的卡片，每个命令占一行，点击行内任何位置都可选中，行中显示命令名，下方用淡色文字显示完整的说明。
列表打开时和输入内容变化时，第一个匹配项会高亮。列表显示期间，**上**和**下**键移动高亮并在两端循环，高亮行始终保持在可见范围内。
**Tab** 或 **Enter** 会把输入框内容替换为 `/` 加高亮的命令名和一个空格，与点击该行相同，**Enter** 不会发送消息。
**Escape** 会关闭列表，直到您修改输入内容。列表隐藏时，**Enter** 发送消息。匹配的命令多于列出的数量时，列表末尾会提示**输入更多内容以缩小范围**。

### 图片

智能体在消息或工具调用中发送的图片会按到达的顺序显示在对话中，位于前后文字之间，加载历史对话时也一样。
工具调用的图片显示在工具行下方。PNG、JPEG、GIF、WebP 和 SVG 图片按原始大小显示，超过面板宽度时会缩小。
其他类型以及超过 3 MB（SVG 为 2 MB）的图片会改为一行淡色文字，例如**未显示图片：文件过大**。
Winc 以名称保存图片，页面只引用该名称。一个对话最多保存 32 MB 图片，放不下新图片时会丢弃最早的图片，
它们显示为**未显示图片：已达图片总量上限**。开始新对话、切换智能体，以及没有任何消息或工具调用再显示图片时，图片也会被释放。

智能体声明支持图片时，**发送**旁的下拉框左侧会出现添加图片按钮。添加图片有四种方式。把剪贴板中的图片粘贴到输入框。
把图片文件从文件管理器或文件树拖到输入框。点击添加图片按钮，在文件选择窗口中选择 PNG、JPEG、GIF 和 WebP 文件，可一次选多个。
或者在文件树中右键点击图片文件或它的标签页，选择**添加到智能体对话**。
支持不超过 3 MB 的 PNG、JPEG、GIF 和 WebP 文件，一条消息最多 5 张。不是这些类型的图片或超过 3 MB 的文件会得到一条简短提示，
其余文件仍会添加。输入框上方会显示带移除按钮的缩略图。
**发送**会把文字和图片一起发出，只有图片也可以发送。排队消息中的图片显示在排队卡片上，您发送的图片会显示在对话中该消息内，位于文字下方。
不支持图片的智能体没有添加图片按钮，菜单项会用提示说明。

### 历史记录

顶部栏的历史按钮（智能体就绪且空闲时可用）会用标题**历史对话**、**返回对话**按钮以及当前智能体和当前文件夹的历史对话替换聊天区，
按时间从新到旧排列，并按本地日历日期分在**今天**、**昨天**和**更早**下。每条完整显示标题，较长时换行，下方用淡色文字显示相对时间，
当前打开的对话标有**当前对话**。没有对话时，视图会说明此智能体在此文件夹中还没有历史对话。智能体支持列出会话时，列表由智能体提供。否则列表是由本插件开始的对话，每个智能体最多 50 条，
连同编号、标题、时间、智能体和文件夹一起保存在 `.winc-agents` 文件夹中。标题取自智能体，或取第一条消息。

选择一条对话即可加载。支持加载会话的智能体会把消息重放到聊天区，重放结束后会出现一条带有标题的淡色分隔线**已恢复：**。
插件附加在每条消息后的上下文块不会出现在重放的文本中。只支持恢复会话的智能体会继续该对话，
但不显示之前的消息，并给出说明。两者都不支持时，视图会显示第一条消息、一条说明（告知此智能体无法恢复对话）和**返回历史记录**按钮。
如果智能体无法打开该对话，聊天区会清空并提示**无法重新打开此对话，已改为开始新对话。**
重放时报告的文件修改会显示在工具调用上，但不会加入对话下方的修改列表。**新对话**始终打开全新的会话。

### SSH 工作区

工作区是 SSH 主机上的文件夹时，智能体会在该主机的该文件夹中运行，因此能看到那里的项目文件和工具。插件按 Winc 显示的写法
（`~/.ssh/config` 中的条目或 `user@host`，可带 `:端口`）启动本机的 `ssh` 程序。它从不询问密码或主机密钥，
并在您的设置没有启用连接共享时，复用 Winc 为该文件夹保持的连接。启动期间面板会显示**正在连接**该主机。
主机必须运行 Linux 或 macOS。对于 Windows 主机，面板会说明智能体无法在其上运行。

智能体安装在主机上的 `~/.cache/winc-agent/agents` 中，每个版本只安装一次。注册表中的程序在那里用 `curl` 下载，
用 `sha256sum` 或 `shasum` 校验，用 `unzip` 或 `tar` 解压，并按 `uname` 报告的系统选择对应的构建。
以 npm 包形式提供的智能体在那里用 `npm` 安装，之后无需网络即可启动。自定义命令也在主机上运行。
API 密钥文件在本机读取，密钥通过连接的标准输入交给智能体，不出现在命令行中。主机上的程序按其登录 shell 的 `PATH` 查找。

智能体读取文件时使用主机上的文件，所以已打开文档中未保存的文本也会读到。Winc 只对本机的文件夹通过编辑器写入，
因此智能体请求写入主机上的文件会失败并返回错误，不会改动任何内容。自行修改主机上文件的智能体可以照常工作。
Winc 只列出本机文件的修改，所以对于主机，插件根据智能体在工具调用中报告的差异自行维护修改列表。
**查看差异**会把已报告的文本与主机上的文件比较。**保留**会移除一行。**拒绝**只会在新建的文件自创建后没有变化时，用主机上的 `rm` 删除它。
它无法把已编辑文件之前的文本写回，所以对这类文件，**拒绝**会显示错误，并保留文件和这一行。智能体的命令在终端标签页中运行，标签页启动 `ssh`，
并在主机上的该文件夹中执行命令。如果与主机的连接断开或停滞，智能体会结束，聊天区会显示错误和**重新连接**按钮。

### 智能体与登录

登录由智能体负责。智能体启动后，可能列出登录方式。此时对话中会显示标题**登录**该智能体、一行说明和以按钮显示的登录方式，
输入框的占位文字和状态点都会说明登录后即可开始对话。

- 智能体方式（例如用 ChatGPT 或 Google 账号登录）由智能体自己发起，通常在浏览器中完成。请等待它结束。
- 终端方式会显示完整命令。选择**在终端中运行**，即可在 Winc 终端中运行它。命令结束后，插件会重新启动
  智能体。运行期间，对话中会提示在终端中完成登录。如果终端无法打开，错误会显示在对话中。

| 智能体 | 启动方式 | 订阅 | API 计费 |
| ------ | -------- | ---- | -------- |
| Claude Code | 智能体列表中的程序。系统（例如 Windows）没有对应程序时使用 npm 包 | Claude 登录方式 | Anthropic Console 方式，或 Anthropic API 密钥文件 |
| Codex | npm 包 | ChatGPT 方式 | OpenAI API 密钥文件和 API 密钥方式 |
| Gemini CLI | npm 包 | Google 登录方式 | Gemini API 密钥文件和 API 密钥方式 |
| 注册表中的其他智能体 | 注册表中的程序或 npm 包 | 智能体自己的登录方式 | 由智能体决定 |
| 自定义 | 在面板中保存的命令 | 由智能体决定 | 由智能体决定 |

#### 自定义智能体

选择**自定义**可运行您自己的命令。它必须在标准输入和输出上使用 Agent Client Protocol。尚未保存命令时，列表会提供**设置自定义智能体…**，面板会
显示设置界面，其中有**命令**输入框、**参数**输入框以及说明每行一个参数、命令必须支持 ACP 的提示。命令为空时，启动智能体的**保存并连接**按钮保持变灰。保存命令前，输入框保持禁用。
命令和参数保存在插件文件夹内的 `.winc-agents` 文件夹中。保存命令后，对话中会以淡色一行显示该命令，未运行的对话还会在旁边显示一个编辑按钮，点击即可回到设置界面。
列表中的自定义条目对已保存的命令提供**编辑命令**按钮，智能体运行时也可使用。此时保存新命令会重新连接智能体并结束当前对话（界面中有相应提示），**取消**可离开设置界面。

列表包含注册表中以程序或 npm 包形式提供的所有智能体（标记为旧版的条目除外）。
热门智能体排在前面，其余按名称的字母顺序排列。**自定义**固定在列表下方，搜索或滚动时始终可见。
需要 `uvx` 的智能体（如 fast-agent 和 minion-code）不在列表中。插件在自己的文件夹中保存最近一次的注册表，
因此列表可立即显示并可离线使用，并在后台重新加载注册表和图标。没有注册表且没有网络时，列表只有
Claude Code、Codex、Gemini CLI 和自定义。

#### API 密钥

插件不会保存密钥。请在设置中选择一个仅包含密钥的文件。每次启动智能体时，插件读取该文件，并通过智能体进程的
环境变量交给它：Claude Code 用 `ANTHROPIC_API_KEY`，Codex 用 `CODEX_API_KEY`，Gemini CLI 用
`GEMINI_API_KEY`。没有为 Claude Code 设置密钥文件时，`ANTHROPIC_API_KEY` 会被设为空，因此环境中残留的密钥
不会被误用。代码插件无法读取标记为机密的插件设置，所以密钥从文件中读取。

### 安装智能体

插件会在后台从 `cdn.agentclientprotocol.com` 加载智能体列表（每天最多一次），并把各智能体的图标下载到
`.winc-agents` 内的 `icons` 文件夹。首次启动以程序形式提供的智能体时，插件用 `curl` 下载程序，用 `shasum`、`sha256sum` 或 `certutil` 按列表中的 SHA-256 校验，再用 `tar` 解压。
程序、列表和插件记住的选择都保存在插件文件夹内的 `.winc-agents` 文件夹中。插件更新会替换插件文件夹，
因此下次启动时可能会重新下载。以 npm 包形式提供的智能体会在首次启动时用 `npm install` 安装到 `.winc-agents` 内各自的文件夹，
下载期间面板会给出提示。之后它们直接从该文件夹启动，不使用 `npx`，也不需要网络，新版本会替换旧版本。

### 模型与模式

**发送**旁的紧凑下拉框按模型、思考强度、模式的顺序设置智能体提供的选项。它们在行的左侧组成一组，**发送**（回复期间为**停止**）位于右端。
每个下拉框只显示当前值，并完整保留智能体给出的名称，将鼠标悬停其上可查看名称和当前值，例如“Mode: Manual”。菜单向上展开。
智能体没有提供某项可选内容时，对应的下拉框不会显示。面板较窄时这一行可能换行。
智能体拒绝更改时，对话中会说明哪项设置失败。插件会分别记住每个智能体的设置，并在下次会话以及加载历史对话时应用。

### 权限与文件修改

智能体请求权限时，会出现一张卡片，询问是否**允许**智能体执行工具调用所说的操作，例如编辑文件。对于编辑，卡片会列出每个文件及其增删行数，
并提供**预览修改**按钮，它打开的是工具调用给出的文本，而不是磁盘上的文件。**允许一次**是主按钮，**拒绝**紧随其后，
允许整个会话的选项是下方的一个链接，沿用智能体自己的措辞。插件不认识的选项类型保留智能体的标签和中性外观。
请求等待期间，状态点会提示正在等待您的批准。

智能体通过 Winc 在本机的文件夹中写入文件时，编辑器会立即保存，每次写入都可单独撤销。缺少的文件和文件夹会自动创建。
有些智能体会自行写入文件，并在工具调用中报告差异。这两类修改都会列在对话下方。只有一个文件时，它占一行，显示名称、增删行数和**查看差异**、**保留**、**拒绝**按钮。
多个文件时显示**已修改 N 个文件**，点击后展开，每个文件一行，名称相同的文件会显示足够的路径以便区分。
修改属于文件夹中的文件，所以开始新对话、打开历史对话或切换智能体时列表仍会保留，更换文件夹时才会清空。工具差异在工具调用结束时才计入，
所以等待权限的文件或被拒绝的修改不会列出。插件把工具差异中的文本当作文件的一部分，而不是整个文件。

智能体通过自己的 Shell 命令（如 `sed -i`）修改文件时，如果没有报告差异，插件就无法跟踪这些修改。

- **查看差异**会在标签页中并排显示智能体首次修改该文件之前的文本和现在的文本。对于智能体创建的文件，左侧为空。对于仅通过工具差异记录的修改，之前的文本由在当前文本中撤销已报告的修改得出，
  对不上时标签页改为显示已报告的文本。
- **保留**会接受该文件，并将它从列表中移除。
- **拒绝**会把文件恢复为智能体修改前的样子。智能体创建的文件会被移到废纸篓，没有可用的废纸篓命令时会直接删除。
  对于仅通过工具差异记录的修改，插件在当前文本中撤销已报告的修改来得出之前的文本。如果某项修改与文本对不上，
  或新建文件的磁盘内容与未保存的文本不同，插件会保留文件并提示您。
- **全部保留**和**全部拒绝**位于多个文件的行下方，会对列表中的每个文件执行同样的操作。**全部拒绝**会先在列表中询问是否拒绝对这些文件的修改。
  拒绝不会覆盖之后的修改：Winc 记录的文件如果其文本与智能体最后通过插件写入的内容不再一致，文件会保持原样并给出提示。

通过插件发出的文件读写请求仅限于工作区内的文件，读取时可以看到已打开文档中未保存的文本。每条消息还会
告诉智能体当前文件和选区范围，但不包含文件内容。

### 终端

智能体通过插件发出的命令在 Winc 终端中运行。每条命令会在终端面板中打开一个标签页，位于您当前所在标签页之后，
对话中的工具调用会显示该命令和输出的末尾部分。智能体可以读取输出、等待命令结束、停止命令并释放终端。
智能体不再需要的终端会在对话结束时释放。仍在运行的命令此时会停止，标签页保持打开。

智能体的命令行在工作区文件夹或其内部的文件夹中，通过 `sh -c` 运行，Windows 上通过 PowerShell 运行。
Winc 不允许命令设置 `PATH` 或 `HOME`，因此插件会从智能体请求的变量中去掉这两个。需要开启 Winc 的终端模块。
如果无法打开终端，错误会显示在对话中，智能体也会收到错误。

对于 SSH 主机上的文件夹，Winc 只能在本机打开终端。该终端会运行 `ssh` 和命令，因此命令在主机上的该文件夹中运行，标签页显示其输出。

### 设置

| 设置 | 含义 |
| ---- | ---- |
| Anthropic API 密钥文件 | 供 Claude Code 使用的 Anthropic API 密钥文件。 |
| OpenAI API 密钥文件 | 供 Codex 使用的 OpenAI API 密钥文件。 |
| Gemini API 密钥文件 | 供 Gemini CLI 使用的 Gemini API 密钥文件。 |

### 运行环境

- `PATH` 中有 `curl` 和 `tar`，以及用于校验下载内容的 `shasum`、`sha256sum` 或 `certutil`。
  macOS、Windows 10 及更高版本和大多数 Linux 系统都已自带。
- Codex、Gemini CLI，以及没有下载包的系统上的 Claude Code，需要带有 `npm` 的 Node.js。
  请从 [nodejs.org](https://nodejs.org/en/download) 安装。
- 需要工作区文件夹，位于本机或 SSH 主机上均可。主机需要 Linux 或 macOS，并带有 `sh`、用于下载智能体的 `curl` 以及
  `tar` 或 `unzip`，以及用于 npm 包形式智能体的 `npm`。使用主机时，本机需要 `ssh`。
- 需要 Winc 的终端模块，用于智能体的命令和登录命令。
- 可点击的行需要报告能力修订号 35 的 Winc，命令列表和智能体列表的按键需要 36，粘贴和拖放图片以及文件选择窗口需要 37。
  更旧的 Winc 中，命令列表使用链接，智能体列表使用按钮，没有按键，添加图片用输入路径的对话框代替文件选择窗口，也不能粘贴或拖放。

插件自己启动智能体程序和 `npm`，因此会请求启动程序的权限。它还会请求修改工作区内文件的权限。
智能体会以您的账号运行命令并修改文件，请只连接您信任的智能体。您输入的内容和智能体读取的文件会发送到该智能体的服务。

插件以原生程序 `.winc-bin/winc-agent`（Windows 上为 `.exe`）的形式在插件文件夹中运行。如需自行构建，
请运行 `cargo build --release`，再将 `target/release` 中的 `winc-agent` 复制到 `.winc-bin`。
