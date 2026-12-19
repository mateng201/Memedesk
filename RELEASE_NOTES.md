# MemeDesk v0.1.0

**MemeDesk** is a single-binary local desktop control panel and 1-click MCP configurator built around the open-source search engine [`qntx/meme`](https://github.com/qntx/meme) (a Rust port of [`tobi/qmd`](https://github.com/tobi/qmd)). It brings local document indexing, code search, and AI editor integration into an intuitive local WebUI—no Python, Node.js, or manual CLI configuration required.

---

## Key Capabilities

### Four Local Search Modes
- **BM25 Keyword Search (Zero-Model)**: Works out of the box with no GGUF model downloads required for instant lookup of exact terms, symbols, and error messages.
- **Vector Semantic Search (`vsearch`)**: Pure vector similarity search for natural-language queries once local embeddings are generated.
- **Fast Hybrid & Deep Hybrid Search**: Combines multi-line lexical queries (`lex:`) and vector similarity (`vec:`) via RRF fusion, with optional fast mode (`--no-rerank`) or deeper candidate reranking, plus bilingual/Chinese intent handling.

### Line-Accurate Document Viewer & In-File Navigation
- Displays full source files with preserved line numbers, clickable match highlights, and automatic internal scrolling without shifting the outer viewport.
- Built-in Ctrl+F-style in-document match navigator (`1 / N`, **Prev / Next**, `Ctrl+F` / `F3`) works across both **Raw Source** and **Rendered Markdown** views, alongside one-click URI copying.

### Visual Collection, Vector & Index Lifecycle Management
- Index any local Markdown or multi-language source folder (`**/*.{md,rs,ts,py}` glob masks) while keeping original files completely untouched in place.
- Stream live task logs (SSE) for incremental scanning (`update`), model downloads (`pull`), vector embedding (`embed`), and cache compaction (`cleanup`).
- Inspect active index database & model cache locations directly in the UI, and safely clear active index data (`.sqlite*`) while preserving registered collection paths (`.yml`) and downloaded GGUF models.

### 1-Click MCP Integration & Mirror Diagnostics
- Automatically detects **Cursor**, **Claude Desktop**, and **Antigravity** (`~/.gemini/config/mcp_config.json`) config files, writes atomic `.json.bak` backups before merging `meme` (`stdio` or persistent `HTTP`), and forwards custom `--index` names.
- Pre-configures `HF_ENDPOINT=https://hf-mirror.com`, provides a one-click `MEME_FORCE_CPU=1` toggle, and includes `meme doctor` system diagnostics.

---

## Download & Quickstart (Windows x64)

1. Download **`MemeDesk-win64-portable.zip`** from the Assets section below and extract it to any folder.
   Package contents:
   - `meme-desk.exe` — Single-binary local WebUI server (embedded UI assets)
   - `bin/meme.exe` — Bundled `qntx/meme` core search engine (`v1.0.0`)
   - `README.md` — Detailed user guide (with screenshots)
   - `LICENSE-meme-MIT.txt`, `LICENSE-meme-APACHE.txt`, `LICENSE-meme-UPSTREAM.txt` — Full open-source license texts
2. Double-click **`meme-desk.exe`**. Your default browser will open `http://127.0.0.1:8182`.
3. Open **Collections & Tasks**, add a local notes or code folder, then return to **Search & Preview** to search immediately.

### Integrity Verification (SHA-256)

Verify the downloaded archive in PowerShell:

```powershell
Get-FileHash .\MemeDesk-win64-portable.zip -Algorithm SHA256
```

Expected SHA-256 for `MemeDesk-win64-portable.zip`:
```text
744CC648FC019D64FE5B199DFA9BF291F9911E3FEA710BC47FB383C18A58AB3B
```

---

## Notes & Scope

- **Windows SmartScreen**: As an unsigned open-source binary, running `meme-desk.exe` for the first time may show a Windows Defender SmartScreen prompt. After verifying the SHA-256 hash above, click **More info** -> **Run anyway**.
- **Supported File Types**: Defaults to `.md` files; source repositories require a glob filter mask (such as `**/*.{md,rs,ts,py}`). Word (`.docx`), PDF, images, and scans are not directly parsed yet.
- **Privacy & Network Boundaries**: Indexing and local search run exclusively on `127.0.0.1` with zero telemetry or background uploads, and original files are never modified. Network access occurs only when downloading the engine or GGUF models; when connected to cloud AI tools via MCP, retrieved excerpts read by the AI are sent with your chat prompt to that AI provider.

---

## Acknowledgements & License

- Built around [`qntx/meme`](https://github.com/qntx/meme) (dual-licensed under MIT OR Apache-2.0), upstreamed from [`tobi/qmd`](https://github.com/tobi/qmd) (MIT License).
- MemeDesk itself is dual-licensed under **MIT OR Apache-2.0**.
