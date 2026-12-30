// What the pet is doing, and which picture shows it. No DOM here, so it can be tested.
export const SLEEP_AFTER = 10 * 60 * 1000;
const STALE = { working: 30 * 60, waiting: 2 * 3600 }; // seconds

export function poseState({ dragging, speaking, asking, event, waiting, working, idleFor }) {
  if (dragging) return 'drag';
  if (speaking) return 'talk';
  if (asking) return 'think';
  if (waiting) return 'wait';
  if (event) return event; // 'done' | 'fail'
  if (working) return 'work';
  if (idleFor >= SLEEP_AFTER) return 'sleep';
  return 'idle';
}

const PICTURES = {
  talk: ['talking', 'neutral'], think: ['thinking'], work: ['typing'], done: ['cheer'],
  fail: ['despair'], drag: ['excited'], sleep: ['curl_sleep'],
};

// elapsed: milliseconds since the pet entered this state.
export function poseImage(state, elapsed) {
  if (state === 'wait') return elapsed < 1500 ? 'shocked' : 'nervous_phone';
  if (state === 'idle') {
    // a short snack or sit now and then
    const cycle = elapsed % 60000;
    if (cycle > 52000) return Math.floor(elapsed / 60000) % 2 ? 'sit' : 'eat';
    return 'neutral';
  }
  const frames = PICTURES[state];
  return frames[Math.floor(elapsed / 220) % frames.length];
}

const SLOTS = { cheer: 'happy', happy: 'happy', despair: 'worried', sad: 'worried', shocked: 'worried', nervous_phone: 'worried', curl_sleep: 'sleep' };

export function avatarSlot(pose, has) {
  const slot = SLOTS[pose] ?? 'normal';
  return has[slot] ? slot : 'normal';
}

// seen: the Map returned last time, or null on the first look.
export function summarize(seen, sessions, nowSeconds) {
  const live = sessions.filter((s) => !(nowSeconds - s.ts > (STALE[s.state] ?? Infinity)));
  const next = new Map(live.map((s) => [s.id, s.state]));
  const events = [];
  const newWaiting = [];
  if (seen) {
    for (const s of live) {
      if (seen.get(s.id) === s.state) continue;
      if (s.state === 'done') events.push({ kind: 'done', folder: s.folder });
      if (s.state === 'failed') events.push({ kind: 'fail', folder: s.folder });
      if (s.state === 'waiting') newWaiting.push(s.folder);
    }
  }
  return {
    seen: next,
    events,
    newWaiting,
    working: live.filter((s) => s.state === 'working').length,
    waiting: live.filter((s) => s.state === 'waiting').map((s) => s.folder),
  };
}
