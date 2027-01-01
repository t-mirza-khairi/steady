<script lang="ts">
  import { tick } from "svelte";
  import {
    activeSession, today, todaysMinutes, formatClock, formatDate, formatMinutes, formatTime, minuteOfDay, categories, isUrgent, assignments, runCommand, clock, sum, endOfDay,
    gymChoice, gymPrograms, gymWeek, currentProgram, isLogged, formatKg, type Assignment, type PlannedExercise,
  } from "./data.svelte";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon from "./Icon.svelte";
  import Scene from "./Scene.svelte";

  /** Given on the Gym page, where the panel is about training unless a study session is running. */
  let { logSets }: { logSets?: (e?: PlannedExercise) => void } = $props();

  const FIRST_STEPS: Record<string, string> = {
    Matematika: "Lihat satu contoh soal, tutup, lalu kerjakan ulang.",
    Laporan: "Buka laporan dan tulis satu kalimat tujuan.",
    "Teori lain": "Tulis 5 poin dari ingatan, baru cek slide.",
    Rust: "Buka proyek Rust dan jalankan cargo test.",
    Video: "Tulis alurnya: masalah, ide utama, satu contoh, kesimpulan.",
  };
  const STARS = [[8, 6, 1], [22, 13, 0.6], [35, 4, 0.8], [47, 17, 0.5], [61, 8, 1], [74, 3, 0.6], [88, 11, 0.9], [94, 24, 0.5], [6, 27, 0.7], [16, 38, 0.5], [82, 35, 0.8], [30, 25, 0.4], [70, 22, 0.6]];

  let chosen = $state("");
  /** Name of the category being added, or undefined while the picker is shown. */
  let newCategory = $state<string>();
  let step = $state<HTMLElement>();
  let error = $state("");
  let busy = $state(false);
  let stoppedAt = $state<number>();
  let minutes = $state<number>();
  /** Minutes of the session just saved, until the next one starts. */
  let saved = $state<number>();
  // shortcut: kept in memory, so closing the app mid-session loses the assignment's step. Store it with the active session if that matters.
  let assignment = $state<Assignment>();
  /** Start time of the session started from `assignment`, or "new" until it is known. The assistant or MCP can start others. */
  let assignmentSession = $state<string>();

  const h = $derived(today.value);
  const plannedCategory = $derived(h?.blocks.find((b) => b.category)?.category);
  const defaultCategory = $derived(h?.minimum ? "Matematika" : (plannedCategory ?? "Matematika"));
  const category = $derived(activeSession.value?.category ?? (chosen || defaultCategory));
  const urgentStep = $derived((assignments.value ?? []).find((t) => isUrgent(t) && t.first_step)?.first_step);
  // Before the start, an assignment that was finished or changed in the meantime no longer counts.
  const picked = $derived(
    (activeSession.value
      ? assignmentSession === "new" || assignmentSession === activeSession.value.start
      : assignments.value?.some((t) => t.line === assignment?.line && !t.done))
      ? assignment
      : undefined,
  );
  const firstStep = $derived(
    (picked ? picked.first_step : h?.blocks.find((b) => b.category === category && b.first_step)?.first_step || (category === defaultCategory && urgentStep)) ||
      FIRST_STEPS[category] ||
      "Tulis satu langkah yang selesai dalam 5 menit.",
  );
  const seconds = $derived(activeSession.value ? ((stoppedAt ?? clock.now) - Date.parse(activeSession.value.start)) / 1000 : 0);
  const maxMinutes = $derived(Math.max(1, Math.ceil(seconds / 60)));
  const roundedMinutes = $derived(Math.max(1, Math.round(seconds / 60)));
  const planned = $derived(h && !h.minimum ? sum(h.blocks.map((b) => b.minutes)) : 0);

  const inWords = (n: number) => formatMinutes(n).replace("mnt", "menit");
  const left = $derived(planned && todaysMinutes.value ? planned - sum(todaysMinutes.value) : undefined);
  const savedText = $derived(
    saved ? `${inWords(saved)} tercatat${left === undefined ? "" : left > 0 ? `, sisa ${inWords(left)} hari ini` : ", target hari ini tercapai"}` : "",
  );
  // The assistant or MCP can start sessions too, so this watches the session instead of the start button.
  $effect(() => {
    if (activeSession.value) saved = undefined;
  });

  const training = $derived(logSets && !activeSession.value);
  const program = $derived(currentProgram());
  const nextExercise = $derived(program?.exercises.find((e) => !isLogged(e)));
  const weight = (e: PlannedExercise) => (e.next ? `, ${e.next.weight_kg ? formatKg(e.next.weight_kg) : "tanpa beban"}` : "");

  /** Moves the keyboard to the next thing to do, because the control just used is gone or was disabled. */
  const focusNext = async (selector = "button.primary") => {
    await tick();
    step?.querySelector<HTMLElement>(selector)?.focus();
  };
  /** The same after a command, unless the keyboard was moved elsewhere while it ran. */
  const focusAfter = () => {
    if (document.activeElement === document.body || step?.contains(document.activeElement)) focusNext();
  };
  async function run(command: string, args = {}) {
    busy = true;
    error = await runCommand(command, args);
    busy = false;
    return !error;
  }
  /** What the rail shows about the session in a narrow window. */
  export const status = () => ({ category, seconds, busy });
  /** Starts a session in the category shown here. Returns whether it started; an error shows here. */
  export async function start() {
    clock.now = Date.now();
    assignmentSession = picked && "new";
    const ok = await run("start_session", { category });
    if (assignmentSession) assignmentSession = ok ? activeSession.value?.start : undefined;
    return ok;
  }
  /** Shows an assignment's first step here, so its category can be checked before starting. */
  export function pick(t?: Assignment) {
    assignment = t;
    return nameCategory();
  }
  function ended() {
    stoppedAt = assignment = undefined;
  }
  /** Swaps the picker and the name field, and keeps the keyboard on whichever is shown. */
  function nameCategory(name?: string) {
    newCategory = name;
    error = "";
    return focusNext("input, select");
  }
  async function addCategory(e: SubmitEvent) {
    e.preventDefault();
    if (!(await run("add_category", { name: newCategory }))) return;
    chosen = categories.value?.at(-1) ?? "";
    await nameCategory();
  }
  function stop() {
    stoppedAt = Date.now();
    minutes = roundedMinutes;
    focusNext("input");
  }
  function resume() {
    stoppedAt = undefined;
    focusNext();
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const recorded = minutes;
    if (await run("save_session", { end: new Date(stoppedAt!).toISOString(), minutes: recorded })) {
      ended();
      saved = recorded;
    }
    focusAfter();
  }
  async function discard() {
    if (await run("discard_session")) ended();
    focusAfter();
  }
</script>

<!-- Focus moves on to the next button, so holding Enter would start, stop and save in one go. -->
<svelte:window onkeydown={(e) => e.repeat && e.key === "Enter" && step?.contains(e.target as Node) && e.preventDefault()} />

<div class="session">
  <svg class="stars" aria-hidden="true">{#each STARS as [x, y, r], i (i)}<circle cx="{x}%" cy="{y}%" {r} />{/each}</svg>
  <div class="step" bind:this={step}>
    <svg class="emblem" width="60" height="60" viewBox="0 0 60 60" aria-hidden="true">
      <circle cx="30" cy="30" r="30" fill="#cfe9f5" />
      {#if training}
        <path d="M19 30h22" stroke="#01575c" stroke-width="3.5" stroke-linecap="round" />
        <path d="M20 20v20M40 20v20" stroke="#5bb989" stroke-width="6" stroke-linecap="round" /><path d="M13 25v10M47 25v10" stroke="#a9cf4e" stroke-width="5" stroke-linecap="round" />
      {:else}
        <path d="M30 33V20" stroke="#01575c" stroke-width="2.5" stroke-linecap="round" />
        <path d="M30 25c0-7 5-11 12-11 0 7-5 11-12 11z" fill="#5bb989" /><path d="M30 29c0-6-4-9-10-9 0 6 4 9 10 9z" fill="#a9cf4e" />
        <path d="M30 34c-5-4-11-5-18-4v15c7-1 13 0 18 4 5-4 11-5 18-4V30c-7-1-13 0-18 4z" fill="#fff" /><path d="M30 34v15c5-4 11-5 18-4V30c-7-1-13 0-18 4z" fill="#dcebf2" />
        <path d="M16 35q5 0 10 2M16 40q5 0 10 2M44 35q-5 0-10 2M44 40q-5 0-10 2" fill="none" stroke="#1b7685" stroke-width="1.5" stroke-linecap="round" />
      {/if}
    </svg>
    {#if training}
      <div>
        <h2>{nextExercise?.exercise ?? (program ? `${program.name} sudah dicatat` : "Catat latihanmu")}</h2>
        <p class="small numeric">
          {nextExercise ? `Gerakan berikutnya, ${nextExercise.sets} x ${nextExercise.reps}${weight(nextExercise)}` : program ? "Semua gerakan sudah punya set" : "Tulis gerakan, beban, dan repetisinya"}
        </p>
      </div>
      <div class="controls">
        {#if program}
          <span class="select">
            <select aria-label="Program" value={program.name} onchange={(e) => (gymChoice.program = e.currentTarget.value)}>
              {#each gymPrograms.value ?? [] as p (p.name)}<option>{p.name}</option>{/each}
            </select>
            <Icon name="down" size={16} />
          </span>
        {/if}
        <button class="primary" onclick={() => logSets?.(nextExercise)}><Icon name="plus" size={16} />Catat set</button>
      </div>
    {:else if activeSession.error}
      <p class="alert" role="alert">{activeSession.error} Perbaiki atau pindahkan file itu dulu supaya timer bisa dipakai.</p>
    {:else if activeSession.value}
      <div>
        <h2>{firstStep}</h2>
        <p class="small">Sedang belajar: {category}{picked ? `, ${picked.name}` : ""}</p>
      </div>
      {#if stoppedAt}
        <form onsubmit={save}>
          <label class="minutes">Catat <input type="number" min="1" max={maxMinutes} required bind:value={minutes} /> menit</label>
          <p class="small">Kurangi menitnya kalau tadi ada jeda atau lupa mematikan timer.</p>
          <button class="primary" disabled={busy}>Simpan sesi</button>
          <div class="pair">
            <button type="button" class="quiet" onclick={resume}>Lanjut belajar</button>
            <ConfirmButton label="Buang sesi" confirm="Ya, buang {formatMinutes(roundedMinutes)}" disabled={busy} onconfirm={discard} />
          </div>
        </form>
      {:else}
        <button class="primary" onclick={stop}>Selesai belajar</button>
      {/if}
    {:else}
      <div>
        <h2>{firstStep}</h2>
        <p class="small">{picked ? `Langkah ${picked.first_step ? "pertama" : "umum"} untuk ${picked.name}` : "Langkah pertama, 5 menit"}</p>
      </div>
      {#if categories.error}<p class="alert" role="alert">{categories.error}</p>{/if}
      <div class="controls">
        {#if newCategory === undefined}
          <span class="select">
            <select aria-label="Kategori" value={category} onchange={(e) => (e.currentTarget.value ? (chosen = e.currentTarget.value) : nameCategory(""))}>
              {#each categories.value ?? [category] as k (k)}<option>{k}</option>{/each}
              <option value="">Tambah kategori…</option>
            </select>
            <Icon name="down" size={16} />
          </span>
          <button class="primary" disabled={busy || activeSession.value === undefined} onclick={() => start().then(focusAfter)}><Icon name="play" size={14} />Mulai belajar</button>
          {#if picked}<div class="pair"><button class="quiet" disabled={busy} onclick={() => pick()}>Kembali ke rencana</button></div>{/if}
        {:else}
          <form class="new" onsubmit={addCategory}>
            <input aria-label="Nama kategori baru" placeholder="Nama kategori" maxlength="24" required bind:value={newCategory} onkeydown={(e) => e.key === "Escape" && nameCategory()} />
            <div class="pair">
              <button class="primary" disabled={busy}>Tambah</button>
              <button type="button" class="quiet" disabled={busy} onclick={() => nameCategory()}>Batal</button>
            </div>
          </form>
        {/if}
      </div>
    {/if}
    <!-- Always present, because screen readers only announce changes inside an existing status. -->
    <p class="saved numeric" role="status">{savedText}</p>
    {#if error && !training}<p class="alert" role="alert">{error}</p>{/if}
  </div>

  <div class="when">
    {#if training}
      {#if gymWeek.value}
        <p>Latihan minggu ini:</p>
        <dl class="hours numeric">
          <div><dt>Sudah</dt><dd>{gymWeek.value.days.length} hari</dd></div>
          <div><dt>Target</dt><dd>{gymWeek.value.target ? `${gymWeek.value.target} hari` : "Belum diatur"}</dd></div>
        </dl>
      {/if}
    {:else if h?.start && planned}
      <p>Jam belajar:</p>
      <dl class="hours numeric">
        <div><dt>Mulai</dt><dd>{formatTime(minuteOfDay(h.start))}</dd></div>
        <div><dt>Selesai</dt><dd>{formatTime(endOfDay(h.blocks))}</dd></div>
      </dl>
    {/if}
    {#if activeSession.value}
      <p class="big numeric" role="timer">{formatClock(seconds)}</p>
    {:else if h}
      <p class="big">{h.day}</p>
    {/if}
    {#if h}<p class="small">{formatDate(h.date, { day: "numeric", month: "long", year: "numeric" })}</p>{/if}
  </div>
  <div class="scene"><Scene /></div>
</div>

<style>
  .session {
    position: relative; display: flex; flex-direction: column; gap: 20px; min-height: 100%; padding-top: 32px; overflow: hidden;
    background: linear-gradient(var(--night), var(--dusk)); color: var(--white); text-align: center;
  }
  .session ::selection { background: var(--lime); color: var(--ink); }
  .session :focus-visible { outline-color: var(--lime); }
  .stars { position: absolute; inset: 0; width: 100%; height: 100%; fill: var(--white); opacity: 0.7; pointer-events: none; }
  .step, .when { position: relative; display: grid; gap: 14px; justify-items: center; padding: 0 24px; }
  .step > div { display: grid; gap: 4px; }
  .step > .controls { gap: 14px; justify-items: center; }
  h2 { font-size: 17px; line-height: 1.35; text-wrap: balance; overflow-wrap: anywhere; }
  .small { color: #d5eaee; overflow-wrap: anywhere; }
  .alert { text-align: left; }
  /* Out of the grid while empty, so it adds no gap but stays readable for screen readers. */
  .saved:empty { position: absolute; }
  select {
    appearance: none; width: auto; padding: 5px 34px 5px 16px; border-color: rgb(255 255 255 / 45%); border-radius: 999px; color: var(--white); background: none;
  }
  .select { position: relative; }
  .select :global(svg) { position: absolute; right: 12px; top: 50%; translate: 0 -50%; pointer-events: none; }
  select:hover { border-color: var(--white); }
  option { color: var(--text); background: var(--bg); }
  button.primary { display: inline-flex; align-items: center; gap: 10px; padding: 9px 26px; background: var(--white); color: var(--teal); box-shadow: 0 6px 16px rgb(2 40 60 / 28%); }
  button.primary:hover:not(:disabled) { background: var(--lime); }
  .pair :global(button.quiet) { padding: 5px 10px; color: var(--white); }
  .pair :global(button.quiet:hover:not(:disabled)) { background: rgb(255 255 255 / 14%); color: var(--white); }
  form { display: grid; gap: 12px; justify-items: center; }
  .minutes { display: flex; align-items: center; gap: 8px; }
  .minutes input { width: 84px; color: var(--text); }
  .new input { width: 200px; border-color: transparent; border-radius: 999px; color: var(--text); text-align: center; }
  .new .pair { gap: 6px; }
  .pair { display: flex; flex-wrap: wrap; justify-content: center; }
  /* On its own line, so the buttons above stay where they were. */
  .pair :global(.danger) { flex-basis: 100%; background: var(--bg); }
  .pair :global(.danger:hover:not(:disabled)) { background: var(--danger-soft); }
  .when { gap: 6px; margin-top: 4px; }
  .hours { display: grid; grid-template-columns: 1fr 1fr; width: 100%; margin: 4px 0 14px; padding: 6px; border-radius: 14px; background: rgb(255 255 255 / 12%); text-align: left; }
  .hours div { padding: 8px 8px 8px 18px; }
  .hours div:first-child { background: var(--white); color: var(--ink); border-radius: 10px 0 0 10px; clip-path: var(--pointed); }
  dt { font-size: 12px; }
  dd { margin: 0; font-weight: 600; }
  .big { font-size: 34px; font-weight: 500; line-height: 1.15; }
  .scene { flex: 1 1 200px; min-height: 90px; max-height: 420px; margin-top: auto; }
  @media (max-width: 940px) {
    .session { flex-flow: row; align-items: center; gap: 0; min-height: 190px; padding: 0 185px 0 0; background: linear-gradient(100deg, var(--night), var(--dusk)); }
    .step { flex: 1.3; padding: 14px 20px; }
    .step > .controls { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 10px; }
    .controls .primary { padding: 9px 18px; }
    .controls button { white-space: nowrap; }
    .when { flex: 1; padding: 0; margin: 0; }
    .hours { margin: 0 0 6px; }
    .emblem, .when > p:first-child:not(.big) { display: none; }
    .big { font-size: 28px; }
    .scene { position: absolute; inset: 0 0 0 auto; width: 190px; max-height: none; mask-image: linear-gradient(90deg, transparent, #000 45%); }
  }
</style>
