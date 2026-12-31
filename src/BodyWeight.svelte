<script lang="ts">
  import DeleteButton from "./DeleteButton.svelte";
  import LineChart from "./LineChart.svelte";
  import { bodyWeights, daysLeft, formatKg, formatPastDate, runCommand, today } from "./data.svelte";

  let weight = $state<number | null>(null);
  let chosenDate = $state<string>();
  let showAll = $state(false);
  let busy = $state(false);
  let error = $state("");

  const date = $derived(chosenDate ?? today.value?.date ?? "");
  const latest = $derived(bodyWeights.value?.[0]);
  const daysAgo = $derived(latest ? -daysLeft(latest.date) : 0);

  /** Change since the entry before it, such as "+0,3 kg". */
  const change = (now: number, before: number) => {
    const d = Math.round((now - before) * 10) / 10;
    return d ? `${d > 0 ? "+" : "−"}${formatKg(Math.abs(d))}` : "tetap";
  };

  async function save(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = await runCommand("add_body_weight", { date, weight });
    busy = false;
    if (error) return;
    weight = null;
    chosenDate = undefined;
  }
</script>

<section class="stack">
  <div>
    <h2>Berat badan</h2>
    <p class="small muted">
      {!latest ? "Timbang seminggu sekali, di waktu yang sama" : daysAgo >= 7 ? `Terakhir ${daysAgo} hari lalu, waktunya timbang lagi` : `Timbang lagi ${7 - daysAgo} hari lagi`}
    </p>
  </div>
  {#if bodyWeights.error}<p class="alert" role="alert">{bodyWeights.error}</p>{/if}
  {#if bodyWeights.value}
    <form class="panel-form" onsubmit={save}>
      <label class="field"><span>Berat (kg)</span><input type="number" min="20" max="400" step="any" required bind:value={weight} /></label>
      <label class="field"><span>Tanggal timbang</span><input type="date" required max={today.value?.date} bind:value={() => date, (d) => (chosenDate = d)} /></label>
      <button disabled={busy}>Simpan berat</button>
    </form>
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    {#if latest}
      <LineChart label="Berat badan" format={formatKg} points={bodyWeights.value.map((w) => ({ date: w.date, value: w.weight_kg })).reverse()} />
      <table>
        <thead><tr><th>Tanggal</th><th>Berat</th><th>Perubahan</th><th><span class="visually-hidden">Hapus</span></th></tr></thead>
        <tbody>
          {#each showAll ? bodyWeights.value : bodyWeights.value.slice(0, 8) as w, i (w.date)}
            {const before = $derived(bodyWeights.value[i + 1])}
            <tr>
              <td>{formatPastDate(w.date)}</td>
              <td class="numeric">{formatKg(w.weight_kg)}</td>
              <td class="numeric muted">{before ? change(w.weight_kg, before.weight_kg) : "–"}</td>
              <td class="delete"><div><DeleteButton name={formatPastDate(w.date)} command="delete_body_weight" args={{ date: w.date }} onerror={(e) => (error = e)} /></div></td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if bodyWeights.value.length > 8 && !showAll}
        <div class="row"><button class="quiet" onclick={() => (showAll = true)}>Tampilkan semua ({bodyWeights.value.length})</button></div>
      {/if}
    {/if}
  {/if}
</section>

<style>
  form { display: grid; grid-template-columns: 1fr 1fr auto; gap: 14px; align-items: end; }
  .delete { padding: 3px 0; }
  /* Reversed, so "Batal" stays on the right where "Hapus" was. */
  .delete div { display: flex; flex-flow: row-reverse wrap; }
</style>
