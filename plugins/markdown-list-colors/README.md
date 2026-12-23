# Markdown List Colors

[简体中文](README.zh-CN.md)

Choose separate colors for bullets and numbered markers in Winc's built-in Markdown source view. The plugin leaves file associations, native preview, text and other syntax colors alone.

## Requirements and use

Use a Winc build containing [Winc #1664](https://github.com/DEEIX-AI/Winc/pull/1664). The development build tested here reports 0.3.1030. The earlier release with that same version predates this API.

1. In Settings → Plugins, install the package for your platform and enable Markdown List Colors.
2. Review the permissions. Winc needs file access to send Markdown document events and process access to start the plugin. The plugin keeps open documents in memory, sends color ranges back to Winc and discards closed documents. It makes no file writes or network requests.
3. Open a Markdown file in source or split view. In the plugin settings, choose a theme color for **Unordered list markers** and **Ordered list markers**. The defaults are Keyword and Number. Choose **Off** for either group to keep its original highlighting.

The eight options use the active theme's existing syntax colors. Two options can look alike in some themes. Winc's `winc/setColors` accepts semantic token types only. It does not expose independent RGB values or a separate preview palette.

## Example

````markdown
- Draft
  + [ ] Review
  * Publish

1. Build
2. Test

12) Archive

---

```text
- Leave this code alone
1. Also code
```
````

Only list markers receive colors, including the delimiter in `12)`. The plugin uses CommonMark parsing, skips leading YAML metadata and respects code blocks, thematic breaks, quotes, indentation and paragraph continuation.

## Build from source

From the repository root, use stable Rust and Cargo on macOS, Linux or Windows.

```sh
cargo test --locked -p winc-markdown-list-colors
cargo run --locked --release -p winc-markdown-list-colors -- --selftest
winc plugin check plugins/markdown-list-colors
```

For a development install, copy the program from `target/release/` to `plugins/markdown-list-colors/.winc-bin/` (keep the `.exe` extension on Windows). Load the plugin folder as a development plugin. The native release workflow supplies binaries for catalog packages. A standalone local ZIP bundles the matching executable under `bin/` with a corresponding command and process permission.
