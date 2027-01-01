<script lang="ts">
  import { tick } from "svelte";
  import { categories, formatDate, formatMinutes, formatTime, minuteOfDay, runCommand, schedule, today, ICONS, type Block } from "./data.svelte";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon from "./Icon.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const DAYS = ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"];

  let chosenDate = $state("");
  let weekly = $state(false);
  /** The blocks and revision from when the form was opened, so saving never undoes a change made meanwhile. No index for a new block. */
  let form = $state<{ index?: number; blocks: Block[]; revision: number; block: Omit<Block, "minutes"> & { minutes: number | null } }>();
  let busy = $state(false);
  let error = $state("");
  let addButton = $state<HTMLButtonElement>();

  const date = $derived(chosenDate || today.value?.date || "");
  const weekday = $derived(DAYS[new Date(`${date}T00:00`).getDay()] ?? "");
  const shortDate = $derived(date && formatDate(date));
  const own = $derived(schedule.value?.days[date]);
  const blocks = $derived((!weekly && own) || (schedule.value?.days[weekday] ?? []));
  const time = (b: Block) => `${formatTime(minuteOfDay(b.start))}, ${formatMinutes(b.minutes)}`;

  function edit(index?: number) {
    const block = index === undefined ? { name: "", category: categories.value?.[0] ?? null, start: "", minutes: null, first_step: null, done_when: null } : { ...blocks[index] };
    form = { index, blocks, revision: schedule.value!.revision, block: { ...block, start: block.start.slice(0, 5) } };
    error = "";
  }
  /** Moves the keyboard to the list, because the control just used is gone. */
  async function focusList() {
    await tick();
    if (document.activeElement === document.body) addButton?.focus();
  }
  /** `null` lets the date follow the weekly schedule again. */
  async function save(blocks: Block[] | null, revision = schedule.value!.revision) {
    busy = true;
    error = await runCommand("save_schedule", { revision, changes: [{ day: weekly ? weekday : date, blocks }] });
    busy = false;
    if (!error) form = undefined;
    focusList();
  }
  function submit(e: SubmitEvent) {
    e.preventDefault();
    const { index, blocks, revision, block } = form!;
    const saved = block as Block;
    save(index === undefined ? [...blocks, saved] : blocks.map((b, i) => (i === index ? saved : b)), revision);
  }
  function closeForm() {
    form = undefined;
    error = "";
    focusList();
  }
</script>

<div class="panel-form stack">
  <!-- Fixed while the form is open, because its content belongs to this day. -->
  <fieldset class="row" disabled={!!form || busy}>
    <label class="field"><span>Tanggal</span><input type="date" min="2026-12-26" {@attach (i) => i.focus()} bind:value={() => date, (d) => (chosenDate = d)} /></label>
    <div class="row scope" role="radiogroup" aria-label="Yang diubah">
      <label class="choice"><input type="radio" name="scope" value={false} bind:group={weekly} />Hanya {weekday}, {shortDate}</label>
      <label class="choice"><input type="radio" name="scope" value={true} bind:group={weekly} />Setiap {weekday}</label>
    </div>
  </fieldset>
  <p class="small muted" role="status">
    {#if weekly}
      Mengubah jadwal mingguan, untuk setiap {weekday} yang tidak punya jadwal sendiri.{own ? ` ${shortDate} punya jadwal sendiri, jadi tidak ikut berubah.` : ""}
    {:else if own}
      {weekday}, {shortDate} punya jadwal sendiri. Jadwal mingguan tidak ikut berubah.
    {:else}
      {weekday}, {shortDate} masih mengikuti jadwal mingguan. Kalau diubah, tanggal ini punya jadwal sendiri dan minggu lain tetap.
    {/if}
  </p>

  {#if schedule.error}<p class="alert" role="alert">{schedule.error}</p>{/if}
  {#if form}
    <form class="stack" onsubmit={submit}>
      <label class="field"><span>Nama kegiatan</span><input required pattern=".*\S.*" title="Tulis nama kegiatannya dulu" {@attach (i) => i.focus()} bind:value={form.block.name} /></label>
      <label class="field"><span>Kategori</span>
        <select bind:value={form.block.category}>
          {#each categories.value ?? [] as k (k)}<option value={k}>{k}</option>{/each}
          <option value={null}>Tanpa kategori, tidak masuk target</option>
        </select>
      </label>
      <div class="two-columns">
        <label class="field"><span>Jam mulai{form.block.start ? "" : " (belum diisi)"}</span><input type="time" required oninvalid={() => (error = "Jam mulai belum diisi. Ketik jam dan menitnya.")} bind:value={form.block.start} /></label>
        <label class="field"><span>Durasi (menit)</span><input type="number" min="5" max="720" required bind:value={form.block.minutes} /></label>
      </div>
      <label class="field"><span>Langkah pertama, 5 menit (boleh kosong)</span><input bind:value={form.block.first_step} /></label>
      <label class="field"><span>Selesai kalau (boleh kosong)</span><input bind:value={form.block.done_when} /></label>
      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="row">
        <button disabled={busy}>Simpan untuk {weekly ? `setiap ${weekday}` : shortDate}</button>
        <button type="button" class="quiet" onclick={closeForm}>Batal</button>
      </div>
    </form>
  {:else if schedule.value}
    {#if blocks.length}
      <ul class="items">
        {#each blocks as b, i (`${date} ${weekly} ${b.start} ${b.name}`)}
          <li>
            <span class="mark"><Icon name={ICONS[b.category ?? ""] ?? "clipboard"} /></span>
            <div><p>{b.name}</p><p class="small muted numeric">{time(b)}, {b.category ?? "tanpa kategori"}</p></div>
            <span class="row actions">
              <ConfirmButton label="Hapus" name={b.name} confirm="Ya, hapus {b.name}" disabled={busy} onconfirm={() => save(blocks.filter((_, j) => j !== i))} />
              <button class="quiet" aria-label="Ubah: {b.name}" disabled={busy} onclick={() => edit(i)}>Ubah</button>
            </span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">Libur, tidak ada kegiatan</p>
    {/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    <div class="row">
      <button bind:this={addButton} disabled={busy} onclick={() => edit()}>Tambah kegiatan</button>
      {#key `${date} ${weekly}`}
        {#if blocks.length}<ConfirmButton label="Tandai libur" confirm="Ya, hapus {blocks.length} kegiatan" disabled={busy} onconfirm={() => save([])} />{/if}
        {#if own && !weekly}<ConfirmButton label="Kembali ke jadwal mingguan" confirm="Ya, hapus jadwal {shortDate}" disabled={busy} onconfirm={() => save(null)} />{/if}
      {/key}
      <button class="quiet" onclick={onclose}>Tutup</button>
    </div>
  {/if}
</div>

<style>
  fieldset { align-items: end; }
  .scope { gap: 8px; }
  li { flex-wrap: wrap; row-gap: 4px; }
  .items div { flex-basis: 130px; }
  /* Reversed, so "Batal" stays on the right where "Hapus" was. */
  .actions { flex-direction: row-reverse; gap: 2px; margin-left: auto; }
  .actions :global(button) { padding: 7px 10px; }
</style>
