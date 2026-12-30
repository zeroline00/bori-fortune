import { poseState, poseImage, summarize, avatarSlot } from './motion.js';
import { todayFortune, localDate } from '../fortune/select.js';
import { strings, fill } from '../i18n.js';
import { saveAvatar } from '../avatar-file.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();
const $ = (id) => document.getElementById(id);

let view;
let t;
const content = {};
const now = { dragging: false, speaking: false, asking: false, event: null, waiting: 0, working: 0 };
let lastActive = Date.now();
let shown = null; // { state, since, pose }
let seen = null;
let sessions = [];
let mode = null; // which bubble is open: fortune | notice | hello | answer
let typing = null;
let eventTimer = null;
let hideTimer = null;
let history = [];
let pending = null;
let current = null;
let quiet = null;
let noticeKind = null;

function render() {
  const state = poseState({ ...now, idleFor: Date.now() - lastActive });
  if (shown?.state !== state) shown = { state, since: Date.now() };
  const pose = poseImage(state, Date.now() - shown.since);
  $('pet').dataset.state = state;
  $('mark').dataset.count = now.waiting > 1 ? now.waiting : '';
  const has = Object.fromEntries(Object.keys(view.avatar).map((k) => [k, true]));
  const src = view.avatar.normal ? view.avatar[avatarSlot(pose, has)] : `../assets/bori/${pose}.png`;
  // setting the same GIF again would restart it
  if (shown.src !== src || $('sprite').getAttribute('src') !== src) {
    if ($('sprite').getAttribute('src') !== src) $('sprite').setAttribute('src', src);
    shown.src = src;
  }
}

async function loadContent() {
  content[view.lang] ??= await (await fetch(`../fortune/content/${view.lang}.json`)).json();
}

function openBubble(kind, { text = '', reason = '', todo = '', fun = '', ask = false, links = false, ok = false } = {}) {
  clearTimeout(hideTimer);
  clearInterval(typing);
  mode = kind;
  $('bubble').hidden = false;
  for (const [id, value] of [['reason', reason], ['todo', todo], ['fun', fun]]) {
    $(id).textContent = value;
    $(id).hidden = !value;
  }
  $('ask').hidden = !ask;
  $('links').hidden = !links;
  $('ok').hidden = !ok;
  say(text);
}

function say(text) {
  clearInterval(typing);
  const chars = [...text];
  let n = 0;
  now.speaking = chars.length > 0;
  $('text').textContent = '';
  typing = setInterval(() => {
    n += 2;
    $('text').textContent = chars.slice(0, n).join('');
    if (n >= chars.length) {
      clearInterval(typing);
      now.speaking = false;
      render();
    }
  }, 45);
  render();
}

function closeBubble() {
  clearInterval(typing);
  clearTimeout(hideTimer);
  now.speaking = false;
  mode = null;
  $('bubble').hidden = true;
  invoke('set_bubble', { open: false, width: 0, height: 0 });
  render();
}

async function showFortune() {
  lastActive = Date.now();
  await loadContent();
  let fortune;
  try {
    fortune = todayFortune(content[view.lang], view.settings.birth, localDate());
  } catch {
    fortune = todayFortune(content[view.lang], null, localDate());
  }
  openBubble('fortune', {
    text: fortune.word, reason: fortune.reason, todo: `${t.todo}: ${fortune.todo}`, fun: t.fun,
    ask: view.settings.ai !== 'off', links: true,
  });
}

function showAsk() {
  openBubble('answer', { text: '', ask: view.settings.ai !== 'off', links: true });
  if (view.settings.ai === 'off') say(t.errors.off);
  $('question').focus();
}

async function sendQuestion(question) {
  lastActive = Date.now();
  if (view.settings.ai === 'claude' && !view.settings.ai_notice_seen) {
    pending = question;
    openBubble('answer', { text: t.noticeClaude, ok: true });
    return;
  }
  const system = `You are Bori, a small friendly hamster who lives on a developer's desktop. Answer in ${view.lang === 'ko' ? 'Korean, in a soft polite tone' : 'English'}. Keep it to three short sentences unless asked for more. Plain text, no markdown. You have no tools: you cannot read or change files or run commands, so say so if asked to.`;
  const past = history.map((h) => `User: ${h.q}\nBori: ${h.a}`).join('\n');
  const prompt = past ? `Earlier conversation:\n${past}\n\nUser: ${question}` : question;
  openBubble('answer', { text: '', ask: true });
  now.asking = true;
  $('text').textContent = `${t.thinking}…`;
  render();
  current = { q: question, a: '' };
  try {
    await invoke('ask_bori', { prompt, system });
  } catch (error) {
    now.asking = false;
    say(t.errors[error] ?? t.errors.failed);
  }
}

listen('answer', ({ payload }) => {
  if (!current) return;
  current.a += payload;
  now.asking = false;
  now.speaking = true;
  clearTimeout(quiet);
  quiet = setTimeout(() => { now.speaking = false; render(); }, 600);
  if (mode === 'answer') {
    clearInterval(typing);
    $('text').textContent = current.a;
    $('bubble').scrollTop = $('bubble').scrollHeight;
  }
  render();
});

listen('answer-done', ({ payload }) => {
  if (!current) return;
  now.asking = false;
  if (payload.error) {
    if (mode !== 'answer') openBubble('answer', { ask: true, links: true });
    say(t.errors[payload.error] ?? t.errors.failed);
  } else {
    history = [...history, current].slice(-4);
    if (mode !== 'answer') openBubble('answer', { text: current.a, ask: true });
    $('links').hidden = false;
  }
  current = null;
  lastActive = Date.now();
  render();
});

function notice(kind, folder) {
  // never cover something the user opened
  if (mode && mode !== 'notice' && mode !== 'hello') return;
  openBubble('notice', { text: fill(t[kind], { folder }) });
  noticeKind = kind;
  if (kind !== 'waiting') hideTimer = setTimeout(closeBubble, 7000);
}

function look() {
  const r = summarize(seen, sessions, Date.now() / 1000);
  seen = r.seen;
  now.working = r.working;
  now.waiting = r.waiting.length;
  if (r.working || r.waiting.length || r.events.length) lastActive = Date.now();
  for (const e of r.events) {
    now.event = e.kind;
    clearTimeout(eventTimer);
    eventTimer = setTimeout(() => { now.event = null; render(); }, e.kind === 'done' ? 3000 : 6000);
    notice(e.kind, e.folder);
  }
  if (r.newWaiting.length) notice('waiting', r.newWaiting[0]);
  // the approval was handled: take the reminder down
  else if (mode === 'notice' && noticeKind === 'waiting' && !now.waiting && !r.events.length) closeBubble();
  render();
}

function apply(next) {
  view = next;
  t = strings(view.lang);
  document.documentElement.lang = view.lang;
  document.documentElement.style.setProperty('--size', `${view.settings.size}px`);
  $('question').placeholder = t.askPlaceholder;
  $('send').textContent = t.send;
  $('again').textContent = t.again;
  $('gear').textContent = t.settings;
  $('ok').textContent = t.ok;
  $('close').title = t.close;
  render();
}

// drag or click
let down = null;
let moveTimer = null;
function dragEnded() {
  if (!now.dragging) return;
  now.dragging = false;
  invoke('remember_position');
  render();
}
$('pet').addEventListener('mousedown', (e) => { if (e.button === 0) down = { x: e.clientX, y: e.clientY }; });
window.addEventListener('mousemove', (e) => {
  if (down && Math.hypot(e.clientX - down.x, e.clientY - down.y) > 4) {
    down = null;
    now.dragging = true;
    lastActive = Date.now();
    render();
    win.startDragging();
    moveTimer = setTimeout(dragEnded, 1500);
  }
});
window.addEventListener('mouseup', () => {
  if (down) {
    down = null;
    lastActive = Date.now();
    if (mode && mode !== 'hello') closeBubble(); else showFortune();
  }
  dragEnded();
});
win.onMoved(() => {
  if (!now.dragging) return;
  clearTimeout(moveTimer);
  moveTimer = setTimeout(dragEnded, 400);
});

window.addEventListener('dragover', (e) => e.preventDefault());
window.addEventListener('drop', async (e) => {
  e.preventDefault();
  try {
    await saveAvatar(invoke, 'normal', e.dataTransfer.files[0]);
    openBubble('notice', { text: t.avatarSet });
  } catch {
    openBubble('notice', { text: t.badImage });
  }
  hideTimer = setTimeout(closeBubble, 5000);
});

$('close').addEventListener('click', closeBubble);
$('again').addEventListener('click', showFortune);
$('gear').addEventListener('click', () => invoke('open_settings'));
$('ok').addEventListener('click', async () => {
  await invoke('update_settings', { next: { ...view.settings, ai_notice_seen: true } });
  view.settings.ai_notice_seen = true;
  if (pending) sendQuestion(pending);
  pending = null;
});
$('ask').addEventListener('submit', (e) => {
  e.preventDefault();
  const question = $('question').value.trim();
  if (!question || current) return;
  $('question').value = '';
  sendQuestion(question);
});
window.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeBubble(); });

new ResizeObserver(() => {
  if (!$('bubble').hidden) invoke('set_bubble', { open: true, width: 300, height: $('bubble').offsetHeight });
}).observe($('bubble'));

listen('changed', async ({ payload }) => {
  const reopen = mode === 'fortune' && (payload.lang !== view.lang || JSON.stringify(payload.settings.birth) !== JSON.stringify(view.settings.birth));
  apply(payload);
  if (reopen) await showFortune();
});
listen('menu', ({ payload }) => (payload === 'ask' ? showAsk() : showFortune()));
listen('sessions', ({ payload }) => { sessions = payload; look(); });

apply(await invoke('get_view'));
sessions = await invoke('sessions');
look();
if (!mode) {
  openBubble('hello', { text: t.hello });
  hideTimer = setTimeout(closeBubble, 6000);
}
setInterval(render, 110);
setInterval(look, 60000);
