<script lang="ts">
  import { output, formatMinutes, iso, hours, sum, categories, scores, formatDate, onTime, topics, runCommand, ICONS, COLORS, type Score } from "./data.svelte";
  import Icon, { type IconName } from "./Icon.svelte";

  const current = $derived(hours.value?.at(-1));
  const peak = $derived(1.05 * Math.max(60, ...(hours.value ?? []).flatMap((m) => [sum(m.minutes), sum(m.target)])));
  // The chart always has eight places, so the weeks still to come keep their date.
  const upcoming = $derived.by(() => {
    if (!current) return [];
    const monday = new Date(`${current.monday}T00:00`);
    return Array.from({ length: 8 - hours.value!.length }, (_, i) =>
      iso(new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + 7 * (i + 1))),
    );
  });
  const percent = (a: number, b: number) => (b ? Math.min(100, (a / b) * 100) : a ? 100 : 0);

  const latest = (kind: string, t: string) => scores.value?.findLast((s) => s.kind === kind && s.topic === t);
  const quizzes = $derived.by(() => {
    const byTopic: Record<string, Score[]> = {};
    for (const s of scores.value ?? []) if (s.kind === "quiz") (byTopic[s.topic] ??= []).push(s);
    return Object.entries(byTopic);
  });

  let kind = $state("diagnostic 1");
  let correct = $state<Record<string, number | null>>({});
  let quizForm = $state<{ topic: string; correct: number | null; total: number }>({ topic: "", correct: null, total: 10 });
  let open = $state(false);
  let busy = $state(false);
  let error = $state("");

  async function save(e: SubmitEvent) {
    e.preventDefault();
    const base = { date: iso(new Date()), kind };
    const entries =
      kind === "quiz"
        ? [{ ...base, ...quizForm, topic: quizForm.topic.trim() }]
        : (topics.value ?? [])
            .filter((t) => correct[t.name] != null)
            .map((t) => ({ ...base, topic: t.name, correct: correct[t.name], total: t.total }));
    busy = true;
    error = await runCommand("add_scores", { scores: entries });
    busy = false;
    if (error) return;
    correct = {};
    quizForm = { topic: "", correct: null, total: 10 };
    open = false;
  }
</script>

{#snippet scoreText(s: Score | undefined)}
  {#if s}{s.correct}/{s.total}{:else}<span class="muted">belum</span>{/if}
{/snippet}

{#snippet result(icon: IconName, name: string, value: string, note: string, reached = false)}
  <li>
    <span class={["mark", { reached }]}><Icon name={reached ? "check" : icon} /></span>
    <div>
      <p class="small muted">{name}</p>
      <p class="figure numeric">{value}</p>
      <p class="small muted">{note}</p>
    </div>
  </li>
{/snippet}

<div class="page">
  <header>
    <h1>Progres</h1>
    <p class="muted">Jam belajar, hasil, dan skor dibandingkan dengan target</p>
  </header>

  <section class="stack">
    <h2>Jam belajar minggu ini</h2>
    {#if hours.error}
      <p class="alert" role="alert">{hours.error}</p>
    {:else if categories.error}
      <p class="alert" role="alert">{categories.error}</p>
    {:else if current}
      <p class="figure numeric">{formatMinutes(sum(current.minutes))} <span class="muted">dari target {formatMinutes(sum(current.target))}</span></p>
      <ul class="categories">
        {#each categories.value ?? [] as k (k)}
          {const m = $derived(current.minutes[k] ?? 0)}
          {const t = $derived(current.target[k] ?? 0)}
          <li>
            <span class="mark" style:background="var(--{COLORS[k] ?? "track"})" style:color={k === "Rust" ? "var(--white)" : COLORS[k] ? "var(--ink)" : "var(--text)"}><Icon name={ICONS[k] ?? "clipboard"} size={16} /></span>
            <span>{k}</span>
            {#if t}<div class="track"><div style:width="{percent(m, t)}%"></div></div>{:else}<span class="small muted">Tidak ada target minggu ini</span>{/if}
            <span class="numeric amount">{formatMinutes(m)}{#if t}<span class="muted">{` / ${formatMinutes(t)}`}</span>{/if}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  {#if hours.value}
    <section class="stack">
      <div class="row between">
        <h2>Tren per minggu</h2>
        <span class="small muted row"><i class="target-line"></i>Target minggu itu</span>
      </div>
      <div class="trend">
        {#each hours.value as m (m.monday)}
          {const total = $derived(sum(m.minutes))}
          {const target = $derived(sum(m.target))}
          {const details = $derived((categories.value ?? []).filter((k) => m.minutes[k]).map((k) => `${k} ${formatMinutes(m.minutes[k])}`).join(", "))}
          {const label = $derived(`Minggu ${formatDate(m.monday)}: ${formatMinutes(total)} dari ${formatMinutes(target)}${details ? ` (${details})` : ""}`)}
          <div class={["week", { current: m === current }]} role="img" aria-label={label} title={label}>
            <div class="column">
              <div class="bar" style:height="{(total / peak) * 100}%"></div>
              <i class="target-line" style:bottom="{(target / peak) * 100}%"></i>
            </div>
            <div class="small">
              <p class="numeric">{(total / 60).toLocaleString("id-ID", { maximumFractionDigits: 1 })} jam</p>
              <p class="date">{formatDate(m.monday)}</p>
            </div>
          </div>
        {/each}
        {#each upcoming as monday (monday)}
          <div class="week" aria-hidden="true"><div class="column"></div><div class="small"><p>–</p><p class="date">{formatDate(monday)}</p></div></div>
        {/each}
      </div>
    </section>
  {/if}

  <section class="stack">
    <h2>Hasil</h2>
    {#each [onTime.error, output.error].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}
    <ul class="results">
      {#if onTime.value}
        {const { on_time, total, undated } = $derived(onTime.value)}
        {@render result(
          "clipboard",
          "Tugas selesai H-2",
          total ? `${Math.round((on_time / total) * 100)}%` : "–",
          (total ? `${on_time} dari ${total} tugas` : "Belum ada tugas yang bisa dinilai") + (undated ? `. ${undated} tidak dihitung, tanpa tanggal selesai` : ""),
        )}
      {/if}
      {#if output.value}
        {@render result("video", "Video latihan", String(output.value.video), "target 1 minggu ini", output.value.video > 0)}
        {@render result("terminal", "Commit Rust", String(output.value.commit), "target 1 minggu ini", output.value.commit > 0)}
      {/if}
    </ul>
  </section>

  <section class="stack">
    <div class="row between">
      <h2>Skor per topik</h2>
      {#if !open}<button disabled={!!scores.error} onclick={() => (open = true)}>Tambah skor</button>{/if}
    </div>
    {#each [scores.error, topics.error, error].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}

    {#if open}
      <form class="panel-form stack" onsubmit={save}>
        <label class="field"><span>Jenis</span>
          <select bind:value={kind}>
            <option value="diagnostic 1">Tes diagnostik 1</option>
            <option value="diagnostic 2">Tes diagnostik 2</option>
            <option value="quiz">Kuis</option>
          </select>
        </label>
        {#if kind === "quiz"}
          <div class="three-columns">
            <label class="field"><span>Topik atau mata kuliah</span><input required bind:value={quizForm.topic} /></label>
            <label class="field"><span>Benar</span><input type="number" min="0" max={quizForm.total} required bind:value={quizForm.correct} /></label>
            <label class="field"><span>Jumlah soal</span><input type="number" min="1" required bind:value={quizForm.total} /></label>
          </div>
        {:else}
          <div class="three-columns">
            {#each topics.value ?? [] as t (t.name)}
              <label class="field"><span>{t.name} (dari {t.total})</span><input type="number" min="0" max={t.total} bind:value={correct[t.name]} /></label>
            {/each}
          </div>
        {/if}
        <div class="row">
          <button class="primary" disabled={busy}>Simpan skor</button>
          <button type="button" onclick={() => (open = false)}>Batal</button>
        </div>
      </form>
    {/if}

    {#if scores.value && topics.value}
      <table>
        <thead><tr><th>Diagnostik</th><th>Tes 1</th><th>Tes 2</th><th>Catatan</th></tr></thead>
        <tbody>
          {#each topics.value as t (t.name)}
            {const first = $derived(latest("diagnostic 1", t.name))}
            {const second = $derived(latest("diagnostic 2", t.name))}
            {const newest = $derived(second ?? first)}
            <tr>
              <td>{t.name}</td><td class="numeric">{@render scoreText(first)}</td><td class="numeric">{@render scoreText(second)}</td>
              <td class="danger">{newest && newest.total - newest.correct >= 2 ? "Perlu diulang" : ""}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if quizzes.length}
      <table>
        <thead><tr><th>Kuis</th><th>Terbaru</th><th>Rata-rata</th><th>Jumlah kuis</th></tr></thead>
        <tbody>
          {#each quizzes as [t, s] (t)}
            <tr>
              <td>{t}</td><td class="numeric">{@render scoreText(s.at(-1))}</td>
              <td class="numeric">{Math.round((s.reduce((a, x) => a + x.correct / x.total, 0) / s.length) * 100)}%</td>
              <td class="numeric">{s.length}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if scores.value}
      <p class="muted small">Belum ada skor kuis.</p>
    {/if}
  </section>
</div>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  .figure { font-size: 26px; font-weight: 500; line-height: 1.3; }
  .figure .muted { font-size: 15px; font-weight: 400; }
  .categories { display: grid; grid-template-columns: auto auto 1fr auto; gap: 10px 14px; }
  .categories li { display: grid; grid-column: 1 / -1; grid-template-columns: subgrid; align-items: center; }
  .categories .mark { width: 32px; height: 32px; border: 0; }
  .amount { text-align: right; }

  .trend { display: grid; grid-template-columns: repeat(8, 1fr); }
  .week { display: grid; gap: 6px; text-align: center; white-space: nowrap; }
  .column { position: relative; height: 140px; border-bottom: 1px solid var(--field-border); }
  .column > * { position: absolute; left: 50%; translate: -50%; }
  .bar { bottom: 0; width: 36px; border-radius: 6px 6px 0 0; background: var(--leaf); }
  .current .bar { background: var(--accent); }
  .current .small p { color: var(--accent); font-weight: 600; }
  .week[aria-hidden] .small { color: var(--muted); }
  .target-line { display: inline-block; width: 20px; border-top: 2px solid var(--text); }
  .column .target-line { width: 52px; }
  .date { color: var(--muted); }

  .results { display: grid; grid-template-columns: repeat(3, 1fr); gap: 20px; }
  .results:empty { display: none; }
  .results li { display: flex; gap: 14px; }
  .results .mark { margin-top: 2px; }
  .three-columns { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
  /* Both score tables share these widths, so their columns line up. */
  table { table-layout: fixed; }
  th:first-child { width: 40%; }
  table + table, table + p { margin-top: 12px; }
</style>
