<script lang="ts">
  import { output, review, today, hours, sum, formatDate, runCommand } from "./data.svelte";

  let form = $state({
    video: null as boolean | null,
    video_fix: "",
    commit: null as boolean | null,
    commit_summary: "",
    reports_on_time: null as number | null,
    reports_total: null as number | null,
    hours: null as number | null,
    block_overrides: null as number | null,
    procrastination: "",
    unclear_topics: "",
    next_change: "",
  });
  let minimum = $state<boolean>();
  let busy = $state(false);
  let error = $state("");

  const recorded = $derived(hours.value ? Math.round((sum(hours.value.at(-1)!.minutes) / 60) * 10) / 10 : null);

  async function save(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = await runCommand("save_review", { form: { ...form, minimum } });
    busy = false;
  }
</script>

{#snippet yesNo(key: "video" | "commit", title: string, note: string)}
  <fieldset class="row">
    <legend>{title} <span class="muted">({note})</span></legend>
    <label class="choice"><input type="radio" name={key} value={true} bind:group={form[key]} />Ada</label>
    <label class="choice"><input type="radio" name={key} value={false} bind:group={form[key]} />Tidak</label>
  </fieldset>
{/snippet}

<div class="stack">
  <header>
    <h1>Evaluasi minggu ini</h1>
    {#if today.value}<p class="muted">Disimpan ke minggu/{today.value.date}.md</p>{/if}
  </header>
  {#if review.error}<p class="alert" role="alert">{review.error}</p>{/if}
  {#if error}<p class="alert" role="alert">{error}</p>{/if}

  {#if review.value != null}
    <section class="card stack">
      <h2>Evaluasi {today.value ? formatDate(today.value.date) : "hari ini"} sudah tersimpan</h2>
      <pre>{review.value}</pre>
    </section>
  {:else if review.value === null}
    <form class="card stack" onsubmit={save}>
      <div class="two-columns">
        {@render yesNo("video", "Video latihan", `${output.value?.video ?? "?"} ditemukan minggu ini`)}
        <label class="field"><span>Satu hal yang diperbaiki</span><input bind:value={form.video_fix} /></label>
        {@render yesNo("commit", "Commit kode", `${output.value?.commit ?? "?"} ditemukan minggu ini`)}
        <label class="field"><span>Yang dibuat</span><input bind:value={form.commit_summary} /></label>
        <label class="field"><span>Laporan selesai H-2</span><input type="number" min="0" bind:value={form.reports_on_time} /></label>
        <label class="field"><span>Dari berapa laporan</span><input type="number" min="0" bind:value={form.reports_total} /></label>
        <label class="field"><span>Jam belajar kira-kira{recorded === null ? "" : ` (tercatat ${recorded.toLocaleString("id-ID")} jam)`}</span><input type="number" min="0" step="any" bind:value={form.hours} /></label>
        <label class="field"><span>Blokir aplikasi dibuka (kali)</span><input type="number" min="0" bind:value={form.block_overrides} /></label>
      </div>
      <label class="field"><span>Yang paling membuat menunda</span><input bind:value={form.procrastination} /></label>
      <label class="field"><span>Materi yang belum paham</span><input bind:value={form.unclear_topics} /></label>
      <label class="field"><span>Satu perubahan untuk minggu depan</span><input bind:value={form.next_change} /></label>
      <fieldset class="row">
        <legend>Minggu depan</legend>
        <label class="choice"><input type="radio" name="next-week" value={false} required bind:group={minimum} />Normal</label>
        <label class="choice"><input type="radio" name="next-week" value={true} required bind:group={minimum} />Minimum (sakit, UTS, atau UAS)</label>
      </fieldset>
      <div class="row">
        <button class="primary" disabled={busy}>Simpan evaluasi</button>
        <span class="small muted">Yang kosong dibiarkan kosong. Setelah disimpan tidak bisa diubah dari sini.</span>
      </div>
    </form>
  {/if}
</div>

<style>
  pre { margin: 0; font: inherit; white-space: pre-wrap; }
</style>
