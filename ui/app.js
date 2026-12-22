(() => {
  const I18N = {
    zh: {
      page_title: "MemeDesk — 本地笔记与代码搜索控制面板",
      brand_sub: "零模型秒查本地文件正文 · 一键接入 AI 查资料",
      ph_gh_mirror: "可选镜像前缀，如 https://ghfast.top/",
      ph_col_path: "例如 D:\\Qntx\\营销 或 D:\\Notes",
      ph_col_name: "留空则使用目录名",
      ph_col_mask: "例如 **/*.md 或 **/*.{md,rs,ts,py}",
      ph_custom_bin: "留空则自动探测 bin/meme.exe 或系统 PATH",
      btn_wrap: "自动换行",
      log_waiting: "等待任务触发...",
      engine_label: "引擎",
      engine_missing_title: "未检测到 meme.exe 核心引擎",
      engine_missing_desc: "可将 meme.exe 置于同级 bin/ 目录，或在下方一键从 GitHub Release 下载（支持国内加速前缀）。",
      btn_download_engine: "一键下载 meme 引擎",
      onboarding_badge: "第一次使用",
      onboarding_title: "先用零模型秒查正文，再一键接入 AI “按意思找”（原文件不动）",
      btn_refresh: "刷新状态",
      badge_recommended: "推荐",
      ms1_title: "添加资料文件夹",
      ms1_desc: "给笔记/代码起个名，原地建索引",
      ms2_title: "按关键词先搜一次",
      ms2_desc: "零模型秒查正文，支持行号高亮",
      ms3_title: "一键接入 AI 查资料",
      ms3_desc: "接通 Cursor / Claude / Antigravity 或兼容客户端，用更聪明的 AI“按意思找”",
      ms4_title: "纯本地向量（离线进阶）",
      ms4_desc: "仅绝不上云或有独显时按需启用",
      tab_search: "本地检索 & 预览",
      tab_collections: "集合与索引管理",
      tab_mcp: "一键接入 AI (MCP)",
      tab_doctor: "环境与体检",
      search_placeholder: "搜文件正文里的关键词（如 UTM、函数名、报错原文）...",
      mode_bm25: "BM25 极速关键词（零模型，推荐日常使用）",
      mode_fast_hybrid: "关键词+意思 · 快速混合 (跳过深度重排)",
      mode_hybrid: "关键词+意思 · 混合精排 (纯 CPU 下可能极慢)",
      mode_vec: "纯语义向量 (vsearch · 需先下载模型并建向量)",
      all_collections: "全部集合",
      btn_search: "检索",
      searching_deep: "正在对更多候选片段进行本地精排，纯 CPU 下可能需要约 1–2 分钟…",
      searching_fast: "正在检索…",
      search_hint_line: "BM25 极速全文检索 · 无需下载模型，秒级定位正文与行号",
      btn_semantic_via_ai: "想“按意思找”？一键接入 AI →",
      btn_offline_search_toggle: "高级：本地离线语义模式",
      lbl_offline_mode: "本地检索模式",
      hw_notice_title: "真实硬件与耗时提醒",
      hw_notice_desc: "纯本地语义模式需额外下载约 2 GB 模型；默认轻量模型对中文短句区分度有限，且在无独显 / 纯 CPU 下执行混合精排（Qwen3-Reranker-0.6B）重排约 22 个候选块实测耗时约 100 秒。仅建议在「涉密绝不上云 / 具备独立显卡（CUDA、Vulkan、Metal）/ 万级以上文档库」时启用；一般场景优先接入 AI 调用 BM25，准确率更高且秒级响应。",
      offline_vec_missing: "当前索引尚未生成向量（0 条）。如需体验纯本地语义模式，请先准备模型与向量。",
      btn_goto_offline_vectors: "前往准备模型与向量 →",
      results_heading: "命中结果",
      search_empty_hint: "输入正文关键词即可开搜。首次使用请先到「集合与索引管理」添加一个本地文件夹。",
      preview_heading: "文档全文预览",
      btn_raw: "源码 / 渲染",
      btn_copy_uri: "复制 URI",
      btn_copy: "复制",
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
      tasks_heading: "索引维护",
      tasks_hint: "资料新增或修改后点击「增量扫描」同步目录即可立即检索或供 AI 调用，无需下载任何模型。",
      stat_files: "文件数",
      stat_vecs: "已嵌入向量",
      stat_pending: "待向量化",
      stat_size: "索引体积",
      stat_cols: "已配置集合",
      lbl_index_db_path: "索引数据库路径",
      lbl_models_dir_path: "模型缓存目录",
      storage_isolation_note: "不同文件夹默认共用同一索引排序池；如需完全隔离可在「环境与体检」切换「Meme Index 名称」。",
      offline_vec_summary: "高级 / 离线模式：本地语义模型与向量（可选）",
      btn_task_update: "增量扫描 (update)",
      btn_task_pull: "拉取模型 (pull)",
      btn_task_embed: "生成向量 (embed)",
      btn_task_cleanup: "清理缓存 (cleanup)",
      btn_reset_index: "清除索引数据",
      log_heading: "实时任务日志 (SSE)",
      mcp_hero_badge: "推荐“按意思找”主力方案",
      mcp_hero_sub: "零模型下载 · 毫秒级 BM25 · 中文理解取决于你接入的 AI",
      mcp_daemon_heading: "接入你的 AI，直接“按意思”查找全部本地资料",
      mcp_daemon_desc: "MCP 可以理解成让 AI 调用本地查资料工具的连接通道。MemeDesk 负责原地检索，你的 AI 负责理解问题、总结并注明出处，不会拿你的文件训练新模型。",
      mcp_flow_1: "① 你用自然语言提问",
      mcp_flow_2: "② AI 自动拆解关键词调用本地 BM25",
      mcp_flow_3: "③ AI 读取原文片段并注明出处",
      mcp_privacy_line: "隐私提醒：通过 MCP 连接云端 AI 后，AI 读取的相关片段会随对话发送给该服务商；高度涉密文件请仅在本机使用 BM25 或离线向量。",
      mcp_deepseek_note: "使用 DeepSeek 等模型？网页版暂不支持直连本地 MCP；只需在支持 MCP 的客户端（如 Cherry Studio、Cursor、Cline 等）中配置 DeepSeek API，并复制下方任意卡片中的 JSON 配置片段填入即可。",
      prompt_examples_title: "接入后试试这样问（点击复制）：",
      prompt_example_1: "请使用 meme 工具检索我索引库里的相关资料，总结核心结论并注明参考的文件路径。",
      prompt_example_2: "帮我找找之前写过的关于「<填入关键词或主题>」的内容，列出原文关键段落和出处。",
      btn_mcp_start: "启动 HTTP MCP",
      btn_mcp_stop: "停止",
      mcp_clients_heading: "一键写入 AI 软件配置",
      mcp_clients_desc: "自动检测 Cursor、Claude Desktop、Antigravity 配置文件，写入前先创建 .bak 备份；写入后请到对应 AI 软件中确认工具已启用。其他支持 MCP 的客户端可直接点击卡片上的「复制 JSON」。",
      btn_install_skill: "安装 Meme Agent Skill",
      settings_heading: "基础服务设置",
      offline_env_summary: "高级 / 离线模型环境设置（仅使用本地向量时需要）",
      set_mirror_title: "默认启用 HuggingFace 国内镜像 (hf-mirror.com)",
      set_mirror_desc: "所有 pull / embed / MCP 子进程自动注入 HF_ENDPOINT=https://hf-mirror.com",
      set_cpu_title: "强制 CPU 推理 (MEME_FORCE_CPU=1)",
      set_cpu_desc: "若本机无独立显卡或 CUDA 驱动报错，勾选此项可稳定运行向量与重排（纯 CPU 速度较慢）",
      set_mcp_port: "MCP HTTP 端口",
      set_index_name: "Meme Index 名称",
      set_custom_bin: "自定义 meme.exe 路径（可选）",
      btn_save_settings: "保存配置",
      doctor_heading: "系统体检 (meme doctor)",
      btn_run_doctor: "运行体检",
      doctor_empty: "点击「运行体检」检查本地索引、SQLite、模型缓存、AST 解析器及硬件环境。",
      privacy_footer: "使用边界与本地隐私说明：BM25 目录整理与检索均在本机完成（127.0.0.1，不含遥测或上传），原文件留在原位置不作改动；默认读取 .md 笔记，代码需设后缀规则，暂不支持 Word/PDF/图片。接入云端 AI（MCP）后，AI 读取到的相关片段会随对话发送至对应服务商；涉密文件请仅在本机使用 BM25 或可选离线向量。"
    },
    en: {
      page_title: "MemeDesk — Local Notes & Code Search Control Panel",
      brand_sub: "Zero-Model Local Search · 1-Click AI Knowledge Base via MCP",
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
      onboarding_badge: "First Time",
      onboarding_title: "Instant zero-model keyword search, then 1-click AI lookup (files stay in place)",
      btn_refresh: "Refresh",
      badge_recommended: "Recommended",
      ms1_title: "Add Notes / Code Folder",
      ms1_desc: "Name a collection and index contents in place",
      ms2_title: "Keyword Search First",
      ms2_desc: "Zero models needed; line-accurate highlights",
      ms3_title: "Connect Your AI (MCP)",
      ms3_desc: "Let Cursor / Claude / Antigravity or compatible clients search by meaning",
      ms4_title: "Local Vectors (Offline)",
      ms4_desc: "Optional—for strict offline or GPU setups only",
      tab_search: "Search & Preview",
      tab_collections: "Collections & Index",
      tab_mcp: "1-Click AI (MCP)",
      tab_doctor: "Env & Doctor",
      search_placeholder: "Search inside files (e.g. UTM, function names, error text)...",
      mode_bm25: "BM25 Fast Keyword (Zero-model, recommended daily)",
      mode_fast_hybrid: "Keyword + Meaning · Fast Hybrid (No deep rerank)",
      mode_hybrid: "Keyword + Meaning · Deep Hybrid (Slow on CPU)",
      mode_vec: "Vector Only (vsearch · Requires local embeddings)",
      all_collections: "All Collections",
      btn_search: "Search",
      searching_deep: "Reranking local candidate passages; CPU mode may take 1–2 minutes…",
      searching_fast: "Searching…",
      search_hint_line: "BM25 fast full-text search · Zero models required, instant line-level hits",
      btn_semantic_via_ai: "Search by meaning? Connect AI →",
      btn_offline_search_toggle: "Advanced: Offline Semantic Mode",
      lbl_offline_mode: "Local search mode",
      hw_notice_title: "Hardware & Latency Notice",
      hw_notice_desc: "Local semantic modes require ~2 GB of GGUF models; small embedding models have modest Chinese precision, and Qwen3-Reranker-0.6B took ~100s on CPU for ~22 chunks. Enable only for strictly offline/confidential docs, discrete GPUs (CUDA/Vulkan/Metal), or 10k+ file vaults. Otherwise, connect your AI via MCP to query BM25 in milliseconds.",
      offline_vec_missing: "No vectors embedded yet (0). Prepare models and vectors before using local semantic modes.",
      btn_goto_offline_vectors: "Set up models & vectors →",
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
      lbl_col_mask: "File Glob Mask (blank = .md only; required for code)",
      btn_add_col: "Add & Index Folder",
      col_list_heading: "Indexed Collections",
      tasks_heading: "Index Maintenance",
      tasks_hint: "Run Scan (update) after adding or editing files so keyword search and AI MCP stay up to date—zero models needed.",
      stat_files: "Files",
      stat_vecs: "Embedded",
      stat_pending: "Pending",
      stat_size: "Index Size",
      stat_cols: "Collections",
      lbl_index_db_path: "Index Database Path",
      lbl_models_dir_path: "Models Cache Dir",
      storage_isolation_note: "Collections in the same index share default ranking; switch Meme Index Name in Env & Doctor for full isolation.",
      offline_vec_summary: "Advanced / Offline: Local Semantic Models & Vectors (Optional)",
      btn_task_update: "Scan (update)",
      btn_task_pull: "Pull Models (pull)",
      btn_task_embed: "Embed Vectors (embed)",
      btn_task_cleanup: "Cleanup Cache",
      btn_reset_index: "Clear Index Data",
      log_heading: "Live Task Stream (SSE)",
      mcp_hero_badge: "Recommended semantic search path",
      mcp_hero_sub: "Zero model downloads · Millisecond BM25 · Understanding powered by your AI",
      mcp_daemon_heading: "Connect Your AI to Search Local Docs by Meaning",
      mcp_daemon_desc: "MCP lets AI tools call MemeDesk directly. MemeDesk indexes and locates passages in place while your AI understands, summarizes, and cites paths—never training a new model.",
      mcp_flow_1: "① Ask in natural language",
      mcp_flow_2: "② AI expands keywords & queries local BM25",
      mcp_flow_3: "③ AI reads matching excerpts with file citations",
      mcp_privacy_line: "Privacy: When connected to a cloud AI, retrieved excerpts are sent with your chat to that provider. Keep sensitive files on local BM25 or offline vectors.",
      mcp_deepseek_note: "Using DeepSeek? The web chat cannot connect to local MCP directly; configure DeepSeek API in an MCP-capable client (such as Cherry Studio, Cursor, or Cline) and paste the JSON snippet from any card below.",
      prompt_examples_title: "Try asking after connecting (click to copy):",
      prompt_example_1: "Use the meme tool to search my indexed local notes, summarize the key takeaways, and cite the source file paths.",
      prompt_example_2: "Find anything I previously wrote about \"<topic or keyword>\" and list the key excerpts with file paths.",
      btn_mcp_start: "Start HTTP MCP",
      btn_mcp_stop: "Stop",
      mcp_clients_heading: "1-Click Client MCP Configuration",
      mcp_clients_desc: "Detects Cursor, Claude Desktop, and Antigravity configs with automatic .bak backups. Confirm the tool is enabled in your AI app. For other MCP clients, click Copy JSON on any card.",
      btn_install_skill: "Install Meme Agent Skill",
      settings_heading: "Basic Service Settings",
      offline_env_summary: "Advanced / Offline Model Settings (Only for local vectors)",
      set_mirror_title: "Enable hf-mirror.com by default",
      set_mirror_desc: "Injects HF_ENDPOINT=https://hf-mirror.com into pull, embed, and MCP subprocesses",
      set_cpu_title: "Force CPU Inference (MEME_FORCE_CPU=1)",
      set_cpu_desc: "Recommended if no discrete GPU is available or CUDA/Vulkan throws driver errors (slow on CPU)",
      set_mcp_port: "MCP HTTP Port",
      set_index_name: "Meme Index Name",
      set_custom_bin: "Custom meme binary path (optional)",
      btn_save_settings: "Save Settings",
      doctor_heading: "System Diagnostics (meme doctor)",
      btn_run_doctor: "Run Doctor",
      doctor_empty: "Click Run Doctor to check index DB, SQLite, GGUF cache, AST support, and device acceleration.",
      privacy_footer: "Scope & Privacy: BM25 indexing and search stay local (127.0.0.1, zero telemetry) and files never move. Defaults to .md notes (code requires glob mask; no Word/PDF/images). Cloud AI MCP sends retrieved snippets in chat to your AI provider; keep sensitive docs on local BM25 or optional offline vectors."
    }
  };

  let state = {
    lang: "zh",
    rawMode: false,
    wrapLines: false,
    currentDoc: null,
    currentHitLine: null,
    lastQuery: "",
    lastHits: [],
    lastSearchMode: "search",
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

  function switchTab(name, opts = {}) {
    $$(".tab").forEach((t) => t.classList.toggle("active", t.getAttribute("data-tab") === name));
    $$(".tab-panel").forEach((p) => p.classList.toggle("active", p.id === `panel-${name}`));
    if (name === "mcp") loadMcpConfigs();
    if (opts.openOfflineVectors) {
      const det = $("#offline-vector-details");
      if (det) {
        det.open = true;
        det.scrollIntoView({ behavior: "smooth", block: "nearest" });
      }
    }
  }

  function updateOfflineSearchBadge() {
    const badge = $("#active-offline-badge");
    const mode = $("#search-mode")?.value || "search";
    if (!badge) return;
    if (mode === "search") {
      badge.classList.add("hidden");
      return;
    }
    const labels = {
      vsearch: state.lang === "zh" ? "当前：纯语义向量" : "Active: Vector",
      query_fast: state.lang === "zh" ? "当前：快速混合" : "Active: Fast Hybrid",
      query: state.lang === "zh" ? "当前：混合精排" : "Active: Deep Hybrid"
    };
    badge.textContent = labels[mode] || mode;
    badge.classList.remove("hidden");
  }

  function updateOfflineVecWarning() {
    const warn = $("#offline-vec-warning");
    const drawerOpen = !$("#offline-search-drawer")?.classList.contains("hidden");
    const vecs = Number(state.lastData?.status?.vectors_embedded || 0);
    if (!warn) return;
    warn.classList.toggle("hidden", !(drawerOpen && vecs === 0));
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
    updateOfflineSearchBadge();
    if (!state.currentDoc) {
      const title = $("#preview-title");
      if (title) title.textContent = dict.preview_heading;
    }
    if (state.lastQuery) {
      const labels = {
        search: state.lang === "zh" ? "BM25 关键词" : "BM25",
        vsearch: state.lang === "zh" ? "纯语义向量" : "Vector",
        query_fast: state.lang === "zh" ? "快速混合" : "Fast Hybrid",
        query: state.lang === "zh" ? "深度混合精排" : "Deep Hybrid"
      };
      const label = labels[state.lastSearchMode] || state.lastSearchMode;
      const count = state.lastHits.length;
      $("#search-meta").textContent = state.lang === "zh"
        ? `${label} · ${count} 条结果 · ${state.lastSearchElapsed} ms`
        : `${label} · ${count} hit(s) · ${state.lastSearchElapsed} ms`;
      if (!count) {
        $("#results-list").innerHTML = `<div class="empty-state">${state.lang === "zh" ? "未找到匹配文档，可尝试切换关键词或检查集合索引。" : "No hits found."}</div>`;
      }
    }
    if (state.lastData) {
      const vecs = Number(state.lastData.status?.vectors_embedded || 0);
      const badge = $("#offline-vec-badge");
      if (badge) {
        badge.textContent = vecs > 0
          ? (state.lang === "zh" ? `已就绪 · ${vecs} 向量` : `Ready · ${vecs} vectors`)
          : (state.lang === "zh" ? "未启用 · 无需下载" : "Optional · No download");
        badge.classList.toggle("badge-accent", vecs > 0);
      }
    }
    if (rerenderDynamic && state.lastData) {
      const formState = {
        mirror: $("#set-hf-mirror").checked,
        cpu: $("#set-force-cpu").checked,
        port: $("#set-mcp-port").value,
        index: $("#set-index-name").value,
        bin: $("#set-custom-bin").value
      };
      renderState(state.lastData, false);
      $("#set-hf-mirror").checked = formState.mirror;
      $("#set-force-cpu").checked = formState.cpu;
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
      let line = rawLine;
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

    // Milestones (reflect real live state instead of permanent one-way latches)
    const cols = data.collections || [];
    const ms = (data.settings && data.settings.milestones) || {};
    const hasCollection = cols.length > 0;
    const hasSearch = !!ms.ran_search;
    const hasMcp = !!data.mcp_configured;
    const hasVectors = !!(data.status && Number(data.status.vectors_embedded) > 0);
    $("#ms-collection").classList.toggle("done", hasCollection);
    $("#ms-search").classList.toggle("done", hasSearch);
    $("#ms-mcp").classList.toggle("done", hasMcp);
    $("#ms-models").classList.toggle("done", hasVectors);
    const onboardingDone = hasCollection && hasSearch && hasMcp;
    $("#onboarding-strip").classList.toggle("hidden", onboardingDone);

    // Collection dropdown & list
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

    // Status stats & storage paths
    const st = data.status || {};
    const vecs = Number(st.vectors_embedded || 0);
    $("#st-files").textContent = st.total_files || "0";
    $("#st-vecs").textContent = st.vectors_embedded || "0";
    $("#st-pending").textContent = st.pending_vectors || "0";
    $("#st-size").textContent = st.size || "-";
    $("#st-cols-count").textContent = String(cols.length);
    $("#col-stats-badge").textContent = state.lang === "zh" ? `${cols.length} 个集合` : `${cols.length} collections`;
    $("#status-summary").textContent = st.updated_ago
      ? (state.lang === "zh" ? `索引更新 ${st.updated_ago}` : `Index updated ${st.updated_ago}`)
      : "";
    const vecBadge = $("#offline-vec-badge");
    if (vecBadge) {
      vecBadge.textContent = vecs > 0
        ? (state.lang === "zh" ? `已就绪 · ${vecs} 向量` : `Ready · ${vecs} vectors`)
        : (state.lang === "zh" ? "未启用 · 无需下载" : "Optional · No download");
      vecBadge.classList.toggle("badge-accent", vecs > 0);
    }
    updateOfflineVecWarning();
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
      card.addEventListener("click", () => {
        const dest = card.getAttribute("data-goto");
        if (dest === "collections-offline") {
          switchTab("collections", { openOfflineVectors: true });
        } else {
          switchTab(dest);
        }
      });
    });

    $("#btn-goto-mcp-cta").addEventListener("click", () => switchTab("mcp"));
    $("#btn-goto-offline-vectors").addEventListener("click", () => {
      switchTab("collections", { openOfflineVectors: true });
    });

    $("#btn-toggle-offline-search").addEventListener("click", () => {
      const drawer = $("#offline-search-drawer");
      const btn = $("#btn-toggle-offline-search");
      const caret = $("#offline-toggle-caret");
      const isOpening = drawer.classList.contains("hidden");
      drawer.classList.toggle("hidden", !isOpening);
      btn.setAttribute("aria-expanded", String(isOpening));
      caret.textContent = isOpening ? "▾" : "▸";
      if (!isOpening) {
        // Collapsing resets back to BM25 so users never trigger slow CPU rerank unexpectedly
        $("#search-mode").value = "search";
      }
      updateOfflineSearchBadge();
      updateOfflineVecWarning();
    });

    $("#search-mode").addEventListener("change", updateOfflineSearchBadge);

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

    // Search
    $("#form-search").addEventListener("submit", async (e) => {
      e.preventDefault();
      const query = $("#search-query").value.trim();
      if (!query) {
        const message = state.lang === "zh" ? "请先输入要检索的内容。" : "Enter a search query first.";
        $("#search-meta").textContent = message;
        showToast(message, true);
        $("#search-query").focus();
        return;
      }
      const drawerOpen = !$("#offline-search-drawer").classList.contains("hidden");
      const mode = drawerOpen ? ($("#search-mode").value || "search") : "search";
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
        state.lastSearchMode = res.mode;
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

    // Tasks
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
        state.lastQuery = "";
        state.lastSearchMode = "search";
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
          ? `已清除 ${count} 个索引库文件（目录配置与模型缓存已保留）`
          : `Removed ${count} index DB file(s); collections and models preserved`);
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
            use_hf_mirror: $("#set-hf-mirror").checked,
            force_cpu: $("#set-force-cpu").checked,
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

    // Doctor
    $("#btn-run-doctor").addEventListener("click", async () => {
      const box = $("#doctor-checks");
      box.innerHTML = `<div class="empty-state">${escapeHtml(state.lang === "zh" ? "正在运行 meme doctor…" : "Running meme doctor...")}</div>`;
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
          nextBox.innerHTML = `<strong>${escapeHtml(state.lang === "zh" ? "建议下一步" : "Next Steps")}</strong><ul>${rep.next_steps.map((s) => `<li>${escapeHtml(s)}</li>`).join("")}</ul>`;
        } else {
          nextBox.classList.add("hidden");
        }
        const hwHint = $("#doctor-hw-hint");
        const cpuProbe = checks.find((c) => /device probe/i.test(c.label) && /running on cpu/i.test(c.detail));
        if (hwHint && cpuProbe) {
          hwHint.classList.remove("hidden");
          hwHint.innerHTML = state.lang === "zh"
            ? `<strong>硬件探测解读：当前为纯 CPU 环境</strong><p>未检测到 Metal / CUDA / Vulkan 加速。日常建议优先使用 BM25 +「一键接入 AI (MCP)」进行语义查找；纯本地语义重排在 CPU 上耗时较长。</p>`
            : `<strong>Hardware Probe: CPU-only Environment</strong><p>No Metal / CUDA / Vulkan GPU acceleration detected. Use BM25 + AI MCP for daily semantic search; local CPU reranking is slow.</p>`;
        } else if (hwHint) {
          hwHint.classList.add("hidden");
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
