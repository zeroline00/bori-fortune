import { calculateSaju, lunarToSolar } from '../vendor/manseryeok/index.mjs';
import { STEMS, BRANCHES } from './elements.js';

export const MIN_YEAR = 1930;
export const MAX_YEAR = 2100;

export class SajuInputError extends Error {
  constructor(code) {
    super(code);
    this.name = 'SajuInputError';
    this.code = code; // range | invalid | leap | future
  }
}

const parse = (text) => ({ stem: STEMS.indexOf(text[0]), branch: BRANCHES.indexOf(text[1]) });

// 율리우스일로 바로 구한다. 1970-01-01 은 신사일(17).
export function dayPillar(year, month, day) {
  const days = Math.floor(Date.UTC(year, month - 1, day) / 86400000);
  const index = (((days + 17) % 60) + 60) % 60;
  return { stem: index % 10, branch: index % 12 };
}

function toSolar({ year, month, day, lunar, leap }) {
  if (![year, month, day].every(Number.isInteger)) throw new SajuInputError('invalid');
  if (year < MIN_YEAR || year > MAX_YEAR) throw new SajuInputError('range');
  if (lunar) {
    try {
      const { solar } = lunarToSolar(year, month, day, Boolean(leap));
      return { year: solar.year, month: solar.month, day: solar.day };
    } catch {
      throw new SajuInputError(leap ? 'leap' : 'invalid');
    }
  }
  const d = new Date(Date.UTC(year, month - 1, day));
  if (d.getUTCMonth() !== month - 1 || d.getUTCDate() !== day) throw new SajuInputError('invalid');
  return { year, month, day };
}

// 1954-03-21 ~ 1961-08-09 의 한국 표준시는 UTC+8:30 이라 서울 태양시와 거의 같다.
function isHalfHourEra({ year, month, day }) {
  const n = year * 10000 + month * 100 + day;
  return n >= 19540321 && n < 19610810;
}

export function computeSaju(input, now = new Date()) {
  const solarDate = toSolar(input);
  const { year, month, day } = solarDate;
  const today = new Date(now.getTime() + 9 * 3600000).toISOString().slice(0, 10);
  if (new Date(Date.UTC(year, month - 1, day)).toISOString().slice(0, 10) > today) {
    throw new SajuInputError('future');
  }

  const known = input.hour !== null && input.hour !== undefined;
  const minute = input.minute ?? 0;
  if (known && !(Number.isInteger(input.hour) && input.hour >= 0 && input.hour < 24 &&
      Number.isInteger(minute) && minute >= 0 && minute < 60)) {
    throw new SajuInputError('invalid');
  }

  const options = { clock: 'korea-legal', longitude: 127.5 };
  const raw = known
    ? calculateSaju(year, month, day, input.hour, minute, options)
    : calculateSaju(year, month, day, undefined, 0, options);

  const pillars = {
    year: parse(raw.yearPillar),
    month: parse(raw.monthPillar),
    day: parse(raw.dayPillar),
    hour: null,
  };
  const notices = [];

  if (known) {
    pillars.hour = parse(raw.hourPillar);
    // 라이브러리는 23시대를 그날 일주로 둔다. 여기서는 보정 뒤 23시부터 다음 날로 본다.
    // UTC+9 시기의 보정 23:30 이후는 표준시로 이미 다음 날이라 일주가 넘어가 있다.
    const { hour, minute: m } = raw.correctedTime ?? { hour: input.hour, minute }; // 보정량이 0이면 값이 없다
    if (hour === 23 && (m < 30 || isHalfHourEra(solarDate))) {
      pillars.day = { stem: (pillars.day.stem + 1) % 10, branch: (pillars.day.branch + 1) % 12 };
    }
    pillars.hour.stem = ((pillars.day.stem % 5) * 2 + pillars.hour.branch) % 10;
  } else if (raw.sajuBoundary) {
    notices.push('boundary');
  }
  if (raw.nearBoundary) notices.push('near-boundary');
  return { pillars, solarDate, notices };
}
