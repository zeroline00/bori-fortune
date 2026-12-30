import test from 'node:test';
import assert from 'node:assert/strict';
import { poseState, poseImage, summarize, avatarSlot, SLEEP_AFTER } from '../src/pet/motion.js';

const base = { dragging: false, speaking: false, asking: false, event: null, waiting: 0, working: 0, idleFor: 0 };
const at = (o) => poseState({ ...base, ...o });

test('priority: drag, speaking, thinking, waiting, event, working, sleep, idle', () => {
  assert.equal(at({}), 'idle');
  assert.equal(at({ idleFor: SLEEP_AFTER }), 'sleep');
  assert.equal(at({ working: 1, idleFor: SLEEP_AFTER }), 'work');
  assert.equal(at({ working: 1, event: 'done' }), 'done');
  assert.equal(at({ working: 1, event: 'fail' }), 'fail');
  assert.equal(at({ waiting: 1, event: 'done' }), 'wait');
  assert.equal(at({ waiting: 1, asking: true }), 'think');
  assert.equal(at({ asking: true, speaking: true }), 'talk');
  assert.equal(at({ speaking: true, dragging: true }), 'drag');
});

test('every state has pictures and talking alternates', () => {
  for (const s of ['idle', 'talk', 'think', 'work', 'wait', 'done', 'fail', 'drag', 'sleep']) {
    assert.match(poseImage(s, 0), /^[a-z_]+$/);
  }
  assert.notEqual(poseImage('talk', 0), poseImage('talk', 250));
  assert.equal(poseImage('wait', 0), 'shocked');
  assert.equal(poseImage('wait', 5000), 'nervous_phone');
});

test('a single custom picture is enough for every pose', () => {
  const only = { normal: true };
  for (const p of ['neutral', 'talking', 'typing', 'cheer', 'despair', 'curl_sleep']) assert.equal(avatarSlot(p, only), 'normal');
  const all = { normal: true, happy: true, worried: true, sleep: true };
  assert.equal(avatarSlot('cheer', all), 'happy');
  assert.equal(avatarSlot('nervous_phone', all), 'worried');
  assert.equal(avatarSlot('curl_sleep', all), 'sleep');
});

const s = (id, state, ts = 1000, folder = id) => ({ id, state, ts, folder });

test('summary counts sessions and reports only new transitions', () => {
  const first = summarize(null, [s('a', 'done'), s('b', 'working')], 1000);
  assert.deepEqual(first.events, [], 'no celebration for things that finished before launch');
  assert.equal(first.working, 1);
  const next = summarize(first.seen, [s('a', 'done'), s('b', 'done'), s('c', 'waiting')], 1001);
  assert.deepEqual(next.events, [{ kind: 'done', folder: 'b' }]);
  assert.deepEqual(next.waiting, ['c']);
  const again = summarize(next.seen, [s('a', 'done'), s('b', 'done'), s('c', 'waiting')], 1002);
  assert.deepEqual(again.events, []);
  assert.deepEqual(again.newWaiting, []);
});

test('failed turns and newly waiting sessions are announced', () => {
  const a = summarize(null, [s('a', 'working')], 1000);
  const b = summarize(a.seen, [s('a', 'waiting')], 1001);
  assert.deepEqual(b.newWaiting, ['a']);
  const c = summarize(b.seen, [s('a', 'failed')], 1002);
  assert.deepEqual(c.events, [{ kind: 'fail', folder: 'a' }]);
});

test('sessions that went silent are dropped', () => {
  const r = summarize(null, [s('a', 'working', 0), s('b', 'waiting', 0)], 3 * 3600);
  assert.equal(r.working, 0);
  assert.deepEqual(r.waiting, []);
});
