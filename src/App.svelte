<script lang="ts">
  import { tick } from "svelte";
  import { activeSession, today, iso, formatClock, loadAll, clock } from "./data.svelte";
  import Review from "./Review.svelte";
  import Today from "./Today.svelte";
  import Progress from "./Progress.svelte";
  import Assignments from "./Assignments.svelte";
  import Chat from "./Chat.svelte";
  import Materials from "./Materials.svelte";
  import Presentation from "./Presentation.svelte";
  import Gym from "./Gym.svelte";
  import Session from "./Session.svelte";
  import Icon from "./Icon.svelte";

  const PAGES = { "Hari ini": "calendar", Tugas: "list", Materi: "book", Presentasi: "mic", Gym: "dumbbell", Progres: "chart", Evaluasi: "clipboard", Asisten: "message" } as const;
  let page = $state<keyof typeof PAGES>("Hari ini");

  let shell: HTMLElement;
  let main: HTMLElement;
  const scrolled: Record<string, number[]> = {};

  /** Pages share the scrolling elements (.shell when narrow, else main), so each page's position is kept here. */
  async function open(next: keyof typeof PAGES) {
    const boxes = [shell, main];
    scrolled[page] = boxes.map((b) => b.scrollTop);
    page = next;
    await tick();
    boxes.forEach((b, i) => (b.scrollTop = scrolled[next]?.[i] ?? 0));
    if (next === "Asisten") chatPage?.opened();
  }

  /** Cmd+1 to Cmd+8 open the pages in navigation order. */
  async function shortcut(e: KeyboardEvent) {
    // Focus moves from the start button to the timer, so holding Enter would press both.
    if (e.repeat && e.key === "Enter" && (e.target as Element).closest(".running, .start")) return e.preventDefault();
    const next = (Object.keys(PAGES) as (keyof typeof PAGES)[])[Number(e.key) - 1];
    if (!next || !e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    if (next === page) return;
    await open(next);
    // Always starts at the new page, because the focused control may be on the one that is now hidden.
    main.focus({ preventScroll: true });
  }

  async function askAbout(path: string) {
    await open("Asisten");
    chatPage?.attachMaterial(path);
  }
  async function practiceQuestions(path: string) {
    await open("Asisten");
    chatPage?.draftQuestions(path);
  }

  let chatPage = $state<ReturnType<typeof Chat>>();
  let gymPage = $state<ReturnType<typeof Gym>>();
  let sessionPanel = $state<ReturnType<typeof Session>>();
  const session = $derived(sessionPanel?.status());

  /** In a narrow window the panel sits at the top of Hari ini. */
  async function showPanel() {
    await open("Hari ini");
    shell.scrollTop = 0;
  }
  async function startSession() {
    if (!(await sessionPanel?.start())) await showPanel();
    // The pressed button was disabled and may be gone.
    await tick();
    if (document.activeElement === document.body) shell.querySelector<HTMLElement>(".running, .start")?.focus({ preventScroll: true });
  }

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
<svelte:window onfocus={loadAll} onkeydown={shortcut} />

<div class={["shell", { home: page === "Hari ini" }]} bind:this={shell}>
  <nav aria-label="Halaman">
    <svg class="brand" width="36" height="36" viewBox="0 0 32 32" role="img" aria-label="Steady">
      <path d="M16 3 2.5 9 16 15l13.5-6z" fill="var(--accent)" /><path d="M7.5 13v6l8.5 4 8.5-4v-6L16 17z" fill="var(--leaf)" /><path d="M28 10v8" stroke="var(--accent)" stroke-width="1.8" stroke-linecap="round" />
      <path d="m6 20.5-3.5 2L16 29l13.5-6.5-3.5-2L16 25.2z" fill="#b9d25a" />
    </svg>
    {#each Object.entries(PAGES) as [p, icon], i (p)}
      <button class="link" aria-label={p} aria-keyshortcuts="Meta+{i + 1}" aria-current={page === p ? "page" : undefined} onclick={() => open(p as keyof typeof PAGES)}><Icon name={icon} size={22} /></button>
    {/each}
    {#if activeSession.value}
      <button class="running numeric" aria-label="Kembali ke sesi {activeSession.value.category}" onclick={showPanel}>
        {formatClock(session?.seconds ?? 0)}
      </button>
    {:else}
      <button class="start" aria-label="Mulai belajar: {session?.category}" disabled={session?.busy || activeSession.value === undefined} onclick={startSession}><Icon name="play" size={16} /></button>
    {/if}
  </nav>
  <main bind:this={main} tabindex="-1">
    <!-- Every page stays mounted so unsaved input survives switching pages. -->
    <div hidden={page !== "Hari ini"}><Today openAssignments={() => open("Tugas")} startAssignment={(t) => sessionPanel?.pick(t)} /></div>
    <div hidden={page !== "Tugas"}><Assignments /></div>
    <div hidden={page !== "Materi"}><Materials {askAbout} {practiceQuestions} /></div>
    <div hidden={page !== "Presentasi"}><Presentation /></div>
    <div hidden={page !== "Gym"}><Gym bind:this={gymPage} /></div>
    <div hidden={page !== "Progres"}><Progress /></div>
    <div hidden={page !== "Evaluasi"}>
      {#key today.value?.date}<Review />{/key}
    </div>
    <div hidden={page !== "Asisten"}><Chat bind:this={chatPage} /></div>
  </main>
  <aside aria-label={page === "Gym" && !activeSession.value ? "Latihan gym" : "Sesi belajar"}><Session bind:this={sessionPanel} logSets={page === "Gym" ? gymPage?.fill : undefined} /></aside>
</div>

<style>
  .shell { display: grid; grid-template-columns: 72px minmax(0, 1fr) 272px; height: 100vh; }
  nav { position: relative; z-index: 1; display: flex; flex-direction: column; align-items: center; gap: 14px; padding: 28px 0 20px; border-right: 1px solid var(--border); background: var(--bg); }
  .brand { margin-bottom: 28px; }
  .link { position: relative; display: grid; place-items: center; width: 100%; height: 44px; padding: 0; border: 0; border-radius: 0; color: var(--muted); }
  .link:hover:not(:disabled) { background: none; color: var(--accent); }
  .link:focus-visible { outline-offset: -4px; }
  .link[aria-current] { color: var(--accent); }
  /* The current page's marker sits on the rail's edge. */
  .link[aria-current]::before { content: ""; position: absolute; right: -1px; width: 3px; height: 20px; border-radius: 2px; background: var(--accent); }
  .link::after, .start::after {
    content: attr(aria-label); position: absolute; left: calc(100% - 6px); padding: 4px 12px; border-radius: 8px; background: var(--teal); color: var(--white);
    font-size: 13px; white-space: nowrap; pointer-events: none; opacity: 0; transition: opacity 150ms;
  }
  .link:hover::after, .link:focus-visible::after, .start:hover::after, .start:focus-visible::after { opacity: 1; }
  .running, .start { display: none; flex: none; margin-top: auto; }
  .start { position: relative; place-items: center; width: 40px; height: 40px; padding: 0; border-color: var(--accent); color: var(--accent); }
  .running { padding: 4px 6px; border-color: var(--accent); font-size: 12px; font-weight: 600; }
  main { overflow-y: auto; padding: 28px 36px 40px; }
  main:focus { outline: none; }
  main > div { max-width: 900px; margin: 0 auto; }
  aside { overflow-y: auto; }
  @media (max-width: 940px) {
    .shell { grid-template-columns: 72px minmax(0, 1fr); grid-template-rows: auto 1fr; overflow-y: auto; }
    nav { grid-row: 1 / span 2; position: sticky; top: 0; height: 100vh; }
    main { grid-row: 2; overflow: visible; padding: 20px 28px 40px; }
    aside { grid-row: 1; grid-column: 2; overflow: visible; }
    .shell:not(.home) aside { display: none; }
    .running { display: block; }
    .start { display: grid; }
  }
  /* Keeps the timer inside the rail down to the minimum window height. */
  @media (max-width: 940px) and (max-height: 640px) {
    nav { gap: 4px; }
    .brand { margin-bottom: 8px; }
  }
  @media (prefers-reduced-motion: reduce) { .link::after, .start::after { transition: none; } }
</style>
