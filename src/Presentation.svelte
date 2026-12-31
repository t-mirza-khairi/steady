<script lang="ts">
  import { tick } from "svelte";
  import { presentations, formatClock, formatDate, runCommand, clock, today } from "./data.svelte";
  import Icon from "./Icon.svelte";
  import Records from "./Records.svelte";

  const TARGETS = [3, 5, 10];
  const OUTLINE = ["Masalah", "Ide utama", "Satu contoh", "Kesimpulan"];

  let topic = $state("");
  let fix = $state("");
  let chosenFocus = $state<string>();
  let chosenTarget = $state<number>();
  // shortcut: a running practice lives only in memory, store it like the study timer if quitting halfway ever loses one.
  let startedAt = $state<number>();
  let seconds = $state<number>();
  let busy = $state(false);
  let error = $state("");
  let stage = $state<HTMLElement>();

  const p = $derived(presentations.value);
  const last = $derived(p?.practices[0]);
  const focus = $derived(chosenFocus ?? p?.focus ?? "");
  const target = $derived(chosenTarget ?? last?.target_minutes ?? 3);
  const elapsed = $derived(seconds ?? (startedAt ? Math.max(0, Math.floor((clock.now - startedAt) / 1000)) : 0));
  const over = $derived(elapsed - target * 60);
  const short = (s: number) => formatClock(s).replace(/^00:/, "");
  const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

  /** Moves the keyboard to the next thing to do, because the control just used is gone. */
  const focusNext = async (selector: string) => {
    await tick();
    stage?.querySelector<HTMLElement>(selector)?.focus();
  };
  function start(e: SubmitEvent) {
    e.preventDefault();
    clock.now = startedAt = Date.now();
    focusNext("button");
  }
  function stop() {
    seconds = Math.max(1, Math.round((Date.now() - startedAt!) / 1000));
    focusNext("input");
  }
  function reset() {
    startedAt = seconds = undefined;
    fix = error = "";
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = await runCommand("add_presentation", { form: { topic, focus, target_minutes: target, seconds, fix } });
    busy = false;
    if (error) return;
    reset();
    topic = "";
    chosenFocus = chosenTarget = undefined;
  }
</script>

<div class="page">
  <header>
    <h1>Latihan presentasi</h1>
    <p class="muted">Jelaskan satu materi tanpa membaca, lalu perbaiki satu hal</p>
  </header>
  {#if presentations.error}<p class="alert" role="alert">{presentations.error}</p>{/if}

  {#if p}
    {#if !startedAt}
      <form class="panel-form stack" onsubmit={start}>
        <h2>Latihan baru</h2>
        <label class="field"><span>Materi yang dijelaskan</span><input required pattern=".*\S.*" title="Tulis materinya dulu" bind:value={topic} /></label>
        <fieldset>
          <legend>Durasi</legend>
          <div class="row">
            {#each TARGETS as t (t)}
              <label class="choice"><input type="radio" name="target" checked={target === t} onchange={() => (chosenTarget = t)} />{t} menit</label>
            {/each}
          </div>
        </fieldset>
        <fieldset>
          <legend>Fokus (minggu ini: {p.focus})</legend>
          <div class="row">
            {#each p.focuses as f (f)}
              <label class="choice"><input type="radio" name="focus" checked={focus === f} onchange={() => (chosenFocus = f)} />{capital(f)}</label>
            {/each}
          </div>
        </fieldset>
        {#if last}<p>Perbaiki kali ini: <strong>{last.fix}</strong></p>{/if}
        <div class="row"><button class="primary">Mulai latihan</button></div>
      </form>
    {:else}
      <section class="panel-form stack stage" bind:this={stage}>
        <div>
          <h2>{topic}</h2>
          <p class="muted">Fokus: {focus}</p>
        </div>
        <div>
          <p class="clock numeric" role="timer">{short(elapsed)}</p>
          <p class={["numeric", over > 0 ? "danger" : "muted"]}>
            {over > 0 ? `Lewat ${short(over)} dari ${target} menit` : seconds ? `Dari target ${target} menit` : `Sisa ${short(-over)}`}
          </p>
        </div>
        <div class="track"><div style:width="{Math.min(100, (elapsed / target / 60) * 100)}%"></div></div>
        {#if seconds}
          <form class="stack" onsubmit={save}>
            <label class="field"><span>Satu hal yang diperbaiki di latihan berikutnya</span><input required pattern=".*\S.*" title="Tulis satu hal dulu" bind:value={fix} /></label>
            {#if error}<p class="alert" role="alert">{error}</p>{/if}
            <div class="row">
              <button class="primary" disabled={busy}>Simpan latihan</button>
              <button type="button" class="quiet" disabled={busy} onclick={reset}>Buang latihan</button>
            </div>
          </form>
        {:else}
          <ol class="outline small">{#each OUTLINE as o (o)}<li>{o}</li>{/each}</ol>
          {#if last}<p>Perbaiki kali ini: <strong>{last.fix}</strong></p>{/if}
          <button class="primary" onclick={stop}>Selesai bicara</button>
        {/if}
      </section>
    {/if}

    <section class="stack">
      <h2>Riwayat latihan</h2>
      {#if p.practices.length}
        <Records
          items={p.practices} icon="mic" name={(r) => `${r.topic}, ${formatDate(r.date)}`}
          toForm={({ topic, focus, target_minutes, seconds, fix }) => ({ topic, focus, target_minutes, minutes: Math.floor(seconds / 60), seconds: seconds % 60, fix })}
          update={(r, { minutes, ...form }) => ["update_presentation", { id: r.id, form: { ...form, seconds: minutes * 60 + form.seconds } }]}
          remove={(r) => ["delete_presentation", { id: r.id }]}
        >
          {#snippet row(r)}
            <div>
              <p>{r.topic}</p>
              <p class="small muted">{capital(r.focus)}. Perbaiki: {r.fix}</p>
            </div>
            <div class="end small muted numeric">
              <p>{formatDate(r.date, { day: "numeric", month: "short", year: r.date.slice(0, 4) === today.value?.date.slice(0, 4) ? undefined : "numeric" })}</p>
              <p>{short(r.seconds)} dari {r.target_minutes} menit</p>
            </div>
          {/snippet}
          {#snippet fields(f)}
            <label class="field"><span>Materi yang dijelaskan</span><input required pattern=".*\S.*" title="Tulis materinya dulu" bind:value={f.topic} /></label>
            <div class="two-columns">
              <label class="field"><span>Fokus</span><select bind:value={f.focus}>{#each p.focuses as x (x)}<option value={x}>{capital(x)}</option>{/each}</select></label>
              <label class="field"><span>Target</span><select bind:value={f.target_minutes}>{#each TARGETS as t (t)}<option value={t}>{t} menit</option>{/each}</select></label>
              <label class="field"><span>Lama bicara, menit</span><input type="number" min="0" required bind:value={f.minutes} /></label>
              <label class="field"><span>Lama bicara, detik</span><input type="number" min="0" max="59" required bind:value={f.seconds} /></label>
            </div>
            <label class="field"><span>Satu hal yang diperbaiki</span><input required pattern=".*\S.*" title="Tulis satu hal dulu" bind:value={f.fix} /></label>
          {/snippet}
        </Records>
      {:else}
        <ul class="items">
          <li>
            <span class="mark"><Icon name="mic" /></span>
            <div><p>Belum ada latihan</p><p class="small muted">Latihan yang disimpan muncul di sini</p></div>
          </li>
        </ul>
      {/if}
    </section>
  {/if}
</div>

<style>
  .stage { gap: 22px; justify-items: center; padding: 32px 24px; text-align: center; }
  .stage > div, .stage form { width: 100%; }
  .stage .track { max-width: 420px; }
  .stage form { max-width: 520px; text-align: left; }
  .stage h2 { overflow-wrap: anywhere; }
  .clock { font-size: 64px; font-weight: 500; line-height: 1.1; }
  .outline { display: flex; flex-wrap: wrap; justify-content: center; gap: 6px 26px; margin: 0; padding: 0 0 0 18px; }
  .outline li::marker { color: var(--muted); }
  .end { flex: none; text-align: right; }
</style>
