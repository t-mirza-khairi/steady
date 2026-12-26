<script lang="ts">
  import {
    activeSession, formatMinutes, today, formatClock, CATEGORIES, isUrgent, daysLeft, daysLeftText, formatDate, assignments, runCommand, clock,
  } from "./data.svelte";
  import FocusIllustration from "./FocusIllustration.svelte";
  import Icon from "./Icon.svelte";

  let { openAssignments }: { openAssignments: () => void } = $props();

  const FIRST_STEPS: Record<string, string> = {
    Matematika: "Lihat satu contoh soal, tutup, lalu kerjakan ulang.",
    Laporan: "Buka laporan dan tulis satu kalimat tujuan.",
    "Teori lain": "Tulis 5 poin dari ingatan, baru cek slide.",
    Rust: "Buka proyek Rust dan jalankan cargo test.",
    Video: "Tulis alurnya: masalah, ide utama, satu contoh, kesimpulan.",
  };

  let chosen = $state("");
  let error = $state("");
  let busy = $state(false);
  let stoppedAt = $state<number>();
  let minutes = $state<number>();

  const h = $derived(today.value);
  const urgent = $derived((assignments.value ?? []).filter(isUrgent));
  const defaultCategory = $derived(h?.minimum ? "Matematika" : (h?.blocks.find((b) => b.category)?.category ?? "Matematika"));
  const category = $derived(chosen || defaultCategory);
  const firstStep = $derived(h?.first_step ?? (urgent.find((t) => t.first_step)?.first_step || FIRST_STEPS[category]));
  // A comma list ending in ", dan" is one sentence, not separate criteria.
  const criteria = $derived(h?.done_when ? (h.done_when.includes(", dan ") ? [h.done_when] : h.done_when.split(", ")) : []);
  const seconds = $derived(activeSession.value ? ((stoppedAt ?? clock.now) - Date.parse(activeSession.value.start)) / 1000 : 0);
  const maxMinutes = $derived(Math.max(1, Math.ceil(seconds / 60)));

  async function run(command: string, args = {}) {
    busy = true;
    error = await runCommand(command, args);
    busy = false;
    return !error;
  }
  async function start() {
    clock.now = Date.now();
    await run("start_session", { category });
  }
  function stop() {
    stoppedAt = Date.now();
    minutes = Math.max(1, Math.round((stoppedAt - Date.parse(activeSession.value!.start)) / 60_000));
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (await run("save_session", { end: new Date(stoppedAt!).toISOString(), minutes })) stoppedAt = undefined;
  }
  async function discard() {
    if (await run("discard_session")) stoppedAt = undefined;
  }
</script>

<div class="stack">
  {#if h}
    <header>
      <p class="pill date"><Icon name="calendar" size={16} />{formatDate(h.date, { weekday: "long", day: "numeric", month: "long", year: "numeric" })}</p>
      <h1>{h.minimum ? "Minggu minimum" : h.focus}</h1>
    </header>
  {:else if today.error}
    <h1>Hari ini</h1>
    <p class="alert" role="alert">{today.error}</p>
  {/if}

  <section class="card stack focus">
    {#if activeSession.error}
      <p class="alert" role="alert">{activeSession.error} Perbaiki atau pindahkan file itu dulu supaya timer bisa dipakai.</p>
    {:else if activeSession.value}
      <div class="scene">
        <div>
          <p class="pill"><Icon name="timer" size={16} />Sedang belajar: {activeSession.value.category}</p>
          <p class="clock numeric" role="timer">{formatClock(seconds)}</p>
        </div>
        <FocusIllustration />
      </div>
      {#if stoppedAt}
        <form class="row" onsubmit={save}>
          <label class="row">Catat <input class="minutes" type="number" min="1" max={maxMinutes} required bind:value={minutes} /> menit</label>
          <button class="primary" disabled={busy}>Simpan sesi</button>
          <button type="button" onclick={() => (stoppedAt = undefined)}>Lanjut belajar</button>
          <button type="button" class="quiet" disabled={busy} onclick={discard}>Buang sesi</button>
        </form>
        <p class="small muted">Kurangi menitnya kalau tadi ada jeda atau lupa mematikan timer.</p>
      {:else}
        <div><button class="primary" onclick={stop}>Selesai</button></div>
      {/if}
    {:else}
      <div class="scene">
        <div class="stack">
          <div>
            <p class="pill"><Icon name="timer" size={16} />Langkah pertama, 5 menit</p>
            <p class="first-step">{firstStep}</p>
          </div>
          <fieldset class="row">
            <legend>Kategori</legend>
            {#each CATEGORIES as k (k)}
              <label class="category">
                <input type="radio" name="category" checked={category === k} onchange={() => (chosen = k)} />{k}
              </label>
            {/each}
          </fieldset>
        </div>
        <FocusIllustration />
      </div>
      <button class="primary large" disabled={busy || activeSession.value === undefined} onclick={start}><Icon name="play" />Mulai belajar</button>
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </section>

  {#if h && (h.minimum || h.blocks.length > 0)}
    <section class="card stack">
      <h2><Icon name="plan" size={22} />Rencana hari ini</h2>
      {#if h.minimum}
        <ul>{#each h.minimum as m, i (i)}<li>{m}</li>{/each}</ul>
      {:else}
        <ul>{#each h.blocks as b, i (i)}<li class="row between"><span class="block"><Icon name="done" size={20} />{b.name}</span><span class="badge numeric"><Icon name="timer" size={16} />{formatMinutes(b.minutes)}</span></li>{/each}</ul>
        {#if criteria.length}
          <div class="criteria">
            <span class="muted">Selesai kalau:</span>
            <ul>{#each criteria as c, i (i)}<li><Icon name="check" size={16} />{c}</li>{/each}</ul>
          </div>
        {/if}
      {/if}
    </section>
  {/if}

  <section class="card stack">
    <div class="row between">
      <h2 class="urgent"><Icon name="bell" size={22} />Tugas mendesak</h2>
      <button class="quiet all" onclick={openAssignments}>Semua tugas<Icon name="arrow" size={16} /></button>
    </div>
    {#if assignments.error}
      <p class="alert" role="alert">{assignments.error}</p>
    {:else}
      <ul>
        {#each urgent as t (t.index)}
          <li class="row between">
            <span>{t.name} <span class="muted">{t.course}</span></span>
            <span class={{ danger: daysLeft(t.personal_deadline) <= 0 }}>{daysLeftText(t.personal_deadline)}</span>
          </li>
        {:else}
          {#if assignments.value}
            <li class="row between">
              <span class="muted">Tidak ada tugas dengan deadline pribadi dalam 3 hari.</span>
              <span class="badge safe"><Icon name="plan" size={16} />Semua aman</span>
            </li>
          {/if}
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  h1 { margin-top: 10px; }
  .pill { display: inline-flex; align-items: center; gap: 8px; padding: 5px 14px; border: 1px solid var(--pill-border); border-radius: 999px; background: var(--pill); color: var(--on-pill); font-weight: 500; }
  .date { border-color: var(--border); background: var(--surface); color: var(--muted); }
  .focus { container-type: inline-size; gap: 24px; border-color: var(--pill-border); border-radius: 14px; box-shadow: 0 8px 24px light-dark(rgb(30 80 140 / 10%), rgb(0 0 0 / 30%)); }
  .scene { display: flex; justify-content: space-between; align-items: center; gap: 24px; }
  @container (max-width: 560px) { .scene > :global(svg) { display: none; } }
  .clock { margin-top: 10px; font-size: 56px; font-weight: 600; line-height: 1.15; }
  .first-step { margin-top: 12px; font-size: 28px; font-weight: 700; line-height: 1.25; letter-spacing: -0.01em; color: var(--lead-ink); text-wrap: balance; overflow-wrap: anywhere; }
  .large { display: flex; justify-content: center; align-items: center; gap: 10px; padding: 15px; font-size: 17px; box-shadow: 0 4px 10px rgb(33 67 179 / 22%); }
  input.minutes { width: 84px; }
  legend { margin-bottom: 8px; color: var(--text); }
  .category { border: 2px solid transparent; border-radius: 8px; padding: 5px 12px; font-weight: 500; cursor: pointer; }
  /* Same order as CATEGORIES. */
  .category:nth-of-type(1) { background: var(--math); color: var(--on-math); }
  .category:nth-of-type(2) { background: var(--report); color: var(--on-report); }
  .category:nth-of-type(3) { background: var(--theory); color: var(--on-theory); }
  .category:nth-of-type(4) { background: var(--rust); color: var(--on-rust); }
  .category:nth-of-type(5) { background: var(--video); color: var(--on-video); }
  .category:hover { border-color: var(--border); }
  .category:has(:checked) { border-color: var(--accent); }
  .category:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .category input { position: absolute; opacity: 0; pointer-events: none; }
  .urgent :global(svg) { color: var(--alert-icon); }
  .all { display: inline-flex; align-items: center; gap: 8px; margin-right: -14px; color: var(--accent); font-weight: 500; }
  ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 10px; }
  .block { display: flex; align-items: center; gap: 10px; font-weight: 500; }
  .block :global(svg), .criteria :global(svg) { color: var(--muted); }
  .criteria, .criteria ul { display: flex; flex-wrap: wrap; gap: 6px 14px; }
  .criteria li { display: flex; align-items: center; gap: 6px; }
</style>
