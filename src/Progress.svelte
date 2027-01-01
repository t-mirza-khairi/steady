<script lang="ts">
  import { output, schedule, formatMinutes, formatPastDate, iso, hours, sessions, sum, categories, scores, formatDate, onTime, topics, runCommand, ICONS, COLORS, type Score } from "./data.svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import Records from "./Records.svelte";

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
  /** Added categories that no session or schedule uses, the only ones that can be deleted. */
  const unused = $derived.by(() => {
    if (!sessions.value || !schedule.value) return [];
    const used = [...sessions.value, ...Object.values(schedule.value.days).flat()].map((s) => s.category);
    return (categories.value ?? []).filter((k) => !ICONS[k] && !used.includes(k));
  });
  let categoryError = $state("");
  const time = (s: string) => new Date(s).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" });
  const KINDS: Record<string, string> = { "diagnostic 1": "Tes diagnostik 1", "diagnostic 2": "Tes diagnostik 2", quiz: "Kuis" };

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
      {#if categoryError}<p class="alert" role="alert">{categoryError}</p>{/if}
      {#each unused as k (k)}
        <div class="row"><span class="small muted">{k} belum pernah dipakai</span><DeleteButton name={k} label="Hapus kategori" command="delete_category" args={{ name: k }} onerror={(e) => (categoryError = e)} /></div>
      {/each}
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

  {#if sessions.error || sessions.value?.length}
    <section class="stack">
      <h2>Sesi belajar</h2>
      {#if sessions.error}<p class="alert" role="alert">{sessions.error}</p>{/if}
      <Records
        items={sessions.value ?? []} icon="timer" name={(s) => `${s.category}, ${formatPastDate(iso(new Date(s.start)))}`}
        toForm={({ category, minutes }) => ({ category, minutes })}
        update={(s, form) => ["update_session", { id: s.id, ...form }]} remove={(s) => ["delete_session", { id: s.id }]}
      >
        {#snippet row(s)}
          <div class="numeric">
            <p>{s.category}, {formatMinutes(s.minutes)}</p>
            <p class="small muted">{formatPastDate(iso(new Date(s.start)))}, {time(s.start)}–{time(s.end)}</p>
          </div>
        {/snippet}
        {#snippet fields(f, s)}
          <div class="two-columns">
            <label class="field"><span>Kategori</span><select bind:value={f.category}>{#each categories.value ?? [] as k (k)}<option>{k}</option>{/each}</select></label>
            <label class="field"><span>Menit belajar</span><input type="number" min="1" max={Math.ceil((Date.parse(s.end) - Date.parse(s.start)) / 60_000)} required bind:value={f.minutes} /></label>
          </div>
        {/snippet}
      </Records>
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
            {#each Object.entries(KINDS) as [value, name] (value)}<option {value}>{name}</option>{/each}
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
    {#if scores.value?.length}
      <details>
        <summary class="small">Semua skor ({scores.value.length})</summary>
        <Records
          items={scores.value.toReversed()} icon="chart" name={(s) => `${s.topic}, ${formatPastDate(s.date)}`}
          toForm={({ date, kind, topic, correct, total }) => ({ date, kind, topic, correct, total })}
          update={(s, score) => ["update_score", { id: s.id, score }]} remove={(s) => ["delete_score", { id: s.id }]}
        >
          {#snippet row(s)}
            <div class="numeric"><p>{s.topic}: {s.correct}/{s.total}</p><p class="small muted">{KINDS[s.kind]}, {formatPastDate(s.date)}</p></div>
          {/snippet}
          {#snippet fields(f)}
            <div class="two-columns">
              <label class="field"><span>Topik</span><input required pattern=".*\S.*" title="Tulis topiknya dulu" bind:value={f.topic} /></label>
              <label class="field"><span>Jenis</span><select bind:value={f.kind}>{#each Object.entries(KINDS) as [value, name] (value)}<option {value}>{name}</option>{/each}</select></label>
            </div>
            <div class="three-columns">
              <label class="field"><span>Tanggal</span><input type="date" required bind:value={f.date} /></label>
              <label class="field"><span>Benar</span><input type="number" min="0" max={f.total} required bind:value={f.correct} /></label>
              <label class="field"><span>Jumlah soal</span><input type="number" min="1" required bind:value={f.total} /></label>
            </div>
          {/snippet}
        </Records>
      </details>
    {/if}
  </section>
</div>

<style>
  summary { width: fit-content; color: var(--accent); cursor: pointer; }
  details[open] summary { margin-bottom: 12px; }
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
