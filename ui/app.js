(() => {
  const I18N = {
    zh: {
      brand_sub: "本地笔记与代码搜索面板 · 也能一键让 AI 来查你的资料",
      engine_label: "引擎",
      engine_missing_title: "未检测到 meme.exe 核心引擎",
      engine_missing_desc: "可将 meme.exe 置于同级 bin/ 目录，或在下方一键从 GitHub Release 下载（支持国内加速前缀）。",
      btn_download_engine: "一键下载 meme 引擎",
      onboarding_badge: "第一次使用",
      onboarding_title: "先走最简 4 步体验基础搜索（查文件正文，原文件留在原位不动）",
      btn_refresh: "刷新状态",
      ms1_title: "添加资料文件夹",
      ms1_desc: "给这组笔记/代码起个名，整理可查目录",
      ms2_title: "按关键词先搜一次",
      ms2_desc: "无需下模型，直接搜正文里的明确词语",
      ms3_title: "接入 AI 帮查（可选）",
      ms3_desc: "让 Cursor / Claude / Antigravity 来翻资料",
      ms4_title: "按意思找（可选进阶）",
      ms4_desc: "想模糊描述搜内容时，再拉模型建向量",
      tab_search: "本地检索 & 预览",
      tab_collections: "集合与向量任务",
      tab_mcp: "一键接入 MCP",
      tab_doctor: "模型镜像 & 体检",
      search_placeholder: "搜文件正文里的关键词（如 UTM、函数名、报错原文）...",
      mode_bm25: "按关键词找 · 极速检索 (BM25 · 无需模型)",
      mode_fast_hybrid: "关键词+意思 · 快速混合 (需向量，不做深度精排)",
      mode_hybrid: "关键词+意思结合 · 混合精排 (需模型，深度重排可能较慢)",
      mode_vec: "按意思找 · 纯语义向量 (需先拉模型并建向量)",
      all_collections: "全部集合",
      btn_search: "检索",
      searching_deep: "正在对更多候选片段进行本地精排，可能需要一些时间…",
      searching_fast: "正在检索…",
      search_hint_line: "提示：按关键词找无需下载模型；「按意思找」和「混合精排」需先在「集合与向量任务」拉取模型并生成向量。",
      results_heading: "命中结果",
      search_empty_hint: "输入正文关键词即可开搜。首次使用请先到「集合与向量任务」添加一个本地文件夹。",
      preview_heading: "文档全文预览",
      btn_raw: "源码 / 渲染",
      btn_copy_uri: "复制 URI",
      find_in_doc_placeholder: "页内定位词 (Ctrl+F)...",
      btn_match_prev: "↑ 上一条",
      btn_match_next: "↓ 下一条",
      preview_empty: "点击左侧命中条目即可查看文档原文（原文件仍在原目录，可用 Typora 等继续编辑）。",
      add_col_heading: "添加资料文件夹",
      add_col_desc: "默认读取 .md 笔记，原文件不会被移动或改动；若需索引代码，请在下方填写文件筛选规则。暂不直接解析 Word、PDF、图片或扫描件。",
      lbl_dir_path: "本地文件夹路径",
      lbl_col_name: "集合名称（给这组资料起个名，可选）",
      lbl_col_mask: "文件过滤 Mask（留空仅扫 .md，代码需填写）",
      btn_add_col: "添加并扫描索引",
      col_list_heading: "已索引集合",
      tasks_heading: "目录更新与向量任务",
      tasks_hint: "资料新增或修改后点「增量扫描」更新目录；使用「按意思找」时，再点「拉取模型」和「生成向量」。",
      stat_files: "文件数",
      stat_vecs: "已嵌入向量",
      stat_pending: "待向量化",
      stat_size: "索引体积",
      lbl_index_db_path: "索引与向量库",
      lbl_models_dir_path: "模型缓存目录",
      storage_isolation_note: "不同文件夹的向量互不影响生成数值，但同一索引下默认检索会共用排序池；如需完全隔离可切换「Meme Index 名称」。",
      btn_task_update: "增量扫描 (update)",
      btn_task_pull: "拉取模型 (pull)",
      btn_task_embed: "生成向量 (embed)",
      btn_task_cleanup: "清理缓存 (cleanup)",
      btn_reset_index: "清除索引数据",
      log_heading: "实时任务日志 (SSE)",
      mcp_daemon_heading: "本地常驻 MCP 通道（让 AI 随时查阅资料）",
      mcp_daemon_desc: "MCP 可以理解成“让 AI 工具调用这套查资料工具的连接方式”。分工上 MemeDesk 负责翻找本地文件，AI 负责理解与总结回答，并不会拿资料去训练新 AI。",
      btn_mcp_start: "启动 HTTP MCP",
      btn_mcp_stop: "停止",
      mcp_clients_heading: "一键写入 AI 软件配置",
      mcp_clients_desc: "自动检测 Cursor、Claude Desktop、Antigravity 配置文件，写入前先创建 .bak 备份；写入后请到对应 AI 软件中确认工具已启用。注意：若连接云端 AI，AI 查到的片段会随对话发送给该服务商。",
      btn_install_skill: "安装 Meme Agent Skill",
      settings_heading: "引擎环境与模型加速设置",
      set_mirror_title: "默认启用 HuggingFace 国内镜像 (hf-mirror.com)",
      set_mirror_desc: "所有 pull / embed / MCP 子进程自动注入 HF_ENDPOINT=https://hf-mirror.com",
      set_cpu_title: "强制 CPU 推理 (MEME_FORCE_CPU=1)",
      set_cpu_desc: "若本机无独立显卡或 CUDA 驱动报错，勾选此项可稳定运行向量与重排",
      set_mcp_port: "MCP HTTP 端口",
      set_index_name: "Meme Index 名称",
      set_custom_bin: "自定义 meme.exe 路径（可选）",
      btn_save_settings: "保存配置",
      doctor_heading: "系统体检 (meme doctor)",
      btn_run_doctor: "运行体检",
      doctor_empty: "点击「运行体检」检查本地索引、SQLite、模型缓存、AST 解析器及硬件环境。",
      privacy_footer: "使用边界与本地隐私说明：目录整理与检索均在本机完成（127.0.0.1，不含遥测或上传），原文件留在原位置不作改动；默认读取 .md 笔记，代码需设后缀规则，暂不支持 Word/PDF/图片。仅下载引擎与拉取模型时联网；若通过 MCP 连接云端 AI，AI 查到的资料片段会随对话发送至该服务商，涉密文件请仅在本机自查。"
    },
    en: {
      brand_sub: "Local Notes & Code Search Panel · Optional 1-Click AI MCP",
      engine_label: "Engine",
      engine_missing_title: "meme.exe core engine not found",
      engine_missing_desc: "Place meme.exe inside bin/ next to this binary, or click below to download from GitHub Releases.",
      btn_download_engine: "Download meme Engine",
      onboarding_badge: "First Time",
      onboarding_title: "Simplest 4-step flow (searches file contents while files stay in place)",
      btn_refresh: "Refresh",
      ms1_title: "Add Notes / Code Folder",
      ms1_desc: "Name a collection and index contents in place",
      ms2_title: "Keyword Search First",
      ms2_desc: "Zero models needed for exact keyword lookup",
      ms3_title: "Connect AI Tool (Optional)",
      ms3_desc: "Let Cursor / Claude / Antigravity look up docs",
      ms4_title: "Search by Meaning (Optional)",
      ms4_desc: "Pull models later for semantic vector search",
      tab_search: "Search & Preview",
      tab_collections: "Collections & Tasks",
      tab_mcp: "1-Click MCP Center",
      tab_doctor: "Mirrors & Doctor",
      search_placeholder: "Search inside files (e.g. UTM, function names, error text)...",
      mode_bm25: "By Keyword · Fast Search (BM25 · No Model)",
      mode_fast_hybrid: "Keyword + Meaning · Fast Hybrid (Vectors, no deep rerank)",
      mode_hybrid: "Keyword + Meaning · Deep Hybrid (Models; reranking may take longer)",
      mode_vec: "By Meaning · Vector Similarity (Requires embedded vectors)",
      all_collections: "All Collections",
      btn_search: "Search",
      searching_deep: "Reranking local candidate passages; this may take a while…",
      searching_fast: "Searching…",
      search_hint_line: "Tip: Keyword search works without models. Semantic & Hybrid search require running Pull Models + Embed Vectors first.",
      results_heading: "Search Hits",
      search_empty_hint: "Enter a query to search file contents. Add a local folder in Collections & Tasks first.",
      preview_heading: "Document Viewer",
      btn_raw: "Raw / Rendered",
      btn_copy_uri: "Copy URI",
      find_in_doc_placeholder: "Find in file (Ctrl+F)...",
      btn_match_prev: "↑ Prev",
      btn_match_next: "↓ Next",
      preview_empty: "Click any hit on the left to read the original content (files stay in place for editing).",
      add_col_heading: "Add Folder Collection",
      add_col_desc: "Defaults to .md notes without moving or modifying files; specify a glob mask for code files. Word, PDF, images, and scans are not directly parsed.",
      lbl_dir_path: "Local Folder Path",
      lbl_col_name: "Collection Name (optional)",
      lbl_col_mask: "File Glob Mask (blank = .md only; required for code)",
      btn_add_col: "Add & Index Folder",
      col_list_heading: "Indexed Collections",
      tasks_heading: "Index Update & Vector Tasks",
      tasks_hint: "Run Scan (update) after adding or editing files. Run Pull Models + Embed Vectors only when you need semantic search.",
      stat_files: "Files",
      stat_vecs: "Embedded",
      stat_pending: "Pending",
      stat_size: "Index Size",
      lbl_index_db_path: "Index & Vectors DB",
      lbl_models_dir_path: "Models Cache Dir",
      storage_isolation_note: "Folder embeddings never alter each other, though collections in the same index share default ranking; use a separate Meme Index name for full isolation.",
      btn_task_update: "Scan (update)",
      btn_task_pull: "Pull Models (pull)",
      btn_task_embed: "Embed Vectors (embed)",
      btn_task_cleanup: "Cleanup Cache",
      btn_reset_index: "Clear Index Data",
      log_heading: "Live Task Stream (SSE)",
      mcp_daemon_heading: "Local MCP Connection (Let Your AI Query Docs)",
      mcp_daemon_desc: "MCP lets AI tools call MemeDesk to search your local files. MemeDesk finds passages while your AI summarizes—adding folders does NOT train a new AI.",
      btn_mcp_start: "Start HTTP MCP",
      btn_mcp_stop: "Stop",
      mcp_clients_heading: "1-Click Client MCP Configuration",
      mcp_clients_desc: "Detects Cursor, Claude Desktop, and Antigravity configs with automatic .bak backups. Confirm the tool is enabled in your AI app. Note: cloud AI models receive retrieved snippets in your chat.",
      btn_install_skill: "Install Meme Agent Skill",
      settings_heading: "Engine Environment & Mirror Settings",
      set_mirror_title: "Enable hf-mirror.com by default",
      set_mirror_desc: "Injects HF_ENDPOINT=https://hf-mirror.com into pull, embed, and MCP subprocesses",
      set_cpu_title: "Force CPU Inference (MEME_FORCE_CPU=1)",
      set_cpu_desc: "Recommended if no discrete GPU is available or CUDA/Vulkan throws driver errors",
      set_mcp_port: "MCP HTTP Port",
      set_index_name: "Meme Index Name",
      set_custom_bin: "Custom meme binary path (optional)",
      btn_save_settings: "Save Settings",
      doctor_heading: "System Diagnostics (meme doctor)",
      btn_run_doctor: "Run Doctor",
      doctor_empty: "Click Run Doctor to check index DB, SQLite, GGUF cache, AST support, and device acceleration.",
      privacy_footer: "Scope & Privacy: Indexing and search stay local (127.0.0.1, zero telemetry) and files never move. Defaults to .md notes (code requires glob mask; no Word/PDF/images). Internet is used only to fetch the engine/models, or when a connected cloud AI receives retrieved snippets in chat."
    }
  };

  let state = {
    lang: "zh",
    rawMode: false,
    currentDoc: null,
    currentHitLine: null,
    lastQuery: "",
    lastHits: [],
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

  function applyLang(lang) {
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
    const cleaned = raw.replace(/\b(?:intent|lex|vec|hyde):/gi, " ");
    const tokens = [];
    // Quoted phrases first
    const phraseRe = /"([^"]+)"/g;
    let m;
    while ((m = phraseRe.exec(cleaned)) !== null) {
      const p = m[1].trim();
      if (p) tokens.push(p);
    }
    const stripped = cleaned.replace(phraseRe, " ");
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

    if (includeHitAnchors) {
      if (Number.isInteger(primaryHitLine) && primaryHitLine > 0) {
        lineSet.add(primaryHitLine);
      }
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
      // Prefer exact full-string line matches first; if none exist (e.g. semantic sentence), fall back to tokens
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
    const escaped = escapeHtml(rawText);
    if (!tokens || !tokens.length) return escaped || " ";
    const sorted = Array.from(new Set(tokens.map((t) => escapeHtml(t)).filter((t) => t.length >= 2)))
      .sort((a, b) => b.length - a.length);
    if (!sorted.length) return escaped || " ";
    const pattern = new RegExp(`(${sorted.map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})`, "gi");
    return (escaped || " ").replace(pattern, '<mark class="inline-hit">$1</mark>');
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
    // In rendered Markdown mode, a hit line may sit inside a multi-line block starting earlier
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
    text = text.replace(/```([a-zA-Z0-9_-]*)\n([\s\S]*?)```/g, (_, lang, code, offset) => {
      const idx = blocks.length;
      const startLine = text.slice(0, offset).split("\n").length + 1;
      blocks.push({ startLine, html: renderLineNumberedCode(code, startLine, `lang-${escapeHtml(lang)}`) });
      return `\uE000BLOCK_${idx}\uE001\n`;
    });

    const lines = text.split("\n");
    const out = [];
    let inList = false;
    lines.forEach((rawLine, idx) => {
      const lineNo = idx + 1;
      let line = escapeHtml(rawLine);
      if (line.startsWith("\uE000BLOCK_")) {
        if (inList) { out.push("</ul>"); inList = false; }
        const m = line.match(/^\uE000BLOCK_(\d+)\uE001/);
        if (m && blocks[Number(m[1])]) {
          const blk = blocks[Number(m[1])];
          out.push(`<div class="md-block" data-line="${blk.startLine}">${blk.html}</div>`);
        }
        return;
      }
      const h = line.match(/^(#{1,4})\s+(.*)$/);
      if (h) {
        if (inList) { out.push("</ul>"); inList = false; }
        out.push(`<h${h[1].length} class="md-block" data-line="${lineNo}">${inlineMd(h[2])}</h${h[1].length}>`);
        return;
      }
      const li = line.match(/^\s*[-*]\s+(.*)$/);
      if (li) {
        if (!inList) { out.push("<ul>"); inList = true; }
        out.push(`<li class="md-block" data-line="${lineNo}">${inlineMd(li[1])}</li>`);
        return;
      }
      if (inList) { out.push("</ul>"); inList = false; }
      if (!line.trim()) {
        out.push("");
      } else {
        out.push(`<p class="md-block" data-line="${lineNo}">${inlineMd(line)}</p>`);
      }
    });
    if (inList) out.push("</ul>");
    return out.join("\n");
  }

  function inlineMd(s) {
    return s
      .replace(/`([^`]+)`/g, "<code>$1</code>")
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/\*([^*]+)\*/g, "<em>$1</em>");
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
    $("#preview-body").innerHTML = `<div class="empty-state">Loading...</div>`;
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

  function renderState(data) {
    state.lastData = data;
    if (data.settings && data.settings.lang && data.settings.lang !== state.lang) {
      applyLang(data.settings.lang);
    }

    // Header pills
    const engPill = $("#pill-engine");
    engPill.classList.toggle("ok", data.engine_found);
    engPill.classList.toggle("warn", !data.engine_found);
    $("#lbl-engine").textContent = data.engine_found ? "Ready" : "Missing";
    $("#engine-banner").classList.toggle("hidden", data.engine_found);

    const mcpPill = $("#pill-mcp");
    mcpPill.classList.toggle("ok", data.mcp_running);
    $("#lbl-mcp").textContent = data.mcp_running ? `ON :${data.mcp_port}` : "OFF";
    $("#btn-mcp-start").disabled = data.mcp_running;
    $("#btn-mcp-stop").disabled = !data.mcp_running;
    $("#mcp-uptime").textContent = data.mcp_running && data.mcp_uptime ? `up ${data.mcp_uptime}` : "";

    const taskPill = $("#pill-task");
    taskPill.classList.toggle("hidden", !data.task_running);
    taskPill.classList.toggle("running", data.task_running);
    if (data.task_running) {
      $("#lbl-task").textContent = `${data.task_kind || "task"}...`;
    }

    // Milestones
    const ms = (data.settings && data.settings.milestones) || {};
    $("#ms-collection").classList.toggle("done", !!ms.added_collection || (data.collections && data.collections.length > 0));
    $("#ms-search").classList.toggle("done", !!ms.ran_search);
    $("#ms-mcp").classList.toggle("done", !!ms.configured_mcp);
    $("#ms-models").classList.toggle("done", !!ms.pulled_models || (data.status && Number(data.status.vectors_embedded) > 0));

    // Collection dropdown & list
    const cols = data.collections || [];
    const sel = $("#search-collection");
    const prevSel = sel.value;
    sel.innerHTML = `<option value="">${I18N[state.lang].all_collections}</option>` +
      cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)} (${escapeHtml(c.files || "-")})</option>`).join("");
    sel.value = prevSel;

    const listEl = $("#collections-list");
    if (!cols.length) {
      listEl.innerHTML = `<div class="empty-state">${state.lang === "zh" ? "暂无集合，请在上方添加代码或文档目录。" : "No collections yet."}</div>`;
    } else {
      listEl.innerHTML = cols.map((c) => `
        <div class="col-item">
          <div>
            <strong>${escapeHtml(c.name)}</strong>
            <div class="col-meta">${escapeHtml(c.uri || "")} ${c.pattern ? `(${escapeHtml(c.pattern)})` : ""}</div>
            <div class="muted">${escapeHtml(c.files || "-")} files · ${escapeHtml(c.updated || "")}</div>
          </div>
          <button class="btn btn-danger btn-sm btn-remove-col" data-name="${escapeHtml(c.name)}" type="button">${state.lang === "zh" ? "移除" : "Remove"}</button>
        </div>
      `).join("");
      $$(".btn-remove-col").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const name = btn.getAttribute("data-name");
          try {
            await api("/api/collections/remove", { method: "POST", body: JSON.stringify({ name }) });
            showToast(`Removed ${name}`);
            refreshState();
          } catch (err) {
            showToast(err.message, true);
          }
        });
      });
    }

    // Status stats & storage paths
    const st = data.status || {};
    $("#st-files").textContent = st.total_files || "0";
    $("#st-vecs").textContent = st.vectors_embedded || "0";
    $("#st-pending").textContent = st.pending_vectors || "0";
    $("#st-size").textContent = st.size || "-";
    $("#col-stats-badge").textContent = `${cols.length} collections`;
    $("#status-summary").textContent = st.updated_ago ? `updated ${st.updated_ago}` : "";
    if (data.storage) {
      $("#lbl-db-path").textContent = data.storage.db_path || "-";
      $("#lbl-models-dir").textContent = data.storage.models_dir || "-";
    }

    // Settings form sync
    if (data.settings) {
      $("#set-hf-mirror").checked = !!data.settings.use_hf_mirror;
      $("#set-force-cpu").checked = !!data.settings.force_cpu;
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
      grid.innerHTML = (data.targets || []).map((t) => `
        <div class="client-card">
          <div class="client-head">
            <strong>${escapeHtml(t.name)}</strong>
            <span class="badge ${t.configured ? "badge-accent" : ""}">${t.configured ? "Configured" : (t.exists ? "Detected" : "New File")}</span>
          </div>
          <div class="client-path">${escapeHtml(t.config_path)}</div>
          <div class="client-actions">
            <button class="btn btn-primary btn-sm btn-apply-mcp" data-id="${escapeHtml(t.id)}" data-tx="stdio" type="button">
              ${state.lang === "zh" ? "一键写入 stdio" : "Apply stdio"}
            </button>
            <button class="btn btn-secondary btn-sm btn-apply-mcp" data-id="${escapeHtml(t.id)}" data-tx="http" type="button">
              ${state.lang === "zh" ? "写入 HTTP 常驻" : "Apply HTTP"}
            </button>
          </div>
          <pre class="snippet-pre">${escapeHtml(t.snippet_stdio)}</pre>
        </div>
      `).join("");

      $$(".btn-apply-mcp").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const client_id = btn.getAttribute("data-id");
          const transport = btn.getAttribute("data-tx");
          try {
            const res = await api("/api/mcp/apply", {
              method: "POST",
              body: JSON.stringify({ client_id, transport })
            });
            showToast(`Updated ${res.path}`);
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
      $("#log-status").textContent = data.running ? `${data.kind} running...` : (data.last_status || "idle");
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
        if (box.textContent === "等待任务触发...") box.textContent = "";
        box.textContent += (box.textContent ? "\n" : "") + evt.line;
        box.scrollTop = box.scrollHeight;
        $("#log-status").textContent = `${evt.kind}: ${evt.status}`;
        if (evt.status === "done" || evt.status === "error") {
          refreshState();
        }
      } catch {
        // ignore heartbeat parse
      }
    };
  }

  function wireEvents() {
    // Tabs
    $$(".tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        const name = tab.getAttribute("data-tab");
        $$(".tab").forEach((t) => t.classList.toggle("active", t === tab));
        $$(".tab-panel").forEach((p) => p.classList.toggle("active", p.id === `panel-${name}`));
        if (name === "mcp") loadMcpConfigs();
      });
    });

    $("#btn-lang").addEventListener("click", async () => {
      const next = state.lang === "zh" ? "en" : "zh";
      applyLang(next);
      try {
        await api("/api/settings", { method: "POST", body: JSON.stringify({ lang: next }) });
      } catch { /* ignore */ }
    });

    $("#btn-refresh-state").addEventListener("click", refreshState);

    $("#btn-download-engine").addEventListener("click", async () => {
      const mirror_prefix = $("#input-gh-mirror").value.trim() || null;
      const btn = $("#btn-download-engine");
      btn.disabled = true;
      try {
        const res = await api("/api/engine/download", {
          method: "POST",
          body: JSON.stringify({ mirror_prefix })
        });
        showToast(`Engine ready: ${res.path}`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      } finally {
        btn.disabled = false;
      }
    });

    // Search
    $("#form-search").addEventListener("submit", async (e) => {
      e.preventDefault();
      const query = $("#search-query").value.trim();
      if (!query) return;
      const mode = $("#search-mode").value;
      const collection = $("#search-collection").value || null;
      const limit = Number($("#search-limit").value) || 20;
      const btn = $("#btn-search");
      btn.disabled = true;
      const t0 = performance.now();
      $("#search-meta").textContent = mode === "query"
        ? I18N[state.lang].searching_deep
        : I18N[state.lang].searching_fast;
      try {
        const res = await api("/api/search", {
          method: "POST",
          body: JSON.stringify({ query, mode, collection, limit })
        });
        const elapsed = Math.round(performance.now() - t0);
        const hits = res.hits || [];
        state.lastQuery = query;
        state.lastHits = hits;
        state.currentDoc = null;
        state.currentHitLine = null;
        state.docMatches = [];
        state.activeMatchIdx = -1;
        state.loadToken += 1;
        updateFindBarUi();
        $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].preview_empty)}</div>`;
        $("#results-count").textContent = `${hits.length}`;
        const modeLabels = {
          search: state.lang === "zh" ? "BM25 关键词" : "BM25",
          vsearch: state.lang === "zh" ? "纯语义向量" : "Vector",
          query_fast: state.lang === "zh" ? "快速混合" : "Fast Hybrid",
          query: state.lang === "zh" ? "深度混合精排" : "Deep Hybrid"
        };
        const modeLabel = modeLabels[res.mode] || res.mode.toUpperCase();
        $("#search-meta").textContent = state.lang === "zh"
          ? `${modeLabel} · ${hits.length} 条结果 · ${elapsed} ms`
          : `${modeLabel} · ${hits.length} hit(s) · ${elapsed} ms`;

        const list = $("#results-list");
        if (!hits.length) {
          list.innerHTML = `<div class="empty-state">${state.lang === "zh" ? "未找到匹配文档，可尝试切换关键词或检查集合索引。" : "No hits found."}</div>`;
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

    $(".preview-pane").addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f" && state.currentDoc) {
        e.preventDefault();
        const inp = $("#preview-find-input");
        inp.focus();
        inp.select();
      } else if (e.key === "F3" && state.currentDoc) {
        e.preventDefault();
        stepMatch(e.shiftKey ? -1 : 1);
      }
    });

    $("#btn-copy-doc").addEventListener("click", async () => {
      if (!state.currentDoc) return;
      try {
        await navigator.clipboard.writeText(state.currentDoc.file);
        showToast(`Copied ${state.currentDoc.file}`);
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
        showToast("Collection indexed!");
        $("#col-path").value = "";
        $("#col-name").value = "";
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      }
    });

    // Tasks
    $$(".task-btn").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const kind = btn.getAttribute("data-kind");
        try {
          await api("/api/tasks/run", {
            method: "POST",
            body: JSON.stringify({ kind })
          });
          showToast(`Started ${kind}`);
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
      const modelsDir = storage.models_dir || "models/";
      const msg = state.lang === "zh"
        ? `确认清除当前索引「${idx}」的数据库文件吗？\n\n将删除：\n• ${dbPath}（含已建全文与向量数据）\n\n将保留：\n• 已登记的文件夹路径配置（.yml）\n• 已下载的模型缓存（${modelsDir}）\n\n清除后可随时点击「增量扫描 (update)」重新建库。`
        : `Clear index database for '${idx}'?\n\nWill remove:\n• ${dbPath} (indexed documents & vectors)\n\nWill preserve:\n• Registered collection folders (.yml)\n• Downloaded GGUF models (${modelsDir})\n\nYou can rebuild anytime via Scan (update).`;
      if (!window.confirm(msg)) return;
      const btn = $("#btn-reset-index");
      btn.disabled = true;
      try {
        const res = await api("/api/index/reset", { method: "POST" });
        state.lastHits = [];
        state.currentDoc = null;
        state.currentHitLine = null;
        state.docMatches = [];
        state.activeMatchIdx = -1;
        updateFindBarUi();
        $("#results-list").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].search_empty_hint)}</div>`;
        $("#results-count").textContent = "0";
        $("#preview-body").innerHTML = `<div class="empty-state">${escapeHtml(I18N[state.lang].preview_empty)}</div>`;
        const count = (res.result && res.result.removed_files && res.result.removed_files.length) || 0;
        showToast(state.lang === "zh"
          ? `已清除 ${count} 个索引库文件（目录配置与模型缓存已保留）`
          : `Removed ${count} index DB file(s); collections and models preserved`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      } finally {
        btn.disabled = false;
      }
    });

    // MCP daemon
    $("#btn-mcp-start").addEventListener("click", async () => {
      try {
        const res = await api("/api/mcp/start", { method: "POST" });
        showToast(`MCP HTTP started on :${res.port}`);
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      }
    });

    $("#btn-mcp-stop").addEventListener("click", async () => {
      try {
        await api("/api/mcp/stop", { method: "POST" });
        showToast("MCP HTTP stopped");
        refreshState();
      } catch (err) {
        showToast(err.message, true);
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
      try {
        await api("/api/settings", {
          method: "POST",
          body: JSON.stringify({
            use_hf_mirror: $("#set-hf-mirror").checked,
            force_cpu: $("#set-force-cpu").checked,
            mcp_port: Number($("#set-mcp-port").value) || 8181,
            index_name: $("#set-index-name").value.trim() || "index",
            custom_meme_bin: $("#set-custom-bin").value.trim()
          })
        });
        showToast("Settings saved");
        refreshState();
      } catch (err) {
        showToast(err.message, true);
      }
    });

    // Doctor
    $("#btn-run-doctor").addEventListener("click", async () => {
      const box = $("#doctor-checks");
      box.innerHTML = `<div class="empty-state">Running meme doctor...</div>`;
      try {
        const res = await api("/api/doctor");
        const rep = res.report || {};
        const checks = rep.checks || [];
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
        const nextBox = $("#doctor-next");
        if (rep.next_steps && rep.next_steps.length) {
          nextBox.classList.remove("hidden");
          nextBox.innerHTML = `<strong>Next Steps</strong><ul>${rep.next_steps.map((s) => `<li>${escapeHtml(s)}</li>`).join("")}</ul>`;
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
