# TeaCSS Language Server for Zed

This [Zed](https://zed.dev) extension connects Zed to the TeaCSS language server. The server provides completions, hover information, color previews, semantic highlighting, diagnostics, code actions, and references for TeaCSS utilities.

The extension does not bundle the server. It runs `teacss lsp`, the `lsp` subcommand of the `teacss` binary from the `teacss` npm package.

| Field | Value |
| --- | --- |
| Extension ID | `teacss-lsp` |
| Language server name | `teacss` |
| Languages | HTML, Vue.js, Svelte, Astro, JavaScript, TypeScript, TSX, PHP, CSS, SCSS, Less, Markdown, and MDX |

## Install

The extension is not in the Zed extension registry yet. Install it as a dev extension:

1. If you installed an earlier dev extension with the ID `teacss`, uninstall it in Zed. Both extensions register the `teacss` language server.
2. Clone this repository.
3. In Zed, run `zed: install dev extension` from the command palette.
4. Select the cloned directory.

Zed compiles the extension when it installs it. Rust must be installed through `rustup`.

## Server binary

The extension uses the first `teacss` binary that it finds:

1. The project's `node_modules/.bin/teacss`. Install it with `npm install -D teacss`.
2. `teacss` on `PATH`.
3. The latest `@teacss/command-<platform>` package from npm. Zed's bundled npm installs it into the extension's working directory. The extension checks npm for a newer version once per Zed session.

The npm package exists for these platforms:

| OS | Architectures |
| --- | --- |
| macOS | arm64, x64 |
| Linux (glibc) | arm64, x64 |
| Windows | arm64, x64 |

Zed reports no difference between musl and glibc Linux, so the extension always downloads the glibc build. On Alpine and other musl systems, put `teacss` on `PATH`. No 32-bit x86 build exists.

To use a specific binary, set `lsp.teacss.binary.path` in Zed's settings.

## Settings

Put settings in Zed's `settings.json` under `lsp.teacss`. Zed sends the `settings` object to the server as the `teacss` configuration section. You can also set `root` in `initialization_options`.

```json
{
  "lsp": {
    "teacss": {
      "settings": { "colorPreview": true, "autocomplete": { "matchType": "fuzzy" } },
      "initialization_options": { "root": "apps/site" },
      "binary": { "path": "/usr/local/bin/teacss", "arguments": ["lsp"] }
    }
  }
}
```

| Key | Default | Description |
| --- | --- | --- |
| `root` | `null` | The directory to resolve the TeaCSS configuration from, or an array of directories. Paths are absolute or relative to the worktree. |
| `colorPreview` | `false` | Shows color swatches for color utilities. |
| `remToPxPreview` | `true` | Shows the px value next to rem values in hover. |
| `remToPxRatio` | `16` | The root font size for the rem-to-px conversion. Must be greater than 0. |
| `syntaxHighlight` | `true` | Turns on semantic highlighting. |
| `strictAnnotationMatch` | `false` | Limits highlighting and references to string literals, HTML tags, and `@apply`. |
| `unmatchedDiagnostics` | `true` | Reports unmatched tokens in class attributes and offers a quick fix. |
| `autocomplete.matchType` | `"prefix"` | The completion match mode: `"prefix"` or `"fuzzy"`. |
| `autocomplete.strict` | `false` | Limits completions to class attributes and styles. |
| `autocomplete.maxItems` | `1000` | The maximum number of completion items, from 0 to 10,000. |

## Semantic highlighting

Zed does not request semantic tokens by default. An extension cannot turn them on for languages that it does not define, so you turn them on in your own settings:

1. In `settings.json`, set `semantic_tokens` to `"combined"` for each language that you use. Zed then draws the server's tokens over its tree-sitter highlighting.
2. Optional: add `semantic_token_rules` that color tokens with the `teacss` modifier. Zed applies the first rule that matches, so the rules with a role modifier come first.
3. Run `editor: restart language server`.

```json
{
  "languages": {
    "HTML": { "semantic_tokens": "combined" },
    "Vue.js": { "semantic_tokens": "combined" },
    "Svelte": { "semantic_tokens": "combined" },
    "Astro": { "semantic_tokens": "combined" },
    "JavaScript": { "semantic_tokens": "combined" },
    "TypeScript": { "semantic_tokens": "combined" },
    "TSX": { "semantic_tokens": "combined" },
    "PHP": { "semantic_tokens": "combined" },
    "CSS": { "semantic_tokens": "combined" },
    "SCSS": { "semantic_tokens": "combined" },
    "Less": { "semantic_tokens": "combined" },
    "Markdown": { "semantic_tokens": "combined" },
    "MDX": { "semantic_tokens": "combined" }
  },
  "global_lsp_settings": {
    "semantic_token_rules": [
      { "token_type": "operator", "token_modifiers": ["teacss", "important"], "foreground_color": "#DFAE5E" },
      { "token_type": "operator", "token_modifiers": ["teacss", "variable"], "foreground_color": "#9A93B8" },
      { "token_type": "operator", "token_modifiers": ["teacss", "condition"], "foreground_color": "#F390B3" },
      { "token_type": "operator", "token_modifiers": ["teacss", "combinator"], "foreground_color": "#BDBDC2" },
      { "token_type": "operator", "token_modifiers": ["teacss", "bracket"], "foreground_color": "#C5B698" },
      { "token_type": "operator", "token_modifiers": ["teacss", "group"], "foreground_color": "#A1A1A7" },
      { "token_type": "operator", "token_modifiers": ["teacss"], "foreground_color": "#F390B3" },
      { "token_type": "keyword", "token_modifiers": ["teacss", "pseudoClass"], "foreground_color": "#67C7C9" },
      { "token_type": "keyword", "token_modifiers": ["teacss", "query"], "foreground_color": "#67C7C9" },
      { "token_type": "keyword", "token_modifiers": ["teacss"], "foreground_color": "#D2A3FF" },
      { "token_type": "type", "token_modifiers": ["teacss", "pseudoElement"], "foreground_color": "#67C7C9" },
      { "token_type": "type", "token_modifiers": ["teacss", "selector"], "foreground_color": "#67C7C9" },
      { "token_type": "type", "token_modifiers": ["teacss"], "foreground_color": "#67C7C9" },
      { "token_type": "property", "token_modifiers": ["teacss"], "foreground_color": "#AFCEF6" },
      { "token_type": "class", "token_modifiers": ["teacss"], "foreground_color": "#BFA3E6" },
      { "token_type": "number", "token_modifiers": ["teacss"], "foreground_color": "#D2A3FF" },
      { "token_type": "enumMember", "token_modifiers": ["teacss"], "foreground_color": "#D2A3FF" },
      { "token_type": "string", "token_modifiers": ["teacss"], "foreground_color": "#D2A3FF" }
    ]
  }
}
```

The colors above are for dark themes. Zed rules do not change with the theme. Without the rules, Zed colors each token by its type from the active theme.

## Development

The extension is written in Rust with `zed_extension_api` 0.7.0 and compiles to WebAssembly. It needs Rust 1.88 or later and the `wasm32-wasip2` target:

```bash
rustup target add wasm32-wasip2
```

Before you open a pull request, run these checks:

```bash
cargo fmt --check
```

```bash
cargo clippy --target wasm32-wasip2 --locked -- -D warnings
```

```bash
cargo build --target wasm32-wasip2 --locked --release
```

The extension version matches the `teacss` release version. To change it, update `version` in `extension.toml` and `Cargo.toml`, then run `cargo update --workspace` to update `Cargo.lock`.

## Publish to the Zed registry

Each release is a pull request to [zed-industries/extensions](https://github.com/zed-industries/extensions):

1. Install the release commit as a dev extension and test it in Zed.
2. Fork `zed-industries/extensions`.
3. Add this repository as the submodule `extensions/teacss-lsp`, checked out at the release commit.
4. Add this entry to `extensions.toml`:

   ```toml
   [teacss-lsp]
   submodule = "extensions/teacss-lsp"
   version = "0.10.16"
   ```

5. Run `pnpm sort-extensions`.
6. Open the pull request.

For later releases, update the submodule commit and `version` only. The Zed registry can fetch the submodule only while this repository is public.

## License

This extension is released under the MIT License. See [LICENSE](LICENSE).
