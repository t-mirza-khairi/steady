import { invoke } from "@tauri-apps/api/core";

export const CATEGORIES = ["Matematika", "Laporan", "Teori lain", "Rust", "Video"];

export interface Assignment {
  line: string;
  index: number;
  course: string;
  name: string;
  real_deadline: string;
  personal_deadline: string;
  first_step: string;
  status: string;
  done: boolean;
  done_date: string | null;
}
export interface Today {
  date: string;
  day: string;
  focus: string;
  day_off: boolean;
  first_step: string | null;
  done_when: string | null;
  blocks: { name: string; minutes: number; category: string | null }[];
  minimum: string[] | null;
}
export interface Week {
  monday: string;
  minutes: Record<string, number>;
  target: Record<string, number>;
}
export interface Score {
  date: string;
  kind: string;
  topic: string;
  correct: number;
  total: number;
}

/** One data source from Rust. If it cannot be read, its error is kept for display. */
class Source<T> {
  value = $state<T>();
  error = $state("");
  constructor(private command: string) {}
  load = async () => {
    try {
      this.value = await invoke<T>(this.command);
      this.error = "";
    } catch (e) {
      this.value = undefined;
      this.error = String(e);
    }
  };
}

export const today = new Source<Today>("today");
export const assignments = new Source<Assignment[]>("list_assignments");
export const activeSession = new Source<{ start: string; category: string } | null>("active_session");
export const hours = new Source<Week[]>("hours_progress");
export const onTime = new Source<{ on_time: number; total: number; undated: number }>("on_time_progress");
export const output = new Source<{ video: number; commit: number }>("output_progress");
export const scores = new Source<Score[]>("list_scores");
export const topics = new Source<{ name: string; total: number }[]>("diagnostic_topics");
export const review = new Source<string | null>("todays_review");

const sources = [today, assignments, activeSession, hours, onTime, output, scores, topics, review];
export const loadAll = () => Promise.all(sources.map((s) => s.load()));

/** Runs a change, then reloads all data. Returns the error message, or "" on success. */
export async function runCommand(command: string, args: Record<string, unknown> = {}): Promise<string> {
  let error = "";
  try {
    await invoke(command, args);
  } catch (e) {
    error = String(e);
  }
  await loadAll();
  return error;
}

export const clock = $state({ now: Date.now() });

const parseDate = (s: string) => new Date(`${s}T00:00`);
export const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const formatDate = (s: string, options: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" }) =>
  parseDate(s).toLocaleDateString("id-ID", options);
export const daysLeft = (s: string) =>
  Math.round((parseDate(s).getTime() - parseDate(iso(new Date(clock.now))).getTime()) / 86_400_000);
export const daysLeftText = (s: string) => {
  const n = daysLeft(s);
  return n < 0 ? `lewat ${-n} hari` : n === 0 ? "hari ini" : n === 1 ? "besok" : `${n} hari lagi`;
};
/** Same limit as the automatic evening plan: overdue or within 3 days. */
export const isUrgent = (t: Assignment) => !t.done && daysLeft(t.personal_deadline) <= 3;

export const formatMinutes = (minutes: number) => {
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return [h && `${h} jam`, (m || !h) && `${m} mnt`].filter(Boolean).join(" ");
};
export const sum = (r: Record<string, number>) => Object.values(r).reduce((a, b) => a + b, 0);
export const formatClock = (seconds: number) => {
  const d = Math.max(0, Math.floor(seconds));
  return [d / 3600, (d / 60) % 60, d % 60].map((n) => String(Math.floor(n)).padStart(2, "0")).join(":");
};
