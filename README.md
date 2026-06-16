# mcp-grimoire

A [Zed](https://zed.dev) extension that connects `mcp-grimoire-server` as a context server,
giving Zed's AI assistant access to your project's indexed documentation.

## Installation

Open Zed → `zed: install extension` → search for **MCP Grimoire**.

## Prerequisites

- [Ollama](https://ollama.com) running locally with `nomic-embed-text` pulled:

  ```sh
  ollama pull nomic-embed-text
  ollama serve
  ```

- `mcp-grimoire-server` — installed automatically from GitHub Releases, or manually:

  ```sh
  brew install mcp-grimoire-server
  ```

## How it works

1. On project open, the extension looks for `.mcp-grimoire.yml` at the project root.
2. If found, it starts `mcp-grimoire-server serve --stdio --config <project>/.mcp-grimoire.yml` automatically.
3. If not found, it reads settings from Zed, writes a generated config to its work directory, and points the server at that file instead.

## Configuration

### Option A — `.mcp-grimoire.yml` (recommended)

Place a `.mcp-grimoire.yml` at your project root. No Zed settings needed.

```yaml
paths:
  - doc/

ollama:
  host: http://localhost:11434
  model: nomic-embed-text

search:
  top_k: 5
```

Index your docs once:

```sh
mcp-grimoire-server index doc/ --config .mcp-grimoire.yml
```

### Option B — inline Zed settings

In your project's Zed settings (`zed: open project settings`):

```json
{
  "context_servers": {
    "mcp-grimoire": {
      "settings": {
        "paths": ["doc/"],
        "ollama_host": "http://localhost:11434",
        "ollama_model": "nomic-embed-text",
        "top_k": 5
      }
    }
  }
}
```

## Development

Requires: [mise](https://mise.jdx.dev) (installs the Rust toolchain) and the
`wasm32-wasip1` target, which `rustup` must add separately:

```sh
rustup target add wasm32-wasip1
mise dev:check    # clippy + tests (run after every change)
mise dev:build    # WASM build
mise dev:format   # cargo fmt
mise dev:doc      # generate and open API docs
```

## License

MIT
