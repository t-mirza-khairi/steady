<script lang="ts">
  import { clock, english, formatDate, iso, runCommand } from "./data.svelte";
  import Icon from "./Icon.svelte";
  // The CSP blocks data: URLs, so small images must stay separate files.
  import duolingo from "./logos/duolingo.png?no-inline";
  import stimuler from "./logos/stimuler.png?no-inline";

  const LOGOS: Record<string, string> = { Duolingo: duolingo, Stimuler: stimuler };

  const today = $derived(iso(new Date(clock.now)));
  /** The date `n` days after today, or before it if negative. */
  const day = (n: number) => {
    const [y, m, d] = today.split("-").map(Number);
    return iso(new Date(y, m - 1, d + n));
  };
  const weekday = $derived((new Date(`${today}T00:00`).getDay() + 6) % 7);
  const dates = $derived(Array.from({ length: 7 }, (_, i) => day(i - weekday)));

  let saving = $state(false);
  let error = $state("");
  async function mark(app: string, date: string, done: boolean) {
    if (saving) return;
    saving = true;
    error = await runCommand("mark_english", { app, date, done });
    saving = false;
  }

  const status = (days: string[]) => {
    if (days.includes(today)) return `Sudah hari ini, ${days.filter((d) => dates.includes(d)).length} hari minggu ini`;
    if (!days.length) return "Tandai harinya setelah latihan";
    return days.includes(day(-1)) ? "Belum hari ini" : "Kemarin kosong, cukup satu latihan hari ini";
  };
</script>

<section class="stack">
  <h2>Bahasa Inggris</h2>
  {#each [english.error, error].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}
  <ul class="items">
    {#each english.value ?? [] as app (app.name)}
      <li>
        <img class={{ round: app.name === "Stimuler" }} src={LOGOS[app.name]} alt="" width="40" height="40" />
        <div>
          <p>{app.name}</p>
          <p class="small muted" role="status">{status(app.days)}</p>
          <span class="days" role="group" aria-label="Hari latihan {app.name}">
            {#each dates as d (d)}
              {const done = $derived(app.days.includes(d))}
              {const name = $derived(formatDate(d, { weekday: "long" }))}
              <button
                class={{ done, today: d === today }} disabled={d > today} aria-pressed={done} title={name}
                aria-label="{app.name}, {name}{d === today ? ' (hari ini)' : ''}" onclick={() => mark(app.name, d, !done)}>
                {#if done}<Icon name="check" size={14} />{:else}{name[0]}{/if}
              </button>
            {/each}
          </span>
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  .stack { gap: 12px; }
  .items { gap: 16px; }
  .items li { align-items: flex-start; }
  img { flex: none; border-radius: 23%; }
  /* The outline keeps the black logo visible on the dark background. */
  .round { border-radius: 50%; box-shadow: 0 0 0 1px var(--field-border); }
  .days { display: grid; grid-template-columns: repeat(7, minmax(0, 30px)); gap: 6px; margin-top: 8px; }
  .days button { display: grid; place-items: center; aspect-ratio: 1; padding: 0; font-size: 12px; }
  .days .today { border: 2px solid var(--accent); color: var(--accent); font-weight: 600; }
  .days .done, .days .done:hover:not(:disabled) { background: var(--leaf); color: var(--ink); }
  .days .done:not(.today) { border-color: transparent; }
</style>
