import { strings } from '../i18n.js';
import { saveAvatar } from '../avatar-file.js';
import { todayFortune, localDate } from '../fortune/select.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const DEFAULT_POSE = { normal: 'neutral', happy: 'cheer', worried: 'despair', sleep: 'curl_sleep' };

let view;
let s;
let ai = [false, []];

const save = (patch) => invoke('update_settings', { next: { ...view.settings, ...patch } });

function fillBirth() {
  const b = view.settings.birth;
  for (const k of ['year', 'month', 'day']) $(k).value = b?.[k] ?? '';
  $('lunar').checked = Boolean(b?.lunar);
  $('leap').checked = Boolean(b?.leap);
}

function apply(next) {
  view = next;
  s = strings(view.lang).s;
  document.documentElement.lang = view.lang;
  document.querySelectorAll('[data-t]').forEach((el) => { el.textContent = s[el.dataset.t]; });
  $('language').value = view.settings.language ?? '';
  $('size').value = String(view.settings.size);
  $('ai').value = view.settings.ai;
  $('claude-model').value = view.settings.claude_model;
  drawSlots();
  drawAi();
  drawHooks();
}

function drawSlots() {
  $('slots').replaceChildren(...Object.keys(DEFAULT_POSE).map((slot) => {
    const box = document.createElement('div');
    box.className = 'slot';
    const name = document.createElement('span');
    name.textContent = s[slot];
    const img = document.createElement('img');
    img.alt = s[slot];
    img.src = view.avatar[slot] ?? view.avatar.normal ?? `../assets/bori/${DEFAULT_POSE[slot]}.png`;
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = 'image/png,image/jpeg,image/gif,image/webp';
    const button = document.createElement('button');
    button.textContent = s.choose;
    button.onclick = () => input.click();
    const use = async (file) => {
      try {
        await saveAvatar(invoke, slot, file);
        $('avatar-msg').textContent = '';
      } catch {
        $('avatar-msg').textContent = strings(view.lang).badImage;
      }
    };
    input.onchange = () => use(input.files[0]);
    box.ondragover = (e) => e.preventDefault();
    box.ondrop = (e) => { e.preventDefault(); use(e.dataTransfer.files[0]); };
    box.append(name, img, button, input);
    return box;
  }));
}

function drawAi() {
  const [claude, models] = ai;
  const chosen = $('ai').value;
  $('claude-row').hidden = chosen !== 'claude';
  $('claude-row').style.display = chosen === 'claude' ? '' : 'none';
  $('ollama-row').style.display = chosen === 'ollama' ? '' : 'none';
  $('ollama-model').replaceChildren(...models.map((m) => new Option(m, m)));
  if (view.settings.ollama_model) $('ollama-model').value = view.settings.ollama_model;
  $('ai-msg').textContent = chosen === 'claude' ? (claude ? s.claudeFound : s.claudeMissing)
    : chosen === 'ollama' && !models.length ? s.ollamaMissing : '';
  $('ai-notice').textContent = chosen === 'claude' ? strings(view.lang).noticeClaude : '';
}

async function drawHooks() {
  try {
    const status = await invoke('hooks_status', { dir: $('dir').value || null });
    $('dir').value = status.dir;
    $('hook-state').textContent = status.connected ? s.on : s.off;
    $('preview').textContent = JSON.stringify(status.preview, null, 2);
    $('disconnect').disabled = !status.connected;
    $('connect').disabled = false;
  } catch (error) {
    $('hook-msg').textContent = s.hookErrors[error] ?? String(error);
    $('connect').disabled = true;
  }
}

async function setHooks(connect) {
  $('hook-msg').textContent = '';
  try {
    await invoke('hooks_set', { dir: $('dir').value, connect });
  } catch (error) {
    $('hook-msg').textContent = s.hookErrors[error] ?? String(error);
  }
  drawHooks();
}

$('language').onchange = (e) => save({ language: e.target.value || null });
$('size').onchange = (e) => save({ size: Number(e.target.value) });
$('ai').onchange = (e) => { drawAi(); save({ ai: e.target.value }); };
$('claude-model').onchange = (e) => save({ claude_model: e.target.value });
$('ollama-model').onchange = (e) => save({ ollama_model: e.target.value });
$('birth-save').onclick = async () => {
  const birth = { year: Number($('year').value), month: Number($('month').value), day: Number($('day').value), lunar: $('lunar').checked, leap: $('leap').checked };
  try {
    const content = await (await fetch(`../fortune/content/${view.lang}.json`)).json();
    todayFortune(content, birth, localDate());
  } catch {
    $('birth-msg').textContent = s.badDate;
    return;
  }
  await save({ birth });
  $('birth-msg').textContent = s.saved;
};
$('birth-clear').onclick = async () => { await save({ birth: null }); fillBirth(); $('birth-msg').textContent = ''; };
$('avatar-reset').onclick = () => invoke('reset_avatar', { slot: null });
$('insta').onclick = () => invoke('open_instagram');
$('connect').onclick = () => setHooks(true);
$('disconnect').onclick = () => setHooks(false);
$('dir').onchange = drawHooks;

listen('changed', ({ payload }) => apply(payload));
apply(await invoke('get_view'));
fillBirth();
ai = await invoke('ai_status');
drawAi();
