<script lang="ts">
  import { output, review, today, hours, sum, formatDate, runCommand } from "./data.svelte";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  let answers = $state({
    video_fix: "",
    commit_summary: "",
    reports_on_time: null as number | null,
    reports_total: null as number | null,
    block_overrides: null as number | null,
    procrastination: "",
    unclear_topics: "",
    next_change: "",
  });
  let minimum = $state<boolean>();
  let error = $state("");

  const recorded = $derived(hours.value ? Math.round((sum(hours.value.at(-1)!.minutes) / 60) * 10) / 10 : null);
  /** Answers changed by hand. The others keep following the data, which can still change while this page is open. */
  let changed = $state<{ video?: boolean | null; commit?: boolean | null; hours?: number | null }>({});
  const form = $derived({
    ...answers,
    video: output.value ? output.value.video > 0 : null,
    commit: output.value ? output.value.commit > 0 : null,
    hours: recorded,
    ...changed,
  });
  const emptyCount = $derived(Object.values(form).filter((v) => v == null || (typeof v === "string" && !v.trim())).length);

  /** What the template holds where a question was not answered. */
  const EMPTY = /^(ada \/ tidak\. [^:]+:|_ dari _|_ kali)$/;
  /** Lines of the saved file as question and answer. The title line is left out, the page already has it. */
  const saved = $derived(
    (review.value ?? "")
      .split("\n")
      .filter((l) => l.trim() && !l.startsWith("# "))
      .map((l) => {
        const [, label, answer] = l.match(/^- ([^:]+):(.*)$/) ?? [];
        return label ? { label, answer: answer.trim().replace(EMPTY, "") } : { label: "", answer: l };
      }),
  );

  async function save() {
    error = await runCommand("save_review", { form: { ...form, minimum } });
  }
</script>

{#snippet yesNo(icon: IconName, key: "video" | "commit", title: string, note: string)}
  <span class="mark"><Icon name={icon} /></span>
  <fieldset>
    <legend>{title} <span>({note})</span></legend>
    <div class="row">
      {#each [["Ada", true], ["Tidak", false], ["Tidak diisi", null]] as const as [label, value] (label)}
        <label class="choice"><input type="radio" name={key} checked={form[key] === value} onchange={() => (changed[key] = value)} />{label}</label>
      {/each}
    </div>
  </fieldset>
{/snippet}

<div class="page">
  <header>
    <h1>Evaluasi minggu ini</h1>
    {#if today.value}<p class="muted">{review.value == null ? "Disimpan ke" : "Tersimpan di"} minggu/{today.value.date}.md</p>{/if}
  </header>
  {#if review.error}<p class="alert" role="alert">{review.error}</p>{/if}

  {#if review.value != null}
    <section class="stack">
      <div class="row">
        <span class="mark reached"><Icon name="check" /></span>
        <h2>Evaluasi {today.value ? formatDate(today.value.date) : "hari ini"} sudah tersimpan</h2>
      </div>
      <dl>
        {#each saved as { label, answer }, i (i)}
          <div>
            {#if label}<dt class="muted">{label}</dt>{/if}
            <dd class={{ wide: !label, muted: !answer }}>{answer || "Tidak diisi"}</dd>
          </div>
        {/each}
      </dl>
    </section>
  {:else if review.value === null}
    <form class="page">
      <section class="stack">
        <h2>Hasil</h2>
        <div class="item">
          {@render yesNo("video", "video", "Video latihan", `${output.value?.video ?? "?"} ditemukan minggu ini`)}
          <label class="field"><span>Satu hal yang diperbaiki</span><input bind:value={answers.video_fix} /></label>
        </div>
        <div class="item">
          {@render yesNo("terminal", "commit", "Commit kode", `${output.value?.commit ?? "?"} ditemukan minggu ini`)}
          <label class="field"><span>Yang dibuat</span><input bind:value={answers.commit_summary} /></label>
        </div>
        <div class="item">
          <span class="mark"><Icon name="file" /></span>
          <label class="field"><span>Laporan selesai H-2</span><input type="number" min="0" bind:value={answers.reports_on_time} /></label>
          <label class="field"><span>Dari berapa laporan</span><input type="number" min="0" bind:value={answers.reports_total} /></label>
        </div>
        <div class="item">
          <span class="mark"><Icon name="timer" /></span>
          <label class="field"><span>Jam belajar kira-kira{recorded === null ? "" : ` (tercatat ${recorded.toLocaleString("id-ID")} jam)`}</span><input type="number" min="0" step="any" bind:value={() => form.hours, (v) => (changed.hours = v)} /></label>
          <label class="field"><span>Blokir aplikasi dibuka (kali)</span><input type="number" min="0" bind:value={answers.block_overrides} /></label>
        </div>
      </section>

      <section class="stack">
        <h2>Kendala</h2>
        <label class="field"><span>Yang paling membuat menunda</span><input bind:value={answers.procrastination} /></label>
        <label class="field"><span>Materi yang belum paham</span><input bind:value={answers.unclear_topics} /></label>
      </section>

      <section class="stack">
        <h2>Minggu depan</h2>
        <label class="field"><span>Satu perubahan untuk minggu depan</span><input bind:value={answers.next_change} /></label>
        <fieldset>
          <legend>Target minggu depan (wajib dipilih)</legend>
          <div class="row">
            <label class="choice"><input type="radio" name="next-week" value={false} required bind:group={minimum} />Normal</label>
            <label class="choice"><input type="radio" name="next-week" value={true} required bind:group={minimum} />Minimum (sakit, UTS, atau UAS)</label>
          </div>
        </fieldset>
      </section>

      <div class="stack">
        {#if error}<p class="alert" role="alert">{error}</p>{/if}
        <p class="small muted" id="review-final">Setelah disimpan, evaluasi tidak bisa diubah dari aplikasi.</p>
        <div class="row" role="group" aria-labelledby="review-final">
          <ConfirmButton primary label="Simpan evaluasi" confirm="Ya, simpan{emptyCount ? ` dengan ${emptyCount} kolom kosong` : ""}" onconfirm={save} />
        </div>
      </div>
    </form>
  {/if}
</div>

<style>
  .item { display: grid; grid-template-columns: 40px 1fr 1fr; gap: 14px; align-items: end; }

  dl { margin: 0; }
  dl div { display: grid; grid-template-columns: 2fr 3fr; gap: 20px; padding: 10px 0; border-bottom: 1px solid var(--border); }
  dl div:last-child { border-bottom: 0; }
  dd { margin: 0; min-width: 0; overflow-wrap: anywhere; }
  dd::first-letter { text-transform: uppercase; }
  dd.wide { grid-column: 1 / -1; }
</style>
