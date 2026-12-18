# MemeDesk v0.1.0 发行说明 (Release Notes)

**MemeDesk** 是围绕本地知识库引擎 [`qntx/meme`](https://github.com/qntx/meme) 打造的 Windows 单文件桌面控制面板：无需记忆命令行或配置 Python/Node.js 环境，解压双击即可在浏览器中管理本地笔记与代码索引，并一键接入主流 AI 编辑器。

---

## 核心亮点 (v0.1.0)

### 1. 四种本地检索模式 + 中文语义扩展
- **BM25 极速检索**：无需下载任何 AI 模型，开箱即可毫秒级精准查找术语、函数符号与报错原文。
- **纯语义向量 / 快速混合 / 混合精排**：区分纯向量语义检索（`vsearch`）、无深度重排的快速混合与候选池重排模式；对中文高频场景采用多行 `lex:` 独立融合，避免传统同义词串联造成的关键词零召回问题。

### 2. 行号对齐预览与文档内上一条/下一条导航
- 预览文档时保留前导空行及 `1:`、`2024:` 等数字前缀行，不再因命令行装饰产生行号偏移。
- 点击任意命中结果后，右侧预览区自动加载原文、高亮当前命中行并仅在预览框内部居中滚动；新增类似 `Ctrl+F` 的 **页内定位条（`1 / N`、`↑ 上一条` / `↓ 下一条`、`Ctrl+F` / `F3`）**，支持在同文档多处命中之间连续切换（兼容源码与 Markdown 渲染视图）。

### 3. 全流程可视化管理与安全加固
- **集合与流式任务**：支持自定义文件过滤 Mask（如 `**/*.{md,rs,ts,py}`），并通过实时日志流执行增量扫描（`update`）、模型拉取（`pull`）、向量嵌入（`embed`）与缓存清理（`cleanup`）。
- **原子写入保护与输入校验**：配置文件更新与核心二进制写入均通过临时文件原子替换（Windows 使用 `MoveFileExW`），防止中断损坏；全面限制请求体积、下载体积及子进程输出上限。

### 4. 一键配置 AI 编辑器 MCP（支持国内镜像）
- 自动探测 **Cursor**、**Claude Desktop** 与 **Antigravity**（兼容 `~/.gemini/config/mcp_config.json` 与旧版路径）配置位置，写入前自动备份 `.json.bak`，并透传自定义 `--index` 参数。
- 默认开启 `HF_ENDPOINT=https://hf-mirror.com` 加速，并支持一键切换 `MEME_FORCE_CPU=1` 与 `meme doctor` 系统体检。

---

## 下载与使用说明

1. 下载下方附件 **`MemeDesk-win64-portable.zip`**。
2. 解压至任意本地目录，压缩包内包含：
   - `meme-desk.exe` — MemeDesk 桌面控制面板主程序（内嵌全部网页界面）
   - `bin/meme.exe` — 预置核心检索引擎（`v1.0.0`）
   - `README.md` — 图文使用说明
   - `LICENSE-meme-MIT.txt`、`LICENSE-meme-APACHE.txt`、`LICENSE-meme-UPSTREAM.txt` — 完整开源许可文本
3. 双击 `meme-desk.exe` 后浏览器会自动打开 `http://127.0.0.1:8182`。

### 文件完整性校验 (SHA-256)

下载完成后，可在 PowerShell 中运行以下命令核对压缩包哈希值：

```powershell
Get-FileHash .\MemeDesk-win64-portable.zip -Algorithm SHA256
```

`MemeDesk-win64-portable.zip` SHA-256：
```text
09EF77F4860357338E3163F474B605EACCA6F12C4390827E8FE57894E2059663
```

---

## 使用边界与注意事项

- **Windows SmartScreen 提示**：首次运行未签名的独立开源程序时，Windows Defender SmartScreen 可能弹出“已保护你的电脑”拦截提示；核对上方 SHA-256 无误后，点击「更多信息」→「仍要运行」即可。
- **支持文件格式**：默认扫描 `.md` 文件，代码仓库需在添加集合时指定过滤 Mask；现阶段暂不直接解析 Word（`.docx`）、PDF、图片或扫描件。
- **隐私与联网边界**：资料建库与搜索全程在本机 `127.0.0.1` 完成，程序自身无任何遥测或上传；仅在下载引擎或拉取模型时联网。若通过 MCP 连接云端 AI 工具，AI 读取到的相关片段会随对话发送给对应 AI 服务商。

---

## 致谢

核心检索引擎来自 [`qntx/meme`](https://github.com/qntx/meme)（MIT / Apache-2.0），上游源自 [`tobi/qmd`](https://github.com/tobi/qmd)（MIT License）。
