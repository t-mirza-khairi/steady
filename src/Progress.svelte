<script lang="ts">
  import { output, formatMinutes, iso, hours, sum, CATEGORIES, scores, formatDate, onTime, topics, runCommand, type Score } from "./data.svelte";
  import Icon from "./Icon.svelte";

  const current = $derived(hours.value?.at(-1));
  const peak = $derived(Math.max(60, ...(hours.value ?? []).flatMap((m) => [sum(m.minutes), sum(m.target)])));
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

<div class="stack">
  <h1>Progres</h1>

  <section class="card stack">
    <h2><Icon name="timer" size={22} />Jam belajar minggu ini</h2>
    {#if hours.error}
      <p class="alert" role="alert">{hours.error}</p>
    {:else if current}
      <p class="figure numeric">{formatMinutes(sum(current.minutes))} <span class="muted">dari target {formatMinutes(sum(current.target))}</span></p>
      <div class="category">
        {#each CATEGORIES as k (k)}
          {const m = $derived(current.minutes[k] ?? 0)}
          {const t = $derived(current.target[k] ?? 0)}
          <span>{k}</span>
          <div class="track"><div style:width="{percent(m, t)}%"></div></div>
          <span class="numeric">{formatMinutes(m)} <span class="muted">{t ? `/ ${formatMinutes(t)}` : "tanpa target"}</span></span>
        {/each}
      </div>
    {/if}
  </section>

  {#if hours.value}
    <section class="card stack">
      <div class="row between">
        <h2><Icon name="chart" size={22} />Tren per minggu</h2>
        <span class="small muted row"><i class="target-line"></i> target minggu itu</span>
      </div>
      <div class="trend">
        {#each hours.value as m (m.monday)}
          {const total = $derived(sum(m.minutes))}
          {const details = $derived(CATEGORIES.filter((k) => m.minutes[k]).map((k) => `${k} ${formatMinutes(m.minutes[k])}`).join(", "))}
          <div class="week" title={`Minggu ${formatDate(m.monday)}: ${formatMinutes(total)} dari ${formatMinutes(sum(m.target))}${details ? ` (${details})` : ""}`}>
            <span class="small numeric">{(total / 60).toLocaleString("id-ID", { maximumFractionDigits: 1 })} jam</span>
            <div class="column">
              <div class="bar" style:height="{(total / peak) * 100}%"></div>
              <i class="target-line" style:bottom="{(sum(m.target) / peak) * 100}%"></i>
            </div>
            <span class="small muted">{formatDate(m.monday)}</span>
          </div>
        {/each}
      </div>
    </section>
  {/if}

  <section class="card summary">
    <div>
      <p class="muted small">Tugas selesai H-2</p>
      {#if onTime.value}
        <p class="figure numeric">{onTime.value.total ? `${Math.round((onTime.value.on_time / onTime.value.total) * 100)}%` : "–"}</p>
        <p class="small muted">
          {onTime.value.total ? `${onTime.value.on_time} dari ${onTime.value.total} tugas` : "Belum ada tugas yang bisa dinilai"}
          {#if onTime.value.undated}<br />{onTime.value.undated} tidak dihitung, tanpa tanggal selesai{/if}
        </p>
      {:else}<p class="alert">{onTime.error}</p>{/if}
    </div>
    {#if output.value}
      <div><p class="muted small">Video latihan minggu ini</p><p class="figure numeric">{output.value.video}</p><p class="small muted">target 1</p></div>
      <div><p class="muted small">Commit Rust minggu ini</p><p class="figure numeric">{output.value.commit}</p><p class="small muted">target 1</p></div>
    {:else if output.error}<p class="alert" role="alert">{output.error}</p>{/if}
  </section>

  <section class="card stack">
    <div class="row between">
      <h2><Icon name="clipboard" size={22} />Skor per topik</h2>
      {#if !open}<button disabled={!!scores.error} onclick={() => (open = true)}>Tambah skor</button>{/if}
    </div>
    {#each [scores.error, topics.error, error].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}

    {#if open}
      <form class="stack entry" onsubmit={save}>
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
        <thead><tr><th>Diagnostik</th><th>Tes 1</th><th>Tes 2</th><th></th></tr></thead>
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
  .figure { font-size: 24px; font-weight: 600; }
  .figure .muted { font-size: 15px; font-weight: 400; }
  .category { display: grid; grid-template-columns: auto 1fr auto; gap: 12px 16px; align-items: center; }
  .track { height: 10px; border-radius: 4px; background: var(--border); overflow: hidden; }
  .track div { height: 100%; border-radius: 4px; background: var(--accent); }
  .trend { display: grid; grid-template-columns: repeat(8, 1fr); gap: 12px; }
  .week { display: grid; gap: 4px; text-align: center; white-space: nowrap; }
  .column { height: 140px; position: relative; border-bottom: 1px solid var(--border); }
  .bar { position: absolute; bottom: 0; left: 50%; width: 24px; margin-left: -12px; border-radius: 4px 4px 0 0; background: var(--accent); }
  .target-line { display: inline-block; width: 20px; border-top: 2px solid var(--text); }
  .column .target-line { position: absolute; left: 50%; width: 40px; margin-left: -20px; }
  .summary { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; }
  .entry { border-bottom: 1px solid var(--border); padding-bottom: 16px; }
  .three-columns { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; align-items: end; }
</style>
