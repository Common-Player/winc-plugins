# SQLite Viewer

Browse SQLite databases in Winc without changing them. Once approved, the plugin opens
`*.db`, `*.sqlite` and `*.sqlite3` files. Use **Open With** to open such a file another way.
A file that does not start with the SQLite 3 header shows a message instead of a table.

The manifest requires Winc `>=0.3.602`.

## Requirements

The plugin runs the native program `.winc-bin/winc-sqlite-viewer` (`winc-sqlite-viewer.exe`
on Windows) on the computer running Winc. SQLite is built into the program, so nothing else
needs to be installed. For an SSH project, Winc copies the database to this computer first.

## Browsing

Pick a table or view from the **Table** list. The **Data** tab shows its rows a page at a time.
**Previous** and **Next** move between pages and the line between them counts the rows.

- **Sort by** orders the rows by one column, ascending or descending.
- **Filter** keeps the rows where any text column contains the typed text. Press Enter to
  apply it. `%` and `_` match themselves. Case is ignored for ASCII letters only.
- `NULL` stands for a missing value. A blob shows its size instead of its bytes.

The **Structure** tab lists the columns with their type, not null flag, default value and
position in the primary key, then the indexes and the `CREATE` statements of the table,
its indexes and triggers.

## Read-only access

The database is opened with SQLite's read-only flag and `PRAGMA query_only`, so the plugin
cannot write to it. A database in WAL mode that no program has open is read without locks,
so SQLite creates no `-wal` or `-shm` file beside it. A database another program is using
is read with the usual shared locks and shows that program's committed changes on the next
page, sort or filter.

## Limits

- The **Table** list holds the first 1,000 tables and views by name.
- Data pages show up to 100 rows and the first 256 columns, and at most 10,000 cells.
  A wider table shows fewer rows per page. **Sort by** lists the shown columns. The filter
  searches every text column, shown or not.
- A value shows at most 2,000 characters. When a page holds a lot of text, long values are
  shortened further so the page stays under Winc's text limit. Shortened values end with `…`.
- Row counts stop at 1,000,000 and show `1000000+` beyond that.
- Sorting or filtering a very large table reads the whole table, which can take a while.

## 中文

在 Winc 中浏览 SQLite 数据库，不会修改数据库。授权后，插件会打开 `*.db`、`*.sqlite` 和
`*.sqlite3` 文件。如需用其他方式打开，请使用**打开方式**。如果文件开头不是 SQLite 3
文件头，页面会显示提示，不显示表格。

插件清单要求 Winc 版本为 `>=0.3.602`。

### 安装要求

插件在运行 Winc 的计算机上运行原生程序 `.winc-bin/winc-sqlite-viewer`（Windows 上为
`winc-sqlite-viewer.exe`）。程序内置 SQLite，无需另外安装。通过 SSH 打开项目时，Winc 会先把
数据库复制到本机。

### 浏览

在**表**列表中选择表或视图。**数据**标签页分页显示其中的行。**上一页**和**下一页**用于翻页，
两者之间显示当前行号和总行数。

- **排序**按一列升序或降序排列。
- **筛选**只保留任一文本列包含所输入文字的行，按 Enter 应用。`%` 和 `_` 按原字符匹配。
  仅 ASCII 字母不区分大小写。
- `NULL` 表示空值。BLOB 显示大小，不显示内容。

**结构**标签页列出各列的类型、是否非空、默认值和在主键中的位置，然后列出索引，以及表、
索引和触发器的 `CREATE` 语句。

### 只读访问

插件使用 SQLite 的只读标志和 `PRAGMA query_only` 打开数据库，无法写入。对于没有其他程序
打开的 WAL 模式数据库，插件不加锁读取，SQLite 不会在旁边创建 `-wal` 或 `-shm` 文件。
对于其他程序正在使用的数据库，插件按常规共享锁读取，翻页、排序或筛选时会显示该程序已提交
的更改。

### 限制

- **表**列表最多按名称显示前 1,000 个表和视图。
- 每页数据最多显示 100 行、前 256 列，共不超过 10,000 个单元格。列数较多时，每页显示的行数
  会减少。**排序**只能选择显示的列，筛选会查找所有文本列，包括未显示的列。
- 每个值最多显示 2,000 个字符。页面文字较多时，较长的值会进一步缩短，使页面不超过 Winc
  的文字上限。被缩短的值以 `…` 结尾。
- 行数最多统计到 1,000,000，超过时显示 `1000000+`。
- 对很大的表排序或筛选需要读取整张表，可能需要一些时间。
