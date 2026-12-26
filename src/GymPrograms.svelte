<script lang="ts">
  import { gym, gymPrograms, formatKg, runCommand, type GymProgram, type GymTarget } from "./data.svelte";
  import Icon from "./Icon.svelte";

  type Planned = GymProgram["exercises"][number];
  let { fill, date }: { fill: (e: Planned) => void; date: string } = $props();

  type Row = { [K in keyof GymTarget]: GymTarget[K] | null };
  let chosen = $state("");
  let form = $state<{ old_name: string | null; name: string; exercises: Row[] }>();
  let confirming = $state(false);
  let busy = $state(false);
  let error = $state("");

  const current = $derived(gymPrograms.value?.find((p) => p.name === chosen) ?? gymPrograms.value?.[0]);
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  const done = (e: Planned) => gym.value?.some((g) => same(g.name, e.exercise) && g.last[0].date === date);

  function advice(e: Planned) {
    if (!e.next) return "belum pernah dicatat";
    const weight = e.next.weight_kg ? formatKg(e.next.weight_kg) : "tanpa beban";
    if (!e.next.reached) return `ulangi ${weight}`;
    return e.step_kg ? `target tercapai, coba ${weight}` : `target tercapai, ${weight}`;
  }

  const newRow = (): Row => ({ exercise: "", sets: 3, reps: 8, step_kg: 2.5 });
  function edit(p?: GymProgram) {
    form = {
      old_name: p?.name ?? null,
      name: p?.name ?? "",
      exercises: p?.exercises.map(({ exercise, sets, reps, step_kg }) => ({ exercise, sets, reps, step_kg })) ?? [newRow()],
    };
    confirming = false;
    error = "";
  }
  async function run(command: string, args: Record<string, unknown>) {
    busy = true;
    error = await runCommand(command, args);
    busy = false;
    return !error;
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const name = form!.name.trim().replace(/\s+/g, " ");
    if (!(await run("save_gym_program", { form }))) return;
    chosen = name;
    form = undefined;
  }
  async function remove() {
    if (await run("delete_gym_program", { name: form!.old_name })) form = undefined;
  }
</script>

<section class="stack">
  <div class="row between">
    <h2>Program</h2>
    {#if gymPrograms.value && !form}
      <div class="row">
        {#if current}<button class="quiet" onclick={() => edit(current)}>Ubah {current.name}</button>{/if}
        <button onclick={() => edit()}>Program baru</button>
      </div>
    {/if}
  </div>
  {#if gymPrograms.error}<p class="alert" role="alert">{gymPrograms.error}</p>{/if}

  {#if form}
    <form class="panel-form stack" onsubmit={save}>
      <label class="field"><span>Nama program</span><input required pattern=".*\S.*" title="Tulis nama programnya dulu" bind:value={form.name} /></label>
      {#each form.exercises as row, i (row)}
        <fieldset>
          <legend>Gerakan {i + 1}</legend>
          <div class="exercise">
            <label class="field"><span>Nama</span><input required pattern=".*\S.*" title="Tulis nama gerakannya dulu" list="exercises" bind:value={row.exercise} /></label>
            <label class="field"><span>Set</span><input type="number" min="1" max="20" required bind:value={row.sets} /></label>
            <label class="field"><span>Repetisi</span><input type="number" min="1" max="1000" required bind:value={row.reps} /></label>
            <label class="field"><span>Naik (kg)</span><input type="number" min="0" max="100" step="any" required bind:value={row.step_kg} /></label>
            <button type="button" class="quiet" aria-label="Hapus gerakan {i + 1}" disabled={form.exercises.length === 1} onclick={() => form!.exercises.splice(i, 1)}>Hapus</button>
          </div>
        </fieldset>
      {/each}
      <p class="small muted">"Naik" ditambahkan ke beban kalau semua set mencapai target. Isi 0 kalau bebannya tidak naik.</p>
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row">
        <button class="primary" disabled={busy}>Simpan program</button>
        <button type="button" onclick={() => form!.exercises.push(newRow())}>Tambah gerakan</button>
        <button type="button" class="quiet" onclick={() => (form = undefined)}>Batal</button>
        {#if form.old_name}
          {#if confirming}
            <button type="button" class="danger" disabled={busy} onclick={remove}>Ya, hapus {form.old_name}</button>
          {:else}
            <button type="button" class="quiet" onclick={() => (confirming = true)}>Hapus program</button>
          {/if}
        {/if}
      </div>
    </form>
  {:else if current}
    {#if gymPrograms.value!.length > 1}
      <div class="row" role="radiogroup" aria-label="Pilih program">
        {#each gymPrograms.value! as p (p.name)}
          <label class="choice"><input type="radio" name="program" checked={p === current} onchange={() => (chosen = p.name)} />{p.name}</label>
        {/each}
      </div>
    {:else}
      <p><strong>{current.name}</strong></p>
    {/if}
    <ul class="items">
      {#each current.exercises as e (e.exercise)}
        <li>
          <span class={["mark", { reached: done(e) }]}><Icon name={done(e) ? "check" : "dumbbell"} /></span>
          <div>
            <p>{e.exercise}</p>
            <p class="small muted numeric">Target {e.sets} x {e.reps}, {advice(e)}{done(e) ? " (sudah dicatat)" : ""}</p>
          </div>
          <button aria-label="Isi form dengan {e.exercise}" onclick={() => fill(e)}>Isi form</button>
        </li>
      {/each}
    </ul>
  {:else if gymPrograms.value}
    <p class="muted">Belum ada program. Buat daftar gerakan seperti Push atau Legs, lalu isi form dari situ.</p>
  {/if}
</section>

<style>
  .exercise { display: grid; grid-template-columns: minmax(0, 1fr) 68px 84px 84px auto; gap: 10px; align-items: end; }
  .exercise button { padding: 7px 10px; }
</style>
