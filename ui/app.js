(() => {
  const I18N = {
    zh: {
      page_title: "MemeDesk — 本地笔记与代码正文检索面板",
      brand_sub: "查本地文件正文，也能一键交给 AI 翻找",
      ph_gh_mirror: "可选 HTTPS 镜像前缀，如 https://ghfast.top/",
      ph_col_path: "例如 D:\\Notes 或 D:\\Projects\\docs",
      ph_col_name: "留空则使用目录名",
      ph_col_mask: "例如 **/*.md 或 **/*.{md,rs,ts,py}",
      ph_custom_bin: "留空则自动探测 bin/meme.exe 或系统 PATH",
      btn_wrap: "自动换行",
      log_waiting: "等待任务触发...",
      engine_label: "引擎",
      engine_missing_title: "未检测到 meme.exe 核心引擎",
      engine_missing_desc: "可将 meme.exe 置于同级 bin/ 目录，或在下方一键从 GitHub Release 下载（支持 HTTPS 加速前缀）。",
      btn_download_engine: "一键下载 meme 引擎",
      onboarding_badge: "快速开始",
      onboarding_title: "三步开始使用：添加文件夹 → 搜关键词 → 按需接给 AI（原文件不动）",
      btn_refresh: "刷新状态",
      ms1_title: "添加资料文件夹",
      ms1_desc: "原地建立目录索引，不搬动原文件",
      ms2_title: "按关键词搜一次",
      ms2_desc: "查正文与行号，搜不到返回 0 条",
      ms3_title: "一键接入 AI（按意思找）",
      ms3_desc: "接通 Cursor / Claude / Antigravity 或兼容客户端，让 AI 直接翻找资料",
      tab_search: "本地检索 & 预览",
      tab_collections: "集合与索引",
      tab_mcp: "接入 AI (MCP)",
      tab_doctor: "设置与体检",
      search_placeholder: "输入正文关键词（如 UTM、函数名、报错原文）...",
      all_collections: "全部集合",
      btn_search: "检索",
      searching_fast: "正在检索…",
      search_hint_line: "BM25 正文关键词检索 · 搜不到返回 0 条，不编造无关结果",
      btn_semantic_via_ai: "想按意思找？请接入你的 AI →",
      results_heading: "命中结果",
      search_empty_hint: "输入正文关键词即可检索。首次使用请先到「集合与索引」添加一个本地文件夹。",
      preview_heading: "文档全文预览",
      btn_raw: "源码 / 渲染",
      btn_copy_uri: "复制 URI",
      btn_copy: "复制",
      find_in_doc_placeholder: "页内定位词 (Ctrl+F)...",
      btn_match_prev: "↑ 上一条",
      btn_match_next: "↓ 下一条",
      preview_empty: "点击左侧命中条目即可查看文档原文（原文件仍在原目录，可用 Typora 等继续编辑）。",
      add_col_heading: "添加资料文件夹",
      add_col_desc: "默认读取 .md 笔记，原文件不会被移动或改动；如需索引代码，请在下方填写文件筛选规则。暂不直接解析 Word、PDF、图片或扫描件。",
      lbl_dir_path: "本地文件夹路径",
      lbl_col_name: "集合名称（可选）",
      lbl_col_mask: "文件过滤 Mask（留空仅扫 .md）",
      btn_add_col: "添加并扫描索引",
      col_list_heading: "已索引集合",
      tasks_heading: "索引维护",
      tasks_hint: "资料新增、修改或删除后，点击「增量扫描」同步目录即可供本机搜索和 AI MCP 使用。",
      stat_files: "文件数",
      stat_size: "索引体积",
      stat_cols: "已配置集合",
      lbl_index_db_path: "索引数据库路径",
      storage_isolation_note: "不同文件夹默认共用同一索引；如需完全隔离，可在「设置与体检」切换「Meme Index 名称」。",
      btn_task_update: "增量扫描 (update)",
      btn_task_cleanup: "清理缓存 (cleanup)",
      btn_reset_index: "清除索引数据",
      log_heading: "实时任务日志 (SSE)",
      mcp_hero_badge: "自然语言查找",
      mcp_hero_sub: "无需下载本地模型 · 由你接入的 AI 负责理解与总结",
      mcp_daemon_heading: "把本地文件夹接给 AI，按意思查找直接问它",
      mcp_daemon_desc: "MemeDesk 只提供本地只读检索入口（MCP），AI 负责拆解关键词、读取命中原文并注明文件路径，不会拿你的文件训练新模型。",
      mcp_flow_1: "① 你直接用自然语言提问",
      mcp_flow_2: "② AI 拆解关键词调用本地 BM25",
      mcp_flow_3: "③ AI 读原文并注明出处路径",
      mcp_privacy_line: "隐私提醒：通过 MCP 连接云端 AI 后，AI 读取的相关片段会随对话发送给对应服务商；涉密文件请仅在本机用 BM25 检索。",
      mcp_deepseek_note: "使用 DeepSeek 等模型？网页版不支持直连本地 MCP；可在支持 MCP 的客户端（如 Cherry Studio、Cursor、Cline 等）中配置 DeepSeek API，并复制下方卡片中的 JSON 配置片段填入。",
      prompt_examples_title: "接入后试试这样问（点击复制）：",
      prompt_example_1: "请使用 meme 工具检索我索引库里的相关资料，总结核心结论并注明参考的文件路径。",
      prompt_example_2: "帮我找找之前写过的关于「<填入关键词或主题>」的内容，列出原文关键段落和出处。",
      btn_mcp_start: "启动 HTTP MCP",
      btn_mcp_stop: "停止",
      mcp_clients_heading: "一键写入 AI 软件配置",
      mcp_clients_desc: "自动检测 Cursor、Claude Desktop、Antigravity 配置文件，写入前先保留首次 .bak 原始备份；其他支持 MCP 的客户端可直接点击卡片上的「复制 JSON」。",
      btn_install_skill: "安装 Meme Agent Skill",
      settings_heading: "基础设置",
      set_mcp_port: "MCP HTTP 端口",
      set_index_name: "Meme Index 名称",
      set_custom_bin: "自定义 meme.exe 路径（可选）",
      btn_save_settings: "保存配置",
      doctor_heading: "系统体检 (meme doctor)",
      btn_run_doctor: "运行体检",
      doctor_empty: "点击「运行体检」检查本地索引、SQLite、集合配置与运行环境。",
      privacy_footer: "使用边界与本地隐私说明：BM25 索引建立与检索均在本机完成（127.0.0.1，不含遥测或上传），原文件留在原位置不作改动；默认读取 .md 笔记，代码需设后缀规则，暂不支持 Word/PDF/图片。按意思找请直接问接入的 AI；连接云端 AI（MCP）后，AI 读取到的相关片段会随对话发送给对应服务商。"
    },
    en: {
      page_title: "MemeDesk — Local Notes & Code Content Search",
      brand_sub: "Search Local File Contents, or Let Your AI Look Them Up",
      ph_gh_mirror: "Optional HTTPS mirror prefix, e.g. https://ghfast.top/",
      ph_col_path: "e.g. D:\\Notes or /home/user/notes",
      ph_col_name: "Blank = use folder name",
      ph_col_mask: "e.g. **/*.md or **/*.{md,rs,ts,py}",
      ph_custom_bin: "Blank = auto-detect bin/meme.exe or PATH",
      btn_wrap: "Wrap",
      log_waiting: "Waiting for tasks...",
      engine_label: "Engine",
      engine_missing_title: "meme.exe core engine not found",
      engine_missing_desc: "Place meme.exe inside bin/ next to this binary, or click below to download from GitHub Releases.",
      btn_download_engine: "Download meme Engine",
      onboarding_badge: "Quickstart",
      onboarding_title: "3 steps: Add folder → Search keywords → Connect AI if needed (files stay in place)",
      btn_refresh: "Refresh",
      ms1_title: "Add Notes / Code Folder",
      ms1_desc: "Index files in place without moving them",
      ms2_title: "Search a Keyword",
      ms2_desc: "Content & line numbers; zero hits if absent",
      ms3_title: "Connect Your AI (MCP)",
      ms3_desc: "Let Cursor / Claude / Antigravity or compatible clients search by meaning",
      tab_search: "Search & Preview",
      tab_collections: "Collections & Index",
      tab_mcp: "AI MCP Setup",
      tab_doctor: "Settings & Doctor",
      search_placeholder: "Search inside files (e.g. UTM, function names, error text)...",
      all_collections: "All Collections",
      btn_search: "Search",
      searching_fast: "Searching…",
      search_hint_line: "BM25 keyword search · Returns 0 hits when absent, never fabricates unrelated files",
      btn_semantic_via_ai: "Search by meaning? Connect your AI →",
      results_heading: "Search Hits",
      search_empty_hint: "Enter a keyword to search file contents. Add a local folder in Collections & Index first.",
      preview_heading: "Document Viewer",
      btn_raw: "Raw / Rendered",
      btn_copy_uri: "Copy URI",
      btn_copy: "Copy",
      find_in_doc_placeholder: "Find in file (Ctrl+F)...",
      btn_match_prev: "↑ Prev",
      btn_match_next: "↓ Next",
      preview_empty: "Click any hit on the left to read the original content (files stay in place for editing).",
      add_col_heading: "Add Folder Collection",
      add_col_desc: "Defaults to .md notes without moving or modifying files; specify a glob mask for code files. Word, PDF, images, and scans are not directly parsed.",
      lbl_dir_path: "Local Folder Path",
      lbl_col_name: "Collection Name (optional)",
      lbl_col_mask: "File Glob Mask (blank = .md only)",
      btn_add_col: "Add & Index Folder",
      col_list_heading: "Indexed Collections",
      tasks_heading: "Index Maintenance",
      tasks_hint: "Run Scan (update) after adding, editing, or removing files so local search and AI MCP stay current.",
      stat_files: "Files",
      stat_size: "Index Size",
      stat_cols: "Collections",
      lbl_index_db_path: "Index Database Path",
      storage_isolation_note: "Collections share the active index by default; change Meme Index Name in Settings & Doctor for full isolation.",
      btn_task_update: "Scan (update)",
      btn_task_cleanup: "Cleanup Cache",
      btn_reset_index: "Clear Index Data",
      log_heading: "Live Task Stream (SSE)",
      mcp_hero_badge: "Natural-language lookup",
      mcp_hero_sub: "No local models needed · Your connected AI handles intent and summaries",
      mcp_daemon_heading: "Connect Local Folders to Your AI for Search by Meaning",
      mcp_daemon_desc: "MemeDesk provides a local read-only MCP entry point. Your AI breaks questions into keywords, reads matching files, and cites paths—never training a new model.",
      mcp_flow_1: "① Ask in natural language",
      mcp_flow_2: "② AI queries local BM25 with keywords",
      mcp_flow_3: "③ AI reads excerpts and cites paths",
      mcp_privacy_line: "Privacy: When connected to a cloud AI, retrieved excerpts are sent with your chat to that provider. Keep sensitive files on local BM25 only.",
      mcp_deepseek_note: "Using DeepSeek? The web chat cannot connect to local MCP directly; configure DeepSeek API in an MCP-capable client (such as Cherry Studio, Cursor, or Cline) and paste the JSON snippet below.",
      prompt_examples_title: "Try asking after connecting (click to copy):",
      prompt_example_1: "Use the meme tool to search my indexed local notes, summarize the key takeaways, and cite the source file paths.",
      prompt_example_2: "Find anything I previously wrote about \"<topic or keyword>\" and list the key excerpts with file paths.",
      btn_mcp_start: "Start HTTP MCP",
      btn_mcp_stop: "Stop",
      mcp_clients_heading: "1-Click Client MCP Configuration",
      mcp_clients_desc: "Detects Cursor, Claude Desktop, and Antigravity configs while keeping the initial .bak backup. For other MCP clients, click Copy JSON on any card.",
      btn_install_skill: "Install Meme Agent Skill",
      settings_heading: "Basic Settings",
      set_mcp_port: "MCP HTTP Port",
      set_index_name: "Meme Index Name",
      set_custom_bin: "Custom meme binary path (optional)",
      btn_save_settings: "Save Settings",
      doctor_heading: "System Diagnostics (meme doctor)",
      btn_run_doctor: "Run Doctor",
      doctor_empty: "Click Run Doctor to check the local index, SQLite, collections, and environment.",
      privacy_footer: "Scope & Privacy: BM25 indexing and search stay local (127.0.0.1, zero telemetry) and files never move. Defaults to .md notes (code requires glob mask; no Word/PDF/images). Ask your connected AI for search by meaning; cloud AI MCP sends retrieved excerpts to that provider."
    }
  };

  // MemeDesk intentionally runs zero-model BM25 + MCP; hide unrelated model/vector doctor noise
  const IGNORED_DOCTOR_LABEL_RE = /^(model defaults|model cache|device mode|device probe|embedding freshness|embedding fingerprints|embedding vector sample)$/i;
  const IGNORED_DOCTOR_STEP_RE = /\bmeme\s+(pull|embed)\b|MEME_FORCE_CPU|Metal,\s*CUDA,\s*or\s*Vulkan/i;

  let state = {
    lang: "zh",
    rawMode: false,
    wrapLines: false,
    currentDoc: null,
    currentHitLine: null,
    lastQuery: "",
    lastHits: [],
    lastSearchElapsed: 0,
    docMatches: [],
    activeMatchIdx: -1,
    loadToken: 0,
    lastData: null,
    sse: null
  };

  const $ = (sel) => document.querySelector(sel);
  const $$ = (sel) => Array.from(document.querySelectorAll(sel));

  function showToast(msg, isError = false) {
    const el = $("#toast");
    el.textContent = msg;
    el.classList.toggle("error", isError);
    el.classList.remove("hidden");
    clearTimeout(showToast._timer);
    showToast._timer = setTimeout(() => el.classList.add("hidden"), 3800);
  }

  async function api(url, opts = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...opts
    });
    const text = await res.text();
    let data;
    try {
      data = JSON.parse(text);
    } catch {
      throw new Error(text || `HTTP ${res.status}`);
    }
    if (!res.ok) {
      throw new Error(data.error || `HTTP ${res.status}`);
    }
    return data;
  }

  function switchTab(name) {
    $$(".tab").forEach((t) => t.classList.toggle("active", t.getAttribute("data-tab") === name));
    $$(".tab-panel").forEach((p) => p.classList.toggle("active", p.id === `panel-${name}`));
    if (name === "mcp") loadMcpConfigs();
  }

  function applyLang(lang, rerenderDynamic = true) {
    state.lang = lang === "en" ? "en" : "zh";
    const dict = I18N[state.lang];
    $$("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (dict[k]) el.textContent = dict[k];
    });
    $$("[data-i18n-placeholder]").forEach((el) => {
      const k = el.getAttribute("data-i18n-placeholder");
      if (dict[k]) el.setAttribute("placeholder", dict[k]);
    });
    $("#btn-lang").textContent = state.lang === "zh" ? "Switch to EN" : "切换中文";
    document.title = dict.page_title;
    const logBox = $("#task-log-box");
    if (logBox && (logBox.textContent === I18N.zh.log_waiting || logBox.textContent === I18N.en.log_waiting)) {
      logBox.textContent = dict.log_waiting;
    }
    if (!state.currentDoc) {
      const title = $("#preview-title");
      if (title) title.textContent = dict.preview_heading;
    }
    if (state.lastQuery) {
      const count = state.lastHits.length;
      $("#search-meta").textContent = state.lang === "zh"
        ? `BM25 · ${count} 条结果 · ${state.lastSearchElapsed} ms`
        : `BM25 · ${count} hit(s) · ${state.lastSearchElapsed} ms`;
      if (!count) {
        $("#results-list").innerHTML = `<div class="empty-state">${state.lang === "zh" ? "未找到包含该关键词的文档（0 条结果）。若记不清原话，可切换到「接入 AI (MCP)」直接问 AI。" : "No matching documents found (0 hits). Connect your AI via MCP to search by meaning."}</div>`;
      }
    }
    if (rerenderDynamic && state.lastData) {
      const formState = {
        port: $("#set-mcp-port").value,
        index: $("#set-index-name").value,
        bin: $("#set-custom-bin").value
      };
      renderState(state.lastData, false);
      $("#set-mcp-port").value = formState.port;
      $("#set-index-name").value = formState.index;
      $("#set-custom-bin").value = formState.bin;
      if ($("#panel-mcp")?.classList.contains("active")) loadMcpConfigs();
    }
  }

  function escapeHtml(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function normalizeFileKey(uri) {
    return String(uri || "").split("?")[0].replace(/\\/g, "/").toLowerCase();
  }

  function extractSearchTokens(queryText) {
    const raw = String(queryText || "").trim();
    if (!raw) return [];
    const tokens = [];
    const phraseRe = /"([^"]+)"/g;
    let m;
    while ((m = phraseRe.exec(raw)) !== null) {
      const p = m[1].trim();
      if (p) tokens.push(p);
    }
    const stripped = raw.replace(phraseRe, " ");
    for (const part of stripped.split(/[\s,，。；;、（）()\[\]【】]+/)) {
      const t = part.trim();
      if (!t || t.startsWith("-")) continue;
      if (t.length >= 2 || /[\u4e00-\u9fff]/.test(t)) {
        tokens.push(t);
      }
    }
    const seen = new Set();
    return tokens.filter((t) => {
      const k = t.toLowerCase();
      if (seen.has(k)) return false;
      seen.add(k);
      return true;
    });
  }

  function computeDocMatches(body, fileUri, primaryHitLine, findText, includeHitAnchors) {
    const lines = String(body || "").replace(/\r\n/g, "\n").split("\n");
    const lineSet = new Set();

    if (includeHitAnchors && Number.isInteger(primaryHitLine) && primaryHitLine > 0) {
      lineSet.add(primaryHitLine);
      const key = normalizeFileKey(fileUri);
      for (const h of state.lastHits || []) {
        if (normalizeFileKey(h.file) === key && Number.isInteger(h.line) && h.line > 0) {
          lineSet.add(h.line);
        }
      }
    }

    const trimmed = String(findText || "").trim();
    const tokens = extractSearchTokens(trimmed);
    const literalNeedle = trimmed.toLowerCase();
    const matchTokens = literalNeedle ? [trimmed, ...tokens] : tokens;

    if (matchTokens.length) {
      const lowerTokens = Array.from(new Set(matchTokens.map((t) => t.toLowerCase())));
      let exactCount = 0;
      if (literalNeedle) {
        lines.forEach((line, idx) => {
          if (line.toLowerCase().includes(literalNeedle)) {
            lineSet.add(idx + 1);
            exactCount++;
          }
        });
      }
      if (exactCount === 0 && lowerTokens.length) {
        lines.forEach((line, idx) => {
          const low = line.toLowerCase();
          if (lowerTokens.some((tok) => tok.length >= 2 && low.includes(tok))) {
            lineSet.add(idx + 1);
          }
        });
      }
    }

    const sorted = Array.from(lineSet)
      .filter((n) => n >= 1 && n <= Math.max(1, lines.length))
      .sort((a, b) => a - b);

    state.docMatches = sorted;
    if (!sorted.length) {
      state.activeMatchIdx = -1;
    } else if (Number.isInteger(primaryHitLine) && sorted.includes(primaryHitLine)) {
      state.activeMatchIdx = sorted.indexOf(primaryHitLine);
    } else {
      state.activeMatchIdx = 0;
    }
    state.currentHitLine = state.activeMatchIdx >= 0 ? sorted[state.activeMatchIdx] : null;
  }

  function highlightEscapedText(rawText, tokens) {
    const raw = String(rawText || "");
    if (!tokens || !tokens.length) return escapeHtml(raw) || " ";
    const sorted = Array.from(new Set(tokens.map(String).filter((token) => token.length >= 2)))
      .sort((a, b) => b.length - a.length);
    if (!sorted.length) return escapeHtml(raw) || " ";
    const pattern = new RegExp(`(${sorted.map((token) => token.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})`, "gi");
    let output = "";
    let cursor = 0;
    for (const match of raw.matchAll(pattern)) {
      const index = match.index ?? 0;
      output += escapeHtml(raw.slice(cursor, index));
      output += `<mark class="inline-hit">${escapeHtml(match[0])}</mark>`;
      cursor = index + match[0].length;
    }
    output += escapeHtml(raw.slice(cursor));
    return output || " ";
  }

  function updateFindBarUi() {
    const bar = $("#preview-findbar");
    if (!state.currentDoc) {
      bar.classList.add("hidden");
      return;
    }
    bar.classList.remove("hidden");
    const total = state.docMatches.length;
    const current = state.activeMatchIdx >= 0 ? state.activeMatchIdx + 1 : 0;
    $("#preview-match-counter").textContent = `${current} / ${total}`;
    const hasNav = total > 1;
    $("#btn-match-prev").disabled = !hasNav;
    $("#btn-match-next").disabled = !hasNav;
  }

  function renderLineNumberedCode(text, firstLine = 1, className = "") {
    const normalized = String(text || "").replace(/\r\n/g, "\n");
    const content = normalized.endsWith("\n") ? normalized.slice(0, -1) : normalized;
    const lines = content ? content.split("\n") : [""];
    const matchSet = new Set(state.docMatches);
    const tokens = extractSearchTokens($("#preview-find-input")?.value || "");
    const rows = lines.map((line, index) => {
      const lineNumber = firstLine + index;
      const isActive = lineNumber === state.currentHitLine;
      const isMatch = matchSet.has(lineNumber);
      const cls = isActive ? "line-row hit-line" : (isMatch ? "line-row match-line" : "line-row");
      const rendered = highlightEscapedText(line, tokens);
      return `<span class="${cls}" data-line="${lineNumber}"><span class="line-no" aria-hidden="true">${lineNumber}</span><span class="line-text">${rendered}</span></span>`;
    }).join("");
    return `<pre class="line-code ${className}"><code>${rows}</code></pre>`;
  }

  function findTargetElementForLine(box, line) {
    if (!Number.isInteger(line) || line < 1) return null;
    const exact = box.querySelector(`.line-row[data-line="${line}"], .md-block[data-line="${line}"]`);
    if (exact) return exact;
    const blocks = Array.from(box.querySelectorAll(".md-block[data-line]"));
    let best = null;
    for (const blk of blocks) {
      const start = Number(blk.getAttribute("data-line"));
      if (start <= line) best = blk;
      else break;
    }
    return best;
  }

  function applyActiveMatchHighlight() {
    const box = $("#preview-body");
    box.querySelectorAll(".hit-line").forEach((el) => el.classList.remove("hit-line"));
    box.querySelectorAll(".md-block.match-line").forEach((el) => el.classList.remove("match-line"));
    if (!state.rawMode) {
      for (const ln of state.docMatches) {
        const blk = findTargetElementForLine(box, ln);
        if (blk) blk.classList.add("match-line");
      }
    }
    const active = findTargetElementForLine(box, state.currentHitLine);
    if (active) {
      active.classList.add("hit-line");
      const boxRect = box.getBoundingClientRect();
      const elRect = active.getBoundingClientRect();
      const targetTop = elRect.top - boxRect.top + box.scrollTop - (box.clientHeight / 2) + (elRect.height / 2);
      box.scrollTop = Math.max(0, targetTop);
    }
  }

  function scrollToHitLine() {
    requestAnimationFrame(() => applyActiveMatchHighlight());
  }

  function stepMatch(delta) {
    if (!state.docMatches.length) return;
    const len = state.docMatches.length;
    state.activeMatchIdx = ((state.activeMatchIdx + delta) % len + len) % len;
    state.currentHitLine = state.docMatches[state.activeMatchIdx];
    updateFindBarUi();
    applyActiveMatchHighlight();
  }

  // Lightweight zero-dependency Markdown renderer for local docs
  function renderMarkdown(md) {
    const blocks = [];
    let text = String(md || "").replace(/\r\n/g, "\n");
    text = text.replace(/```([a-zA-Z0-9_-]*)\n([\s\S]*?)```/g, (full, lang, code, offset) => {
      const idx = blocks.length;
      const startLine = text.slice(0, offset).split("\n").length + 1;
      blocks.push({ startLine, html: renderLineNumberedCode(code, startLine, `lang-${escapeHtml(lang)}`) });
      return `\uE000BLOCK_${idx}\uE001` + "\n".repeat(Math.max(0, full.split("\n").length - 1));
    });

    const lines = text.split("\n");
    const out = [];
    let inList = false;
    lines.forEach((rawLine, idx) => {
      const lineNo = idx + 1;
      if (rawLine.startsWith("\uE000BLOCK_")) {
        if (inList) { out.push("</ul>"); inList = false; }
        const m = rawLine.match(/^\uE000BLOCK_(\d+)\uE001/);
        if (m && blocks[Number(m[1])]) {
          const blk = blocks[Number(m[1])];
          out.push(`<div class="md-block" data-line="${blk.startLine}">${blk.html}</div>`);
        }
        return;
      }
      const h = rawLine.match(/^(#{1,4})\s+(.*)$/);
      if (h) {
        if (inList) { out.push("</ul>"); inList = false; }
        out.push(`<h${h[1].length} class="md-block" data-line="${lineNo}">${inlineMd(h[2])}</h${h[1].length}>`);
        return;
      }
      const li = rawLine.match(/^\s*[-*]\s+(.*)$/);
      if (li) {
        if (!inList) { out.push("<ul>"); inList = true; }
        out.push(`<li class="md-block" data-line="${lineNo}">${inlineMd(li[1])}</li>`);
        return;
      }
      if (inList) { out.push("</ul>"); inList = false; }
      if (!rawLine.trim()) {
        out.push("");
      } else {
        out.push(`<p class="md-block" data-line="${lineNo}">${inlineMd(rawLine)}</p>`);
      }
    });
    if (inList) out.push("</ul>");
    return out.join("\n");
  }

  function inlineMd(s) {
    const text = String(s || "");
    const codePattern = /`([^`]+)`/g;
    let output = "";
    let cursor = 0;
    const formatText = (value) => escapeHtml(value)
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/\*([^*]+)\*/g, "<em>$1</em>");
    for (const match of text.matchAll(codePattern)) {
      const index = match.index ?? 0;
      output += formatText(text.slice(cursor, index));
      output += `<code>${escapeHtml(match[1])}</code>`;
      cursor = index + match[0].length;
    }
    return output + formatText(text.slice(cursor));
  }

  function renderPreview() {
    const box = $("#preview-body");
    if (!state.currentDoc) return;
    if (state.rawMode) {
      box.innerHTML = renderLineNumberedCode(state.currentDoc.body, 1, "raw-code");
    } else {
      box.innerHTML = renderMarkdown(state.currentDoc.body);
    }
    scrollToHitLine();
  }

  async function loadDoc(fileUri, line) {
    const token = ++state.loadToken;
    const hitLine = Number.isSafeInteger(line) && line > 0 ? line : null;
    state.currentHitLine = hitLine;
    state.rawMode = true;
    $("#preview-title").textContent = fileUri;
    $("#preview-findbar").classList.add("hidden");
    $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(state.lang === "zh" ? "正在加载…" : "Loading...")}</div>`;
    try {
      const res = await api(`/api/doc?path=${encodeURIComponent(fileUri)}`);
      if (token !== state.loadToken) return;
      state.currentDoc = res.doc;
      const findInput = $("#preview-find-input");
      findInput.value = state.lastQuery || "";
      computeDocMatches(state.currentDoc.body, fileUri, hitLine, findInput.value, true);
      updateFindBarUi();
      renderPreview();
    } catch (err) {
      if (token !== state.loadToken) return;
      state.currentDoc = null;
      state.docMatches = [];
      state.activeMatchIdx = -1;
      updateFindBarUi();
      $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(err.message)}</div>`;
    }
  }

  function renderState(data, syncLanguage = true) {
    state.lastData = data;
    if (syncLanguage && data.settings && data.settings.lang && data.settings.lang !== state.lang) {
      applyLang(data.settings.lang, false);
    }

    // Header pills
    const engPill = $("#pill-engine");
    engPill.classList.toggle("ok", data.engine_found);
    engPill.classList.toggle("warn", !data.engine_found);
    $("#lbl-engine").textContent = data.engine_found
      ? (state.lang === "zh" ? "已就绪" : "Ready")
      : (state.lang === "zh" ? "缺失" : "Missing");
    $("#engine-banner").classList.toggle("hidden", data.engine_found);

    const mcpPill = $("#pill-mcp");
    mcpPill.classList.toggle("ok", data.mcp_running);
    $("#lbl-mcp").textContent = data.mcp_running
      ? (state.lang === "zh" ? `运行中 :${data.mcp_port}` : `ON :${data.mcp_port}`)
      : (state.lang === "zh" ? "已停止" : "OFF");
    $("#btn-mcp-start").disabled = data.mcp_running;
    $("#btn-mcp-stop").disabled = !(data.mcp_running || data.mcp_managed);
    $("#mcp-uptime").textContent = data.mcp_running && data.mcp_uptime
      ? (state.lang === "zh" ? `运行 ${data.mcp_uptime} 秒` : `up ${data.mcp_uptime}s`)
      : "";

    const taskPill = $("#pill-task");
    taskPill.classList.toggle("hidden", !data.task_running);
    taskPill.classList.toggle("running", data.task_running);
    $("#lbl-task").textContent = data.task_running
      ? `${data.task_kind || (state.lang === "zh" ? "任务" : "task")}...`
      : (data.task_last_status || "idle");
    $("#log-status").textContent = data.task_running
      ? (state.lang === "zh" ? `${data.task_kind || "任务"} 运行中…` : `${data.task_kind || "task"} running...`)
      : (state.lang === "zh"
        ? ({ done: "已完成", error: "失败", idle: "空闲" }[data.task_last_status] || data.task_last_status || "空闲")
        : (data.task_last_status || "idle"));

    // 3-step live onboarding status
    const cols = data.collections || [];
    const ms = (data.settings && data.settings.milestones) || {};
    const hasCollection = cols.length > 0;
    const hasSearch = !!ms.ran_search;
    const hasMcp = !!data.mcp_configured;
    $("#ms-collection").classList.toggle("done", hasCollection);
    $("#ms-search").classList.toggle("done", hasSearch);
    $("#ms-mcp").classList.toggle("done", hasMcp);
    $("#onboarding-strip").classList.toggle("hidden", hasCollection && hasSearch && hasMcp);

    // Collection dropdown & list
    const sel = $("#search-collection");
    const prevSel = sel.value;
    sel.innerHTML = `<option value="">${I18N[state.lang].all_collections}</option>` +
      cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)} (${escapeHtml(c.files || "-")})</option>`).join("");
    sel.value = prevSel;

    const listEl = $("#collections-list");
    if (!cols.length) {
      listEl.innerHTML = `<div class="empty-state">${state.lang === "zh" ? "暂无集合，请在上方添加笔记或代码文件夹。" : "No collections yet."}</div>`;
    } else {
      listEl.innerHTML = cols.map((c) => `
        <div class="col-item">
          <div>
            <strong>${escapeHtml(c.name)}</strong>
            <div class="col-meta">${escapeHtml(c.uri || "")} ${c.pattern ? `(${escapeHtml(c.pattern)})` : ""}</div>
            <div class="muted">${escapeHtml(c.files || "-")} ${state.lang === "zh" ? "个文件" : "files"}${c.updated ? ` · ${state.lang === "zh" ? "引擎记录" : "Engine metadata"}: ${escapeHtml(c.updated)}` : ""}</div>
          </div>
          <button class="btn btn-danger btn-sm btn-remove-col" data-name="${escapeHtml(c.name)}" type="button">${state.lang === "zh" ? "移除" : "Remove"}</button>
        </div>
      `).join("");
      $$(".btn-remove-col").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const name = btn.getAttribute("data-name");
          const confirmMsg = state.lang === "zh"
            ? `确认移除集合「${name}」吗？（不会删除磁盘上的原始文件）`
            : `Remove collection '${name}'? (Original files on disk will NOT be deleted.)`;
          if (!window.confirm(confirmMsg)) return;
          try {
            await api("/api/collections/remove", { method: "POST", body: JSON.stringify({ name }) });
            showToast(state.lang === "zh" ? `已移除集合 ${name}` : `Removed ${name}`);
            refreshState();
          } catch (err) {
            showToast(err.message, true);
          }
        });
      });
    }

    // Status stats & DB path
    const st = data.status || {};
    $("#st-files").textContent = st.total_files || "0";
    $("#st-size").textContent = st.size || "-";
    $("#st-cols-count").textContent = String(cols.length);
    $("#col-stats-badge").textContent = state.lang === "zh" ? `${cols.length} 个集合` : `${cols.length} collections`;
    $("#status-summary").textContent = st.updated_ago
      ? (state.lang === "zh" ? `索引更新 ${st.updated_ago}` : `Index updated ${st.updated_ago}`)
      : "";
    if (data.storage) {
      $("#lbl-db-path").textContent = data.storage.db_path || "-";
    }

    // Settings form sync
    if (data.settings) {
      $("#set-mcp-port").value = data.settings.mcp_port || 8181;
      $("#set-index-name").value = data.settings.index_name || "index";
      $("#set-custom-bin").value = data.settings.custom_meme_bin || "";
    }
  }

  async function refreshState() {
    try {
      const data = await api("/api/state");
      renderState(data);
    } catch (err) {
      showToast(err.message, true);
    }
  }

  async function loadMcpConfigs() {
    try {
      const data = await api("/api/mcp/configs");
      const grid = $("#mcp-clients-grid");
      grid.innerHTML = (data.targets || []).map((t) => {
        const transport = t.current_transport === "http" ? "http" : "stdio";
        const snippet = transport === "http" ? t.snippet_http : t.snippet_stdio;
        const status = t.configured
          ? (state.lang === "zh" ? "已配置" : "Configured")
          : (t.exists
            ? (state.lang === "zh" ? "已检测" : "Detected")
            : (state.lang === "zh" ? "新建配置" : "New File"));
        return `
          <div class="client-card">
            <div class="client-head">
              <strong>${escapeHtml(t.name)}</strong>
              <span class="badge ${t.configured ? "badge-accent" : ""}">${status}</span>
            </div>
            <div class="client-path">${escapeHtml(t.config_path)}</div>
            <div class="client-actions">
              <button class="btn btn-primary btn-sm btn-apply-mcp" data-id="${escapeHtml(t.id)}" data-tx="stdio" type="button">
                ${state.lang === "zh" ? "一键写入 stdio" : "Apply stdio"}
              </button>
              <button class="btn btn-secondary btn-sm btn-apply-mcp" data-id="${escapeHtml(t.id)}" data-tx="http" type="button">
                ${state.lang === "zh" ? "写入 HTTP 常驻" : "Apply HTTP"}
              </button>
              <button class="btn btn-ghost btn-sm btn-copy-snippet" data-id="${escapeHtml(t.id)}" type="button">
                ${state.lang === "zh" ? `复制 ${transport} JSON` : `Copy ${transport} JSON`}
              </button>
            </div>
            <pre class="snippet-pre">${escapeHtml(snippet)}</pre>
          </div>
        `;
      }).join("");

      $$(".btn-copy-snippet").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const id = btn.getAttribute("data-id");
          const target = (data.targets || []).find((x) => x.id === id);
          if (!target) return;
          const transport = target.current_transport === "http" ? "http" : "stdio";
          const snippet = transport === "http" ? target.snippet_http : target.snippet_stdio;
          try {
            await navigator.clipboard.writeText(snippet);
            showToast(state.lang === "zh" ? `已复制 MCP ${transport} JSON 配置` : `Copied MCP ${transport} JSON snippet`);
          } catch {
            showToast(state.lang === "zh" ? "请手动复制下方 JSON 片段" : "Please copy the JSON snippet below", true);
          }
        });
      });

      $$(".btn-apply-mcp").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const client_id = btn.getAttribute("data-id");
          const transport = btn.getAttribute("data-tx");
          try {
            const res = await api("/api/mcp/apply", {
              method: "POST",
              body: JSON.stringify({ client_id, transport })
            });
            showToast(state.lang === "zh" ? `已更新 ${res.path}` : `Updated ${res.path}`);
            loadMcpConfigs();
            refreshState();
          } catch (err) {
            showToast(err.message, true);
          }
        });
      });
    } catch (err) {
      showToast(err.message, true);
    }
  }

  async function loadTaskLogs() {
    try {
      const data = await api("/api/tasks/logs");
      if (data.logs && data.logs.length) {
        $("#task-log-box").textContent = data.logs.join("\n");
        $("#task-log-box").scrollTop = $("#task-log-box").scrollHeight;
      }
      $("#log-status").textContent = data.running
        ? (state.lang === "zh" ? `${data.kind} 运行中…` : `${data.kind} running...`)
        : (state.lang === "zh"
          ? ({ done: "已完成", error: "失败", idle: "空闲" }[data.last_status] || data.last_status || "空闲")
          : (data.last_status || "idle"));
    } catch {
      // ignore initial empty state
    }
  }

  function connectSse() {
    if (state.sse) state.sse.close();
    const es = new EventSource("/api/tasks/stream");
    state.sse = es;
    es.onmessage = (ev) => {
      try {
        const evt = JSON.parse(ev.data);
        const box = $("#task-log-box");
        if (box.textContent === I18N.zh.log_waiting || box.textContent === I18N.en.log_waiting) {
          box.textContent = "";
        }
        box.textContent += (box.textContent ? "\n" : "") + evt.line;
        box.scrollTop = box.scrollHeight;
        $("#log-status").textContent = evt.status === "warning"
          ? evt.line
          : `${evt.kind}: ${evt.status}`;
        if (evt.status === "done" || evt.status === "error") {
          refreshState();
        }
      } catch {
        // ignore heartbeat parse
      }
    };
  }

  function wireEvents() {
    // Tabs & onboarding shortcuts
    $$(".tab").forEach((tab) => {
      tab.addEventListener("click", () => switchTab(tab.getAttribute("data-tab")));
    });

    $$(".milestone[data-goto]").forEach((card) => {
      card.addEventListener("click", () => switchTab(card.getAttribute("data-goto")));
    });

    $("#btn-goto-mcp-cta").addEventListener("click", () => switchTab("mcp"));

    $$(".btn-copy-prompt").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const text = $(`#prompt-text-${btn.getAttribute("data-idx")}`)?.textContent || "";
        if (!text) return;
        try {
          await navigator.clipboard.writeText(text);
          showToast(state.lang === "zh" ? "已复制示例提问，可粘贴到 AI 对话中使用" : "Prompt copied");
        } catch {
          showToast(text);
        }
      });
    });

    $("#btn-lang").addEventListener("click", async () => {
      const next = state.lang === "zh" ? "en" : "zh";
      applyLang(next);
      try {
        await api("/api/settings", { method: "POST", body: JSON.stringify({ lang: next }) });
      } catch { /* ignore */ }
    });

    $("#btn-refresh-state").addEventListener("click", () => {
      refreshState();
      if ($("#panel-mcp")?.classList.contains("active")) loadMcpConfigs();
    });

    $("#btn-download-engine").addEventListener("click", async () => {
      const mirror_prefix = $("#input-gh-mirror").value.trim() || null;
      const btn = $("#btn-download-engine");
      btn.disabled = true;
      try {
        const res = await api("/api/engine/download", {
          method: "POST",
          body: JSON.stringify({ mirror_prefix })
        });
        showToast(state.lang === "zh" ? `引擎已就绪：${res.path}` : `Engine ready: ${res.path}`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      } finally {
        btn.disabled = false;
      }
    });

    // BM25 Search
    $("#form-search").addEventListener("submit", async (e) => {
      e.preventDefault();
      const query = $("#search-query").value.trim();
      if (!query) {
        const message = state.lang === "zh" ? "请先输入要检索的关键词。" : "Enter a keyword first.";
        $("#search-meta").textContent = message;
        showToast(message, true);
        $("#search-query").focus();
        return;
      }
      const collection = $("#search-collection").value || null;
      const limit = Number($("#search-limit").value) || 20;
      const btn = $("#btn-search");
      btn.disabled = true;
      state.currentDoc = null;
      state.currentHitLine = null;
      state.docMatches = [];
      state.activeMatchIdx = -1;
      state.loadToken += 1;
      updateFindBarUi();
      $("#preview-title").textContent = I18N[state.lang].preview_heading;
      $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].preview_empty)}</div>`;
      const t0 = performance.now();
      $("#search-meta").textContent = I18N[state.lang].searching_fast;
      try {
        const res = await api("/api/search", {
          method: "POST",
          body: JSON.stringify({ query, mode: "search", collection, limit })
        });
        const elapsed = Math.round(performance.now() - t0);
        const hits = res.hits || [];
        state.lastQuery = query;
        state.lastHits = hits;
        state.lastSearchElapsed = elapsed;
        state.currentDoc = null;
        state.currentHitLine = null;
        state.docMatches = [];
        state.activeMatchIdx = -1;
        state.loadToken += 1;
        updateFindBarUi();
        $("#preview-title").textContent = I18N[state.lang].preview_heading;
        $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].preview_empty)}</div>`;
        $("#results-count").textContent = `${hits.length}`;
        $("#search-meta").textContent = state.lang === "zh"
          ? `BM25 · ${hits.length} 条结果 · ${elapsed} ms`
          : `BM25 · ${hits.length} hit(s) · ${elapsed} ms`;

        const list = $("#results-list");
        if (!hits.length) {
          list.innerHTML = `<div class="empty-state">${state.lang === "zh" ? "未找到包含该关键词的文档（0 条结果）。若记不清原话，可切换到「接入 AI (MCP)」直接问 AI。" : "No matching documents found (0 hits). Connect your AI via MCP to search by meaning."}</div>`;
        } else {
          list.innerHTML = hits.map((h, i) => `
            <button class="hit-card" data-idx="${i}" data-file="${escapeHtml(h.file)}" type="button">
              <div class="hit-top">
                <span class="hit-file">${escapeHtml(h.file)}${h.line ? `:${h.line}` : ""}</span>
                <span class="hit-score">${h.score !== undefined && h.score !== null ? Number(h.score).toFixed(2) : ""}</span>
              </div>
              ${h.title ? `<div class="hit-title">${escapeHtml(h.title)}</div>` : ""}
              <div class="hit-snippet">${escapeHtml(h.snippet || "")}</div>
            </button>
          `).join("");
          $$(".hit-card").forEach((card) => {
            card.addEventListener("click", () => {
              $$(".hit-card").forEach((c) => c.classList.remove("selected"));
              card.classList.add("selected");
              const hit = hits[Number(card.getAttribute("data-idx"))];
              loadDoc(card.getAttribute("data-file"), hit && hit.line);
            });
          });
        }
        refreshState();
      } catch (err) {
        $("#search-meta").textContent = err.message;
        showToast(err.message, true);
      } finally {
        btn.disabled = false;
      }
    });

    $("#btn-toggle-wrap").addEventListener("click", () => {
      state.wrapLines = !state.wrapLines;
      $("#preview-body").classList.toggle("wrap-lines", state.wrapLines);
      $("#btn-toggle-wrap").classList.toggle("btn-accent-outline", state.wrapLines);
    });

    $("#btn-toggle-raw").addEventListener("click", () => {
      state.rawMode = !state.rawMode;
      renderPreview();
    });

    $("#btn-match-prev").addEventListener("click", () => stepMatch(-1));
    $("#btn-match-next").addEventListener("click", () => stepMatch(1));

    $("#preview-find-input").addEventListener("input", () => {
      if (!state.currentDoc) return;
      const val = $("#preview-find-input").value;
      computeDocMatches(state.currentDoc.body, state.currentDoc.file, null, val, false);
      updateFindBarUi();
      renderPreview();
    });

    $("#preview-find-input").addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        stepMatch(e.shiftKey ? -1 : 1);
      }
    });

    document.addEventListener("keydown", (e) => {
      const onSearchTab = $("#panel-search")?.classList.contains("active");
      if (!onSearchTab || !state.currentDoc) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        const inp = $("#preview-find-input");
        inp.focus();
        inp.select();
      } else if (e.key === "F3") {
        e.preventDefault();
        stepMatch(e.shiftKey ? -1 : 1);
      }
    });

    $("#btn-copy-doc").addEventListener("click", async () => {
      if (!state.currentDoc) return;
      try {
        await navigator.clipboard.writeText(state.currentDoc.file);
        showToast(state.lang === "zh" ? `已复制 ${state.currentDoc.file}` : `Copied ${state.currentDoc.file}`);
      } catch {
        showToast(state.currentDoc.file);
      }
    });

    // Add collection
    $("#form-add-col").addEventListener("submit", async (e) => {
      e.preventDefault();
      const path = $("#col-path").value.trim();
      const name = $("#col-name").value.trim() || null;
      const mask = $("#col-mask").value.trim() || null;
      try {
        await api("/api/collections/add", {
          method: "POST",
          body: JSON.stringify({ path, name, mask })
        });
        showToast(state.lang === "zh" ? "集合已添加并完成扫描" : "Collection indexed!");
        $("#col-path").value = "";
        $("#col-name").value = "";
        $("#col-mask").value = "";
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      }
    });

    // Maintenance tasks (update / cleanup)
    $$(".task-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const kind = btn.getAttribute("data-kind");
        try {
          await api("/api/tasks/run", {
            method: "POST",
            body: JSON.stringify({ kind })
          });
          showToast(state.lang === "zh" ? `已启动任务：${kind}` : `Started ${kind}`);
          refreshState();
        } catch (err) {
          showToast(err.message, true);
        }
      });
    });

    $("#btn-reset-index").addEventListener("click", async () => {
      const storage = (state.lastData && state.lastData.storage) || {};
      const idx = storage.index_name || "index";
      const dbPath = storage.db_path || `${idx}.sqlite`;
      const msg = state.lang === "zh"
        ? `确认清除当前索引「${idx}」的数据库文件吗？\n\n将删除：\n• ${dbPath}（已建立的索引数据）\n\n将保留：\n• 已登记的文件夹路径配置（.yml）\n\n清除后可随时点击「增量扫描 (update)」重新建库。`
        : `Clear index database for '${idx}'?\n\nWill remove:\n• ${dbPath} (indexed search database)\n\nWill preserve:\n• Registered collection folders (.yml)\n\nYou can rebuild anytime via Scan (update).`;
      if (!window.confirm(msg)) return;
      const btn = $("#btn-reset-index");
      btn.disabled = true;
      try {
        const res = await api("/api/index/reset", { method: "POST" });
        state.lastHits = [];
        state.lastQuery = "";
        state.lastSearchElapsed = 0;
        state.currentDoc = null;
        state.currentHitLine = null;
        state.docMatches = [];
        state.activeMatchIdx = -1;
        updateFindBarUi();
        $("#results-list").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].search_empty_hint)}</div>`;
        $("#results-count").textContent = "0";
        $("#search-meta").textContent = I18N[state.lang].search_hint_line;
        $("#preview-title").textContent = I18N[state.lang].preview_heading;
        $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].preview_empty)}</div>`;
        const count = (res.result && res.result.removed_files && res.result.removed_files.length) || 0;
        showToast(state.lang === "zh"
          ? `已清除 ${count} 个索引库文件（文件夹配置已保留）`
          : `Removed ${count} index DB file(s); collection configs preserved`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
        refreshState();
      } finally {
        btn.disabled = false;
      }
    });

    // MCP daemon
    $("#btn-mcp-start").addEventListener("click", async () => {
      try {
        const res = await api("/api/mcp/start", { method: "POST" });
        showToast(state.lang === "zh" ? `MCP HTTP 已启动于 :${res.port}` : `MCP HTTP started on :${res.port}`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
        refreshState();
      }
    });

    $("#btn-mcp-stop").addEventListener("click", async () => {
      try {
        const res = await api("/api/mcp/stop", { method: "POST" });
        showToast(res.stopped
          ? (state.lang === "zh" ? "已停止 MemeDesk 管理的 MCP HTTP 服务" : "Stopped the managed MCP HTTP server")
          : (state.lang === "zh" ? "当前没有由 MemeDesk 管理的 MCP 进程可停止" : "There is no MemeDesk-managed MCP process to stop"));
        refreshState();
      } catch (err) {
        showToast(err.message, true);
        refreshState();
      }
    });

    $("#btn-install-skill").addEventListener("click", async () => {
      try {
        const res = await api("/api/skills/install", { method: "POST" });
        showToast(res.output || "Skill installed");
      } catch (err) {
        showToast(err.message, true);
      }
    });

    // Settings
    $("#form-settings").addEventListener("submit", async (e) => {
      e.preventDefault();
      const rawPort = $("#set-mcp-port").value.trim();
      const parsedPort = Number(rawPort);
      if (!rawPort || !Number.isInteger(parsedPort) || parsedPort < 1024 || parsedPort > 65535) {
        showToast(
          state.lang === "zh"
            ? "MCP HTTP 端口必须是 1024–65535 之间的整数"
            : "MCP HTTP port must be an integer between 1024 and 65535",
          true
        );
        $("#set-mcp-port").focus();
        return;
      }
      try {
        const res = await api("/api/settings", {
          method: "POST",
          body: JSON.stringify({
            mcp_port: parsedPort,
            index_name: $("#set-index-name").value.trim() || "index",
            custom_meme_bin: $("#set-custom-bin").value.trim()
          })
        });
        if (res.mcp_restart_required) {
          showToast(
            state.lang === "zh"
              ? "配置已保存；当前受管 HTTP MCP 仍使用旧配置，请手动停止后重新启动以生效。"
              : "Settings saved; restart the managed HTTP MCP server for changes to take effect."
          );
        } else {
          showToast(state.lang === "zh" ? "配置已保存" : "Settings saved");
        }
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      }
    });

    // Doctor (filter out local embedding/model noise unrelated to BM25 + MCP)
    $("#btn-run-doctor").addEventListener("click", async () => {
      const box = $("#doctor-checks");
      box.innerHTML = `<div class="empty-state">${escapeHtml(state.lang === "zh" ? "正在运行 meme doctor…" : "Running meme doctor...")}</div>`;
      try {
        const res = await api("/api/doctor");
        const rep = res.report || {};
        const checks = (rep.checks || []).filter((c) => !IGNORED_DOCTOR_LABEL_RE.test(String(c.label || "").trim()));
        if (checks.length) {
          box.innerHTML = checks.map((c) => `
            <div class="doc-check ${escapeHtml(c.level)}">
              <strong>${escapeHtml(c.label)}</strong>
              <span class="muted">${escapeHtml(c.detail)}</span>
            </div>
          `).join("");
        } else {
          box.innerHTML = `<pre class="raw-code">${escapeHtml(rep.raw || "OK")}</pre>`;
        }
        const nextSteps = (rep.next_steps || []).filter((s) => !IGNORED_DOCTOR_STEP_RE.test(String(s || "")));
        const nextBox = $("#doctor-next");
        if (nextSteps.length) {
          nextBox.classList.remove("hidden");
          nextBox.innerHTML = `<strong>${escapeHtml(state.lang === "zh" ? "建议下一步" : "Next Steps")}</strong><ul>${nextSteps.map((s) => `<li>${escapeHtml(s)}</li>`).join("")}</ul>`;
        } else {
          nextBox.classList.add("hidden");
        }
      } catch (err) {
        box.innerHTML = `<div class="empty-state">${escapeHtml(err.message)}</div>`;
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    applyLang("zh");
    wireEvents();
    connectSse();
    refreshState();
    loadTaskLogs();
  });
})();
