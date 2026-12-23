# MemeDesk

**MemeDesk** 是一个轻量级的本地文本检索与 MCP 接入面板，底层基于 [`qntx/meme`](https://github.com/qntx/meme)（源自 [`tobi/qmd`](https://github.com/tobi/qmd)）。它把原本需要敲命令行的建库、搜索和 AI 工具配置收进一个单文件程序，解压双击就能在浏览器里打开。

它**不内置本地大模型，也不跑向量语义推理**，只把两件确定靠谱的小事做好：
1. **按正文关键词检索本地 Markdown 与代码**——给出文件路径、行号和高亮原文；**搜不到就返回 `0` 条，不硬凑无关文档**。
2. **一键把本地文件夹接给 AI（MCP）**——需要“按意思找”或总结多篇资料时，直接让你的 Cursor / Claude Desktop / Antigravity 或兼容客户端去读原文。

---

## 这个小工具适合什么场景？（真实小痛点）

它不需要显得多“厉害”，能解决下面这几件日常琐事就够了：

1. **记得写过某个词、参数或报错，却忘了在哪个文件**
   比如你在几十个 Markdown 文件夹里记过 `utm_campaign`、某个错误码 `ERR_MEME_SQLITE_LOCKED`，或者一段配置记录。系统自带搜索对 `.md` 和源码正文经常漏搜，也不会告诉你具体在第几行。把目录加进 MemeDesk 后，输入关键词就能直接跳到对应行并查看上下文。
2. **文档和少量代码混在一起查，不想开重型编辑器，也不想记命令行**
   填一条文件后缀规则（如 `**/*.{md,rs,ts,py}`），就可以同时查笔记和代码函数名。预览区自带 `Ctrl+F` 页内上下条跳转、自动换行和 `源码 / 渲染` 切换，原文件仍留在原目录，继续用 Typora / Obsidian / VS Code 正常编辑。
3. **平时问 AI 时，不想每次手工找文件再复制粘贴**
   比如让 AI *“汇总我之前写的渠道规划，并注明参考了哪几个文件”*。配置一次 MCP 后，AI 会自己拆解关键词调用本地 BM25 检索、读出相关段落再回答——相比强塞一个体积庞大又不准的本地小模型，直接交给用户手里已有的 AI 既省硬盘又更准确。
4. **不想把资料迁进封闭软件，也不想折腾运行环境**
   单文件启动，不需要提前装 Python、Node.js，也不用下载几个 GB 的模型文件。

---

## 它不适合做什么？（提前说清楚）

- **不内置本地 AI 聊天或向量搜索**：记不清原话想“按意思找”，请接入你正在使用的 AI 工具（通过 MCP）。
- **不直接解析 Word（`.docx`）、PDF、图片或扫描件**：当前定位是纯文本笔记与源码检索工具。
- **不改变你的文件夹结构**：只建立只读查询索引，不会搬动、覆盖或上传你的原始文档。

---

## 三步开始使用

1. **下载解压**：从 [GitHub Releases](../../releases) 获取 `MemeDesk-win64-portable.zip` 并解压到任意目录。
2. **双击启动**：运行 `meme-desk.exe`，浏览器会自动打开 `http://127.0.0.1:8182`（默认只监听本机回环地址）。
3. **建库 → 搜词 → 按需接 AI**：
   - 到 **「集合与索引」** 添加一个本地文件夹（留空集合名会自动取目录名，留空 Mask 默认只扫 `**/*.md`）。
   - 回到 **「本地检索 & 预览」** 输入关键词直接搜正文。
   - 如果想让 AI 帮你翻资料，切换到 **「接入 AI (MCP)」** 一键写入客户端配置即可。

---

## 页面功能一览

### 1. 本地检索 & 预览

![本地检索与预览界面](docs/screenshots/01-search-preview.png)

*注：截图将于本轮界面精简定型后统一更新。*

- **纯 BM25 关键词检索**：可限定某个集合或返回条数（`Top 10 / 20 / 50`），输入正文中的词即可列出命中路径、行号和片段；不存在的词会直接显示 `0` 条结果。
- **想按意思找**：搜索栏下方提供快捷入口 **`想按意思找？请接入你的 AI →`**，直接跳到 MCP 配置页。
- **预览与页内定位**：点击结果卡片后右侧显示全文，琥珀色标出当前命中行、蓝色标出同文件其余匹配行；内置 `Ctrl+F` / `F3` / `Enter` **`↑ 上一条 / ↓ 下一条`** 跳转、`自动换行`、`源码 / 渲染` 切换（已保护反引号内字符如 `` `**/*.md` ``）及 `复制 URI`。

### 2. 接入 AI (MCP)

![一键接入 MCP 界面](docs/screenshots/03-mcp-center.png)

*注：截图将于本轮界面精简定型后统一更新。*

- **工作方式**：`① 你直接用自然语言提问` → `② AI 拆解关键词调用本地 BM25` → `③ AI 读原文并注明出处路径`。MemeDesk 不会拿你的文件训练新模型。
- **内置可复制示例提问**：配置完可直接粘贴到 AI 对话里验证是否生效。
- **自动检测与安全备份**：自动识别 **Cursor**、**Claude Desktop** 和 **Antigravity** 配置文件（Windows 下优先探测 `~/.gemini/config/mcp_config.json`），支持 `stdio`（按需拉起，推荐）和常驻 `HTTP MCP` 两种方式，并仅保留**首次原始 `.json.bak` 备份**，不会覆盖掉你最早的原配置。每张卡片也提供 **`复制 stdio/http JSON`** 按钮。
- **关于 DeepSeek**：DeepSeek 官方网页版目前不支持直连本地 MCP；只需在支持 MCP 的客户端（如 Cherry Studio、Cursor、Cline 等）中配置 DeepSeek API，然后复制本页 JSON 片段填入即可。
- **安装 Meme Agent Skill**：可一键安装配套工具说明（注：普通权限的 Windows 若未开启「开发者模式」，创建 `.claude\skills\meme` 符号链接时可能触发 `os error 1314`，界面会给出明确处理提示）。

### 3. 集合与索引

![集合与向量任务界面](docs/screenshots/02-collections-tasks.png)

*注：截图将于本轮界面精简定型后统一更新。*

- **添加文件夹**：填写目录路径即可，集合名留空默认取文件夹名；代码目录需填 Mask（如 `**/*.{md,rs,ts,py}`）。移除集合会弹二次确认，且绝不删除磁盘原文件。
- **维护面板**：展示 `文件数`、`索引体积`、`已配置集合` 以及当前活动 `索引数据库路径`（默认位于 `C:\Users\<用户名>\.cache\meme\<索引名>.sqlite`，集合列表位于 `C:\Users\<用户名>\.config\meme\<索引名>.yml`）。
- **三个维护操作 + SSE 实时日志**：
  - `增量扫描 (update)`：资料新增、修改或删除后同步目录。
  - `清理缓存 (cleanup)`：压缩本地全文索引库。
  - `清除索引数据`：自动停止受管 HTTP MCP 并删除 `.sqlite*` 数据库文件，**保留 `.yml` 文件夹列表配置**（若被外部 AI 客户端的 `stdio` MCP 占用，请先关闭对应客户端后重试）。

### 4. 设置与体检

![模型镜像与系统体检界面](docs/screenshots/04-settings-doctor.png)

*注：截图将于本轮界面精简定型后统一更新。*

- **基础设置**：`MCP HTTP 端口`（默认 `8181`，修改需填写 `1024–65535` 整数）、`Meme Index 名称`（用于多库彻底隔离，仅允许安全字符防路径穿越）、`自定义 meme.exe 路径`（非空且不存在会直接拒绝保存）。如果修改端口/索引/路径时受管 HTTP MCP 正在运行，界面会提示手动重启以生效。
- **系统体检 (`meme doctor`)**：检查 SQLite、向量库扩展、索引配置与运行环境（界面已过滤掉与零模型 BM25 无关的模型缓存/GPU 噪声提示）。

---

## 本地安全与隐私说明

- **只监听本机回环地址**：服务绑定 `127.0.0.1`，并通过 `Host` / `Origin`（拦截 `null` 来源）校验防止跨站请求和 DNS Rebinding，同时附加 `CSP`、`nosniff`、`X-Frame-Options: DENY` 等安全响应头。
- **下载校验与并发保护**：单独运行时如需在线下载 `meme.exe`，仅允许 `https://` 镜像前缀、限制重定向次数并校验官方发布包 SHA-256；集合增删、维护任务与清除索引共享非阻塞互斥锁，避免并发冲突锁库。
- **联网与隐私边界**：纯 BM25 检索全程离线无遥测；连接云端 AI（MCP）后，AI 读取到的文档片段会随对话发送给对应服务商。涉密文件建议仅在本机用 BM25 自查。

---

## 从源码构建与开源许可

```text
tools/meme-desk/
├── Cargo.toml        # Rust + Axum + Tokio + RustEmbed 配置
├── src/
│   ├── main.rs       # CLI 参数校验、本机安全中间件与静态资源托管
│   ├── api.rs        # 17 条 /api/* 路由（BM25 检索、维护任务、MCP 与输入校验）
│   ├── engine.rs     # 引擎探测/SHA-256 下载、ANSI 清理、原子写入与进程管理
│   └── mcp_config.rs # Cursor / Claude / Antigravity 探测、原始备份与 JSON 合并
├── ui/               # 内嵌前端资源 (index.html, styles.css, app.js)
├── landing/          # 双语宣传页与 UTM 链接生成器
├── docs/screenshots/ # 说明文档截图
├── licenses/         # 核心与上游开源协议文本
└── build_dist.ps1    # 编译 Release、打包 zip 并同步更新 dist\MemeDesk-win64-portable\
```

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
powershell -ExecutionPolicy Bypass -File .\build_dist.ps1
```

- 本项目以 **MIT OR Apache-2.0** 许可分发。
- 底层引擎基于 [`qntx/meme`](https://github.com/qntx/meme)（MIT / Apache-2.0），上游源自 [`tobi/qmd`](https://github.com/tobi/qmd)（MIT License），随包附带 `LICENSE-meme-MIT.txt`、`LICENSE-meme-APACHE.txt`、`LICENSE-meme-UPSTREAM.txt`。
