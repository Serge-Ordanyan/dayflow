(() => {
const $ = id => document.getElementById(id);
const newId = () => Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
const read = key => { try { return JSON.parse(localStorage.getItem(key)); } catch { return null; } };

// Same key as the previous version, so saved tasks are kept.
// data.arm is the left (source) column, data.eng is the right (translated) column.
const KEY = 'dayflow-tasks-v1';
const stored = read(KEY);
let data = stored && Array.isArray(stored.arm) && Array.isArray(stored.eng) ? stored : { arm: [], eng: [] };
data.arm.forEach(t => { t.id ||= newId(); t.lang ||= 'hy'; });
data.eng.forEach(e => {
  e.id ||= newId();
  if (e.src) { e.lang ||= 'en'; e.tr ||= e.text ? { [e.lang]: e.text } : {}; }
});

const prefs = { ui: 'en', from: 'hy', to: 'en', theme: matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light', ...read('dayflow-prefs') };
const T = () => TEXT[prefs.ui];
const fill = (s, values) => s.replace(/\{(\w+)\}/g, (_, k) => values[k]);
let storageOk = true;
const write = (key, value) => { try { localStorage.setItem(key, JSON.stringify(value)); storageOk = true; } catch { storageOk = false; } };
const save = () => { write(KEY, data); $('notice').textContent = storageOk ? T().saved : T().unsaved; };

const source = e => data.arm.find(t => t.id === e.src);
const linked = t => data.eng.find(e => e.src === t.id);
const hint = e => e.pending ? T().translating : e.failed ? T().failed : '';

function showRow(e) {
  const el = document.querySelector('[data-id="' + e.id + '"]');
  if (!el) return;
  if (document.activeElement !== el) el.value = e.text;
  el.placeholder = hint(e);
}

// Bring one translated row up to date with the chosen right-column language.
async function update(e) {
  const t = source(e);
  if (!t) return;
  const to = prefs.to, asked = t.text;
  e.lang = to;
  e.failed = false;
  e.text = e.tr[to] || (t.lang === to ? t.text : '');
  e.pending = !e.text;
  showRow(e);
  save();
  if (!e.pending) return;
  const out = await translateText(asked, t.lang, to);
  if (!data.eng.includes(e) || !e.pending || e.lang !== to || t.text !== asked) return;
  e.pending = false;
  e.failed = !out;
  e.text = out;
  if (out) e.tr[to] = out;
  save();
  showRow(e);
}

function remove(side, t) {
  data[side].splice(data[side].indexOf(t), 1);
  if (side === 'arm' && linked(t)) data.eng.splice(data.eng.indexOf(linked(t)), 1);
}

function row(side, t) {
  const el = (tag, props) => Object.assign(document.createElement(tag), props);
  const div = el('div', { className: 'task' + (t.done ? ' done' : '') });
  const check = el('input', { type: 'checkbox', checked: t.done, ariaLabel: 'Done' });
  const input = el('input', { type: 'text', value: t.text, ariaLabel: 'Edit', placeholder: hint(t) });
  const del = el('button', { className: 'delete', type: 'button', textContent: '×', ariaLabel: 'Delete' });
  input.dataset.id = t.id;
  check.onchange = () => {
    t.done = check.checked;
    const pair = side === 'arm' ? linked(t) : source(t);
    if (pair) pair.done = t.done;
    save(); render();
  };
  input.onchange = () => {
    t.text = input.value.trim();
    t.pending = t.failed = false;
    if (!t.text) remove(side, t);
    else if (side === 'arm') { t.lang = prefs.from; const e = linked(t); if (e) e.tr = {}; }
    else if (t.src) t.tr[t.lang] = t.text;
    save(); render();
    if (side === 'arm' && t.text && linked(t)) update(linked(t));
  };
  del.onclick = () => { remove(side, t); save(); render(); };
  div.append(check, input, del);
  return div;
}

function render() {
  for (const side of ['arm', 'eng']) {
    const host = $(side + 'Tasks');
    host.replaceChildren(...data[side].map(t => row(side, t)));
    if (!data[side].length) host.append(Object.assign(document.createElement('div'), { className: 'empty', textContent: T().empty }));
    $(side + 'Count').textContent = fill(T().count, { n: data[side].length });
  }
  const all = [...data.arm, ...data.eng.filter(e => !source(e))];
  const d = all.filter(t => t.done).length;
  const p = all.length ? Math.round(d / all.length * 100) : 0;
  $('percent').textContent = fill(T().percent, { p });
  $('total').textContent = fill(T().total, { d, n: all.length });
  $('bar').style.width = p + '%';
}

function applyPrefs() {
  document.documentElement.lang = prefs.ui;
  document.documentElement.dataset.theme = prefs.theme;
  $('theme').textContent = prefs.theme === 'dark' ? '☀' : '☾';
  document.querySelectorAll('[data-i18n]').forEach(el => { el.textContent = T()[el.dataset.i18n]; });
  $('armInput').placeholder = TEXT[prefs.from].write;
  $('engInput').placeholder = TEXT[prefs.to].write;
  $('today').textContent = new Date().toLocaleDateString({ hy: 'hy-AM', en: 'en-GB', ru: 'ru-RU' }[prefs.ui], { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });
  $('notice').textContent = T().saved;
  write('dayflow-prefs', prefs);
  render();
}

for (const id of ['from', 'to']) $(id).append(...Object.entries(LANGS).map(([value, name]) => new Option(name, value)));
for (const id of ['ui', 'from', 'to']) {
  $(id).value = prefs[id];
  $(id).onchange = () => {
    prefs[id] = $(id).value;
    applyPrefs();
    if (id === 'to') data.eng.filter(e => e.src).forEach(update);
  };
}
$('theme').onclick = () => { prefs.theme = prefs.theme === 'dark' ? 'light' : 'dark'; applyPrefs(); };

for (const side of ['arm', 'eng']) {
  $(side + 'Form').onsubmit = event => {
    event.preventDefault();
    const input = $(side + 'Input'), text = input.value.trim();
    if (!text) return;
    const t = { id: newId(), text, done: false };
    data[side].push(t);
    input.value = '';
    let e;
    if (side === 'arm') { t.lang = prefs.from; e = { id: newId(), src: t.id, text: '', done: false, tr: {} }; data.eng.push(e); }
    save(); render();
    if (e) update(e);
  };
}

$('clearDone').onclick = () => { data.arm = data.arm.filter(t => !t.done); data.eng = data.eng.filter(t => !t.done); save(); render(); };
let armed;
$('reset').onclick = () => {
  const button = $('reset');
  if (!armed) {
    button.textContent = T().confirm;
    armed = setTimeout(() => { armed = null; button.textContent = T().reset; }, 3000);
    return;
  }
  clearTimeout(armed); armed = null; button.textContent = T().reset;
  data = { arm: [], eng: [] };
  save(); render();
};

applyPrefs();
data.eng.filter(e => e.src && (e.pending || e.failed || e.lang !== prefs.to)).forEach(update);
})();
