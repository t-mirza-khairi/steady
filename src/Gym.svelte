<script lang="ts">
  import { tick } from "svelte";
  import { gym, gymChoice, gymDate, gymWeek, formatDate, formatKg, formatPastDate as day, runCommand, today, type GymSet, type PlannedExercise } from "./data.svelte";
  import BodyWeight from "./BodyWeight.svelte";
  import LineChart from "./LineChart.svelte";
  import GymPrograms from "./GymPrograms.svelte";

  let exercise = $state("");
  let weight = $state<number | null>(null);
  let reps = $state<number | null>(null);
  let sets = $state<number | null>(1);
  let busy = $state(false);
  let error = $state("");
  let weightInput = $state<HTMLInputElement>();
  let exerciseInput = $state<HTMLInputElement>();

  const date = $derived(gymDate());
  const cleanName = (s: string) => s.trim().replace(/\s+/g, " ").toLowerCase();
  const known = $derived(gym.value?.find((e) => cleanName(e.name) === cleanName(exercise)));

  const kg = (n: number) => (n ? formatKg(n) : "Tanpa beban");
  /** "40 kg: 8, 8, 6 rep", with a new part each time the weight changes. */
  const summary = (list: GymSet[]) =>
    list
      .map((s, i) => (s.weight_kg === list[i - 1]?.weight_kg ? `, ${s.reps}` : `${i ? " rep; " : ""}${kg(s.weight_kg)}: ${s.reps}`))
      .join("") + " rep";

  /** Fills the form with the target, to be corrected to what was really done. Without an exercise it only opens the form. */
  export async function fill(e?: PlannedExercise) {
    if (!e) return exerciseInput?.focus();
    exercise = e.exercise;
    weight = e.next?.weight_kg ?? null;
    reps = e.reps;
    sets = e.sets;
    error = "";
    await tick();
    weightInput?.focus();
  }

  let charted = $state("");
  const chart = $derived(gym.value?.find((e) => e.name === charted) ?? gym.value?.[0]);
  /** Without any added weight, more repetitions are the only progress to show. */
  const byReps = $derived(chart?.best.weight_kg === 0);

  let targetError = $state("");
  async function setTarget(e: Event & { currentTarget: HTMLSelectElement }) {
    targetError = await runCommand("set_gym_target", { days: Number(e.currentTarget.value) });
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = await runCommand("add_gym_sets", { form: { date, exercise, weight_kg: weight, reps, sets } });
    busy = false;
    if (error) return;
    // The exercise and date stay, because the next set is often the same exercise.
    weight = reps = null;
    sets = 1;
    weightInput?.focus();
  }
</script>

<div class="page">
  <header>
    <h1>Gym</h1>
    <p class="muted">Catat set setelah latihan, lalu lihat beban terakhir dan terbaikmu</p>
  </header>

  <section class="week">
    {#if gymWeek.value}
      {const w = $derived(gymWeek.value)}
      <div>
        <h2>Latihan minggu ini</h2>
        <p class="numeric"><strong>{w.days.length}{w.target ? ` dari ${w.target}` : ""} hari</strong>
          <span class="muted">{w.days.map((d) => formatDate(d, { weekday: "long" })).join(", ")}</span></p>
      </div>
      <label class="field"><span>Target per minggu</span>
        <select value={w.target ?? ""} onchange={setTarget}>
          {#if !w.target}<option value="" disabled>Belum diatur</option>{/if}
          {#each [1, 2, 3, 4, 5, 6, 7] as n (n)}<option value={n}>{n} hari</option>{/each}
        </select>
      </label>
    {/if}
  </section>
  {#each [gymWeek.error, targetError].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}

  <GymPrograms {fill} />

  {#if gym.error}<p class="alert" role="alert">{gym.error}</p>{/if}

  {#if gym.value}
    <form class="panel-form stack" onsubmit={save}>
      <h2>Catat set</h2>
      <div class="two-columns">
        <label class="field"><span>Gerakan</span><input required pattern=".*\S.*" title="Tulis nama gerakannya dulu" list="exercises" bind:value={exercise} bind:this={exerciseInput} /></label>
        <label class="field"><span>Tanggal</span><input type="date" required max={today.value?.date} bind:value={() => date, (d) => (gymChoice.date = d)} /></label>
      </div>
      <datalist id="exercises">{#each gym.value as e (e.name)}<option value={e.name}></option>{/each}</datalist>
      <div class="numbers">
        <label class="field"><span>Beban (kg), 0 = tanpa beban</span><input type="number" min="0" max="1000" step="any" required bind:value={weight} bind:this={weightInput} /></label>
        <label class="field"><span>Repetisi per set</span><input type="number" min="1" max="1000" required bind:value={reps} /></label>
        <label class="field"><span>Jumlah set</span><input type="number" min="1" max="20" required bind:value={sets} /></label>
      </div>
      <p class="small muted" aria-live="polite">{known ? `Terakhir ${day(known.last[0].date)}, ${summary(known.last)}` : ""}</p>
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row"><button class="primary" disabled={busy}>Simpan set</button></div>
    </form>

    <section class="stack">
      <h2>Per gerakan</h2>
      {#if gym.value.length}
        <table>
          <thead><tr><th>Gerakan</th><th>Latihan terakhir</th><th>Set terbaik</th></tr></thead>
          <tbody>
            {#each gym.value as e (e.name)}
              <tr>
                <td class="name">{e.name}</td>
                <td class="numeric">{summary(e.last)}<p class="small muted">{day(e.last[0].date)}</p></td>
                <td class="numeric">{summary([e.best])}<p class="small muted">{day(e.best.date)}</p></td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if chart}
          <div class="row between chart-head">
            <div>
              <h3>Progres {byReps ? "repetisi" : "beban"}</h3>
              <p class="small muted">{byReps ? "Repetisi terbanyak" : "Set terberat"} tiap hari latihan</p>
            </div>
            <label class="field"><span>Gerakan di grafik</span>
              <select value={chart.name} onchange={(e) => (charted = e.currentTarget.value)}>
                {#each gym.value as e (e.name)}<option value={e.name}>{e.name}</option>{/each}
              </select>
            </label>
          </div>
          <LineChart
            label="Progres {chart.name}"
            format={byReps ? (n) => `${n} rep` : formatKg}
            points={chart.history.map((s) => ({ date: s.date, value: byReps ? s.reps : s.weight_kg, note: byReps ? "" : `${s.reps} rep` }))}
          />
          {#if chart.history.length > 1}
            <details>
              <summary class="small">Semua angka {chart.name}</summary>
              <table>
                <thead><tr><th>Tanggal</th><th>Set terbaik hari itu</th></tr></thead>
                <tbody>
                  {#each chart.history.toReversed() as s (s.date)}<tr><td>{day(s.date)}</td><td class="numeric">{summary([s])}</td></tr>{/each}
                </tbody>
              </table>
            </details>
          {/if}
        {/if}
      {:else}
        <p class="muted">Belum ada set. Set yang disimpan muncul di sini.</p>
      {/if}
    </section>
  {/if}

  <BodyWeight />
</div>

<style>
  .week { display: flex; justify-content: space-between; align-items: end; gap: 16px; }
  .numbers { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
  h3 { font-size: 15px; font-weight: 600; }
  .chart-head { margin-top: 12px; align-items: end; }
  .chart-head .field { max-width: 100%; }
  summary { width: fit-content; color: var(--accent); cursor: pointer; }
  .name { overflow-wrap: anywhere; }
</style>
