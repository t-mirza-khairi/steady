import { invoke, type InvokeArgs, type InvokeOptions } from "@tauri-apps/api/core";
import type { IconName } from "./Icon.svelte";

// Added categories have no icon or color of their own.
export const ICONS: Record<string, IconName> = { Matematika: "sigma", Laporan: "file", "Teori lain": "book", Rust: "terminal", Video: "video" };
export const COLORS: Record<string, string> = { Matematika: "lime", Laporan: "leaf", "Teori lain": "pale", Rust: "teal", Video: "mint" };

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
/** One planned activity. Without a category it does not count towards a target. */
export interface Block {
  name: string;
  category: string | null;
  /** "20:00:00" */
  start: string;
  minutes: number;
  first_step: string | null;
  done_when: string | null;
}
export interface Today {
  date: string;
  day: string;
  focus: string;
  day_off: boolean;
  first_step: string | null;
  blocks: Block[];
  /** "20:00:00", or null on a day off or in a minimum week. */
  start: string | null;
  minimum: string[] | null;
}
export interface Week {
  monday: string;
  minutes: Record<string, number>;
  target: Record<string, number>;
}
export interface Day {
  date: string;
  minutes: number;
  blocks: Block[];
  start: Today["start"];
}
export interface StudySession {
  id: number;
  start: string;
  end: string;
  category: string;
  minutes: number;
}
export interface Score {
  id: number;
  date: string;
  kind: string;
  topic: string;
  correct: number;
  total: number;
}

export interface Course {
  folder: string;
  name: string;
  files: { name: string; path: string; modified: string }[];
}

export interface Practice {
  id: number;
  date: string;
  topic: string;
  focus: string;
  target_minutes: number;
  seconds: number;
  fix: string;
}
export interface Presentations {
  focus: string;
  focuses: string[];
  practices: Practice[];
}
export interface Lab {
  folder: string;
  name: string;
  day: string | null;
  since: string | null;
}
export interface GymSet {
  id: number;
  date: string;
  exercise: string;
  weight_kg: number;
  reps: number;
}
export interface GymTarget {
  exercise: string;
  sets: number;
  reps: number;
  step_kg: number;
}
export type PlannedExercise = GymTarget & { next: { weight_kg: number; reached: boolean } | null };
export interface GymProgram {
  name: string;
  exercises: PlannedExercise[];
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
/** The keys of `days` are weekdays, and the dates that have their own schedule. */
export const schedule = new Source<{ revision: number; days: Record<string, Block[]> }>("list_schedule");
export const assignments = new Source<Assignment[]>("list_assignments");
export const categories = new Source<string[]>("list_categories");
export const activeSession = new Source<{ start: string; category: string } | null>("active_session");
export const sessions = new Source<StudySession[]>("list_sessions");
export const todaysMinutes = new Source<Record<string, number>>("todays_minutes");
export const week = new Source<Day[]>("week_plan");
export const hours = new Source<Week[]>("hours_progress");
export const onTime = new Source<{ on_time: number; total: number; undated: number }>("on_time_progress");
export const output = new Source<{ video: number; commit: number }>("output_progress");
export const scores = new Source<Score[]>("list_scores");
export const topics = new Source<{ name: string; total: number }[]>("diagnostic_topics");
export const materials = new Source<Course[]>("list_materials");
export const presentations = new Source<Presentations>("list_presentations");
export const labs = new Source<Lab[]>("list_labs");
export const dueLabs = new Source<{ folder: string; name: string; date: string }[]>("due_labs");
export const markedLabs = new Source<{ folder: string; name: string; date: string; processed: boolean }[]>("marked_labs");
export const english = new Source<{ name: string; days: string[] }[]>("english_days");
export const gym = new Source<{ name: string; last: GymSet[]; best: GymSet; history: GymSet[] }[]>("list_gym");
export const gymSets = new Source<GymSet[]>("list_gym_sets");
export const gymPrograms = new Source<GymProgram[]>("list_gym_programs");
export const gymWeek = new Source<{ days: string[]; target: number | null }>("gym_week");
export const bodyWeights = new Source<{ date: string; weight_kg: number }[]>("list_body_weights");
export const review = new Source<string | null>("todays_review");
export const reviewDue = new Source<boolean>("review_due");

const sources = [today, schedule, assignments, categories, activeSession, sessions, todaysMinutes, week, hours, onTime, output, scores, topics, materials, presentations, labs, dueLabs, markedLabs, english, gym, gymSets, gymPrograms, gymWeek, bodyWeights, review, reviewDue];
export const loadAll = () => Promise.all(sources.map((s) => s.load()));

/** Chosen on the Gym page and shared with the side panel. No date means today. */
export const gymChoice = $state<{ program: string; date?: string }>({ program: "" });
export const gymDate = () => gymChoice.date ?? today.value?.date ?? "";
export const currentProgram = () => gymPrograms.value?.find((p) => p.name === gymChoice.program) ?? gymPrograms.value?.[0];
export const isLogged = (e: PlannedExercise) =>
  gym.value?.some((g) => g.name.toLowerCase() === e.exercise.toLowerCase() && g.last[0].date === gymDate()) ?? false;

/** Runs a change, then reloads all data. Returns the error message, or "" on success. */
export async function runCommand(command: string, args: InvokeArgs = {}, options?: InvokeOptions): Promise<string> {
  let error = "";
  try {
    await invoke(command, args, options);
  } catch (e) {
    error = String(e);
  }
  await loadAll();
  return error;
}

/** Headers only take ASCII, so other characters are sent as JSON escapes. */
const headerJson = (value: unknown) =>
  JSON.stringify(value).replace(/[^\x20-\x7e]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`);

/** Saves a practice recording in video/. Returns the error message, or "" on success. */
export async function savePracticeVideo(topic: string, video: Blob): Promise<string> {
  try {
    // shortcut: the whole video is held in memory, write it in parts if practices get much longer than 10 minutes.
    await invoke("save_practice_video", await video.arrayBuffer(), { headers: { topic: headerJson(topic) } });
    return "";
  } catch (e) {
    return `Video belum tersimpan: ${e}`;
  }
}

/** Copies one chosen file into a course folder. Returns the error message, or "" on success. */
export async function addMaterial(folder: string, file: File): Promise<string> {
  const material = headerJson({ folder, name: file.name });
  try {
    // shortcut: the whole file is held in memory, switch to copying by path if long videos are added here.
    return await runCommand("add_material", await file.arrayBuffer(), { headers: { material } });
  } catch (e) {
    return `${file.name} tidak bisa dibaca: ${e}`;
  }
}

export const clock = $state({ now: Date.now() });

const parseDate = (s: string) => new Date(`${s}T00:00`);
export const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const formatDate = (s: string, options: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" }) =>
  parseDate(s).toLocaleDateString("id-ID", options);
/** Leaves out the year when it is this year. */
export const formatPastDate = (s: string) =>
  formatDate(s, { day: "numeric", month: "short", year: s.slice(0, 4) === iso(new Date(clock.now)).slice(0, 4) ? undefined : "numeric" });
export const formatKg = (n: number) => `${n.toLocaleString("id-ID")} kg`;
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
/** "20:00:00" as minutes after midnight. */
export const minuteOfDay = (time: string) => Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5));
export const formatTime = (minute: number) =>
  `${String(Math.floor(minute / 60) % 24).padStart(2, "0")}.${String(minute % 60).padStart(2, "0")}`;
/** When the last block ends, as minutes after midnight. */
export const endOfDay = (blocks: Block[]) => Math.max(0, ...blocks.map((b) => minuteOfDay(b.start) + b.minutes));
export const sum = (r: Record<string, number> | number[]) => Object.values(r).reduce((a, b) => a + b, 0);
export const formatClock = (seconds: number) => {
  const d = Math.max(0, Math.floor(seconds));
  return [d / 3600, (d / 60) % 60, d % 60].map((n) => String(Math.floor(n)).padStart(2, "0")).join(":");
};
