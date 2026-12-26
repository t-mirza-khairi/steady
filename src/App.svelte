<script lang="ts">
  import { activeSession, today, iso, formatClock, loadAll, clock } from "./data.svelte";
  import Review from "./Review.svelte";
  import Today from "./Today.svelte";
  import Progress from "./Progress.svelte";
  import Assignments from "./Assignments.svelte";

  const PAGES = ["Hari ini", "Tugas", "Progres", "Evaluasi"] as const;
  let page = $state<(typeof PAGES)[number]>("Hari ini");

  loadAll();
  $effect(() => {
    const id = setInterval(() => {
      const previous = iso(new Date(clock.now));
      clock.now = Date.now();
      if (iso(new Date(clock.now)) !== previous) loadAll();
    }, 1000);
    return () => clearInterval(id);
  });
</script>

<!-- Reload when the window regains focus, because files can be edited outside the app. -->
<svelte:window onfocus={loadAll} />

<div class="shell">
  <nav aria-label="Halaman">
    {#each PAGES as p (p)}
      <button class="quiet" aria-current={page === p ? "page" : undefined} onclick={() => (page = p)}>{p}</button>
    {/each}
    {#if activeSession.value && page !== "Hari ini"}
      <button class="session" onclick={() => (page = "Hari ini")}>
        <span class="small">{activeSession.value.category}</span>
        <strong class="numeric">{formatClock((clock.now - Date.parse(activeSession.value.start)) / 1000)}</strong>
      </button>
    {/if}
  </nav>
  <main>
    <!-- Every page stays mounted so unsaved input survives switching pages. -->
    <div hidden={page !== "Hari ini"}><Today openAssignments={() => (page = "Tugas")} /></div>
    <div hidden={page !== "Tugas"}><Assignments /></div>
    <div hidden={page !== "Progres"}><Progress /></div>
    <div hidden={page !== "Evaluasi"}>
      {#key today.value?.date}<Review />{/key}
    </div>
  </main>
</div>

<style>
  .shell { display: grid; grid-template-columns: 180px 1fr; height: 100vh; }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 20px 12px; border-right: 1px solid var(--border); }
  nav button { text-align: left; }
  nav button[aria-current] { background: var(--accent-soft); color: var(--text); font-weight: 600; }
  .session { margin-top: auto; display: grid; border-color: var(--accent); }
  main { overflow-y: auto; padding: 28px 32px 48px; }
  main > div { max-width: 780px; margin: 0 auto; }
</style>
