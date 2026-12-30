// 천간·지지 번호와 관계. 번호는 갑=0…계=9, 자=0…해=11.
export const STEMS = '갑을병정무기경신임계';
export const BRANCHES = '자축인묘진사오미신유술해';

// 오행 번호: 목0 화1 토2 금3 수4
export const stemElement = (stem) => stem >> 1;
const BRANCH_ELEMENT = [4, 2, 0, 0, 2, 1, 1, 2, 3, 3, 2, 4];
export const branchElement = (branch) => BRANCH_ELEMENT[branch];

// 지지의 음양은 속에 든 본기를 따른다 (자·오는 음, 사·해는 양).
const BRANCH_MAIN_STEM = [9, 5, 0, 1, 4, 2, 3, 5, 6, 7, 4, 8];
export const branchMainStem = (branch) => BRANCH_MAIN_STEM[branch];

export function pillarIndex({ stem, branch }) {
  return (6 * stem - 5 * branch + 60) % 60;
}

// 비견0 겁재1 식신2 상관3 편재4 정재5 편관6 정관7 편인8 정인9
export function tenGod(dayStem, stem) {
  const group = (stemElement(stem) - stemElement(dayStem) + 5) % 5;
  const samePolarity = dayStem % 2 === stem % 2;
  return group * 2 + (samePolarity ? 0 : 1);
}

const HYEONG_PA_HAE = new Set([
  // 형
  '2-5', '5-8', '2-8', '1-10', '7-10', '1-7', '0-3',
  // 파
  '0-9', '3-6', '1-4', '2-11', '5-8', '7-10',
  // 해
  '0-7', '1-6', '2-5', '3-4', '8-11', '9-10',
]);

// 겹치면 충, 육합, 삼합, 형해파 순으로 하나만.
export function branchRelation(a, b) {
  if (a === b) return 'same';
  if ((a - b + 12) % 12 === 6) return 'chung';
  if ((a + b) % 12 === 1) return 'yukhap';
  if (a % 4 === b % 4) return 'samhap';
  const key = a < b ? `${a}-${b}` : `${b}-${a}`;
  return HYEONG_PA_HAE.has(key) ? 'hyeong' : 'none';
}

const present = ({ pillars }) =>
  [pillars.year, pillars.month, pillars.day, pillars.hour].filter(Boolean);

export function countElements(saju) {
  const counts = [0, 0, 0, 0, 0];
  for (const p of present(saju)) {
    counts[stemElement(p.stem)]++;
    counts[branchElement(p.branch)]++;
  }
  return counts;
}

// 비겁·식상·재성·관성·인성. 일간 자신은 세지 않는다.
export function countTenGodGroups(saju) {
  const { day } = saju.pillars;
  const counts = [0, 0, 0, 0, 0];
  for (const p of present(saju)) {
    if (p !== day) counts[tenGod(day.stem, p.stem) >> 1]++;
    counts[tenGod(day.stem, branchMainStem(p.branch)) >> 1]++;
  }
  return counts;
}
