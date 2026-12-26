<script lang="ts">
  import {
    activeSession, formatMinutes, today, formatClock, CATEGORIES, isUrgent, daysLeft, daysLeftText, formatDate, assignments, runCommand, clock,
  } from "./data.svelte";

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
      <p class="muted">{formatDate(h.date, { weekday: "long", day: "numeric", month: "long", year: "numeric" })}</p>
      <h1>{h.minimum ? "Minggu minimum" : h.focus}</h1>
    </header>
  {:else if today.error}
    <h1>Hari ini</h1>
    <p class="alert" role="alert">{today.error}</p>
  {/if}

  <section class="card stack">
    {#if activeSession.error}
      <p class="alert" role="alert">{activeSession.error} Perbaiki atau pindahkan file itu dulu supaya timer bisa dipakai.</p>
    {:else if activeSession.value}
      <div>
        <p class="muted">Sedang belajar: {activeSession.value.category}</p>
        <p class="clock numeric" role="timer">{formatClock(seconds)}</p>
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
      <div>
        <p class="muted">Langkah pertama, 5 menit</p>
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
      <button class="primary large" disabled={busy || activeSession.value === undefined} onclick={start}>Mulai belajar</button>
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
  </section>

  {#if h && (h.minimum || h.blocks.length > 0)}
    <section class="card stack">
      <h2>Rencana hari ini</h2>
      {#if h.minimum}
        <ul>{#each h.minimum as m, i (i)}<li>{m}</li>{/each}</ul>
      {:else}
        <ul>{#each h.blocks as b, i (i)}<li class="row between"><span>{b.name}</span><span class="muted numeric">{formatMinutes(b.minutes)}</span></li>{/each}</ul>
        {#if h.done_when}<p><span class="muted">Selesai kalau:</span> {h.done_when}</p>{/if}
      {/if}
    </section>
  {/if}

  <section class="card stack">
    <div class="row between">
      <h2>Tugas mendesak</h2>
      <button class="quiet" onclick={openAssignments}>Semua tugas</button>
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
          <li class="muted">Tidak ada tugas dengan deadline pribadi dalam 3 hari.</li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .clock { font-size: 56px; font-weight: 600; line-height: 1.15; }
  .first-step { font-size: 20px; font-weight: 600; }
  .large { padding: 14px; font-size: 17px; }
  input.minutes { width: 84px; }
  legend { margin-bottom: 6px; }
  .category { border: 1px solid var(--border); border-radius: 8px; padding: 6px 12px; cursor: pointer; }
  .category:has(:checked) { border-color: var(--accent); background: var(--accent-soft); }
  .category:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .category input { position: absolute; opacity: 0; pointer-events: none; }
  ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 8px; }
</style>
