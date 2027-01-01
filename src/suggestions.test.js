import assert from "node:assert/strict";
import { after, beforeEach, test } from "node:test";
import { createServer } from "vite";

// Vite compiles the runes in data.svelte.ts.
const vite = await createServer({ server: { middlewareMode: true, ws: false }, appType: "custom", logLevel: "error" });
const data = await vite.ssrLoadModule("/src/data.svelte.ts");
const { questionsDraft, suggestions } = await vite.ssrLoadModule("/src/suggestions.ts");
after(() => vite.close());

const assignment = (name, personal_deadline, done = false) => ({ name, course: "Fisika", personal_deadline, done });
const day = (start, minutes) => ({ start, blocks: minutes ? [{ name: "Matematika", minutes, category: "Matematika" }] : [] });

beforeEach(() => {
  data.clock.now = new Date("2027-01-20T19:00").getTime();
  for (const source of [data.assignments, data.hours, data.today, data.todaysMinutes, data.reviewDue]) source.value = undefined;
});

test("general suggestions remain without urgent assignments or missing hours", () => {
  const unread = suggestions();
  assert.equal(unread.length, 3);

  data.assignments.value = [assignment("Laporan 1", "2027-01-24"), assignment("Laporan 2", "2027-01-20", true)];
  data.hours.value = [{ minutes: { Matematika: 300 }, target: { Matematika: 300 } }];
  data.today.value = day(null, 0);
  data.todaysMinutes.value = {};
  assert.deepEqual(suggestions(), unread);
});

test("the urgent assignment with the earliest personal deadline is broken into steps", () => {
  data.assignments.value = [assignment("Laporan 2", "2027-01-19"), assignment("Laporan 1", "2027-01-23"), assignment("Laporan 3", "2027-01-18", true)];
  assert.equal(suggestions()[0], "Pecah tugas Laporan 2 (Fisika) jadi langkah kecil.");
  assert.equal(suggestions().length, 4);
});

test("hours name the category furthest below this week's target, even if another is above it", () => {
  data.hours.value = [
    { minutes: {}, target: { Laporan: 600 } },
    { minutes: { Matematika: 400, Rust: 30 }, target: { Matematika: 300, Rust: 90, Laporan: 45 } },
  ];
  assert.equal(suggestions()[0], "Jam Rust minggu ini baru 30 mnt dari target 1 jam 30 mnt. Bagaimana mengejarnya?");
});

test("a plan is offered until today's planned minutes are reached", () => {
  data.today.value = day("20:00:00", 90);
  data.todaysMinutes.value = { Matematika: 60 };
  assert.equal(suggestions()[0], "Susun rencana belajarku untuk malam ini.");
  data.today.value = day("08:30:00", 90);
  assert.equal(suggestions()[0], "Susun rencana belajarku untuk hari ini.");
  data.todaysMinutes.value = { Matematika: 90 };
  assert.equal(suggestions().length, 3);
});

test("the weekly review comes first while it is due", () => {
  data.assignments.value = [assignment("Laporan 1", "2027-01-20")];
  data.reviewDue.value = true;
  assert.equal(suggestions()[0], "Bantu isi evaluasi minggu ini.");
  data.reviewDue.value = false;
  assert.equal(suggestions()[0], "Pecah tugas Laporan 1 (Fisika) jadi langkah kecil.");
});

test("at most four suggestions", () => {
  data.assignments.value = [assignment("Laporan 1", "2027-01-20")];
  data.hours.value = [{ minutes: {}, target: { Matematika: 300 } }];
  data.today.value = day("20:00:00", 90);
  data.todaysMinutes.value = {};
  data.reviewDue.value = true;
  assert.equal(new Set(suggestions()).size, 4);
});

test("a practice request names the file, keeps the draft and selects the number of questions", () => {
  const selected = ({ text, start, end }) => text.slice(start, end);

  const fresh = questionsDraft("", "bab 12.pdf");
  assert.equal(fresh.text, "Latihan 5 soal dari bab 12.pdf.");
  assert.equal(selected(fresh), "5");

  const added = questionsDraft("Jelaskan 5 rumus ini", "bab 12.pdf");
  assert.equal(added.text, "Jelaskan 5 rumus ini\nLatihan 5 soal dari bab 12.pdf.");
  assert.equal(added.start, 29);
  assert.equal(selected(added), "5");
});
