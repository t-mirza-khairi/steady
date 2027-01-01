import { assignments, formatMinutes, hours, isUrgent, minuteOfDay, sum, today, todaysMinutes } from "./data.svelte";

/** Up to four questions for an empty chat: first what today's data calls for, then general ones. */
export function suggestions(): string[] {
  const result: string[] = [];

  const [urgent] = (assignments.value ?? []).filter(isUrgent).sort((a, b) => a.personal_deadline.localeCompare(b.personal_deadline));
  if (urgent) result.push(`Pecah tugas ${urgent.name} (${urgent.course}) jadi langkah kecil.`);

  const week = hours.value?.at(-1);
  const [behind] = Object.entries(week?.target ?? {})
    .map(([category, target]) => ({ category, target, minutes: week!.minutes[category] ?? 0 }))
    .filter((c) => c.minutes < c.target)
    .sort((a, b) => b.target - b.minutes - (a.target - a.minutes));
  if (behind) result.push(`Jam ${behind.category} minggu ini baru ${formatMinutes(behind.minutes)} dari target ${formatMinutes(behind.target)}. Bagaimana mengejarnya?`);

  const plan = today.value;
  if (plan?.start && todaysMinutes.value && sum(todaysMinutes.value) < sum(plan.blocks.map((b) => b.minutes)))
    result.push(`Susun rencana belajarku untuk ${minuteOfDay(plan.start) >= 18 * 60 ? "malam" : "hari"} ini.`);

  return [
    ...result,
    "Tugas apa yang sebaiknya kukerjakan lebih dulu?",
    "Bagaimana progres belajarku minggu ini?",
    "Beri ide topik untuk latihan presentasi berikutnya.",
  ].slice(0, 4);
}
