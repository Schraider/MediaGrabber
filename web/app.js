"use strict";

/* ================================================================ ikonlar */
const ICONS = {
  download: '<path d="M12 3v12m0 0-4.5-4.5M12 15l4.5-4.5M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/>',
  refresh: '<path d="M20 11a8 8 0 0 0-14.9-3.9L4 9m0-5v5h5M4 13a8 8 0 0 0 14.9 3.9L20 15m0 5v-5h-5"/>',
  stop: '<rect x="6" y="6" width="12" height="12" rx="2"/>',
  users: '<path d="M16 19v-1.5a3.5 3.5 0 0 0-3.5-3.5h-5A3.5 3.5 0 0 0 4 17.5V19M10 10.5a3.25 3.25 0 1 0 0-6.5 3.25 3.25 0 0 0 0 6.5ZM20 19v-1.5a3.5 3.5 0 0 0-2.5-3.35M15.5 4.2a3.25 3.25 0 0 1 0 6.1"/>',
  settings: '<path d="M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/>',
  list: '<path d="M8 6h13M8 12h13M8 18h13M3.5 6h.01M3.5 12h.01M3.5 18h.01"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  x: '<path d="M6 6l12 12M18 6 6 18"/>',
  copy: '<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"/>',
  paperclip: '<path d="m21 11-8.6 8.6a5 5 0 0 1-7-7l8.5-8.6a3.3 3.3 0 0 1 4.7 4.7l-8.6 8.6a1.7 1.7 0 0 1-2.3-2.4l7.9-7.9"/>',
  external: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  check: '<path d="M5 12.5 10 17l9-10"/>',
  left: '<path d="m15 6-6 6 6 6"/>',
  right: '<path d="m9 6 6 6-6 6"/>',
  play: '<path d="M7 5v14l12-7Z" fill="currentColor"/>',
  image: '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 16-5-5-9 9"/>',
  trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  upload: '<path d="M12 16V4m0 0L7.5 8.5M12 4l4.5 4.5M4 16v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/>',
  alert: '<path d="M12 9v4m0 4h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/>',
};
const PF_ICONS = {
  twitter: '<path fill="currentColor" stroke="none" d="M17.75 3h3.07l-6.7 7.66L22 21h-6.17l-4.83-6.32L5.47 21H2.4l7.17-8.2L2 3h6.33l4.36 5.77L17.75 3Zm-1.08 16.2h1.7L7.4 4.73H5.58L16.67 19.2Z"/>',
  instagram: '<rect x="3" y="3" width="18" height="18" rx="5"/><circle cx="12" cy="12" r="4"/><circle cx="17.5" cy="6.5" r="1" fill="currentColor"/>',
  tiktok: '<path fill="currentColor" stroke="none" d="M16.6 3c.3 2.1 1.6 3.6 3.9 3.8v3.1c-1.4.1-2.7-.3-3.9-1.1v6.3c0 3.9-4.2 6.3-7.6 4.4-2.2-1.2-3.2-3.9-2.3-6.3.8-2.3 3.2-3.6 5.6-3.2v3.2c-1.3-.4-2.8.4-3 1.8-.3 1.5 1 2.8 2.5 2.6 1.1-.1 1.9-1 1.9-2.1V3h2.9Z"/>',
};
function svg(name, set = ICONS) {
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${set[name] || ""}</svg>`;
}
function hydrateIcons(root = document) {
  root.querySelectorAll("[data-icon]").forEach(el => { el.innerHTML = svg(el.dataset.icon); el.removeAttribute("data-icon"); });
}

/* ================================================================ yardımcılar */
const $ = sel => document.querySelector(sel);
const TOKEN = new URLSearchParams(location.search).get("t") || "";
const PF_NAMES = { twitter: "X", instagram: "Instagram", tiktok: "TikTok" };
const TABS = [["sui", "Sui"], ["haum", "Haum"], ["jiyu", "Jiyu"], ["leesol", "Leesol"], ["kya", "Kya"], ["group", "Not defined/Group"]];

function h(tag, attrs, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = v;
    else if (k === "html") el.innerHTML = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "value") el.value = v;
    else if (k === "checked") el.checked = !!v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const kid of kids.flat()) {
    if (kid == null || kid === false) continue;
    el.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
  }
  return el;
}
const icon = (name, set) => h("span", { html: svg(name, set), style: "display:inline-flex" });

async function api(path, body = {}) {
  const r = await fetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Token": TOKEN },
    body: JSON.stringify(body),
  });
  const data = await r.json().catch(() => ({ ok: false, error: `HTTP ${r.status}` }));
  return data;
}

function toast(msg, isError = false) {
  const el = h("div", { class: "toast" + (isError ? " error" : "") }, icon(isError ? "alert" : "check"), msg);
  $("#toasts").append(el);
  setTimeout(() => { el.style.transition = "opacity .3s"; el.style.opacity = "0"; }, 2600);
  setTimeout(() => el.remove(), 3000);
}

function relTime(ts) {
  if (!ts) return "";
  const s = Date.now() / 1000 - ts;
  if (s < 60) return t("time_now");
  if (s < 3600) return t("time_min", { n: Math.floor(s / 60) });
  if (s < 86400) return t("time_hour", { n: Math.floor(s / 3600) });
  if (s < 86400 * 30) { const d = Math.floor(s / 86400); return d === 1 ? t("time_day_one") : t("time_day", { n: d }); }
  return new Date(ts * 1000).toLocaleDateString(LOCALE());
}
function setTitle() {
  document.title = S.newKeys.size ? `(${S.newKeys.size}) ${t("app_name")}` : t("app_name");
}
function applyStaticI18n() {
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-title]").forEach(el => { el.title = t(el.dataset.i18nTitle); });
  document.querySelectorAll("[data-i18n-placeholder]").forEach(el => { el.placeholder = t(el.dataset.i18nPlaceholder); });
  $("#btn-lang").textContent = LANG === "en" ? "TR" : "EN";
  setTitle();
}

function pfBadge(platform) {
  return h("span", { class: `pf ${platform}`, title: PF_NAMES[platform], html: svg(platform, PF_ICONS) });
}

async function writeClipboard(text) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const ta = h("textarea", { style: "position:fixed;opacity:0" });
    ta.value = text;
    document.body.append(ta);
    ta.select();
    document.execCommand("copy");
    ta.remove();
  }
}

/* ================================================================ durum */
const S = {
  cfg: null,
  posts: [],
  pv: -1,
  logSeq: 0,
  logs: [],
  unseenErrors: false,
  filter: { account: "all", type: "all", hideCopied: false, q: "" },
  shown: 48,
  cards: new Map(),
  known: null,          // ilk yüklemede görülen gönderiler (sonrakiler "YENİ")
  newKeys: new Set(),
  running: false,
  drawer: null,
  tab: "sui",
  events: { items: [], history: [], undated: 0 },
  eventRows: new Map(),       // date -> row of the E panel
  accountsVersion: null,
  book: { state: "ok", pending: 0 },
  drafts: {},                 // half-typed links in the Accounts panel
  openSections: new Set(),
};
const accountId = a => accountKey(a.platform, a.username);

/* ================================================================ sunucu ile senkron */
async function poll() {
  try {
    const st = await api("/api/state", { since: S.logSeq, pv: S.pv });
    renderStatus(st);
    if (st.logs && st.logs.length) {
      for (const l of st.logs) {
        S.logs.push(l);
        if (l.kind === "err") S.unseenErrors = S.drawer !== "log";
      }
      if (S.logs.length > 3000) S.logs.splice(0, S.logs.length - 3000);
      S.logSeq = st.logs[st.logs.length - 1].seq;
      $("#log-dot").classList.toggle("hidden", !S.unseenErrors);
      if (S.drawer === "log") appendLogs(st.logs);
    }
    if (st.posts) {
      S.pv = st.posts_version;
      if (st.events) S.events = st.events;
      receivePosts(st.posts);
      if (S.drawer === "events") updateEvents();
    }
    if (st.book) await syncAccountsState(st);
  } catch (e) {
    $("#status-text").textContent = t("cannot_connect");
    $("#status").className = "status error";
  }
  setTimeout(poll, document.hidden ? 5000 : 1500);
}

function receivePosts(posts) {
  if (S.known === null) {
    S.known = new Set(posts.map(p => p.key));
  } else {
    let fresh = 0;
    for (const p of posts) {
      if (!S.known.has(p.key)) { S.known.add(p.key); S.newKeys.add(p.key); fresh++; }
    }
    if (fresh) {
      toast(t("new_posts_toast", { n: fresh }));
      setTitle();
    }
  }
  S.posts = posts;
  renderTabs();
  renderChips();
  renderGrid();
}

/* the account list can change from outside (accounts.xlsx) */
async function syncAccountsState(st) {
  const bookChanged = st.book.state !== S.book.state || st.book.pending !== S.book.pending;
  if (st.book.state === "locked" && S.book.state !== "locked") toast(t("book_locked_toast"), true);
  S.book = st.book;
  let listChanged = false;
  if (st.accounts_version !== S.accountsVersion) {
    listChanged = S.accountsVersion !== null;
    S.accountsVersion = st.accounts_version;
    if (listChanged) {
      S.cfg = await api("/api/config");
      renderTabs(); renderChips(); renderGrid();
    }
  }
  if (S.drawer === "accounts" && (listChanged || bookChanged)) refreshAccounts();
}

/* ================================================================ sekmeler */
function renderTabs() {
  const counts = {}, fresh = new Set();
  for (const p of S.posts) {
    counts[p.tab] = (counts[p.tab] || 0) + 1;
    if (S.newKeys.has(p.key)) fresh.add(p.tab);
  }
  $("#tabs").replaceChildren(...TABS.map(([key, label]) =>
    h("button", { class: "tab" + (S.tab === key ? " active" : ""), role: "tab", "data-tab": key, onclick: () => setTab(key) },
      label, h("span", { class: "count" }, counts[key] || 0),
      fresh.has(key) && S.tab !== key ? h("i", { class: "tab-dot" }) : null)));
}

function setTab(tab) {
  S.tab = tab;
  localStorageSet("tab", tab);
  renderTabs();
  setFilter({ account: "all" });
}

function renderStatus(st) {
  S.running = st.running;
  const box = $("#status");
  box.className = "status" + (st.running ? " running" : "");
  let text = st.status || "";
  if (!st.running && st.next_run) {
    const tm = new Date(st.next_run * 1000).toLocaleTimeString(LOCALE(), { hour: "2-digit", minute: "2-digit" });
    text += " · " + t("next_check", { time: tm });
  }
  $("#status-text").textContent = text;
  const pr = $("#progress");
  pr.classList.toggle("hidden", !st.running);
  if (st.running && st.progress[1]) pr.firstElementChild.style.width = `${(st.progress[0] / st.progress[1]) * 100}%`;
  $("#btn-start").disabled = st.running;
  $("#btn-stop").classList.toggle("hidden", !st.running && !st.next_run);
}

async function loadConfig() {
  S.cfg = await api("/api/config");
  setLang(S.cfg.language);
  applyStaticI18n();
}

/* ================================================================ filtreler */
function accountKey(platform, account) { return `${platform}:${account.toLowerCase()}`; }

function renderChips() {
  const counts = new Map();
  for (const p of S.posts) {
    if (p.tab !== S.tab) continue;
    const k = accountKey(p.platform, p.account);
    const c = counts.get(k) || { platform: p.platform, display: p.display, n: 0 };
    c.n++;
    c.display = p.display;
    counts.set(k, c);
  }
  for (const a of S.cfg?.accounts || []) {
    const k = accountId(a);
    if ((a.group || "group") === S.tab && !counts.has(k)) counts.set(k, { platform: a.platform, display: a.display || a.username, n: 0 });
  }
  if (S.filter.account !== "all" && !counts.has(S.filter.account)) S.filter.account = "all";
  // no "All" chip: clicking the selected account again shows the whole tab
  $("#chips").replaceChildren(...[...counts.entries()].map(([k, c]) =>
    h("button", { class: "chip" + (S.filter.account === k ? " active" : ""), onclick: () => setFilter({ account: S.filter.account === k ? "all" : k }) },
      h("span", { class: `pf ${c.platform}`, style: "width:18px;height:18px;border-radius:5px", html: svg(c.platform, PF_ICONS) }),
      c.display, h("span", { class: "count" }, c.n))));
}

function setFilter(patch) {
  Object.assign(S.filter, patch);
  S.shown = 48;
  renderChips();
  renderGrid();
  window.scrollTo({ top: 0 });
}

function filteredPosts() {
  const f = S.filter;
  const q = f.q.trim().toLocaleLowerCase(LOCALE());
  return S.posts.filter(p => {
    if (p.tab !== S.tab) return false;
    if (f.account !== "all" && accountKey(p.platform, p.account) !== f.account) return false;
    if (f.type === "video" && !p.has_video) return false;
    if (f.type === "image" && p.has_video) return false;
    if (f.hideCopied && p.copied) return false;
    if (q && !(`${p.caption} ${p.display} ${p.text}`.toLocaleLowerCase(LOCALE()).includes(q))) return false;
    return true;
  });
}

/* ================================================================ galeri */
const lazyObserver = new IntersectionObserver(entries => {
  for (const e of entries) {
    if (!e.isIntersecting) continue;
    e.target.querySelectorAll("video[data-src]").forEach(v => { v.src = v.dataset.src + "#t=0.1"; v.removeAttribute("data-src"); });
    lazyObserver.unobserve(e.target);
  }
}, { rootMargin: "400px" });

function renderGrid() {
  const list = filteredPosts();
  const grid = $("#grid");
  const visible = list.slice(0, S.shown);
  const want = new Set(visible.map(p => p.key));

  for (const [key, el] of S.cards) {
    if (!want.has(key)) { el.remove(); }
  }
  let prev = null;
  for (const p of visible) {
    let el = S.cards.get(p.key);
    if (!el) { el = buildCard(p); S.cards.set(p.key, el); lazyObserver.observe(el); }
    updateCard(el, p);
    const expected = prev ? prev.nextSibling : grid.firstChild;
    if (expected !== el) grid.insertBefore(el, expected);
    prev = el;
  }
  // bellekte gereksiz kart tutma
  if (S.cards.size > 600) {
    for (const [key, el] of S.cards) if (!el.isConnected) S.cards.delete(key);
  }
  renderEmpty(list.length);
}

function renderEmpty(count) {
  const box = $("#empty");
  box.replaceChildren();
  if (count) return;
  const hasAccounts = (S.cfg?.accounts || []).length > 0;
  if (!hasAccounts) {
    box.append(h("div", { class: "empty" },
      h("div", { class: "big-icon", html: svg("users") }),
      h("h2", null, t("empty_no_accounts_title")),
      h("p", null, t("empty_no_accounts_text")),
      h("button", { class: "btn primary", onclick: () => openDrawer("accounts") }, icon("plus"), t("add_account"))));
  } else if (!S.posts.length && S.running) {
    box.append(h("div", { class: "grid" }, ...Array.from({ length: 6 }, () => h("div", { class: "skeleton skeleton-card" }))));
  } else if (!S.posts.length) {
    box.append(h("div", { class: "empty" },
      h("div", { class: "big-icon", html: svg("download") }),
      h("h2", null, t("empty_no_posts_title")),
      h("p", null, t("empty_no_posts_text")),
      h("button", { class: "btn primary", onclick: startAll }, icon("refresh"), t("check_now"))));
  } else if (!S.posts.some(p => p.tab === S.tab)) {
    box.append(h("div", { class: "empty" },
      h("div", { class: "big-icon", html: svg("image") }),
      h("h2", null, t("empty_tab_title")),
      h("p", null, t("empty_tab_text"))));
  } else {
    box.append(h("div", { class: "empty" },
      h("div", { class: "big-icon", html: svg("search") }),
      h("h2", null, t("empty_no_match_title")),
      h("button", { class: "btn", onclick: () => { $("#search").value = ""; S.filter.hideCopied = false; $("#hide-copied").checked = false; setFilter({ account: "all", type: "all", q: "" }); syncTypeButtons(); } }, t("clear_filters"))));
  }
}

function buildCard(p) {
  const card = h("article", { class: "card", "data-key": p.key });
  card._post = p;
  card._index = 0;

  const track = h("div", { class: "track" });
  p.files.forEach((f, i) => {
    const slide = h("div", { class: "slide" });
    if (f.type === "video") {
      slide.append(h("video", { "data-src": f.src, controls: true, preload: "metadata", playsinline: true }));
    } else {
      slide.append(h("img", { src: f.src, loading: "lazy", alt: "", onclick: () => openLightbox(card._post, i) }));
    }
    track.append(slide);
  });
  const media = h("div", { class: "media" + (p.has_video ? " has-video" : "") }, track);

  const nImg = p.files.filter(f => f.type === "image").length;
  const nVid = p.files.length - nImg;
  const plural = (n, k) => t(n === 1 ? `${k}_one` : `${k}_many`, { n });
  const tagText = nVid && nImg ? t("tag_mixed", { v: plural(nVid, "n_video"), i: plural(nImg, "n_photo") }) : nVid ? (nVid > 1 ? t("tag_videos", { n: nVid }) : t("tag_video")) : (nImg > 1 ? t("tag_photos", { n: nImg }) : t("tag_photo"));
  media.append(h("span", { class: "tag" }, icon(nVid ? "play" : "image"), tagText));
  card._newTag = h("span", { class: "new hidden" }, t("new_badge"));
  media.append(card._newTag);

  if (p.files.length > 1) {
    const prevBtn = h("button", { class: "nav prev", title: t("previous"), html: svg("left"), onclick: () => slideTo(card, card._index - 1) });
    const nextBtn = h("button", { class: "nav next", title: t("next"), html: svg("right"), onclick: () => slideTo(card, card._index + 1) });
    const dots = h("div", { class: "dots" }, ...p.files.map((_, i) => h("i", { class: i === 0 ? "on" : "" })));
    media.append(prevBtn, nextBtn, dots);
    card._nav = { prevBtn, nextBtn, dots, track };
    slideTo(card, 0);
  }

  card._acct = h("span", { class: "acct" });
  card._when = h("span", { class: "when" });
  card._caption = h("p", { class: "caption" });
  card._template = h("div", { class: "template", title: t("copy_text_title"), onclick: () => copyText(card._post) });
  const mediaLabel = nVid ? (p.files.length > 1 ? t("copy_media") : t("copy_video")) : (nImg > 1 ? t("copy_photos") : t("copy_photo"));

  const body = h("div", { class: "body" },
    h("div", { class: "meta-row" }, pfBadge(p.platform), card._acct, card._when,
      h("button", { class: "mini", title: t("open_post"), html: svg("external"), onclick: () => api("/api/open-url", { url: card._post.url }) }),
      h("button", { class: "mini", title: t("show_in_folder"), html: svg("folder"), onclick: () => api("/api/reveal", { key: card._post.key }) })),
    card._caption,
    card._template,
    card._fs = h("div", { class: "fs-row hidden" }),
    h("div", { class: "actions" },
      h("button", { class: "btn primary", onclick: () => copyText(card._post) }, icon("copy"), h("span", { class: "lbl" }, t("copy_text"))),
      h("button", { class: "btn", onclick: () => copyMedia(card._post), title: p.files.length > 1 ? t("copy_media_title_many", { n: p.files.length }) : t("copy_media_title_one") }, icon("paperclip"), h("span", { class: "lbl" }, mediaLabel)),
    ));

  card._flag = h("button", { class: "copied-flag hidden", title: t("unmark_title"), "data-undo": t("undo"), onclick: () => unmark(card._post) }, icon("check"), t("copied_badge"));
  card.append(media, body, card._flag);
  return card;
}

function updateCard(card, p) {
  card._post = p;
  card._acct.textContent = p.display;
  card._when.textContent = `${p.date} · ${relTime(p.ts)}`;
  card._when.title = p.ts ? new Date(p.ts * 1000).toLocaleString(LOCALE()) : "";
  card._acct.title = p.display;
  card._caption.textContent = p.caption || t("no_caption");
  card._caption.title = p.caption || "";
  card._template.textContent = p.text;
  updateFanControls(card, p);
  card.classList.toggle("copied", p.copied);
  card._flag.classList.toggle("hidden", !p.copied);
  card._newTag.classList.toggle("hidden", p.copied || !S.newKeys.has(p.key));
}

/* FanSite posts: "Not bubble" and the date for posts that don't write one */
function updateFanControls(card, p) {
  const signature = `${p.kind}|${p.date1}|${p.manual_date}|${p.trigger}`;
  if (card._fsSignature === signature || card._fs.contains(document.activeElement) && document.activeElement.tagName === "INPUT") return;
  card._fsSignature = signature;
  const parts = [];
  const send = async (path, body) => {
    const r = await api(path, { key: card._post.key, ...body });
    if (!r.ok) return toast(r.error, true);
    S.pv = -1;
  };
  if (p.kind === "bubble") {
    parts.push(h("button", { class: "btn sm not-bubble", onclick: () => send("/api/posts/bubble", { bubble: false }) }, t("not_bubble")));
  } else if (p.kind === "fansite" && p.trigger) {
    parts.push(h("button", { class: "btn sm restore-bubble", onclick: () => send("/api/posts/bubble", { bubble: true }) }, t("is_bubble")));
  }
  if (p.kind !== "official" && (!p.date1 || p.manual_date)) {
    const input = h("input", { class: "input date-input", value: p.manual_date ? p.date1 : "", placeholder: t("date_placeholder"), title: t("date_title") });
    input.addEventListener("keydown", async e => {
      if (e.key !== "Enter" || e.isComposing) return;
      const value = input.value;
      input.blur();
      await send("/api/posts/date", { value });
    });
    parts.push(input);
  }
  card._fs.replaceChildren(...parts);
  card._fs.classList.toggle("hidden", !parts.length);
}

function slideTo(card, i) {
  const n = card._post.files.length;
  i = Math.max(0, Math.min(n - 1, i));
  card._index = i;
  const { prevBtn, nextBtn, dots, track } = card._nav;
  track.style.transform = `translateX(-${i * 100}%)`;
  prevBtn.disabled = i === 0;
  nextBtn.disabled = i === n - 1;
  [...dots.children].forEach((d, j) => d.classList.toggle("on", j === i));
  track.querySelectorAll("video").forEach(v => v.pause());
}

/* ================================================================ eylemler */
async function copyText(p) {
  await writeClipboard(p.text);
  toast(t("text_copied"));
  if (!p.copied) markLocal(p, true), api("/api/mark-copied", { key: p.key });
}

async function copyMedia(p) {
  const r = await api("/api/copy-media", { key: p.key });
  if (!r.ok) return toast(r.error || t("copy_failed"), true);
  toast(r.count > 1 ? t("files_copied", { n: r.count }) : t("file_copied"));
  markLocal(p, true);
}

async function unmark(p) {
  markLocal(p, false);
  api("/api/unmark-copied", { key: p.key });
}

function markLocal(p, value) {
  p.copied = value;
  if (value) S.newKeys.delete(p.key);
  setTitle();
  renderTabs();
  const card = S.cards.get(p.key);
  if (card) updateCard(card, p);
  if (S.filter.hideCopied) renderGrid();
}

async function startAll() {
  const r = await api("/api/start");
  if (!r.ok) toast(r.message || t("start_failed"), true);
}

/* ================================================================ büyük görüntüleyici */
const LB = { post: null, i: 0 };
function openLightbox(post, i) {
  LB.post = post; LB.i = i;
  $("#lightbox").classList.add("open");
  renderLightbox();
}
function renderLightbox() {
  const f = LB.post.files[LB.i];
  const box = $("#lb-content");
  box.replaceChildren(f.type === "video"
    ? h("video", { src: f.src, controls: true, autoplay: true })
    : h("img", { src: f.src, alt: "" }));
  const n = LB.post.files.length;
  $("#lb-prev").disabled = LB.i === 0;
  $("#lb-next").disabled = LB.i === n - 1;
  $("#lb-counter").textContent = n > 1 ? `${LB.i + 1} / ${n}` : "";
}
function closeLightbox() {
  $("#lightbox").classList.remove("open");
  $("#lb-content").replaceChildren();
}

/* ================================================================ yan panel */
function openDrawer(kind) {
  S.drawer = kind;
  $("#drawer").classList.add("open");
  $("#backdrop").classList.add("open");
  $("#drawer-foot").classList.add("hidden");
  $("#drawer-foot").replaceChildren();
  if (kind === "accounts") { S.openSections.add(S.tab); renderAccounts(); }
  if (kind === "events") renderEvents();
  if (kind === "settings") renderSettings();
  if (kind === "log") renderLog();
}
function closeDrawer() {
  S.drawer = null;
  $("#drawer").classList.remove("open");
  $("#backdrop").classList.remove("open");
}

/* ---------- hesaplar ---------- */
function loginState(platform) {
  const c = S.cfg.cookies[platform] || {};
  if (platform === "tiktok") return { ok: true, text: t("login_none_needed") };
  if (platform === "instagram" && S.cfg.instagram_mode === "api") {
    return S.cfg.ig_token && S.cfg.ig_user_id
      ? { ok: true, text: t("login_api_ok") }
      : { ok: false, text: t("login_api_missing") };
  }
  if (c.mode === "cookies.txt dosyası" && c.file) return { ok: true, text: t("login_cookies") };
  if (c.mode && c.mode !== "Yok" && c.mode !== "cookies.txt dosyası") return { ok: true, text: t("login_browser", { browser: c.mode }) };
  return { ok: false, text: t("login_missing") };
}

function cookieUploader(platform, onDone) {
  const input = h("input", { type: "file", accept: ".txt", class: "hidden" });
  const drop = h("div", { class: "drop", onclick: () => input.click() },
    icon("upload"), t("drop_cookies"));
  const handle = async file => {
    if (!file) return;
    const content = await file.text();
    const r = await api("/api/cookies/upload", { platform, content });
    if (!r.ok) return toast(r.error, true);
    S.cfg = r.config;
    toast(t("login_connected", { platform: PF_NAMES[platform] }));
    if (r.warning) toast(r.warning, true);
    onDone && onDone();
  };
  input.addEventListener("change", () => handle(input.files[0]));
  drop.addEventListener("dragover", e => { e.preventDefault(); drop.classList.add("over"); });
  drop.addEventListener("dragleave", () => drop.classList.remove("over"));
  drop.addEventListener("drop", e => { e.preventDefault(); drop.classList.remove("over"); handle(e.dataTransfer.files[0]); });
  return h("div", null, drop, input);
}

function accountRow(a) {
  const id = accountId(a);
  const disp = h("input", { class: "disp", value: a.display || a.username, title: t("display_title") });
  disp.addEventListener("change", async () => {
    const r = await api("/api/accounts/update", { id, display: disp.value });
    S.cfg = r.config; toast(r.ok ? t("display_saved") : r.error, !r.ok);
  });
  disp.addEventListener("keydown", e => { if (e.key === "Enter") disp.blur(); });
  const sw = h("input", { type: "checkbox", checked: a.enabled !== false });
  sw.addEventListener("change", async () => {
    const r = await api("/api/accounts/update", { id, enabled: sw.checked });
    S.cfg = r.config; renderAccounts();
  });
  return h("div", { class: "acc" + (a.enabled === false ? " off" : ""), "data-id": id },
    pfBadge(a.platform),
    h("div", { class: "names" }, disp, h("span", { class: "user" }, `${PF_NAMES[a.platform]} · @${a.username}`)),
    h("label", { class: "toggle", title: t("active_title") }, sw, h("span", { class: "sw" })),
    h("button", { class: "btn ghost icon-btn sm", title: t("check_this"), html: svg("refresh"),
      onclick: async () => { const r = await api("/api/start", { id }); toast(r.ok ? t("checking_toast", { name: a.display || a.username }) : r.message, !r.ok); } }),
    h("button", { class: "btn ghost icon-btn sm danger", title: t("delete"), html: svg("trash"),
      onclick: async () => {
        if (!confirm(t("delete_confirm", { name: a.display || a.username }))) return;
        const r = await api("/api/accounts/delete", { id }); S.cfg = r.config;
        if (!r.ok) toast(r.error, true);
        renderAccounts(); renderChips(); renderGrid();
      } }));
}

/* one "add links" box plus the accounts of one group and type */
function accountBox(group, type, title) {
  const draft = `${group}:${type}`;
  const ta = h("textarea", { class: "input", "data-draft": draft, value: S.drafts[draft] || "",
    placeholder: "https://x.com/kullanici\nhttps://www.instagram.com/kullanici/\nhttps://www.tiktok.com/@kullanici" });
  ta.addEventListener("input", () => { S.drafts[draft] = ta.value; });
  const add = async () => {
    if (!ta.value.trim()) return;
    const r = await api("/api/accounts/add", { text: ta.value, group, type });
    if (!r.ok) return toast(r.error, true);
    S.cfg = r.config;
    S.drafts[draft] = ta.value = "";
    if (r.added) toast(t("accounts_added", { n: r.added }));
    if (r.skipped.length) toast(t("accounts_skipped", { list: r.skipped.join(", ") }), true);
    if (r.bad?.length) toast(t("accounts_bad", { list: r.bad.join(", ") }), true);
    renderAccounts(); renderChips(); renderGrid();
  };
  const accounts = S.cfg.accounts.filter(a => (a.group || "group") === group && (group !== "group" || (a.type || "official") === type));
  return h("div", { class: "acc-box", "data-box": draft },
    h("h4", null, title),
    ta,
    h("div", { class: "row", style: "justify-content:flex-end;margin-top:8px" },
      h("button", { class: "btn primary sm", onclick: add }, icon("plus"), t("add"))),
    h("div", { class: "acc-list" }, ...accounts.map(accountRow)));
}

function accountSection(group, label) {
  const n = S.cfg.accounts.filter(a => (a.group || "group") === group).length;
  const boxes = group === "group"
    ? [accountBox(group, "official", t("official_accounts")), accountBox(group, "fansite", t("fansite_accounts"))]
    : [accountBox(group, "fansite", t("fansite_accounts"))];
  const det = h("details", { class: "group-box", "data-group": group, open: S.openSections.has(group) },
    h("summary", null, label, h("span", { class: "count" }, n)), ...boxes);
  det.addEventListener("toggle", () => S.openSections[det.open ? "add" : "delete"](group));
  return det;
}

/* re-draw after an outside change without losing what is being typed */
function refreshAccounts() {
  const active = document.activeElement;
  if (active?.classList.contains("disp")) { active.addEventListener("blur", () => setTimeout(refreshAccounts, 300), { once: true }); return; }
  const draft = active?.dataset?.draft, start = active?.selectionStart, end = active?.selectionEnd;
  const top = $("#drawer-body").scrollTop;
  renderAccounts();
  $("#drawer-body").scrollTop = top;
  if (draft) {
    const ta = $(`#drawer-body textarea[data-draft="${draft}"]`);
    if (ta) { ta.focus({ preventScroll: true }); ta.setSelectionRange(start, end); }
  }
}

function renderAccounts() {
  $("#drawer-title").textContent = t("accounts");
  const body = $("#drawer-body");
  const bookText = S.book.state === "locked" ? t("book_state_locked") : S.book.state === "error" ? t("book_state_error") : t("book_state_ok");

  const logins = h("div", { class: "login-cards" }, ...["twitter", "instagram", "tiktok"].map(p => {
    const st = loginState(p);
    const card = h("div", { class: "login-card" }, pfBadge(p),
      h("div", { class: "info" }, h("div", { class: "title" }, PF_NAMES[p]),
        h("div", { class: "state " + (st.ok ? "ok" : "bad") }, st.ok ? "✓ " + st.text : st.text)));
    if (p === "tiktok") return card;
    const wrap = h("div", null, card);
    const showUpload = !(p === "instagram" && S.cfg.instagram_mode === "api");
    if (showUpload) {
      const det = h("details", { class: "more", open: !st.ok },
        h("summary", null, st.ok ? t("login_refresh") : t("login_how")),
        h("ol", { class: "steps" },
          h("li", { html: t("login_step1") }),
          h("li", null, t("login_step2", { site: p === "twitter" ? "x.com" : "instagram.com" })),
          h("li", { html: t("login_step3") })),
        cookieUploader(p, renderAccounts));
      wrap.append(det);
    }
    return wrap;
  }));

  body.replaceChildren(
    h("div", { class: "book-state " + S.book.state }, bookText),
    h("div", { class: "section" },
      h("h3", null, t("following", { n: S.cfg.accounts.length })),
      h("p", { class: "hint" }, t("add_accounts_hint")),
      h("p", { class: "hint" }, t("following_hint")),
      ...TABS.map(([group, label]) => accountSection(group, label))),
    h("div", { class: "section" },
      h("h3", null, t("login_title")),
      h("p", { class: "hint" }, t("login_hint")),
      logins));
}

/* ---------- event names (E) ---------- */
function renderEvents() {
  $("#drawer-title").textContent = t("events");
  S.eventRows = new Map();
  $("#drawer-body").replaceChildren(
    h("p", { class: "hint" }, t("events_hint")),
    h("div", { class: "ev-list", id: "ev-list" }),
    h("p", { class: "hint", id: "ev-empty" }),
    h("p", { class: "hint", id: "ev-undated" }));
  updateEvents();
}

/* Updates the rows in place: a name that is being typed is never overwritten. */
function updateEvents() {
  const list = $("#ev-list");
  if (!list) return;
  const { items, undated } = S.events;
  const wanted = new Set(items.map(i => i.date));
  for (const [date, row] of S.eventRows) {
    if (!wanted.has(date) && !row._dirty && document.activeElement !== row._input) { row.remove(); S.eventRows.delete(date); }
  }
  let prev = null;
  for (const item of items) {
    let row = S.eventRows.get(item.date);
    if (!row) { row = buildEventRow(item.date); S.eventRows.set(item.date, row); }
    row._item = item;
    row._meta.textContent = `${t(item.count === 1 ? "n_post_one" : "n_post_many", { n: item.count })} · ${item.tabs.map(k => Object.fromEntries(TABS)[k]).join(", ")}`;
    if (row._pending !== null && (item.name === row._pending || Date.now() > row._pendingUntil)) row._pending = null;
    if (!row._dirty) {
      const value = row._pending ?? item.name;
      if (row._input.value !== value) row._input.value = value;
    }
    const expected = prev ? prev.nextSibling : list.firstChild;
    // moving the row that has the cursor would drop the focus
    if (expected !== row && !(row.isConnected && row.contains(document.activeElement))) list.insertBefore(row, expected);
    prev = row;
  }
  $("#ev-empty").textContent = items.length ? "" : t("events_empty");
  $("#ev-undated").textContent = undated ? t("events_undated", { n: undated }) : "";
}

function buildEventRow(date) {
  const input = h("input", { class: "input ev-input", placeholder: "Event Name", autocomplete: "off", maxlength: "100", "data-date": date });
  const menu = h("div", { class: "ev-menu hidden" });
  const note = h("div", { class: "ev-note hidden" }, t("events_enter"));
  const meta = h("span", null);
  const row = h("div", { class: "ev-row" },
    h("div", { class: "ev-date" }, h("b", null, date), meta),
    h("div", { class: "ev-field" }, input, menu, note));
  Object.assign(row, { _input: input, _meta: meta, _item: null, _dirty: false, _pending: null, _pendingUntil: 0 });
  let options = [], selected = -1;

  const changed = () => {
    row._dirty = input.value !== (row._pending ?? row._item.name);
    note.classList.toggle("hidden", !row._dirty);
  };
  const close = () => { menu.classList.add("hidden"); selected = -1; };
  const choose = name => { input.value = name; changed(); close(); };
  const open = () => {
    const seen = new Set();
    options = [...row._item.suggestions, ...S.events.history].filter(n => !seen.has(n.toLowerCase()) && seen.add(n.toLowerCase()));
    selected = -1;
    menu.replaceChildren(...options.map((name, i) => h("button", {
      type: "button", class: "ev-option" + (i >= row._item.suggestions.length ? " past" : ""), tabindex: "-1",
      onclick: () => choose(name),
    }, name)));
    menu.classList.toggle("hidden", !options.length);
  };
  const commit = async () => {
    const name = input.value.split(/\s+/).filter(Boolean).join(" ");
    input.value = name;
    Object.assign(row, { _pending: name, _pendingUntil: Date.now() + 5000, _dirty: false });
    note.classList.add("hidden");
    close();
    const r = await api("/api/events/set", { date, name });
    if (!r.ok) { row._pending = null; return toast(r.error, true); }
    toast(name ? t("event_saved", { date, name }) : t("event_cleared", { date }));
    S.pv = -1;
  };

  menu.addEventListener("mousedown", e => e.preventDefault());  // keep the cursor while picking or scrolling
  input.addEventListener("focus", open);
  input.addEventListener("click", () => { if (menu.classList.contains("hidden")) open(); });
  input.addEventListener("blur", close);
  input.addEventListener("input", changed);
  input.addEventListener("keydown", e => {
    if (e.isComposing) return;  // Korean/Japanese keyboards use Enter to finish a syllable
    const isOpen = !menu.classList.contains("hidden");
    if ((e.key === "ArrowDown" || e.key === "ArrowUp") && isOpen) {
      e.preventDefault();
      selected = (selected + (e.key === "ArrowDown" ? 1 : selected < 0 ? 0 : -1) + options.length) % options.length;
      [...menu.children].forEach((el, i) => el.classList.toggle("on", i === selected));
      menu.children[selected].scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (isOpen && selected >= 0) input.value = options[selected];
      commit();
    } else if (e.key === "Escape" && isOpen) {
      e.stopPropagation();
      close();
    }
  });
  return row;
}

/* ---------- ayarlar ---------- */
function renderSettings() {
  $("#drawer-title").textContent = t("settings");
  const c = JSON.parse(JSON.stringify(S.cfg));
  const body = $("#drawer-body");

  const field = (label, input, hint) => h("div", { class: "field" }, h("label", null, label), input, hint ? h("div", { class: "hint" }, hint) : null);
  const text = (key, attrs = {}) => {
    const el = h("input", { class: "input", value: c[key] ?? "", ...attrs });
    el.addEventListener("input", () => { c[key] = el.value; });
    return el;
  };
  const num = (key, attrs = {}) => {
    const el = h("input", { class: "input", type: "number", value: c[key], ...attrs });
    el.addEventListener("input", () => { c[key] = el.value === "" ? 0 : Number(el.value); });
    return el;
  };
  const sw = (key, label) => {
    const el = h("input", { type: "checkbox", checked: c[key] });
    el.addEventListener("change", () => { c[key] = el.checked; refreshVisibility(); });
    return h("label", { class: "toggle big" }, el, h("span", { class: "sw" }), label);
  };

  // örnek gönderi ile canlı önizleme
  const sample = p => S.posts.find(x => x.platform === p);
  const previews = {};
  const updatePreview = p => {
    const s = sample(p);
    const off = Number(c.utc_offset) || 0;
    let date = "250523";
    if (s?.ts) {
      const d = new Date((s.ts + off * 3600) * 1000);
      date = String(d.getUTCFullYear()).slice(2) + String(d.getUTCMonth() + 1).padStart(2, "0") + String(d.getUTCDate()).padStart(2, "0");
    }
    const user = s ? s.display : (c.accounts.find(a => a.platform === p)?.display || "user");
    const url = s ? s.url : "https://…";
    previews[p].textContent = (c.templates[p] || "").replaceAll("{date}", date).replaceAll("{user}", user).replaceAll("{url}", url).replaceAll("{platform}", PF_NAMES[p]);
  };
  const tplFields = ["tiktok", "instagram", "twitter"].map(p => {
    const input = h("input", { class: "input mono", value: c.templates[p] });
    previews[p] = h("div", { class: "preview" });
    input.addEventListener("input", () => { c.templates[p] = input.value; updatePreview(p); });
    return h("div", { class: "field" },
      h("label", null, h("span", { class: `pf ${p}`, style: "width:18px;height:18px;border-radius:5px;vertical-align:-4px;margin-right:6px", html: svg(p, PF_ICONS) }), PF_NAMES[p]),
      input, previews[p]);
  });
  const tz = num("utc_offset", { min: -12, max: 14 });
  tz.addEventListener("input", () => ["tiktok", "instagram", "twitter"].forEach(updatePreview));

  // indirme klasörü
  const outInput = text("output_dir");
  const outRow = h("div", { class: "row" }, outInput,
    h("button", { class: "btn", onclick: async () => { const r = await api("/api/pick-folder"); if (r.path) { outInput.value = r.path; c.output_dir = r.path; } } }, t("choose")));

  // instagram
  const modeSel = h("select", { class: "input" }, ...Object.keys(c.instagram_modes).map(k => h("option", { value: k }, t("ig_mode_" + k))));
  modeSel.value = c.instagram_mode;
  const apiBox = h("div");
  modeSel.addEventListener("change", () => { c.instagram_mode = modeSel.value; refreshVisibility(); });
  const igToken = text("ig_token", { type: "password", placeholder: "EAAG…" });
  const igId = text("ig_user_id");
  const appId = text("fb_app_id");
  const appSecret = text("fb_app_secret", { type: "password" });
  const ver = text("graph_version", { placeholder: t("optional") });
  apiBox.append(
    field(t("ig_token"), igToken),
    h("div", { class: "row" },
      field(t("ig_id"), igId),
      h("button", { class: "btn", style: "margin-top:10px", onclick: async () => {
        const r = await api("/api/ig/find-id", { token: c.ig_token, version: c.graph_version });
        if (!r.ok) return toast(r.error, true);
        igId.value = c.ig_user_id = r.id; toast(t("found", { user: r.username }));
      } }, t("find"))),
    h("div", { class: "row" }, field(t("app_id"), appId), field(t("app_secret"), appSecret)),
    h("div", { class: "row" },
      h("button", { class: "btn", onclick: async () => {
        const r = await api("/api/ig/extend", { token: c.ig_token, app_id: c.fb_app_id, app_secret: c.fb_app_secret, version: c.graph_version });
        if (!r.ok) return toast(r.error, true);
        igToken.value = c.ig_token = r.token; toast(t("token_extended", { days: r.days ?? "?" }));
      } }, t("extend_token")),
      h("button", { class: "btn", onclick: async () => {
        await save(false);
        const r = await api("/api/ig/test");
        toast(r.ok ? r.message : r.error, !r.ok);
      } }, t("test"))),
    field(t("api_version"), ver),
    h("details", { class: "more" }, h("summary", null, t("setup_steps")),
      h("ol", { class: "steps" },
        h("li", null, t("ig_step1")),
        h("li", null, t("ig_step2")),
        h("li", null, t("ig_step3"), h("code", null, "instagram_basic, pages_show_list, pages_read_engagement, business_management")),
        h("li", null, t("ig_step4")))));
  const igCookie = h("div", null,
    h("p", { class: "hint" }, t("ig_cookie_hint")));

  // giriş (tarayıcı seçimi)
  const cookieRows = ["twitter", "instagram"].map(p => {
    const sel = h("select", { class: "input" }, ...c.cookie_choices.map(v => h("option", { value: v }, v === "Yok" ? t("cookie_none") : v === "cookies.txt dosyası" ? t("cookie_file") : t("cookie_browser", { browser: v }))));
    sel.value = c.cookies[p].mode;
    sel.addEventListener("change", () => { c.cookies[p].mode = sel.value; });
    return field(PF_NAMES[p], sel, c.cookies[p].file ? t("file_label", { path: c.cookies[p].file }) : null);
  });

  const refreshVisibility = () => {
    apiBox.classList.toggle("hidden", c.instagram_mode !== "api");
    igCookie.classList.toggle("hidden", c.instagram_mode === "api");
    repeatField.classList.toggle("hidden", !c.auto_repeat);
  };
  const repeatField = field(t("interval"), num("repeat_minutes", { min: 5, step: 5 }), t("interval_hint"));
  const langSel = h("select", { class: "input" }, h("option", { value: "en" }, "English"), h("option", { value: "tr" }, "Türkçe"));
  langSel.value = c.language || "en";
  langSel.addEventListener("change", () => { c.language = langSel.value; });

  body.replaceChildren(
    h("div", { class: "section" },
      h("h3", null, t("language") + (LANG === "en" ? "" : " / Language")),
      langSel),
    h("div", { class: "section" },
      h("h3", null, t("copy_text_section")),
      h("p", { class: "hint", html: t("template_hint") }),
      h("p", { class: "hint" }, t("template_fansite_note")),
      ...tplFields,
      field(t("timezone"), tz, t("timezone_hint"))),
    h("div", { class: "section" },
      h("h3", null, t("auto_section")),
      h("div", { class: "switch-list" }, sw("fetch_on_start", t("fetch_on_start")), sw("auto_repeat", t("auto_repeat"))),
      h("div", { style: "margin-top:12px" }, repeatField)),
    h("div", { class: "section" },
      h("h3", null, t("download_section")),
      field(t("download_folder"), outRow),
      h("div", { class: "switch-list", style: "margin-bottom:14px" },
        sw("photos", t("dl_photos")), sw("videos", t("dl_videos")),
        sw("twitter_retweets", t("dl_retweets")), sw("instagram_reels", t("dl_reels")),
        sw("instagram_stories", t("dl_stories")),
        sw("only_new", t("dl_only_new"))),
      h("div", { class: "row" },
        field(t("max_posts"), num("max_posts", { min: 0, step: 10 }), t("max_posts_hint")),
        field(t("sleep"), num("sleep", { min: 0, step: 0.5 })))),
    h("div", { class: "section" },
      h("h3", null, t("ig_section")),
      field(t("method"), modeSel), apiBox, igCookie),
    h("div", { class: "section" },
      h("h3", null, t("login_source")),
      h("p", { class: "hint" }, t("login_source_hint")),
      ...cookieRows),
    h("div", { class: "section" },
      h("h3", null, t("appearance")),
      (() => {
        const sel = h("select", { class: "input" }, h("option", { value: "" }, t("theme_system")), h("option", { value: "light" }, t("theme_light")), h("option", { value: "dark" }, t("theme_dark")));
        sel.value = localStorageGet("theme") || "";
        sel.addEventListener("change", () => { localStorageSet("theme", sel.value); applyTheme(); });
        return field(t("theme"), sel);
      })()),
  );
  ["tiktok", "instagram", "twitter"].forEach(updatePreview);
  refreshVisibility();

  async function save(close = true) {
    const r = await api("/api/config/save", c);
    if (!r.ok) return toast(r.error || t("save_failed"), true);
    const langChanged = r.config.language !== LANG;
    S.cfg = r.config;
    if (langChanged) changeLanguage(r.config.language, false);
    if (close) { toast(t("saved")); closeDrawer(); }
  }
  const foot = $("#drawer-foot");
  foot.replaceChildren(
    h("button", { class: "btn", onclick: closeDrawer }, t("cancel")),
    h("button", { class: "btn primary", onclick: () => save(true) }, icon("check"), t("save")));
  foot.classList.remove("hidden");
}

/* ---------- kayıt ---------- */
function logLine(l) { return h("div", { class: l.kind }, l.text); }
function renderLog() {
  $("#drawer-title").textContent = t("log");
  S.unseenErrors = false;
  $("#log-dot").classList.add("hidden");
  const box = h("div", { class: "log-list", id: "log-list" }, ...S.logs.slice(-800).map(logLine));
  $("#drawer-body").replaceChildren(
    S.logs.length ? box : h("p", { class: "hint" }, t("log_empty")));
  const b = $("#drawer-body");
  b.scrollTop = b.scrollHeight;
}
function appendLogs(lines) {
  const box = $("#log-list");
  if (!box) return renderLog();
  const b = $("#drawer-body");
  const atBottom = b.scrollHeight - b.scrollTop - b.clientHeight < 40;
  for (const l of lines) box.append(logLine(l));
  if (atBottom) b.scrollTop = b.scrollHeight;
}

/* ================================================================ tema */
function localStorageGet(k) { try { return localStorage.getItem(k); } catch { return null; } }
function localStorageSet(k, v) { try { v ? localStorage.setItem(k, v) : localStorage.removeItem(k); } catch { /* yok say */ } }
function applyTheme() {
  const t = localStorageGet("theme");
  if (t) document.documentElement.dataset.theme = t; else delete document.documentElement.dataset.theme;
}

/* ================================================================ başlat */
function syncTypeButtons() {
  document.querySelectorAll("#type-filter button").forEach(b => b.classList.toggle("active", b.dataset.type === S.filter.type));
}

function bind() {
  $("#btn-start").addEventListener("click", startAll);
  $("#btn-stop").addEventListener("click", async () => { await api("/api/stop"); toast(t("stopped_toast")); });
  $("#btn-lang").addEventListener("click", () => changeLanguage(LANG === "en" ? "tr" : "en", true));
  $("#btn-events").addEventListener("click", () => openDrawer("events"));
  $("#btn-accounts").addEventListener("click", () => openDrawer("accounts"));
  $("#btn-settings").addEventListener("click", () => openDrawer("settings"));
  $("#btn-log").addEventListener("click", () => openDrawer("log"));
  $("#btn-folder").addEventListener("click", () => api("/api/open-folder"));
  $("#drawer-close").addEventListener("click", closeDrawer);
  $("#backdrop").addEventListener("click", closeDrawer);
  $("#lb-close").addEventListener("click", closeLightbox);
  $("#lb-prev").addEventListener("click", () => { LB.i--; renderLightbox(); });
  $("#lb-next").addEventListener("click", () => { LB.i++; renderLightbox(); });
  $("#lightbox").addEventListener("click", e => { if (e.target.id === "lightbox") closeLightbox(); });
  document.querySelectorAll("#type-filter button").forEach(b =>
    b.addEventListener("click", () => { setFilter({ type: b.dataset.type }); syncTypeButtons(); }));
  $("#hide-copied").addEventListener("change", e => setFilter({ hideCopied: e.target.checked }));
  let searchTimer;
  $("#search").addEventListener("input", e => { clearTimeout(searchTimer); searchTimer = setTimeout(() => setFilter({ q: e.target.value }), 200); });
  document.addEventListener("keydown", e => {
    if ($("#lightbox").classList.contains("open")) {
      if (e.key === "Escape") closeLightbox();
      if (e.key === "ArrowLeft" && LB.i > 0) { LB.i--; renderLightbox(); }
      if (e.key === "ArrowRight" && LB.i < LB.post.files.length - 1) { LB.i++; renderLightbox(); }
    } else if (e.key === "Escape" && S.drawer) closeDrawer();
  });
  new IntersectionObserver(entries => {
    if (entries[0].isIntersecting && S.shown < filteredPosts().length) { S.shown += 48; renderGrid(); }
  }, { rootMargin: "800px" }).observe($("#sentinel"));
  setInterval(() => S.cards.forEach(c => { if (c.isConnected) c._when.textContent = `${c._post.date} · ${relTime(c._post.ts)}`; }), 60000);
  window.addEventListener("focus", setTitle);
}

/* dil değiştir: metinleri ve kartları yeniden çiz */
async function changeLanguage(lang, persist) {
  setLang(lang);
  if (persist) {
    const r = await api("/api/config/save", { language: lang });
    if (r.config) S.cfg = r.config;
  }
  applyStaticI18n();
  S.cards.forEach(el => el.remove());
  S.cards.clear();
  renderTabs();
  renderChips();
  renderGrid();
  if (S.drawer) openDrawer(S.drawer);
  S.pv = -1;  // sunucudan güncel durum metnini al
}

(async function init() {
  applyTheme();
  hydrateIcons();
  bind();
  const tab = localStorageGet("tab");
  if (TABS.some(([key]) => key === tab)) S.tab = tab;
  await loadConfig();
  renderTabs();
  renderChips();
  poll();
  const hash = location.hash.slice(1);
  if (["events", "accounts", "settings", "log"].includes(hash)) openDrawer(hash);
})();
