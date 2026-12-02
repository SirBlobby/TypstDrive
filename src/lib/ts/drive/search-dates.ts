const DAY_MS = 24 * 60 * 60 * 1000;

const PERIOD_DAYS: Record<string, number> = { today: 1, week: 7, month: 30, year: 365 };

export function shiftDay(day: string, days: number) {
    return new Date(Date.parse(day) + days * DAY_MS).toISOString().slice(0, 10);
}

export function periodStart(period: string) {
    const today = new Date().toISOString().slice(0, 10);
    return shiftDay(today, 1 - (PERIOD_DAYS[period] ?? 1));
}
