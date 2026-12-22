"use strict";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (id) => document.getElementById(id);

// DOM references
const tabBar = $("tabBar");
const tabs = Array.from(document.querySelectorAll(".tab"));
const pages = Array.from(document.querySelectorAll(".tab-page"));

const projectCombo = $("projectCombo");
const modeControl = $("modeControl");
const dropZone = $("dropZone");
const fileCountLabel = $("fileCountLabel");

const refreshProjectsBtn = $("refreshProjectsBtn");
const projectList = $("projectList");
const projectDetails = $("projectDetails");
const loadProjectBtn = $("loadProjectBtn");
const saveCurrentBtn = $("saveCurrentBtn");
const deleteProjectBtn = $("deleteProjectBtn");

const chipGroup = $("chipGroup");
const selectAllBtn = $("selectAllBtn");
const clearAllBtn = $("clearAllBtn");
const resetDefaultBtn = $("resetDefaultBtn");
const excludeList = $("excludeList");
const excludeInput = $("excludeInput");
const addExcludeBtn = $("addExcludeBtn");
const removeExcludeBtn = $("removeExcludeBtn");
const hiddenCb = $("hiddenCb");
const openFolderCb = $("openFolderCb");
const rememberDirCb = $("rememberDirCb");
const formatCombo = $("formatCombo");
const saveSettingsBtn = $("saveSettingsBtn");

const logSearch = $("logSearch");
const logFilter = $("logFilter");
const logClearBtn = $("logClearBtn");
const logCopyBtn = $("logCopyBtn");
const logExportBtn = $("logExportBtn");
const logAutoScroll = $("logAutoScroll");
const logText = $("logText");

const fileCountStats = $("fileCountStats");
const filePreviewList = $("filePreviewList");
const statsGrid = $("statsGrid");

const outputDisplay = $("outputDisplay");
const recentCombo = $("recentCombo");
const browseOutputBtn = $("browseOutputBtn");
const copyBtn = $("copyBtn");

const progressBar = $("progressBar");
const progressChunk = $("progressChunk");
const progressText = $("progressText");
const timeLabel = $("timeLabel");
const processedLabel = $("processedLabel");

const btnStart = $("btnStart");
const btnPause = $("btnPause");
const btnCancel = $("btnCancel");
const livePreview = $("livePreview");

const modalOverlay = $("modalOverlay");
const modalTitle = $("modalTitle");
const modalText = $("modalText");
const modalInput = $("modalInput");
const modalButtons = $("modalButtons");

const statusDot = $("statusDot");
const statusText = $("statusText");

const settingsSplitter = $("settingsSplitter");
const splitLeft = $("splitLeft");
const splitRight = $("splitRight");
const splitHandle = $("splitHandle");

const STATUS_COLORS = {
  ready: "#4a9a5a",
  processing: "#4a6fa5",
  warning: "#c9a84a",
  error: "#c94a4a",
  idle: "#cccccc",
};

const state = {
  settings: null,
  extensionChoices: [],
  defaultExtensions: [],
  inputPath: "",
  outputPath: "",
  isSingleFileMode: false,
  currentProjectName: null,
  fileDirty: false,
  selectedProjectName: null,
  dropZonePath: "",
  scanning: false,
  paused: false,
  statusResetTimer: null,
  projects: [],
};

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

function pad2(n) {
  return String(n).padStart(2, "0");
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (c) => ({
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    '"': "&quot;",
    "'": "&#39;",
  }[c]));
}

function formatSize(sizeBytes) {
  const n = Number(sizeBytes) || 0;
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function basename(p) {
  if (!p) return "";
  const s = String(p).replace(/[\\/]+$/, "");
  if (!s) return String(p);
  const i = Math.max(s.lastIndexOf("/"), s.lastIndexOf("\\"));
  return i >= 0 ? s.slice(i + 1) : s;
}

function dirname(p) {
  if (!p) return "";
  const s = String(p).replace(/[\\/]+$/, "");
  if (!s) return "";
  const i = Math.max(s.lastIndexOf("/"), s.lastIndexOf("\\"));
  if (i < 0) return "";
  if (i === 0) return s.slice(0, 1);
  if (i === 2 && s[1] === ":") return s.slice(0, 3);
  return s.slice(0, i);
}

function splitExt(name) {
  const i = name.lastIndexOf(".");
  if (i <= 0) return [name, ""];
  let leading = 0;
  while (leading < name.length && name[leading] === ".") leading++;
  if (i < leading) return [name, ""];
  return [name.slice(0, i), name.slice(i)];
}

function stemOf(p) {
  return splitExt(basename(p))[0];
}

function joinPath(dir, name) {
  if (!dir) return name;
  if (/[\\/]$/.test(dir)) return dir + name;
  return dir + "\\" + name;
}

function nowTime() {
  const d = new Date();
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}:${pad2(d.getSeconds())}`;
}

function nowDateStamp() {
  const d = new Date();
  return `${d.getFullYear()}${pad2(d.getMonth() + 1)}${pad2(d.getDate())}`;
}

function nowDateMinute() {
  const d = new Date();
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())} ${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
}

function autoFilename(inputPath, isSingleFile, outputFormat) {
  const stem = isSingleFile ? stemOf(inputPath) : basename(inputPath);
  const extMap = { txt: ".txt", json: ".json", md: ".md" };
  const ext = extMap[outputFormat] || ".txt";
  return `${stem}_extract_${nowDateStamp()}${ext}`;
}

// ---------------------------------------------------------------------------
// Status indicator
// ---------------------------------------------------------------------------

function setStatus(status, text) {
  statusDot.style.backgroundColor = STATUS_COLORS[status] || STATUS_COLORS.idle;
  if (text !== undefined && text !== null) statusText.textContent = text;
}

function scheduleStatusReset() {
  if (state.statusResetTimer) clearTimeout(state.statusResetTimer);
  state.statusResetTimer = setTimeout(() => {
    state.statusResetTimer = null;
    setStatus("ready", "Ready");
  }, 2000);
}

// ---------------------------------------------------------------------------
// Modal dialogs
// ---------------------------------------------------------------------------

let modalResolver = null;

function showModal({ title, text, buttons, input }) {
  return new Promise((resolve) => {
    modalResolver = resolve;
    modalTitle.textContent = title || "";
    modalText.textContent = text || "";
    modalText.style.display = text ? "block" : "none";
    if (input) {
      modalInput.style.display = "block";
      modalInput.value = input.value || "";
      modalInput.placeholder = input.placeholder || "";
    } else {
      modalInput.style.display = "none";
      modalInput.value = "";
    }
    modalButtons.innerHTML = "";
    const items = buttons || [{ label: "OK", value: true }];
    for (const b of items) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn " + (b.style || "");
      btn.textContent = b.label;
      if (b.value === false || b.value === null) btn.dataset.cancel = "1";
      btn.addEventListener("click", () => {
        closeModal({ value: b.value, input: input ? modalInput.value : undefined });
      });
      modalButtons.appendChild(btn);
    }
    modalOverlay.style.display = "flex";
    setTimeout(() => {
      if (input) {
        modalInput.focus();
        modalInput.select();
      } else {
        const first = modalButtons.querySelector("button");
        if (first) first.focus();
      }
    }, 0);
  });
}

function closeModal(result) {
  modalOverlay.style.display = "none";
  const resolve = modalResolver;
  modalResolver = null;
  if (resolve) resolve(result);
}

function alertDialog(title, text) {
  return showModal({
    title,
    text,
    buttons: [{ label: "OK", value: true }],
  });
}

async function confirmDialog(title, text) {
  const result = await showModal({
    title,
    text,
    buttons: [
      { label: "Yes", value: true },
      { label: "No", value: false, style: "secondary" },
    ],
  });
  return !!(result && result.value);
}

async function promptDialog(title, label, initial) {
  const result = await showModal({
    title,
    text: label,
    input: { value: initial || "", placeholder: "" },
    buttons: [
      { label: "OK", value: true },
      { label: "Cancel", value: false, style: "secondary" },
    ],
  });
  if (!result || !result.value) return null;
  return result.input;
}

document.addEventListener("keydown", (e) => {
  if (modalOverlay.style.display === "none") return;
  if (e.key === "Escape") {
    e.preventDefault();
    closeModal({ value: null, input: undefined });
  } else if (e.key === "Enter") {
    e.preventDefault();
    const primary =
      modalButtons.querySelector("button:not([data-cancel])") ||
      modalButtons.querySelector("button");
    if (primary) primary.click();
  }
});

// ---------------------------------------------------------------------------
// Log viewer
// ---------------------------------------------------------------------------

let logLines = [];
let logCounter = 0;

function formatLogLine(num, timestamp, level, message) {
  const prefixMap = { info: "[INFO]", warning: "[WARN]", error: "[ERROR]" };
  const lvl = String(level || "info").toLowerCase();
  const prefix = prefixMap[lvl] || "[INFO]";
  let color = "var(--text)";
  if (lvl === "warning") color = "var(--warning)";
  else if (lvl === "error") color = "var(--error)";
  const numStr = String(num).padStart(4, " ");
  return (
    `<div class="log-line"><span class="log-num">${numStr}</span> ` +
    `<span style="color:${color}">[${escapeHtml(timestamp)}] ${prefix} ${escapeHtml(message)}</span></div>`
  );
}

function appendLog(message, level = "info") {
  const timestamp = nowTime();
  const lvl = String(level || "info").toLowerCase();
  logLines.push({ t: timestamp, level: lvl, m: message });
  logCounter += 1;
  logText.insertAdjacentHTML(
    "beforeend",
    formatLogLine(logCounter, timestamp, lvl, message)
  );
  if (logAutoScroll.checked) logText.scrollTop = logText.scrollHeight;
}

function filterLogs() {
  const search = logSearch.value.toLowerCase();
  const levelFilter = logFilter.value.toLowerCase();
  logText.innerHTML = "";
  let counter = 0;
  for (const { t, level, m } of logLines) {
    if (levelFilter !== "all" && !level.startsWith(levelFilter.slice(0, 4))) {
      continue;
    }
    if (search && !String(m).toLowerCase().includes(search)) continue;
    counter += 1;
    logText.insertAdjacentHTML("beforeend", formatLogLine(counter, t, level, m));
  }
}

function clearLogs() {
  logText.innerHTML = "";
  logLines = [];
  logCounter = 0;
}

async function copyAllLogs() {
  const text = logLines.map(({ t, m }) => `[${t}] ${m}`).join("\n");
  try {
    await invoke("copy_text", { text });
  } catch (e) {
    appendLog(`Failed to copy: ${e}`, "error");
  }
}

async function exportLogs() {
  let path;
  try {
    path = await invoke("browse_logs");
  } catch (e) {
    return;
  }
  if (!path) return;
  const prefixMap = { info: "[INFO]", warning: "[WARN]", error: "[ERROR]" };
  const content = logLines
    .map(({ t, level, m }) => `[${t}] ${prefixMap[level] || "[INFO]"} ${m}\n`)
    .join("");
  try {
    await invoke("write_text_file", { path, content });
  } catch (e) {
    appendLog(`Export failed: ${e}`, "error");
  }
}

// ---------------------------------------------------------------------------
// Stats panel
// ---------------------------------------------------------------------------

const STAT_KEYS = [
  ["Progress", "progress"],
  ["Total Files", "total_files"],
  ["Total Size", "total_size"],
  ["File Types", "file_types"],
  ["Processing Time", "elapsed"],
  ["Memory Usage", "memory"],
  ["Errors", "errors"],
];

const statCards = {};
const statValues = {};

function buildStatsGrid() {
  statsGrid.innerHTML = "";
  for (const [title, key] of STAT_KEYS) {
    const card = document.createElement("div");
    card.className = "stat-card";
    const titleEl = document.createElement("div");
    titleEl.className = "stat-title";
    titleEl.textContent = title;
    const valueEl = document.createElement("div");
    valueEl.className = "stat-value";
    valueEl.textContent = "---";
    card.append(titleEl, valueEl);
    statsGrid.appendChild(card);
    statCards[key] = card;
    statValues[key] = valueEl;
  }
}

function setStatValue(key, value) {
  if (statValues[key]) statValues[key].textContent = value;
}

function updateStatsPanel(stats) {
  if (!stats) return;
  setStatValue("progress", `${stats.progress_percent}%`);
  setStatValue("total_files", String(stats.total_files));
  setStatValue("total_size", formatSize(stats.total_size));

  const fileTypes = stats.file_types || {};
  const entries = Object.keys(fileTypes)
    .sort()
    .map((ext) => [ext, fileTypes[ext]]);
  if (entries.length > 0) {
    const items = entries.map(
      ([ext, count]) => `${ext}: ${count} file${count !== 1 ? "s" : ""}`
    );
    const typesStr =
      items.slice(0, 3).join(", ") + (items.length > 3 ? "..." : "");
    setStatValue("file_types", typesStr);
    if (statCards.file_types) statCards.file_types.title = items.join("\n");
  } else {
    setStatValue("file_types", "---");
    if (statCards.file_types) {
      statCards.file_types.title = "No file types recorded yet";
    }
  }

  const elapsed = Number(stats.elapsed) || 0;
  let timeStr;
  if (elapsed < 60) {
    timeStr = `${elapsed.toFixed(1)}s`;
  } else if (elapsed < 3600) {
    timeStr = `${Math.floor(elapsed / 60)}m ${Math.floor(elapsed % 60)}s`;
  } else {
    timeStr = `${Math.floor(elapsed / 3600)}h ${Math.floor((elapsed % 3600) / 60)}m`;
  }
  setStatValue("elapsed", timeStr);
  setStatValue("memory", stats.memory_usage);
  setStatValue("errors", String(stats.errors));
}

function resetStatsPanel() {
  for (const key of Object.keys(statValues)) {
    setStatValue(key, key === "progress" ? "0%" : "---");
  }
}

// ---------------------------------------------------------------------------
// Tabs
// ---------------------------------------------------------------------------

function switchTab(index) {
  tabs.forEach((tab) => {
    tab.classList.toggle("active", Number(tab.dataset.tab) === index);
  });
  pages.forEach((page) => {
    page.classList.toggle("active", Number(page.dataset.page) === index);
  });
}

// ---------------------------------------------------------------------------
// Drop zone
// ---------------------------------------------------------------------------

function renderDropZone(path, kind) {
  const main = document.createElement("div");
  main.className = "dz-main";
  const sub = document.createElement("div");
  sub.className = "dz-sub";
  if (path) {
    const isFile = kind === "file";
    let text = isFile ? basename(path) : path;
    if (text.length > 70) text = "..." + text.slice(-67);
    main.textContent = `${isFile ? "\u{1F4C4}" : "\u{1F4C1}"}  ${text}`;
    sub.textContent = isFile ? "Single file" : "Project folder";
    dropZone.classList.add("has-path");
  } else {
    main.textContent = "Drag & drop a file or folder here";
    sub.textContent = "Click to browse or drag and drop";
    dropZone.classList.remove("has-path");
  }
  dropZone.innerHTML = "";
  dropZone.append(main, sub);
}

async function setDropZonePath(path) {
  state.dropZonePath = path;
  if (!path) {
    renderDropZone("", "other");
    return;
  }
  let kind = "other";
  try {
    kind = await invoke("path_kind", { path });
  } catch (_) {
    kind = "other";
  }
  if (state.dropZonePath !== path) return;
  renderDropZone(path, kind);
}

// ---------------------------------------------------------------------------
// Settings & UI state
// ---------------------------------------------------------------------------

function markDirty() {
  state.fileDirty = true;
}

function updateStartButton() {
  btnStart.disabled = !(state.inputPath && state.outputPath) || state.scanning;
}

async function persistSettings() {
  try {
    await invoke("save_settings", { settings: state.settings });
  } catch (e) {
    appendLog(`Failed to save settings: ${e}`, "error");
  }
}

async function saveCurrentSettings() {
  state.settings.extensions = getActiveExtensions();
  state.settings.include_hidden_files = hiddenCb.checked;
  state.settings.open_folder_after = openFolderCb.checked;
  state.settings.remember_output_dir = rememberDirCb.checked;
  state.settings.output_format = formatCombo.value;
  state.settings.exclude_dirs = getExcludeDirs();
  await persistSettings();
}

function refreshRecentCombo() {
  const recents = (state.settings && state.settings.recent_outputs) || [];
  recentCombo.innerHTML = "";
  if (recents.length === 0) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = "Recent outputs...";
    opt.disabled = true;
    opt.selected = true;
    recentCombo.appendChild(opt);
    return;
  }
  for (const p of recents) {
    const opt = document.createElement("option");
    opt.value = p;
    opt.textContent = p;
    recentCombo.appendChild(opt);
  }
  recentCombo.value = recents[0];
}

async function autoPopulateOutputPath() {
  if (!state.inputPath) return;
  const lastDir = state.settings.last_output_dir;
  if (!lastDir) return;
  let exists = false;
  try {
    exists = await invoke("dir_exists", { path: lastDir });
  } catch (_) {
    exists = false;
  }
  if (!exists) return;
  const autoName = autoFilename(
    state.inputPath,
    state.isSingleFileMode,
    state.settings.output_format
  );
  state.outputPath = joinPath(lastDir, autoName);
  outputDisplay.textContent = state.outputPath;
  updateStartButton();
}

async function scanPreview() {
  if (!state.inputPath) return;
  try {
    const info = await invoke("preview_count", { path: state.inputPath });
    if (info.kind === "file") {
      fileCountLabel.textContent = "1 file selected";
    } else {
      fileCountLabel.textContent = `~${info.count} files in project (before filtering)`;
    }
  } catch (e) {
    fileCountLabel.textContent = "Unable to scan project folder";
    appendLog(`Could not scan project folder: ${e}`, "error");
  }
}

// ---------------------------------------------------------------------------
// Extension chips
// ---------------------------------------------------------------------------

function buildChips(choices, defaults, activeExts) {
  state.extensionChoices = choices;
  state.defaultExtensions = defaults;
  const activeList = (activeExts || []).filter((e) => choices.includes(e));
  const allActive = activeList.length === 0;
  chipGroup.innerHTML = "";
  for (const ext of choices) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "chip";
    chip.dataset.ext = ext;
    chip.textContent = ext;
    if (allActive || activeList.includes(ext)) chip.classList.add("active");
    chip.addEventListener("click", () => {
      chip.classList.toggle("active");
      markDirty();
    });
    chipGroup.appendChild(chip);
  }
}

function setAllChips(active) {
  for (const chip of chipGroup.querySelectorAll(".chip")) {
    chip.classList.toggle("active", active);
  }
}

function resetChipsToDefaults() {
  const defaults = state.defaultExtensions || [];
  for (const chip of chipGroup.querySelectorAll(".chip")) {
    chip.classList.toggle("active", defaults.includes(chip.dataset.ext));
  }
  appendLog("Extensions reset to defaults", "info");
}

function getActiveExtensions() {
  return Array.from(chipGroup.querySelectorAll(".chip.active")).map(
    (c) => c.dataset.ext
  );
}

// ---------------------------------------------------------------------------
// Excluded directories
// ---------------------------------------------------------------------------

function renderExcludeList(dirs) {
  excludeList.innerHTML = "";
  for (const d of dirs || []) {
    const item = document.createElement("div");
    item.className = "list-item";
    item.textContent = d;
    excludeList.appendChild(item);
  }
}

function getExcludeDirs() {
  return Array.from(excludeList.querySelectorAll(".list-item")).map(
    (el) => el.textContent
  );
}

function addExcludeDir() {
  const name = excludeInput.value.trim();
  if (!name) return;
  const item = document.createElement("div");
  item.className = "list-item";
  item.textContent = name;
  excludeList.appendChild(item);
  excludeInput.value = "";
  markDirty();
}

function removeExcludeDir() {
  const selected = excludeList.querySelector(".list-item.selected");
  if (selected) {
    selected.remove();
    appendLog("Excluded directory removed");
    markDirty();
  } else {
    appendLog("No excluded directory selected to remove", "warning");
  }
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

async function refreshProjectList() {
  let projects = [];
  try {
    projects = await invoke("get_projects");
  } catch (e) {
    projects = [];
  }
  state.projects = projects;
  state.selectedProjectName = null;
  projectList.innerHTML = "";
  const sorted = projects.slice().sort((a, b) => {
    const ta = a.timestamp || "";
    const tb = b.timestamp || "";
    if (ta < tb) return 1;
    if (ta > tb) return -1;
    return 0;
  });
  for (const p of sorted) {
    const item = document.createElement("div");
    item.className = "list-item";
    item.dataset.name = p.name;
    item.textContent = `${p.name}  (${(p.timestamp || "").slice(0, 10)})`;
    projectList.appendChild(item);
  }
  projectDetails.innerHTML = "";
}

async function refreshProjectCombo() {
  let projects = [];
  try {
    projects = await invoke("get_projects");
  } catch (e) {
    projects = [];
  }
  projectCombo.innerHTML = "";
  if (projects.length === 0) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = "(No saved projects)";
    opt.disabled = true;
    opt.selected = true;
    projectCombo.appendChild(opt);
    return;
  }
  for (const p of projects) {
    const opt = document.createElement("option");
    opt.value = p.name;
    opt.textContent = p.name;
    projectCombo.appendChild(opt);
  }
  projectCombo.value = projects[0].name;
}

async function selectProjectItem(item) {
  for (const el of projectList.querySelectorAll(".list-item.selected")) {
    el.classList.remove("selected");
  }
  item.classList.add("selected");
  const name = item.dataset.name;
  state.selectedProjectName = name;
  let projects = [];
  try {
    projects = await invoke("get_projects");
  } catch (_) {
    projects = [];
  }
  const p = projects.find((x) => x.name === name);
  if (!p) return;
  const mode = p.is_single_file_mode ? "Single File" : "Project";
  const exts = (p.extensions || []).slice(0, 10).join(", ") + ((p.extensions || []).length > 10 ? "..." : "");
  projectDetails.innerHTML =
    `<b>${escapeHtml(p.name)}</b>  |  ${mode}  |  ${(p.extensions || []).length} extensions (${escapeHtml(exts)})  |  ` +
    escapeHtml((p.timestamp || "").slice(0, 19).replace("T", " "));
}

function setModeVisual(idx) {
  for (const btn of modeControl.querySelectorAll(".seg-btn")) {
    btn.classList.toggle("active", Number(btn.dataset.idx) === idx);
  }
}

async function loadProject(entry) {
  state.inputPath = entry.input_path || "";
  state.isSingleFileMode = !!entry.is_single_file_mode;
  state.currentProjectName = entry.name;

  const modeIdx = entry.is_single_file_mode ? 1 : 0;
  setModeVisual(modeIdx);
  setDropZonePath(state.inputPath);

  for (const chip of chipGroup.querySelectorAll(".chip")) {
    chip.classList.remove("active");
  }
  const extSet = new Set(entry.extensions || []);
  for (const chip of chipGroup.querySelectorAll(".chip")) {
    if (extSet.has(chip.dataset.ext)) chip.classList.add("active");
  }

  renderExcludeList(entry.exclude_dirs || []);
  hiddenCb.checked = !!entry.include_hidden_files;
  formatCombo.value = entry.output_format || "txt";

  updateStartButton();
  scanPreview();
  await autoPopulateOutputPath();
  switchTab(0);

  setStatus("success", `Loaded: ${entry.name}`);
  scheduleStatusReset();
}

async function loadSelectedProject() {
  if (!state.selectedProjectName) return;
  const name = state.selectedProjectName;
  let projects = [];
  try {
    projects = await invoke("get_projects");
  } catch (_) {
    projects = [];
  }
  const p = projects.find((x) => x.name === name);
  if (!p) return;
  await loadProject(p);
  appendLog(`Loaded project: ${name}`);
}

async function saveCurrentAsProject() {
  if (!state.inputPath) {
    await alertDialog("No Input", "Please select an input path first.");
    return;
  }
  const rawName = await promptDialog("Save Project", "Project name:", "");
  if (rawName !== null && rawName.trim()) {
    const name = rawName.trim();
    await saveCurrentSettings();
    const entry = {
      name,
      input_path: state.inputPath,
      is_single_file_mode: state.isSingleFileMode,
      extensions: getActiveExtensions(),
      exclude_dirs: getExcludeDirs(),
      include_hidden_files: hiddenCb.checked,
      output_format: formatCombo.value,
    };
    try {
      await invoke("save_project", { entry });
    } catch (e) {
      appendLog(`Failed to save project: ${e}`, "error");
      return;
    }
    await refreshProjectList();
    await refreshProjectCombo();
    appendLog(`Project saved: ${name}`, "info");
  }
}

async function deleteSelectedProject() {
  if (!state.selectedProjectName) return;
  const name = state.selectedProjectName;
  const yes = await confirmDialog("Delete Project", `Delete project '${name}'?`);
  if (!yes) return;
  try {
    await invoke("delete_project", { name });
  } catch (e) {
    appendLog(`Failed to delete project: ${e}`, "error");
    return;
  }
  await refreshProjectList();
  await refreshProjectCombo();
  appendLog(`Project deleted: ${name}`, "warning");
}

async function deleteProjectsWhere(predicate) {
  let projects = [];
  try {
    projects = await invoke("get_projects");
  } catch (_) {
    projects = [];
  }
  const filtered = projects.filter((p) => !predicate(p));
  if (filtered.length !== projects.length) {
    await invoke("save_projects", { projects: filtered });
  }
}

// ---------------------------------------------------------------------------
// Mode / input path handling
// ---------------------------------------------------------------------------

function onModeChanged(idx) {
  const newMode = idx === 1;
  if (state.isSingleFileMode === newMode) return;
  state.isSingleFileMode = newMode;
  state.inputPath = "";
  state.outputPath = "";
  setDropZonePath("");
  outputDisplay.textContent = "No output selected";
  updateStartButton();
  fileCountLabel.textContent = "";
  state.currentProjectName = null;
  markDirty();
}

async function onPathDropped(path) {
  state.inputPath = path;
  setDropZonePath(path);
  markDirty();
  let kind = "other";
  try {
    kind = await invoke("path_kind", { path });
  } catch (_) {
    kind = "other";
  }
  if (kind === "file") {
    state.isSingleFileMode = true;
    setModeVisual(1);
  } else if (kind === "dir") {
    state.isSingleFileMode = false;
    setModeVisual(0);
  }
  appendLog(`Input selected: ${path}`);
  updateStartButton();
  scanPreview();
  await autoPopulateOutputPath();
}

async function browseInput() {
  let path = null;
  try {
    if (state.isSingleFileMode) {
      path = await invoke("browse_input", {
        single: true,
        extensions: state.settings.extensions || [],
      });
    } else {
      path = await invoke("browse_input", {
        single: false,
        extensions: [],
      });
    }
  } catch (e) {
    appendLog(`Browse failed: ${e}`, "error");
    return;
  }
  if (path) await onPathDropped(path);
}

async function browseOutput() {
  const baseDir = state.settings.remember_output_dir
    ? state.settings.last_output_dir
    : "";
  const autoName = state.inputPath
    ? autoFilename(
        state.inputPath,
        state.isSingleFileMode,
        state.settings.output_format
      )
    : "output.txt";
  const fmt = state.settings.output_format;
  const filterMap = {
    txt: ["Text (*.txt)", ".txt"],
    json: ["JSON (*.json)", ".json"],
    md: ["Markdown (*.md)", ".md"],
  };
  const [filterLabel, filterExt] = filterMap[fmt] || filterMap.txt;
  let path = null;
  try {
    path = await invoke("browse_output", {
      baseDir,
      fileName: autoName,
      filterLabel,
      filterExt,
    });
  } catch (e) {
    appendLog(`Browse failed: ${e}`, "error");
    return;
  }
  if (path) {
    state.outputPath = path;
    outputDisplay.textContent = path;
    if (state.settings.remember_output_dir) {
      state.settings.last_output_dir = dirname(path);
    }
    await persistSettings();
    appendLog(`Output path: ${path}`);
    updateStartButton();
  }
}

// ---------------------------------------------------------------------------
// Scanning
// ---------------------------------------------------------------------------

function setProgress(value) {
  const v = Math.max(0, Math.min(100, Number(value) || 0));
  progressChunk.style.width = `${v}%`;
  progressText.textContent = `${v}%`;
}

function setPauseLabel(text) {
  const label = btnPause.querySelector(".btn-label");
  if (label) label.textContent = text;
}

function resetControls() {
  state.scanning = false;
  state.paused = false;
  updateStartButton();
  btnPause.disabled = true;
  setPauseLabel("Pause");
  btnCancel.disabled = true;
}

function appendLivePreview(relPath) {
  const item = document.createElement("div");
  item.className = "list-item";
  item.textContent = relPath;
  livePreview.appendChild(item);
  livePreview.scrollTop = livePreview.scrollHeight;
  const count = livePreview.querySelectorAll(".list-item").length;
  fileCountStats.textContent = `${count} files processed`;
}

async function startExtraction() {
  if (!state.inputPath || !state.outputPath) return;

  const outDir = dirname(state.outputPath);
  let dirOk = false;
  try {
    dirOk = await invoke("dir_exists", { path: outDir });
  } catch (_) {
    dirOk = false;
  }
  if (!dirOk) {
    const yes = await confirmDialog(
      "Create Output Directory?",
      `Directory does not exist:\n${outDir}\n\nCreate it?`
    );
    if (!yes) return;
    try {
      await invoke("create_dir", { path: outDir });
    } catch (e) {
      await alertDialog("Error", `Cannot create directory:\n${e}`);
      return;
    }
  }

  await saveCurrentSettings();

  const params = {
    inputPath: state.inputPath,
    outputPath: state.outputPath,
    extensions: getActiveExtensions(),
    excludeDirs: getExcludeDirs(),
    isSingleFile: state.isSingleFileMode,
    includeHidden: hiddenCb.checked,
    outputFormat: formatCombo.value,
  };

  progressBar.style.display = "flex";
  setProgress(0);
  state.scanning = true;
  state.paused = false;
  btnStart.disabled = true;
  btnPause.disabled = false;
  setPauseLabel("Pause");
  btnCancel.disabled = false;
  setStatus("processing", "Processing...");
  livePreview.innerHTML = "";
  resetStatsPanel();

  try {
    await invoke("start_scan", { params });
  } catch (e) {
    appendLog(`Failed to start extraction: ${e}`, "error");
    setStatus("error", "Error");
    resetControls();
    return;
  }

  const mode = state.isSingleFileMode ? "file" : "project";
  appendLog(`Started extraction from ${mode}: ${state.inputPath}`);
}

async function togglePause() {
  if (!state.scanning) return;
  try {
    if (state.paused) {
      await invoke("resume_scan");
      state.paused = false;
      setPauseLabel("Pause");
      setStatus("processing", "Processing...");
      appendLog("Resumed");
    } else {
      await invoke("pause_scan");
      state.paused = true;
      setPauseLabel("Resume");
      setStatus("warning", "Paused");
      appendLog("Paused", "warning");
    }
  } catch (e) {
    appendLog(`Pause toggle failed: ${e}`, "error");
  }
}

async function cancelExtraction() {
  if (!state.scanning) return;
  try {
    await invoke("cancel_scan");
  } catch (e) {
    appendLog(`Cancel failed: ${e}`, "error");
    return;
  }
  btnCancel.disabled = true;
  setStatus("warning", "Cancelling...");
  appendLog("Cancel requested", "warning");
}

function addRecentOutput(outputPath) {
  const recents = (state.settings.recent_outputs || []).filter(
    (p) => p !== outputPath
  );
  recents.unshift(outputPath);
  state.settings.recent_outputs = recents.slice(0, 5);
}

async function onScanFinished(payload) {
  const outputPath = payload.outputPath;
  setProgress(100);
  setStatus("ready", "Complete");
  appendLog(`Extraction complete: ${outputPath}`);
  addRecentOutput(outputPath);
  await persistSettings();
  refreshRecentCombo();
  resetControls();

  if (openFolderCb.checked) {
    try {
      await invoke("open_folder", { path: dirname(outputPath) });
    } catch (_) {
      // ignore
    }
  }
}

function onScanError(msg) {
  appendLog(msg, "error");
  setStatus("error", "Error");
  resetControls();
}

// ---------------------------------------------------------------------------
// Copy output
// ---------------------------------------------------------------------------

async function copyOutput() {
  if (!state.outputPath) return;
  let exists = false;
  try {
    exists = await invoke("path_exists", { path: state.outputPath });
  } catch (_) {
    exists = false;
  }
  if (!exists) return;
  try {
    const info = await invoke("copy_output", { path: state.outputPath });
    if (info.truncated) {
      appendLog(
        `Output is large (${formatSize(info.size)}); copied truncated preview to clipboard`,
        "warning"
      );
    } else {
      appendLog("Output copied to clipboard");
    }
    setStatus("ready", "Copied!");
    scheduleStatusReset();
  } catch (e) {
    appendLog(`Failed to copy: ${e}`, "error");
  }
}

// ---------------------------------------------------------------------------
// Window close (with auto-save)
// ---------------------------------------------------------------------------

async function handleCloseRequested() {
  if (state.scanning) {
    const yes = await confirmDialog(
      "Quit",
      "Extraction is in progress. Are you sure you want to quit?"
    );
    if (!yes) return;
    try {
      await invoke("cancel_scan_wait", { timeoutMs: 2000 });
    } catch (_) {
      // ignore
    }
    state.scanning = false;
  }

  if (state.inputPath && state.fileDirty) {
    if (!state.currentProjectName) {
      const autoName = `Auto-saved ${nowDateMinute()}`;
      await saveCurrentSettings();
      const entry = {
        name: autoName,
        input_path: state.inputPath,
        is_single_file_mode: state.isSingleFileMode,
        extensions: getActiveExtensions(),
        exclude_dirs: getExcludeDirs(),
        include_hidden_files: hiddenCb.checked,
        output_format: formatCombo.value,
      };
      try {
        await deleteProjectsWhere(
          (p) =>
            String(p.name).startsWith("Auto-saved") &&
            p.input_path === state.inputPath
        );
        await invoke("save_project", { entry });
      } catch (e) {
        appendLog(`Auto-save failed: ${e}`, "error");
      }
      await refreshProjectList();
      await refreshProjectCombo();
      appendLog(`Auto-saved project: ${autoName}`, "info");

      const rename = await confirmDialog(
        "Project Auto-saved",
        `Your work has been auto-saved as '${autoName}'.\nWould you like to give it a custom name?`
      );
      if (rename) {
        const rawName = await promptDialog(
          "Rename Project",
          "Project name:",
          autoName
        );
        if (rawName !== null && rawName.trim()) {
          const newName = rawName.trim();
          try {
            await invoke("delete_project", { name: autoName });
            entry.name = newName;
            await invoke("save_project", { entry });
          } catch (e) {
            appendLog(`Rename failed: ${e}`, "error");
          }
          await refreshProjectList();
          await refreshProjectCombo();
          appendLog(`Project renamed to: ${newName}`, "info");
        }
      }
    } else {
      await saveCurrentSettings();
      const entry = {
        name: state.currentProjectName,
        input_path: state.inputPath,
        is_single_file_mode: state.isSingleFileMode,
        extensions: getActiveExtensions(),
        exclude_dirs: getExcludeDirs(),
        include_hidden_files: hiddenCb.checked,
        output_format: formatCombo.value,
      };
      try {
        await invoke("save_project", { entry });
      } catch (e) {
        appendLog(`Auto-save failed: ${e}`, "error");
      }
    }
    state.fileDirty = false;
  }

  try {
    await invoke("save_settings", { settings: state.settings });
  } catch (_) {
    // ignore
  }
  await invoke("close_window");
}

// ---------------------------------------------------------------------------
// Splitter
// ---------------------------------------------------------------------------

function initSplitter() {
  if (!splitHandle) return;
  splitHandle.addEventListener("mousedown", (e) => {
    e.preventDefault();
    const startX = e.clientX;
    const total =
      settingsSplitter.getBoundingClientRect().width -
      splitHandle.getBoundingClientRect().width;
    const leftStart = splitLeft.getBoundingClientRect().width;
    splitHandle.classList.add("dragging");
    const onMove = (ev) => {
      const dx = ev.clientX - startX;
      const min = 200;
      const newLeft = Math.max(min, Math.min(total - min, leftStart + dx));
      splitLeft.style.flex = `0 0 ${newLeft}px`;
      splitRight.style.flex = "1 1 0";
    };
    const onUp = () => {
      splitHandle.classList.remove("dragging");
      document.removeEventListener("mousemove", onMove);
      document.removeEventListener("mouseup", onUp);
    };
    document.addEventListener("mousemove", onMove);
    document.addEventListener("mouseup", onUp);
  });
}

// ---------------------------------------------------------------------------
// Drag & drop from OS (window-level)
// ---------------------------------------------------------------------------

async function onDragDropEvent(payload) {
  if (!payload) return;
  if (payload.type === "enter" || payload.type === "over") {
    dropZone.classList.add("drag-over");
  } else {
    dropZone.classList.remove("drag-over");
  }
  if (payload.type === "drop" && Array.isArray(payload.paths) && payload.paths.length > 0) {
    await onPathDropped(payload.paths[0]);
  }
}

// ---------------------------------------------------------------------------
// Event binding
// ---------------------------------------------------------------------------

function bindEvents() {
  // Tabs
  tabBar.addEventListener("click", (e) => {
    const tab = e.target.closest(".tab");
    if (!tab) return;
    switchTab(Number(tab.dataset.tab));
  });

  // Input tab
  projectCombo.addEventListener("change", async () => {
    const name = projectCombo.value;
    if (!name) return;
    let projects = [];
    try {
      projects = await invoke("get_projects");
    } catch (_) {
      projects = [];
    }
    const p = projects.find((x) => x.name === name);
    if (p) {
      await loadProject(p);
      appendLog(`Loaded project: ${name}`);
      return;
    }
    appendLog(`Project not found: ${name}`, "error");
    setStatus("error", "Project not found");
  });

  modeControl.addEventListener("click", (e) => {
    const btn = e.target.closest(".seg-btn");
    if (!btn) return;
    const idx = Number(btn.dataset.idx);
    setModeVisual(idx);
    onModeChanged(idx);
  });

  dropZone.addEventListener("click", () => {
    browseInput();
  });

  // Projects tab
  refreshProjectsBtn.addEventListener("click", () => {
    refreshProjectList();
  });

  projectList.addEventListener("click", (e) => {
    const item = e.target.closest(".list-item");
    if (!item) return;
    selectProjectItem(item);
  });

  loadProjectBtn.addEventListener("click", () => {
    loadSelectedProject();
  });

  saveCurrentBtn.addEventListener("click", () => {
    saveCurrentAsProject();
  });

  deleteProjectBtn.addEventListener("click", () => {
    deleteSelectedProject();
  });

  // Settings tab
  selectAllBtn.addEventListener("click", () => setAllChips(true));
  clearAllBtn.addEventListener("click", () => setAllChips(false));
  resetDefaultBtn.addEventListener("click", resetChipsToDefaults);

  excludeList.addEventListener("click", (e) => {
    const item = e.target.closest(".list-item");
    if (!item) return;
    for (const el of excludeList.querySelectorAll(".list-item.selected")) {
      el.classList.remove("selected");
    }
    item.classList.add("selected");
  });

  excludeInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      addExcludeDir();
    }
  });

  addExcludeBtn.addEventListener("click", addExcludeDir);
  removeExcludeBtn.addEventListener("click", removeExcludeDir);
  hiddenCb.addEventListener("change", markDirty);
  formatCombo.addEventListener("change", markDirty);
  saveSettingsBtn.addEventListener("click", async () => {
    await saveCurrentSettings();
    appendLog("Settings saved as default", "info");
  });

  // Log tab
  logSearch.addEventListener("input", filterLogs);
  logFilter.addEventListener("change", filterLogs);
  logClearBtn.addEventListener("click", clearLogs);
  logCopyBtn.addEventListener("click", copyAllLogs);
  logExportBtn.addEventListener("click", exportLogs);

  // Output section
  recentCombo.addEventListener("change", async () => {
    const text = recentCombo.value;
    if (!text) return;
    let exists = false;
    try {
      exists = await invoke("path_exists", { path: text });
    } catch (_) {
      exists = false;
    }
    if (exists) {
      state.outputPath = text;
      outputDisplay.textContent = text;
      updateStartButton();
    }
  });
  browseOutputBtn.addEventListener("click", browseOutput);
  copyBtn.addEventListener("click", copyOutput);

  // Controls
  btnStart.addEventListener("click", startExtraction);
  btnPause.addEventListener("click", togglePause);
  btnCancel.addEventListener("click", cancelExtraction);

  // Live preview clear (no selection behavior required)
}

async function listenEvents() {
  await listen("scan-progress", (event) => {
    setProgress(event.payload);
  });
  await listen("scan-status", (event) => {
    processedLabel.textContent = event.payload;
  });
  await listen("scan-file", (event) => {
    appendLivePreview(event.payload);
  });
  await listen("scan-stats", (event) => {
    const stats = event.payload;
    updateStatsPanel(stats);
    if (stats) {
      processedLabel.textContent = `${stats.processed_files}/${stats.total_files} files  |  ${stats.estimated_remaining}`;
    }
  });
  await listen("scan-error", (event) => {
    onScanError(event.payload);
  });
  await listen("scan-finished", (event) => {
    onScanFinished(event.payload);
  });
  await listen("drag-drop", (event) => {
    onDragDropEvent(event.payload);
  });
  await listen("close-requested", () => {
    handleCloseRequested();
  });
}

// ---------------------------------------------------------------------------
// Initialization
// ---------------------------------------------------------------------------

async function applySettings() {
  hiddenCb.checked = !!state.settings.include_hidden_files;
  openFolderCb.checked = !!state.settings.open_folder_after;
  rememberDirCb.checked = !!state.settings.remember_output_dir;
  formatCombo.value = state.settings.output_format || "txt";
  renderExcludeList(state.settings.exclude_dirs || []);
  refreshRecentCombo();
  await autoPopulateOutputPath();
}

async function init() {
  try {
    state.settings = await invoke("get_settings");
  } catch (e) {
    state.settings = {
      extensions: [],
      exclude_dirs: [],
      last_output_dir: "",
      recent_outputs: [],
      include_hidden_files: false,
      output_format: "txt",
      open_folder_after: false,
      remember_output_dir: true,
    };
  }

  let choices = [];
  let defaults = [];
  try {
    [choices, defaults] = await Promise.all([
      invoke("extension_choices"),
      invoke("default_extensions"),
    ]);
  } catch (_) {
    choices = [];
    defaults = [];
  }

  buildStatsGrid();
  buildChips(choices, defaults, state.settings.extensions || []);
  setModeVisual(0);
  renderDropZone("", "other");
  bindEvents();
  await listenEvents();
  await applySettings();
  await refreshProjectList();
  await refreshProjectCombo();
  updateStartButton();
  initSplitter();
  switchTab(0);
}

init();
