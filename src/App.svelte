<script lang="ts">
  import { activeSession, today, iso, formatClock, loadAll, clock } from "./data.svelte";
  import Review from "./Review.svelte";
  import Today from "./Today.svelte";
  import Progress from "./Progress.svelte";
  import Assignments from "./Assignments.svelte";
  import Chat from "./Chat.svelte";
  import Icon from "./Icon.svelte";

  const PAGES = { "Hari ini": "calendar", Tugas: "list", Progres: "chart", Evaluasi: "clipboard", Asisten: "message" } as const;
  let page = $state<keyof typeof PAGES>("Hari ini");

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
    <p class="brand">
      <svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true">
        <path d="M16 3 2.5 9 16 15l13.5-6z" fill="var(--accent-fill)" /><path d="M7.5 13v6l8.5 4 8.5-4v-6L16 17z" fill="var(--accent-fill-end)" /><path d="M28 10v8" stroke="var(--accent)" stroke-width="1.8" stroke-linecap="round" />
        <path d="m6 20.5-3.5 2L16 29l13.5-6.5-3.5-2L16 25.200z" fill="#35ab98" />
      </svg>
      Steady
    </p>
    {#each Object.entries(PAGES) as [p, icon] (p)}
      <button class="quiet" aria-current={page === p ? "page" : undefined} onclick={() => (page = p as keyof typeof PAGES)}><Icon name={icon} />{p}</button>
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
    <div hidden={page !== "Asisten"}><Chat /></div>
  </main>
</div>

<style>
  .shell { display: grid; grid-template-columns: 212px 1fr; height: 100vh; }
  nav { display: flex; flex-direction: column; gap: 6px; padding: 20px 16px; background: var(--surface); border-right: 1px solid var(--border); }
  .brand { display: flex; align-items: center; gap: 10px; margin-bottom: 20px; font-size: 17px; font-weight: 600; white-space: nowrap; }
  nav .quiet { display: flex; align-items: center; gap: 10px; text-align: left; font-weight: 500; }
  nav .quiet[aria-current] { background: var(--accent-fill); color: var(--on-accent); }
  nav .quiet[aria-current]::after { content: ""; width: 8px; height: 8px; margin-left: auto; border-radius: 50%; background: var(--nav-dot); }
  .session { margin-top: auto; display: grid; text-align: left; border-color: var(--accent); }
  main {
    overflow-y: auto; padding: 28px 32px 48px;
    background:
      radial-gradient(60% 50% at 100% 12%, var(--wash-sun), transparent),
      radial-gradient(50% 50% at 0% 90%, var(--wash-sea), transparent),
      radial-gradient(70% 60% at 100% 100%, var(--wash-sky), transparent),
      var(--bg);
  }
  main > div { max-width: 810px; margin: 0 auto; }
</style>
