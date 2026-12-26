<script lang="ts">
  import { gym, formatDate, runCommand, today, type GymSet } from "./data.svelte";

  let exercise = $state("");
  let weight = $state<number | null>(null);
  let reps = $state<number | null>(null);
  let sets = $state<number | null>(1);
  let chosenDate = $state<string>();
  let busy = $state(false);
  let error = $state("");
  let weightInput = $state<HTMLInputElement>();

  const date = $derived(chosenDate ?? today.value?.date ?? "");
  const cleanName = (s: string) => s.trim().replace(/\s+/g, " ").toLowerCase();
  const known = $derived(gym.value?.find((e) => cleanName(e.name) === cleanName(exercise)));

  const kg = (n: number) => (n ? `${n.toLocaleString("id-ID")} kg` : "Tanpa beban");
  const day = (s: string) =>
    formatDate(s, { day: "numeric", month: "short", year: s.slice(0, 4) === today.value?.date.slice(0, 4) ? undefined : "numeric" });
  /** "40 kg: 8, 8, 6 rep", with a new part each time the weight changes. */
  const summary = (list: GymSet[]) =>
    list
      .map((s, i) => (s.weight_kg === list[i - 1]?.weight_kg ? `, ${s.reps}` : `${i ? " rep; " : ""}${kg(s.weight_kg)}: ${s.reps}`))
      .join("") + " rep";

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
  {#if gym.error}<p class="alert" role="alert">{gym.error}</p>{/if}

  {#if gym.value}
    <form class="panel-form stack" onsubmit={save}>
      <h2>Catat set</h2>
      <div class="two-columns">
        <label class="field"><span>Gerakan</span><input required pattern=".*\S.*" title="Tulis nama gerakannya dulu" list="exercises" bind:value={exercise} /></label>
        <label class="field"><span>Tanggal</span><input type="date" required max={today.value?.date} bind:value={() => date, (d) => (chosenDate = d)} /></label>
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
      {:else}
        <p class="muted">Belum ada set. Set yang disimpan muncul di sini.</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .numbers { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
  .name { overflow-wrap: anywhere; }
</style>
