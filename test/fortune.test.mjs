import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { todayFortune, localDate } from '../src/fortune/select.js';

const load = (l) => JSON.parse(readFileSync(new URL(`../src/fortune/content/${l}.json`, import.meta.url)));
const ko = load('ko');
const en = load('en');
const birth = { year: 1990, month: 3, day: 14, lunar: false, leap: false };

test('same day and birthday give the same fortune', () => {
  assert.deepEqual(todayFortune(ko, birth, '2026-12-30'), todayFortune(ko, birth, '2026-12-30'));
});

test('fortune changes across days', () => {
  const seen = new Set();
  for (let d = 1; d <= 20; d++) {
    seen.add(JSON.stringify(todayFortune(ko, birth, `2027-01-${String(d).padStart(2, '0')}`)));
  }
  assert.ok(seen.size >= 18, `only ${seen.size} different fortunes`);
  // the to-do must move with the date, not only the day name in the reason line
  const todos = new Set(Array.from({ length: 30 }, (_, i) => todayFortune(ko, birth, `2027-04-${String(i + 1).padStart(2, '0')}`).todo));
  assert.ok(todos.size >= 12, `only ${todos.size} different to-dos in a month`);
});

test('works without a birthday', () => {
  const f = todayFortune(ko, null, '2026-12-30');
  assert.ok(f.word && f.reason && f.todo);
  assert.deepEqual(f, todayFortune(ko, null, '2026-12-30'));
});

test('lunar and leap-month birthdays resolve to the solar day', () => {
  // 음력 1990-01-01 = 양력 1990-01-27
  const lunar = todayFortune(ko, { year: 1990, month: 1, day: 1, lunar: true }, '2026-12-30');
  const solar = todayFortune(ko, { year: 1990, month: 1, day: 27 }, '2026-12-30');
  assert.deepEqual(lunar, solar);
  assert.throws(() => todayFortune(ko, { year: 1990, month: 1, day: 1, lunar: true, leap: true }, '2026-12-30'));
  assert.throws(() => todayFortune(ko, { year: 1990, month: 2, day: 30 }, '2026-12-30'));
});

test('localDate uses the local calendar day, rolling over at local midnight', () => {
  assert.equal(localDate(new Date(2026, 11, 31, 23, 59)), '2026-12-31');
  assert.equal(localDate(new Date(2027, 0, 1, 0, 0)), '2027-01-01');
});

test('both languages have the same shape: 40 words, 18 relations, 30 todos', () => {
  for (const c of [ko, en]) {
    assert.equal(c.word.length, 10);
    c.word.forEach((w) => assert.equal(w.length, 4));
    assert.deepEqual(Object.keys(c.relation).sort(), ['chung', 'hyeong', 'none', 'same', 'samhap', 'yukhap']);
    Object.values(c.relation).forEach((r) => assert.equal(r.length, 3));
    assert.equal(c.todo.length, 30);
  }
});

test('no scary or absolute wording, and lines fit a speech bubble', () => {
  const flat = (c) => [...c.word.flat(), ...Object.values(c.relation).flat(), ...c.todo];
  for (const line of flat(ko)) {
    assert.doesNotMatch(line, /해고|질병|입원|죽|파산|빚|반드시|무조건|큰일|망해|망한/, line);
    assert.ok(line.length <= 60, `too long: ${line}`);
  }
  for (const line of flat(en)) {
    assert.doesNotMatch(line, /\b(fired|sick|die|death|debt|bankrupt|must|guaranteed|certainly|doomed)\b/i, line);
    assert.ok(line.length <= 100, `too long: ${line}`);
  }
  for (const c of [ko, en]) assert.equal(new Set(flat(c)).size, 88);
});
