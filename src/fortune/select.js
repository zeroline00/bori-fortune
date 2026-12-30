import { computeSaju, dayPillar } from './pillars.js';
import { STEMS, BRANCHES, stemElement, tenGod, branchRelation } from './elements.js';

const pad = (n) => String(n).padStart(2, '0');

export const localDate = (now = new Date()) =>
  `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;

function hash(text) {
  let h = 2166136261;
  for (const c of text) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  h ^= h >>> 15;
  return Math.imul(h, 2246822519) >>> 0;
}

const fill = (template, values) => template.replace(/\{(\w+)\}/g, (_, k) => values[k]);

// birth: { year, month, day, lunar?, leap? } | null. date: 'YYYY-MM-DD'.
export function todayFortune(content, birth, date) {
  const today = dayPillar(...date.split('-').map(Number));
  const dayName = content.dayName === 'hangul'
    ? STEMS[today.stem] + BRANCHES[today.branch]
    : `${content.stems[today.stem]} ${content.branches[today.branch]}`;
  const me = birth ? computeSaju({ ...birth, hour: null }).pillars.day : null;
  const seed = `${me ? `${me.stem},${me.branch}` : 'x'}|${date}`;
  const todo = content.todo[hash(`${seed}t`) % content.todo.length];

  if (!me) {
    const word = content.word[hash(`${seed}g`) % 10][hash(`${seed}w`) % 4];
    const reason = fill(content.reasonPlain, { day: dayName, element: content.elements[stemElement(today.stem)] });
    return { word, reason, todo };
  }
  const god = tenGod(me.stem, today.stem);
  const relation = branchRelation(me.branch, today.branch);
  return {
    word: content.word[god][hash(`${seed}w`) % 4],
    reason: `${fill(content.reason, { day: dayName, god: content.gods[god] })} ${content.relation[relation][hash(`${seed}r`) % 3]}`,
    todo,
  };
}
