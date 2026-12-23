# MemeDesk v0.1.0

**MemeDesk** is a lightweight, zero-model local desktop panel and 1-click MCP configurator built around [`qntx/meme`](https://github.com/qntx/meme) (a Rust port of [`tobi/qmd`](https://github.com/tobi/qmd)). It skips bulky local AI/vector downloads altogether and focuses on two reliable everyday tasks: **exact BM25 content search** inside local notes and code, and **1-click MCP setup** so the AI tool you already use can read those files for you.

---

## Practical Use Cases

- **Finding a forgotten term, config key, or error line in local Markdown/code**: Point MemeDesk at your folders and get matching file paths, line numbers, and highlighted context instantly. Queries with no match return `0` hits instead of fabricating unrelated suggestions.
- **Browsing mixed notes and source repos without opening a heavy IDE**: Index Markdown and code extensions (e.g. `**/*.{md,rs,ts,py}`) while keeping every original file untouched in place. Includes Ctrl+F-style in-file `1 / N` **Prev / Next** jumping, line wrap, Raw / Rendered Markdown toggle, and one-click URI copy.
- **Letting your AI look up local notes instead of copy-pasting**: Generate or merge clean MCP configs for **Cursor**, **Claude Desktop**, and **Antigravity** (`~/.gemini/config/mcp_config.json`) with initial `.json.bak` backups preserved, plus one-click copyable JSON snippets (works with DeepSeek API setups inside MCP clients such as Cherry Studio, Cursor, or Cline) and sample prompts.

---

## Scope & Limitations

- **No built-in local AI or vector models**: For natural-language lookup by meaning, connect your preferred AI tool via MCP.
- **Plain-text notes & code only**: Defaults to `.md` files; source files require a glob filter mask. Word (`.docx`), PDF, images, and scans are not directly parsed yet.
- **Local-only security & privacy**: Serves strictly on `127.0.0.1` with `Host` / `Origin` (including `null` origin) checks, CSP/security headers, index-name traversal validation, mutex-guarded index writes, ANSI-cleaned SSE logs, and HTTPS + SHA-256 verification for optional engine downloads. Pure BM25 stays completely offline with zero telemetry; when connected to a cloud AI via MCP, retrieved excerpts are sent with your chat to that provider.

---

## Download & Quickstart (Windows x64)

1. Download **`MemeDesk-win64-portable.zip`** from the Assets section below and extract it anywhere.
   Package contents:
   - `meme-desk.exe` — Single-binary local WebUI server (embedded UI assets)
   - `bin/meme.exe` — Bundled `qntx/meme` core search engine (`v1.0.0`)
   - `README.md` — User guide
   - `LICENSE-meme-MIT.txt`, `LICENSE-meme-APACHE.txt`, `LICENSE-meme-UPSTREAM.txt` — Open-source license texts
2. Double-click **`meme-desk.exe`** to open `http://127.0.0.1:8182`.
3. Add a folder under **Collections & Index**, run a keyword search in **Search & Preview**, and optionally open **AI MCP Setup** to connect your AI tool.

### Integrity Verification (SHA-256)

```powershell
Get-FileHash .\MemeDesk-win64-portable.zip -Algorithm SHA256
```

Expected SHA-256 for `MemeDesk-win64-portable.zip`:
```text
2AED2C23F5F8C32D3234B9BCB9D97AD4ACC5D6BECC797F0D49F29B6861100388
```

### Windows Notes

- **SmartScreen**: As an unsigned binary, first launch may trigger Windows Defender SmartScreen. Verify the SHA-256 hash above, then click **More info** -> **Run anyway**.
- **Agent Skill symlink privilege (`os error 1314`)**: On Windows without Developer Mode or Administrator privileges, creating the `~/.claude/skills/meme` symlink may fail while `~/.agents/skills/meme` is already written; MemeDesk surfaces clear guidance if that occurs.

---

## Acknowledgements & License

- Built around [`qntx/meme`](https://github.com/qntx/meme) (MIT OR Apache-2.0), upstreamed from [`tobi/qmd`](https://github.com/tobi/qmd) (MIT License).
- MemeDesk is dual-licensed under **MIT OR Apache-2.0**.
