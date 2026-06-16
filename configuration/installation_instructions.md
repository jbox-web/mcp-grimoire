## mcp-grimoire

Indexes your project's Markdown documentation via [Ollama](https://ollama.com) embeddings and exposes search to Zed's AI assistant.

### Prerequisites

1. **Ollama** running locally with the embedding model:

   ```sh
   # macOS native (recommended — uses Metal GPU)
   brew install ollama
   ollama pull nomic-embed-text
   ollama serve

   # or via Docker
   docker run -d --name ollama -p 11434:11434 ollama/ollama
   docker exec ollama ollama pull nomic-embed-text
   ```

2. **mcp-grimoire-server** binary — installed automatically from GitHub Releases, or manually:

   ```sh
   brew install mcp-grimoire-server
   ```

### Configuration

**Option A — project has a `.mcp-grimoire.yml` file (recommended)**

The extension detects it automatically. No Zed settings needed.

**Option B — no `.mcp-grimoire.yml`**

Add to your project's Zed settings (`zed: open project settings`):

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

### Index your docs

```sh
mcp-grimoire-server index doc/ --config .mcp-grimoire.yml
```
