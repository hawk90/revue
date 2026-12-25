# tree-sitter-revue-css

Tree-sitter grammar for Revue CSS - the styling language for the Revue TUI framework.

## Features

- Full CSS3 syntax support
- CSS custom properties (`--var-name`)
- `var()` function with fallback values
- Keyframe animations
- Media queries
- Pseudo-classes and pseudo-elements
- Complex selectors (combinators, attribute selectors)

## Installation

The repository has the grammar and its queries, but not `package.json` or the
generated `src/parser.c` ([#2059](https://github.com/hawk90/revue/issues/2059)). Generate the parser with the
[tree-sitter CLI](https://tree-sitter.github.io/tree-sitter/) first; the editor
setups below need it.

### Neovim

Add to your tree-sitter configuration:

```lua
local parser_config = require("nvim-treesitter.parsers").get_parser_configs()

parser_config.revue_css = {
  install_info = {
    url = "https://github.com/hawk90/revue",
    location = "tree-sitter-revue-css",
    files = {"src/parser.c"},
  },
  filetype = "css",
}
```

### Helix

Add to `languages.toml`:

```toml
[[language]]
name = "revue-css"
scope = "source.revue-css"
file-types = ["css"]
roots = []

[language.grammar]
name = "revue_css"
source = { git = "https://github.com/hawk90/revue", subdir = "tree-sitter-revue-css" }
```

### VS Code

There is no extension to install. [`extensions/vscode`](../extensions/vscode) has a
TextMate grammar and snippets, without the manifest VS Code needs ([#2059](https://github.com/hawk90/revue/issues/2059)).

## Usage

```bash
# Generate parser
tree-sitter generate

# Run tests
tree-sitter test

# Parse a file
tree-sitter parse example.css
```

## Syntax Highlighting

The grammar includes highlight queries for:

| Node | Highlight Group |
|------|-----------------|
| `.class` | `@attribute` |
| `#id` | `@label` |
| `property` | `@property` |
| `--variable` | `@variable.parameter` |
| `#hex` | `@constant.numeric` |
| `"string"` | `@string` |
| `123px` | `@number` |
| `rgb()` | `@function` |
| `@keyframes` | `@keyword` |

## Example

```css
/* Revue CSS example */
:root {
  --primary: #bd93f9;
  --bg: #282a36;
}

.button {
  color: var(--primary);
  background: var(--bg);
  transition: all 0.3s ease;
}

.button:hover {
  background: #44475a;
}

@keyframes pulse {
  0% { opacity: 1; }
  50% { opacity: 0.5; }
  100% { opacity: 1; }
}
```

## License

MIT
