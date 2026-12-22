# MemeDesk v0.1.0

**MemeDesk** is a single-binary local desktop control panel and 1-click MCP configurator built around the open-source search engine [`qntx/meme`](https://github.com/qntx/meme) (a Rust port of [`tobi/qmd`](https://github.com/tobi/qmd)). It delivers **zero-model local keyword search** out of the box and turns any local notes or code folder into a **1-click AI knowledge base via MCP**—no Python, Node.js, or manual CLI setup required.

---

## Key Capabilities

### Zero-Model Primary Path: BM25 Search + 1-Click AI (MCP)
- **BM25 Full-Text Search (Default)**: Instant lookup of exact terms, symbols, and error messages with zero GGUF model downloads required.
- **AI-Powered Semantic Lookup via MCP (Recommended)**: Automatically detects **Cursor**, **Claude Desktop**, and **Antigravity** (`~/.gemini/config/mcp_config.json`), creates atomic `.json.bak` backups before merging `meme` (`stdio` or persistent `HTTP`), forwards custom `--index` names, provides copyable JSON snippets (compatible with DeepSeek API setups inside MCP clients such as Cherry Studio, Cursor, or Cline), and includes ready-to-copy sample prompts.
- **Line-Accurate Document Viewer & In-File Navigation**: Displays full files with preserved line numbers, clickable match highlights, internal scrolling, and Ctrl+F-style `1 / N` **Prev / Next** navigation (`Ctrl+F` / `F3`) across Raw Source and Rendered Markdown views, plus one-click URI copying.

### Visual Collection & Index Lifecycle Management
- Index local Markdown or multi-language source folders (`**/*.{md,rs,ts,py}` glob masks) while keeping original files completely untouched in place.
- Monitor core index stats (`Files`, `Index Size`, `Collections`) and active database paths, run incremental scans (`update`) and cache compaction (`cleanup`) with live SSE logs, and safely clear active index databases (`.sqlite*`) while preserving registered collection configs (`.yml`) and cached GGUF models.

### Advanced / Offline Mode (Full `qntx/meme` Power Preserved)
- Local semantic modes (`vsearch`, `query_fast`, `query`), model pulls (`pull`), and vector embedding (`embed`) remain fully available inside collapsible **Advanced / Offline** sections across Search, Collections, and Environment settings—paired with clear hardware and CPU-latency guidance (`~2 GB` models; CPU reranking of ~22 chunks takes ~100s, so local vectors are recommended mainly for strictly offline docs, GPU acceleration, or very large vaults).
- Includes `HF_ENDPOINT=https://hf-mirror.com` (enabled by default), `MEME_FORCE_CPU=1`, and `meme doctor` diagnostics with plain-language CPU-only guidance.

---

## Download & Quickstart (Windows x64)

1. Download **`MemeDesk-win64-portable.zip`** from the Assets section below and extract it to any folder.
   Package contents:
   - `meme-desk.exe` — Single-binary local WebUI server (embedded UI assets)
   - `bin/meme.exe` — Bundled `qntx/meme` core search engine (`v1.0.0`)
   - `README.md` — Detailed user guide
   - `LICENSE-meme-MIT.txt`, `LICENSE-meme-APACHE.txt`, `LICENSE-meme-UPSTREAM.txt` — Full open-source license texts
2. Double-click **`meme-desk.exe`**. Your default browser will open `http://127.0.0.1:8182`.
3. Add a local folder under **Collections & Index**, verify instant **BM25** lookup in **Search & Preview**, then open **1-Click AI (MCP)** to connect your AI tool for natural-language semantic search.

### Integrity Verification (SHA-256)

Verify the downloaded archive in PowerShell:

```powershell
Get-FileHash .\MemeDesk-win64-portable.zip -Algorithm SHA256
```

Expected SHA-256 for `MemeDesk-win64-portable.zip`:
```text
77874E4EDC0BCAEBADC39127D94941D2376DB8DCACEC14A76CE2A6D99CECBCE9
```

---

## Notes & Scope

- **Windows SmartScreen**: As an unsigned open-source binary, running `meme-desk.exe` for the first time may show a Windows Defender SmartScreen prompt. After verifying the SHA-256 hash above, click **More info** -> **Run anyway**.
- **Supported File Types**: Defaults to `.md` files; source repositories require a glob filter mask (such as `**/*.{md,rs,ts,py}`). Word (`.docx`), PDF, images, and scans are not directly parsed yet.
- **Privacy & Network Boundaries**: BM25 indexing and search run exclusively on `127.0.0.1` with zero telemetry or background uploads, and original files are never modified. Cloud AI tools connected via MCP receive retrieved excerpts with your chat prompt; keep sensitive files on local BM25 or optional offline vectors.

---

## Acknowledgements & License

- Built around [`qntx/meme`](https://github.com/qntx/meme) (dual-licensed under MIT OR Apache-2.0), upstreamed from [`tobi/qmd`](https://github.com/tobi/qmd) (MIT License).
- MemeDesk itself is dual-licensed under **MIT OR Apache-2.0**.
