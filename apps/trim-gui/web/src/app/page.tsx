<script>
"use strict";
var invoke = window.__TAURI_INTERNALS__ ? window.__TAURI_INTERNALS__.invoke : null;
function reportError(msg) { try { if (invoke) invoke("log_frontend", { message: String(msg) }); } catch (e) {} }
window.addEventListener("error", function (e) { reportError("error: " + (e.message || e.error)); });
window.addEventListener("unhandledrejection", function (e) { reportError("reject: " + (e.reason && e.reason.message ? e.reason.message : e.reason)); });

var PALETTE = ["#e5815a", "#bb87fc", "#f2994a", "#52b4c4", "#4cb782", "#d9788b", "#a8b2c0", "#f2c94c"];
var FOCUS_COLOR = "#5e6ad2";
var SYSTEM_COLOR = "#62666d";
var OTHER_COLOR = "#8f9299";
var appColors = Object.create(null);
var usedColors = [];

function colorFor(group) {
  if (group.focused) return FOCUS_COLOR;
  if (!appColors[group.group_id]) {
    if (usedColors.length >= PALETTE.length) return OTHER_COLOR;
    var c = PALETTE[usedColors.length];
    usedColors.push(c);
    appColors[group.group_id] = c;
  }
  return appColors[group.group_id];
}

function fmt(kb) {
  if (!isFinite(kb) || kb < 0) kb = 0;
  var mib = kb / 1024;
  var gib = mib / 1024;
  if (gib >= 1) {
    var v = Math.floor(gib * 100) / 100;
    return (gib >= 10 ? v.toFixed(1) : v.toFixed(2)) + " GiB";
  }
  return Math.floor(mib) + " MiB";
}

function pressureBand(p) {
  if (p < 10) return { label: "Calm", color: "var(--text)" };
  if (p <= 25) return { label: "Busy", color: "var(--warning)" };
  return { label: "Tight", color: "var(--danger)" };
}

var state = { page: "overview", sample: null, setup: null, error: "", history: [], hover: null, showGrowth: false, dry: false };

function visibleGroups(sample) {
  var total = sample.mem.total_kb || 1;
  var groups = (sample.app_groups || []).slice().sort(function (a, b) { return b.pss_kb - a.pss_kb; });
  var focused = groups.filter(function (g) { return g.focused; })[0] || null;
  var others = groups.filter(function (g) { return !g.focused; });
  var big = others.filter(function (g) { return g.pss_kb / total >= 0.012; });
  var shown = big.slice(0, 8);
  var shownIds = {};
  shown.forEach(function (g) { shownIds[g.group_id] = true; });
  var rest = others.filter(function (g) { return !shownIds[g.group_id]; });
  return { focused: focused, shown: shown, rest: rest };
}

function applySample(s) {
  state.sample = s;
  state.error = "";
  var totalKb = s.mem.total_kb || 1;
  var used = Math.max(0, totalKb - s.mem.available_kb);
  var sumGroups = (s.app_groups || []).reduce(function (a, g) { return a + g.pss_kb; }, 0);
  var point = {
    t: s.ts_ms,
    total: totalKb,
    used: used,
    systemKb: Math.max(0, used - sumGroups),
    mem: (s.app_groups || []).map(function (g) { return { id: g.group_id, name: g.name, kb: g.pss_kb, color: colorFor(g) }; }),
    cpu: (s.app_groups || []).map(function (g) { return { id: g.group_id, name: g.name, pct: g.cpu_percent, color: colorFor(g) }; }),
    cpuTotal: s.cpu.usage_percent,
    pressure: s.pressure.some_avg10,
    temp: s.cpu.temp_c,
    coreTemps: s.core_temps || [],
    coreLabels: s.core_labels || [],
  };
  state.history.push(point);
  if (state.history.length > 300) state.history.shift();
  render();
}

function refresh() {
  if (!invoke) { state.error = "Trim cannot reach its data layer."; render(); return; }
  invoke("get_sample").then(function (raw) {
    applySample(typeof raw === "string" ? JSON.parse(raw) : raw);
  }).catch(function (e) {
    state.error = "Trim could not read your system: " + (e && e.message ? e.message : e);
    reportError(state.error);
    render();
  });
}

function route() {
  var h = (location.hash || "#overview").replace("#", "");
  if (["overview", "profiles", "crash", "setup"].indexOf(h) < 0) h = "overview";
  state.page = h;
  var titles = { overview: "Overview", profiles: "Profiles", crash: "Crash reports", setup: "Setup" };
  document.getElementById("page-title").textContent = titles[h];
  document.querySelectorAll(".nav").forEach(function (n) { n.classList.toggle("active", n.getAttribute("data-route") === h); });
  render();
}
function go(page) { location.hash = page; }

document.querySelectorAll(".nav").forEach(function (b) { b.addEventListener("click", function () { go(b.getAttribute("data-route")); }); });
document.getElementById("search-btn").addEventListener("click", openCmd);
window.addEventListener("hashchange", route);
function openCmd() { document.getElementById("cmd-overlay").classList.add("show"); var i = document.getElementById("cmd-input"); i.value = ""; i.focus(); buildCmdList(""); }
function closeCmd() { document.getElementById("cmd-overlay").classList.remove("show"); }
document.getElementById("cmd-overlay").addEventListener("click", function (e) { if (e.target.id === "cmd-overlay") closeCmd(); });
document.getElementById("cmd-input").addEventListener("input", function (e) { buildCmdList(e.target.value.toLowerCase()); });
document.addEventListener("keydown", function (e) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openCmd(); }
  if (e.key === "Escape") { closeCmd(); hideTip(); }
});
function buildCmdList(filter) {
  var items = [{ label: "Overview", route: "overview" }, { label: "Profiles", route: "profiles" }, { label: "Crash reports", route: "crash" }, { label: "Setup", route: "setup" }];
  var ul = document.getElementById("cmd-list"); ul.innerHTML = "";
  items.filter(function (c) { return c.label.toLowerCase().indexOf(filter) >= 0; }).forEach(function (c) {
    var li = document.createElement("li"); li.textContent = c.label;
    li.addEventListener("click", function () { closeCmd(); go(c.route); });
    ul.appendChild(li);
  });
}

function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }

function render() {
  var c = document.getElementById("content");
  c.innerHTML = "";
  if (state.error) c.appendChild(el("div", "error", state.error));
  if (state.page === "overview") renderOverview(c);
  else if (state.page === "profiles") renderProfiles(c);
  else if (state.page === "crash") renderCrash(c);
  else if (state.page === "setup") renderSetup(c);
  updateHeader();
}

function updateHeader() {
  var anyAction = false;
  if (state.sample && state.sample.app_groups) {
    anyAction = state.sample.app_groups.some(function (g) { return g.cap_bytes || g.frozen; });
  }
  document.getElementById("release-all").style.display = anyAction ? "inline-block" : "none";
  document.getElementById("dry-tag").style.display = state.dry ? "inline-block" : "none";
}

function renderOverview(c) {
  var s = state.sample;
  if (!s) { if (!state.error) c.appendChild(el("div", "loading", "Reading your system")); return; }
  var total = s.mem.total_kb, available = s.mem.available_kb;
  var used = Math.max(0, total - available);
  var swapUsed = Math.max(0, s.mem.swap_total_kb - s.mem.swap_free_kb);
  var pressure = s.pressure.some_avg10;
  var band = pressureBand(pressure);
  var temp = s.cpu.temp_c;
  var tempOk = temp != null && temp >= 10 && temp <= 120;
  var tempColor = !tempOk ? "var(--muted)" : temp > 92 ? "var(--danger)" : temp > 85 ? "var(--warning)" : "var(--text)";

  c.appendChild(el("div", "big", fmt(used)));
  c.appendChild(el("div", "sub", "of " + fmt(total) + " in use"));
  var props = el("div", "props");
  function prop(label, value, color) { var sp = el("span", null, label + " "); var v = el("span", "val", value); if (color) v.style.color = color; sp.appendChild(v); props.appendChild(sp); }
  prop("Available", fmt(available));
  prop("Memory pressure", band.label + ", " + pressure.toFixed(1) + "%", band.color);
  prop("Swap", fmt(swapUsed) + " of " + fmt(s.mem.swap_total_kb));
  prop("CPU", Math.round(s.cpu.usage_percent) + "%");
  prop("Temp", tempOk ? Math.round(temp) + " \u00b0C" : "Unavailable", tempColor);
  c.appendChild(props);

  var v = visibleGroups(s);
  var bar = el("div", "bar"); bar.setAttribute("data-testid", "memory-bar");
  function seg(key, g, kb, color, title) {
    var d = el("div", "seg");
    d.style.flexBasis = Math.max(0.1, (kb / total) * 100).toFixed(3) + "%";
    d.style.background = color;
    d.title = title + " " + fmt(kb);
    d.setAttribute("data-group", g);
    d.setAttribute("data-testid", "bar-seg");
    attachBarHover(d, g);
    bar.appendChild(d);
  }
  if (v.focused) seg("focus", v.focused.group_id, v.focused.pss_kb, FOCUS_COLOR, v.focused.name);
  v.shown.forEach(function (g) { seg("app", g.group_id, g.pss_kb, colorFor(g), g.name); });
  var restKb = v.rest.reduce(function (a, g) { return a + g.pss_kb; }, 0);
  if (v.rest.length) seg("other", "other", restKb, OTHER_COLOR, "Other apps (" + v.rest.length + ")");
  if (s.sysmem_kb > 0) seg("system", "system", s.sysmem_kb, SYSTEM_COLOR, "System");
  var availSeg = el("div", "free-space");
  availSeg.style.flexBasis = Math.max(0.1, (available / total) * 100).toFixed(3) + "%";
  availSeg.title = "Available " + fmt(available);
  bar.appendChild(availSeg);
  var wrap = el("div", "bar-wrap"); wrap.appendChild(bar); wrap.appendChild(el("div", "bar-label", fmt(available) + " available"));
  c.appendChild(wrap);

  function row(g, focusedRow) {
    var r = el("div", "app-row"); r.setAttribute("data-group", g.group_id); r.setAttribute("data-testid", "app-row");
    var dot = el("div", "dot"); dot.style.background = colorFor(g);
    r.appendChild(dot);
    r.appendChild(el("span", "app-name", g.name));
    var tags = [];
    if (focusedRow) tags.push("In focus, protected");
    else tags.push("Background");
    if (g.cap_bytes) tags.push("limited to " + fmt(g.cap_bytes / 1024));
    if (g.frozen) tags.push("frozen");
    if (g.protected && !focusedRow) tags.push("protected");
    r.appendChild(el("span", "app-state", tags.join(", ")));
    r.appendChild(el("span", "app-mem", fmt(g.pss_kb)));
    if (!g.protected && !focusedRow) r.appendChild(buildPill(r, g));
    attachRowHover(r, g);
    return r;
  }

  if (v.focused) {
    var fh = el("div", "group-header", "In focus "); fh.appendChild(el("span", "count", "1")); c.appendChild(fh);
    c.appendChild(row(v.focused, true));
  }
  if (v.shown.length) {
    var bh = el("div", "group-header", "Background ");
    bh.appendChild(el("span", "count", String(v.shown.length + (v.rest.length ? 1 : 0))));
    c.appendChild(bh);
    v.shown.forEach(function (g) { c.appendChild(row(g, false)); });
  }
  if (v.rest.length) {
    var otherRow = el("div", "app-row"); otherRow.setAttribute("data-group", "other"); otherRow.setAttribute("data-testid", "app-row");
    var od = el("div", "dot"); od.style.background = OTHER_COLOR; otherRow.appendChild(od);
    otherRow.appendChild(el("span", "app-name", "Other apps (" + v.rest.length + ")"));
    otherRow.appendChild(el("span", "app-state", "Below 1.2% of memory"));
    otherRow.appendChild(el("span", "app-mem", fmt(restKb)));
    otherRow.addEventListener("click", function () { expandOther(otherRow, v.rest); });
    attachRowHover(otherRow, null);
    c.appendChild(otherRow);
  }

  c.appendChild(renderCharts(s, v));
  document.getElementById("sidebar-foot").textContent = (s.app_groups || []).length + " apps grouped";
}

function expandOther(row, rest) {
  var existing = row.nextElementSibling;
  if (existing && existing.className === "members") { existing.remove(); return; }
  var box = el("div", "members");
  rest.slice().sort(function (a, b) { return b.pss_kb - a.pss_kb; }).slice(0, 5).forEach(function (g) {
    var d = el("div", null, g.name + " " + fmt(g.pss_kb));
    box.appendChild(d);
  });
  row.parentNode.insertBefore(box, row.nextSibling);
}

function buildPill(row, g) {
  var pill = el("div", "pill");
  if (g.cap_bytes) {
    var rl = el("button", null, "remove limit");
    rl.addEventListener("click", function (e) { e.stopPropagation(); undoLimit(g); });
    pill.appendChild(rl);
  } else {
    var lim = el("button", null, "limit");
    lim.addEventListener("click", function (e) { e.stopPropagation(); openLimitPanel(row, g); });
    pill.appendChild(lim);
  }
  if (g.frozen) {
    var rf = el("button", null, "resume");
    rf.addEventListener("click", function (e) { e.stopPropagation(); resume(g); });
    pill.appendChild(rf);
  } else {
    var fr = el("button", null, "freeze");
    fr.addEventListener("click", function (e) { e.stopPropagation(); freeze(g); });
    pill.appendChild(fr);
  }
  var more = el("button", null, "more");
  more.addEventListener("click", function (e) { e.stopPropagation(); openMore(row, g); });
  pill.appendChild(more);
  return pill;
}

function openLimitPanel(row, g) {
  closePanels();
  var panel = el("div", "panel");
  panel.appendChild(el("h4", null, "Limit " + g.name));
  var presets = el("div", "preset");
  var gibNow = g.pss_kb / 1048576;
  [1, 2, 3].forEach(function (v) {
    var b = el("button", null, v + " GiB");
    if (v >= gibNow) b.disabled = true;
    b.addEventListener("click", function () { applyLimit(row, g, v * 1073741824); });
    presets.appendChild(b);
  });
  panel.appendChild(presets);
  var input = document.createElement("input");
  input.type = "number"; input.min = "0.1"; input.step = "0.1"; input.placeholder = "custom GiB";
  panel.appendChild(input);
  var actions = el("div", "actions");
  var ok = el("button", null, "limit " + g.name);
  ok.addEventListener("click", function () {
    var v = parseFloat(input.value);
    if (!isFinite(v) || v <= 0) { input.focus(); return; }
    if (v >= gibNow) { input.value = ""; input.placeholder = "above current size"; return; }
    applyLimit(row, g, Math.round(v * 1073741824));
  });
  var cancel = el("button", "ghost", "cancel");
  cancel.addEventListener("click", closePanels);
  actions.appendChild(ok); actions.appendChild(cancel);
  panel.appendChild(actions);
  row.appendChild(panel);
  document.addEventListener("click", outsideClose);
}

function closePanels() { document.querySelectorAll(".panel").forEach(function (p) { p.remove(); }); document.removeEventListener("click", outsideClose); }
function outsideClose(e) { if (!e.target.closest(".panel")) closePanels(); }

function applyLimit(row, g, capBytes) {
  if (!invoke) return;
  invoke("limit_group", { group_id: g.group_id, name: g.name, pids: g.members.map(function (m) { return m.pid; }), cap_bytes: capBytes })
    .then(function (sentence) { closePanels(); feed(sentence); toast(sentence, function () { undoLimit(g); }); refresh(); })
    .catch(function (e) { feed("could not limit " + g.name + ": " + e); closePanels(); });
}

function undoLimit(g) {
  if (!invoke) return;
  invoke("remove_limit", { group_id: g.group_id }).then(function (s) { feed(s); refresh(); }).catch(function (e) { feed(String(e)); });
}

function freeze(g) {
  if (!invoke) return;
  invoke("freeze_group", { group_id: g.group_id, name: g.name, pids: g.members.map(function (m) { return m.pid; }) })
    .then(function (s) { feed(s); toast(s, function () { resume(g); }); refresh(); })
    .catch(function (e) { feed("could not freeze " + g.name + ": " + e); });
}

function resume(g) {
  if (!invoke) return;
  invoke("resume_group", { group_id: g.group_id, name: g.name }).then(function (s) { feed(s); refresh(); }).catch(function (e) { feed(String(e)); });
}

function openMore(row, g) {
  closePanels();
  var panel = el("div", "panel");
  panel.style.width = "220px";
  function item(label, fn) { var b = el("button", "ghost", label); b.style.width = "100%"; b.style.marginBottom = "6px"; b.style.height = "30px"; b.addEventListener("click", fn); panel.appendChild(b); }
  item("show processes", function () { closePanels(); expandMembers(row, g); });
  item("quit " + g.name, function () { closePanels(); confirmQuit(g); });
  item("copy details", function () {
    closePanels();
    var text = g.name + " " + g.group_id + " " + g.members.map(function (m) { return m.pid; }).join(",");
    if (navigator.clipboard) navigator.clipboard.writeText(text).then(function () { feed("copied details for " + g.name + "."); });
  });
  row.appendChild(panel);
  document.addEventListener("click", outsideClose);
}

function expandMembers(row, g) {
  var existing = row.nextElementSibling;
  if (existing && existing.className === "members") { existing.remove(); return; }
  var box = el("div", "members");
  (g.members || []).slice(0, 12).forEach(function (m) {
    box.appendChild(el("div", null, m.name + " pid " + m.pid + " " + fmt(m.pss_kb) + " " + m.cpu_percent.toFixed(1) + "%"));
  });
  row.parentNode.insertBefore(box, row.nextSibling);
}

function confirmQuit(g) {
  closePanels();
  var panel = el("div", "panel");
  panel.style.width = "300px";
  panel.appendChild(el("h4", null, "Quit " + g.name + "?"));
  panel.appendChild(el("div", null, "Unsaved work can be lost and this cannot be undone."));
  var actions = el("div", "actions");
  var ok = el("button", "danger", "quit " + g.name);
  ok.addEventListener("click", function () {
    closePanels();
    invoke("quit_group", { group_id: g.group_id, root_pid: g.members.length ? g.members[0].pid : 0, pids: g.members.map(function (m) { return m.pid; }) })
      .then(function (s) { feed(s); refresh(); })
      .catch(function (e) { feed("could not quit " + g.name + ": " + e); });
  });
  var cancel = el("button", "ghost", "cancel");
  cancel.addEventListener("click", closePanels);
  actions.appendChild(ok); actions.appendChild(cancel);
  panel.appendChild(actions);
  var row = document.querySelector('.app-row[data-group="' + g.group_id + '"]');
  if (row) row.appendChild(panel); else document.getElementById("content").appendChild(panel);
}

function feed(sentence) {
  var list = document.getElementById("activity-list");
  if (!list) return;
  var d = el("div", null, sentence);
  list.insertBefore(d, list.firstChild);
  while (list.children.length > 30) list.removeChild(list.lastChild);
}

var toastTimer = null;
function toast(sentence, undo) {
  var t = document.getElementById("toast");
  document.getElementById("toast-text").textContent = sentence;
  t.classList.add("show");
  document.getElementById("toast-undo").onclick = function () { t.classList.remove("show"); undo(); };
  clearTimeout(toastTimer);
  toastTimer = setTimeout(function () { t.classList.remove("show"); }, 8000);
}

document.getElementById("release-all").addEventListener("click", function () {
  if (!invoke) return;
  invoke("release_all").then(function (s) { feed(s); refresh(); }).catch(function (e) { feed(String(e)); });
});

// hover tooltip shared by bar, rows, legend
var tip = document.getElementById("tooltip");
function showTip(html, x, y) {
  tip.innerHTML = html;
  tip.classList.add("show");
  var w = tip.offsetWidth, h = tip.offsetHeight;
  var nx = Math.min(x + 14, window.innerWidth - w - 8);
  var ny = Math.min(y + 14, window.innerHeight - h - 8);
  tip.style.left = nx + "px"; tip.style.top = ny + "px";
}
function hideTip() { tip.classList.remove("show"); }

function tipHtml(g, extra) {
  var share = state.sample && state.sample.mem.total_kb ? (g.pss_kb / state.sample.mem.total_kb * 100).toFixed(1) : "0.0";
  var rows = "";
  rows += '<div class="tt-row">' + g.name + '</div>';
  rows += '<div class="tt-row">' + fmt(g.pss_kb) + (g.approx ? " approximate" : "") + '</div>';
  rows += '<div class="tt-row">' + share + "% of memory</div>";
  var st = g.focused ? "in focus" : "background";
  if (g.cap_bytes) st = "limited to " + fmt(g.cap_bytes / 1024);
  if (g.frozen) st = "frozen";
  rows += '<div class="tt-row">' + st + '</div>';
  rows += '<div class="tt-row">' + (g.members || []).length + " processes</div>";
  if (g.members && g.members.length) rows += '<div class="tt-row">largest ' + g.members[0].name + '</div>';
  if (extra) rows += extra;
  return rows;
}

function highlight(id) {
  document.querySelectorAll(".seg, .app-row, .legend span").forEach(function (e) {
    var gid = e.getAttribute("data-group") || e.getAttribute("data-id");
    if (!id) { e.classList.remove("dim"); e.classList.remove("hl"); return; }
    if (gid === id) { e.classList.add("hl"); e.classList.remove("dim"); }
    else { e.classList.add("dim"); e.classList.remove("hl"); }
  });
}

function attachBarHover(node, id) {
  node.addEventListener("mousemove", function (e) {
    highlight(id);
    var s = state.sample;
    var g = s && s.app_groups ? s.app_groups.filter(function (x) { return x.group_id === id; })[0] : null;
    showTip(g ? tipHtml(g) : id, e.clientX, e.clientY);
  });
  node.addEventListener("mouseleave", function () { highlight(null); hideTip(); });
  node.addEventListener("click", function () {
    var row = document.querySelector('.app-row[data-group="' + id + '"]');
    if (row) { row.scrollIntoView({ block: "center" }); row.classList.add("hl"); }
  });
}

function attachRowHover(row, g) {
  row.addEventListener("mousemove", function (e) {
    var id = row.getAttribute("data-group");
    highlight(id);
    if (g) showTip(tipHtml(g), e.clientX, e.clientY);
  });
  row.addEventListener("mouseleave", function () { highlight(null); hideTip(); });
}

// charts
function svgEl(tag, attrs) { var e = document.createElementNS("http://www.w3.org/2000/svg", tag); for (var k in attrs) e.setAttribute(k, attrs[k]); return e; }

function niceMax(v) {
  if (!(v > 0)) return 1;
  var exp = Math.pow(10, Math.floor(Math.log10(v)));
  var f = v / exp;
  var nf = f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10;
  return nf * exp;
}

function chartFrame(container, title, value) {
  var card = el("div", "card");
  var head = el("div"); head.style.display = "flex"; head.style.justifyContent = "space-between"; head.style.alignItems = "baseline";
  head.appendChild(el("span", "card-title", title));
  head.appendChild(el("span", "card-value", value));
  card.appendChild(head);
  var holder = el("div"); holder.style.position = "relative"; card.appendChild(holder);
  return { card: card, holder: holder };
}

function drawChart(holder, build) {
  holder.innerHTML = "";
  var w = Math.max(240, holder.clientWidth || 300);
  var h = 140;
  var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
  build(svg, w, h);
  holder.appendChild(svg);
  return svg;
}

function axisLabels(svg, w, h, padL, padR, padB, minLabel, maxLabel, leftLabel, rightLabel) {
  var max = svgEl("text", { x: 2, y: 14, class: "axis" }); max.textContent = maxLabel; svg.appendChild(max);
  var min = svgEl("text", { x: 2, y: h - padB, class: "axis" }); min.textContent = minLabel; svg.appendChild(min);
  var l = svgEl("text", { x: padL, y: h - 2, class: "axis" }); l.textContent = leftLabel; svg.appendChild(l);
  var r = svgEl("text", { x: w - padR, y: h - 2, "text-anchor": "end", class: "axis" }); r.textContent = rightLabel; svg.appendChild(r);
}

function windowPoints() {
  var pts = state.history;
  if (!pts.length) return { pts: [], spanMs: 0 };
  var last = pts[pts.length - 1].t;
  var cutoff = last - 300000;
  var inWin = pts.filter(function (p) { return p.t >= cutoff; });
  if (!inWin.length) inWin = pts.slice(-1);
  return { pts: inWin, spanMs: Math.max(0, last - inWin[0].t) };
}

function spanLabel(spanMs) {
  var mins = Math.max(0, Math.round(spanMs / 60000));
  if (mins <= 0) return "just now";
  if (mins < 60) return mins + " min ago";
  return Math.round(mins / 60) + " hr ago";
}

function drawStacked(holder, opts) {
  var w = Math.max(240, holder.clientWidth || 300), h = 140;
  var padL = 46, padR = 8, padB = 18, padT = 6;
  var data = opts.data;
  if (data.length < 2) { holder.innerHTML = '<div class="chart-empty">Collecting data</div>'; return; }
  var t0 = data[0].t, t1 = data[data.length - 1].t;
  var span = Math.max(1, t1 - t0);
  var x = function (t) { return padL + ((t - t0) / span) * (w - padL - padR); };
  var y = function (v) { return padT + (1 - Math.min(1, v / opts.yMax)) * (h - padT - padB); };

  var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
  var names = opts.names;
  var cum = data.map(function () { return 0; });
  names.forEach(function (n) {
    var bottom = [], top = [];
    for (var i = 0; i < data.length; i++) {
      var b = data[i].values[n.id] || 0;
      var y0 = cum[i], y1 = y0 + b;
      bottom.push([x(data[i].t), y(y0)]);
      top.push([x(data[i].t), y(y1)]);
      cum[i] = y1;
    }
    var d = "M" + bottom.map(function (p) { return p[0].toFixed(1) + " " + p[1].toFixed(1); }).join(" L");
    for (var j = top.length - 1; j >= 0; j--) d += " L" + top[j][0].toFixed(1) + " " + top[j][1].toFixed(1);
    d += " Z";
    svg.appendChild(svgEl("path", { d: d, fill: n.color, "fill-opacity": 0.7, "data-id": n.id }));
  });
  axisLabels(svg, w, h, padL, padR, padB, opts.minLabel, opts.maxLabel, spanLabel(t1 - t0), "now");
  holder.innerHTML = "";
  holder.appendChild(svg);
  attachChartHover(holder, svg, data, names, opts);
  return svg;
}

function attachChartHover(holder, svg, data, names, opts) {
  var line = svgEl("line", { y1: 0, y2: 140, stroke: "var(--line)", "stroke-width": 1, visibility: "hidden" });
  svg.appendChild(line);
  holder.onmousemove = function (e) {
    var rect = svg.getBoundingClientRect();
    var mx = e.clientX - rect.left;
    var padL = 46, padR = 8;
    var t0 = data[0].t, t1 = data[data.length - 1].t;
    var span = Math.max(1, t1 - t0);
    var t = t0 + ((mx - padL) / Math.max(1, rect.width - padL - padR)) * span;
    var idx = 0, best = Infinity;
    data.forEach(function (p, i) { var d = Math.abs(p.t - t); if (d < best) { best = d; idx = i; } });
    var px = (46 + ((data[idx].t - t0) / span) * (rect.width - 46 - 8));
    line.setAttribute("x1", px); line.setAttribute("x2", px); line.setAttribute("visibility", "visible");
    var rows = [];
    names.forEach(function (n) { rows.push({ name: n.name, color: n.color, v: data[idx].values[n.id] || 0 }); });
    rows.sort(function (a, b) { return b.v - a.v; });
    var html = '<div class="tt-row">' + new Date(data[idx].t).toLocaleTimeString() + '</div>' + rows.map(function (r) {
      return '<div class="tt-row"><i style="background:' + r.color + '"></i>' + r.name + " " + opts.fmt(r.v) + '</div>';
    }).join("");
    showTip(html, e.clientX, e.clientY);
  };
  holder.onmouseleave = function () { line.setAttribute("visibility", "hidden"); hideTip(); };
}

function renderCharts(s, v) {
  var block = el("div", "chart-block");
  var head = el("div", "chart-head");
  head.appendChild(el("span", "chart-title", "History"));
  block.appendChild(head);
  if (state.history.length < 10) { var e = el("div", "card"); e.appendChild(el("div", "chart-empty", "Collecting data")); block.appendChild(e); return block; }
  var win = windowPoints();
  var grid = el("div", "charts");

  // memory by app, stacked from the bottom: system then apps
  var mCard = chartFrame(grid, "Memory by app", fmt(s.mem.total_kb - s.mem.available_kb) + " in use");
  var mg = el("div"); mg.style.display = "flex"; mg.style.gap = "8px"; mg.style.alignItems = "baseline";
  var growBtn = el("button", "toggle" + (state.showGrowth ? " on" : ""), "show growth");
  growBtn.addEventListener("click", function () { state.showGrowth = !state.showGrowth; render(); });
  mg.appendChild(growBtn);
  mCard.card.insertBefore(mg, mCard.holder);
  grid.appendChild(mCard.card);
  if (!state.showGrowth) {
    var peak = 0;
    win.pts.forEach(function (p) { peak = Math.max(peak, p.used); });
    var yMax = niceMax(peak * 1.1);
    var names = [{ id: "system", name: "System", color: SYSTEM_COLOR }];
    v.shown.forEach(function (g) { names.push({ id: g.group_id, name: g.name, color: colorFor(g) }); });
    if (v.rest.length) names.push({ id: "other", name: "Other apps", color: OTHER_COLOR });
    var data = win.pts.map(function (p) {
      var values = { system: p.systemKb };
      (s.app_groups || []).forEach(function (g) { values[g.group_id] = g.pss_kb; });
      var restKb = 0;
      (s.app_groups || []).forEach(function (g) { if (v.rest.some(function (r) { return r.group_id === g.group_id; })) restKb += g.pss_kb; });
      values.other = restKb;
      return { t: p.t, values: values };
    });
    drawStacked(mCard.holder, { data: data, names: names, yMax: yMax, minLabel: "0", maxLabel: fmt(yMax), fmt: function (x) { return fmt(x); } });
    var legend = el("div", "legend");
    names.slice(0, 6).forEach(function (n) {
      var sp = el("span"); sp.setAttribute("data-id", n.id);
      var i = el("i"); i.style.background = n.color; sp.appendChild(i);
      sp.appendChild(document.createTextNode(n.name));
      sp.addEventListener("mousemove", function (e) { highlight(n.id); showTip('<div class="tt-row">' + n.name + '</div>', e.clientX, e.clientY); });
      sp.addEventListener("mouseleave", function () { highlight(null); hideTip(); });
      legend.appendChild(sp);
    });
    mCard.card.appendChild(legend);
  } else {
    var start = win.pts[0];
    var base = {};
    (s.app_groups || []).forEach(function (g) { base[g.group_id] = g.pss_kb; });
    var lo = Infinity, hi = -Infinity;
    var series = [];
    v.shown.forEach(function (g) {
      var vals = win.pts.map(function (p) { var cur = (p.mem.filter(function (m) { return m.id === g.group_id; })[0] || { kb: 0 }).kb; return (cur - (base[g.group_id] || 0)) / 1024; });
      lo = Math.min(lo, Math.min.apply(null, vals)); hi = Math.max(hi, Math.max.apply(null, vals));
      series.push({ id: g.group_id, name: g.name, color: colorFor(g), vals: vals });
    });
    if (!series.length) { mCard.holder.innerHTML = '<div class="chart-empty">No app data yet</div>'; }
    else {
      var pad = Math.max(1, (hi - lo) * 0.1);
      if (lo > 0) lo = 0; else lo -= pad;
      hi += pad;
      var w = Math.max(240, mCard.holder.clientWidth || 300), h = 140, padL = 46, padR = 8, padB = 18, padT = 6;
      var t0 = win.pts[0].t, t1 = win.pts[win.pts.length - 1].t, span = Math.max(1, t1 - t0);
      var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
      series.forEach(function (sr) {
        var d = sr.vals.map(function (val, i) { var x = padL + ((win.pts[i].t - t0) / span) * (w - padL - padR); var y = padT + (1 - (val - lo) / (hi - lo)) * (h - padT - padB); return (i ? " L" : "M") + x.toFixed(1) + " " + y.toFixed(1); }).join("");
        svg.appendChild(svgEl("path", { d: d, fill: "none", stroke: sr.color, "stroke-width": 2 }));
      });
      axisLabels(svg, w, h, padL, padR, padB, lo.toFixed(0) + " MiB", hi.toFixed(0) + " MiB", spanLabel(span), "now");
      mCard.holder.innerHTML = ""; mCard.holder.appendChild(svg);
    }
  }

  // cpu by app stacked
  var cCard = chartFrame(grid, "CPU by app", Math.round(s.cpu.usage_percent) + "%");
  grid.appendChild(cCard.card);
  var cpuPeak = 0;
  win.pts.forEach(function (p) { cpuPeak = Math.max(cpuPeak, p.cpuTotal); });
  var cMax = Math.min(100, niceMax(Math.max(1, cpuPeak * 1.1)));
  var cpuNames = [{ id: "system", name: "System", color: SYSTEM_COLOR }];
  v.shown.forEach(function (g) { cpuNames.push({ id: g.group_id, name: g.name, color: colorFor(g) }); });
  if (v.rest.length) cpuNames.push({ id: "other", name: "Other apps", color: OTHER_COLOR });
  var cpuData = win.pts.map(function (p) {
    var values = {};
    (s.app_groups || []).forEach(function (g) { values[g.group_id] = g.cpu_percent; });
    var restPct = 0;
    (s.app_groups || []).forEach(function (g) { if (v.rest.some(function (r) { return r.group_id === g.group_id; })) restPct += g.cpu_percent; });
    values.other = restPct;
    var appsSum = Object.keys(values).reduce(function (a, k) { return a + values[k]; }, 0);
    values.system = Math.max(0, p.cpuTotal - appsSum);
    return { t: p.t, values: values };
  });
  drawStacked(cCard.holder, { data: cpuData, names: cpuNames, yMax: cMax, minLabel: "0", maxLabel: Math.round(cMax) + "%", fmt: function (x) { return x.toFixed(1) + "%"; } });

  // pressure
  var pCard = chartFrame(grid, "Memory pressure", pressureBand(s.pressure.some_avg10).label + ", " + s.pressure.some_avg10.toFixed(1) + "%");
  grid.appendChild(pCard.card);
  var pPeak = 0;
  win.pts.forEach(function (p) { pPeak = Math.max(pPeak, p.pressure); });
  var pMax = Math.max(25, niceMax(pPeak * 1.2));
  var w = Math.max(240, pCard.holder.clientWidth || 300), h = 140, padL = 46, padR = 8, padB = 18, padT = 6;
  var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
  [{ from: 0, to: 10, color: "#4cb782" }, { from: 10, to: 25, color: "#f2c94c" }, { from: 25, to: pMax, color: "#e5645a" }].forEach(function (b) {
    var y1 = padT + (1 - b.from / pMax) * (h - padT - padB);
    var y2 = padT + (1 - b.to / pMax) * (h - padT - padB);
    svg.appendChild(svgEl("rect", { x: padL, y: y2, width: w - padL - padR, height: Math.max(0, y1 - y2), fill: b.color, "fill-opacity": 0.1 }));
  });
  var t0 = win.pts[0].t, t1 = win.pts[win.pts.length - 1].t, span = Math.max(1, t1 - t0);
  var d = win.pts.map(function (p, i) { var x = padL + ((p.t - t0) / span) * (w - padL - padR); var y = padT + (1 - p.pressure / pMax) * (h - padT - padB); return (i ? " L" : "M") + x.toFixed(1) + " " + y.toFixed(1); }).join("");
  svg.appendChild(svgEl("path", { d: d, fill: "none", stroke: "var(--text)", "stroke-width": 2 }));
  axisLabels(svg, w, h, padL, padR, padB, "0", pMax.toFixed(0), spanLabel(span), "now");
  pCard.holder.innerHTML = ""; pCard.holder.appendChild(svg);

  // temperature package plus cores
  var tCard = chartFrame(grid, "Temperature", s.cpu.temp_c != null ? Math.round(s.cpu.temp_c) + " \u00b0C" : "Unavailable");
  grid.appendChild(tCard.card);
  var coreSeries = [];
  (s.core_labels || []).forEach(function (lab, i) { coreSeries.push({ name: lab, color: PALETTE[i % PALETTE.length], vals: win.pts.map(function (p) { return p.coreTemps[i]; }) }); });
  var allTemps = [];
  win.pts.forEach(function (p) { if (p.temp != null) allTemps.push(p.temp); (p.coreTemps || []).forEach(function (t) { if (t != null) allTemps.push(t); }); });
  if (allTemps.length) {
    var lo = Math.min.apply(null, allTemps) - 3, hi = Math.max.apply(null, allTemps) + 3;
    lo = Math.floor(lo / 5) * 5; hi = Math.ceil(hi / 5) * 5;
    var w = Math.max(240, tCard.holder.clientWidth || 300), h = 140, padL = 46, padR = 8, padB = 18, padT = 6;
    var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
    function plot(vals, color) {
      var parts = [];
      vals.forEach(function (val, i) {
        if (val == null) return;
        var x = padL + ((win.pts[i].t - t0) / span) * (w - padL - padR);
        var y = padT + (1 - (val - lo) / (hi - lo)) * (h - padT - padB);
        parts.push((parts.length ? " L" : "M") + x.toFixed(1) + " " + y.toFixed(1));
      });
      if (parts.length) svg.appendChild(svgEl("path", { d: parts.join(""), fill: "none", stroke: color, "stroke-width": 2 }));
    }
    plot(win.pts.map(function (p) { return p.temp; }), "var(--text)");
    coreSeries.forEach(function (sr) { plot(sr.vals, sr.color); });
    axisLabels(svg, w, h, padL, padR, padB, lo.toFixed(0) + "\u00b0C", hi.toFixed(0) + "\u00b0C", spanLabel(span), "now");
    if (lo !== 0) { var note = svgEl("text", { x: w - padR, y: 14, "text-anchor": "end", class: "axis" }); note.textContent = "axis does not start at zero"; svg.appendChild(note); }
    tCard.holder.innerHTML = ""; tCard.holder.appendChild(svg);
    var legend = el("div", "legend");
    var pl = el("span"); var pi = el("i"); pi.style.background = "var(--text)"; pl.appendChild(pi); pl.appendChild(document.createTextNode("package")); legend.appendChild(pl);
    coreSeries.slice(0, 5).forEach(function (sr) { var sp = el("span"); var i = el("i"); i.style.background = sr.color; sp.appendChild(i); sp.appendChild(document.createTextNode(sr.name)); legend.appendChild(sp); });
    tCard.card.appendChild(legend);
  } else {
    tCard.holder.innerHTML = '<div class="chart-empty">Collecting data</div>';
  }

  block.appendChild(grid);
  return block;
}

function renderProfiles(c) {
  c.appendChild(el("div", "group-header", "Profiles"));
  c.appendChild(el("div", "empty-state", "No profiles yet. Trim already protects the app you are using. Create a profile when you want fixed rules for a kind of work."));
  c.appendChild(el("div", "group-header", "Seen on this machine"));
  var table = el("table", "seen-table");
  var thead = el("thead"); var hr = el("tr");
  ["App", "Now", "State", "Processes"].forEach(function (h) { hr.appendChild(el("th", null, h)); });
  thead.appendChild(hr); table.appendChild(thead);
  var tbody = el("tbody");
  var s = state.sample;
  if (!s || !s.app_groups || !s.app_groups.length) {
    var tr = el("tr"); var td = el("td", null, "Trim is still learning your apps."); td.colSpan = 4; td.style.color = "var(--muted)"; td.style.padding = "16px 0"; tr.appendChild(td); tbody.appendChild(tr);
  } else {
    s.app_groups.slice().sort(function (a, b) { return b.pss_kb - a.pss_kb; }).forEach(function (g) {
      var tr = el("tr");
      var nameTd = el("td");
      var dot = el("span", "dot"); dot.style.background = colorFor(g); dot.style.display = "inline-block"; dot.style.marginRight = "8px";
      nameTd.appendChild(dot); nameTd.appendChild(document.createTextNode(g.name));
      tr.appendChild(nameTd);
      tr.appendChild(el("td", null, fmt(g.pss_kb)));
      tr.appendChild(el("td", null, g.focused ? "In focus" : "Background"));
      tr.appendChild(el("td", null, String(g.pid_count)));
      tbody.appendChild(tr);
    });
  }
  table.appendChild(tbody); c.appendChild(table);
}

function renderCrash(c) {
  var s = state.sample;
  var box = el("div", "blackbox");
  box.appendChild(el("div", "card-title", "Black box"));
  box.appendChild(el("div", "card-value", "Recording. " + state.history.length + " samples kept."));
  var pts = state.history.slice(-60);
  if (pts.length >= 2) {
    var w = Math.max(240, document.getElementById("content").clientWidth - 70), h = 140, padL = 46, padR = 46, padB = 18, padT = 6;
    var svg = svgEl("svg", { width: w, height: h, viewBox: "0 0 " + w + " " + h, class: "chart" });
    var temps = pts.map(function (p) { return p.temp != null ? p.temp : 0; });
    var press = pts.map(function (p) { return p.pressure; });
    var tlo = Math.min.apply(null, temps), thi = Math.max.apply(null, temps);
    var tMax = Math.max(thi + 5, 100), tMin = Math.min(tlo - 5, 0);
    var pMax = Math.max(25, Math.max.apply(null, press) * 1.2);
    var t0 = pts[0].t, t1 = pts[pts.length - 1].t, span = Math.max(1, t1 - t0);
    var x = function (t) { return padL + ((t - t0) / span) * (w - padL - padR); };
    function path(vals, min, max) { return vals.map(function (v, i) { var y = padT + (1 - (v - min) / (max - min)) * (h - padT - padB); return (i ? " L" : "M") + x(pts[i].t).toFixed(1) + " " + y.toFixed(1); }).join(""); }
    svg.appendChild(svgEl("path", { d: path(temps, tMin, tMax), fill: "none", stroke: "var(--text)", "stroke-width": 2 }));
    svg.appendChild(svgEl("path", { d: path(press, 0, pMax), fill: "none", stroke: "#e5815a", "stroke-width": 2 }));
    var tl = svgEl("text", { x: 2, y: 14, class: "axis" }); tl.textContent = Math.round(tMax) + "\u00b0C"; svg.appendChild(tl);
    var pl = svgEl("text", { x: w - padR + 6, y: 14, class: "axis" }); pl.textContent = Math.round(pMax) + "%"; svg.appendChild(pl);
    var l = svgEl("text", { x: padL, y: h - 2, class: "axis" }); l.textContent = spanLabel(span); svg.appendChild(l);
    var r = svgEl("text", { x: w - padR, y: h - 2, "text-anchor": "end", class: "axis" }); r.textContent = "now"; svg.appendChild(r);
    box.appendChild(svg);
    var legend = el("div", "legend");
    [["temperature", "var(--text)"], ["memory pressure", "#e5815a"]].forEach(function (x2) {
      var sp = el("span"); var i = el("i"); i.style.background = x2[1]; sp.appendChild(i); sp.appendChild(document.createTextNode(x2[0])); legend.appendChild(sp);
    });
    box.appendChild(legend);
  } else {
    box.appendChild(el("div", "chart-empty", "Collecting data"));
  }
  c.appendChild(box);
  c.appendChild(el("div", "empty-state", "No crashes recorded. If your laptop shuts down unexpectedly, Trim shows what happened here."));
}

function renderSetup(c) {
  var setup = state.setup;
  c.appendChild(el("div", "group-header", "Setup"));
  if (!setup) { c.appendChild(el("div", "loading", "Checking your system")); return; }
  function row(title, desc, on) {
    var r = el("div", "setup-row");
    var info = el("div"); info.appendChild(el("h3", null, title)); info.appendChild(el("p", null, desc));
    r.appendChild(info); r.appendChild(el("span", "tag" + (on ? " on" : ""), on ? "On" : "Not set up"));
    return r;
  }
  c.appendChild(row("Compress memory with zram", "Uses part of memory as compressed swap.", setup.zram));
  c.appendChild(row("Stop runaway apps early", "Closes the biggest hog before the system freezes.", setup.earlyoom));
  c.appendChild(row("Let Trim control CPU", "Delegates the cpu controller to your user session.", setup.cpu_delegated));
  if (setup.jetbrains) c.appendChild(row("Cap JetBrains IDE heap", "Writes a lower heap limit to idea.vmoptions.", false));
}

function loadSetup() {
  if (!invoke) return;
  invoke("get_setup").then(function (raw) { state.setup = typeof raw === "string" ? JSON.parse(raw) : raw; if (state.page === "setup") render(); }).catch(function (e) { reportError("setup: " + e); });
}

// activity feed lives in the sidebar foot area so it is always visible
function buildActivityDock() {
  var foot = document.getElementById("sidebar-foot");
  foot.innerHTML = "";
  var title = el("div", null, "Activity");
  title.style.marginBottom = "4px";
  var list = el("div", "activity-list"); list.id = "activity-list";
  list.appendChild(el("div", null, "Trim explains every action here."));
  foot.appendChild(title); foot.appendChild(list);
}
buildActivityDock();

// re-render charts when the window changes size
if (window.ResizeObserver) {
  var ro = new ResizeObserver(function () { if (state.page === "overview") render(); });
  ro.observe(document.getElementById("content"));
}

refresh();
loadSetup();
route();
setTimeout(function loop() { refresh(); setTimeout(loop, 1000); }, 1000);
</script>