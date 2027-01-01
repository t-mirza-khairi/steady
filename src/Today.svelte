<script lang="ts">
  import { tick } from "svelte";
  import {
    todaysMinutes, formatMinutes, today, isUrgent, daysLeft, daysLeftText, formatDate, formatTime, minuteOfDay, assignments, clock, hours, onTime,
    output, sum, week, ICONS, COLORS, dueLabs, markedLabs, activeSession, runCommand, schedule, endOfDay, type Assignment, type Block,
  } from "./data.svelte";
  import English from "./English.svelte";
  import Icon from "./Icon.svelte";
  import Schedule from "./Schedule.svelte";

  let { openAssignments, startAssignment }: { openAssignments: () => void; startAssignment: (t: Assignment) => void } = $props();

  const h = $derived(today.value);
  const urgent = $derived((assignments.value ?? []).filter(isUrgent));
  // A comma list ending in ", dan" is one sentence, not separate criteria.
  const criteria = $derived((h?.blocks ?? []).flatMap(({ done_when: c }) => (!c ? [] : c.includes(", dan ") ? [c] : c.split(", "))));

  let markingLab = $state(false);
  let labError = $state("");
  async function markLab(folder: string, date: string, processed: boolean) {
    markingLab = true;
    labError = await runCommand("mark_lab", { folder, date, processed });
    markingLab = false;
  }
  async function unmarkLab(folder: string, date: string) {
    markingLab = true;
    labError = await runCommand("unmark_lab", { folder, date });
    markingLab = false;
  }

  let editing = $state(false);
  let editButton = $state<HTMLButtonElement>();
  async function closeEditor() {
    editing = false;
    await tick();
    editButton?.focus();
  }

  const total = (blocks: Block[]) => sum(blocks.map((b) => b.minutes));
  /** When a block starts, like "20.00", or "" without one. */
  const startOf = (b?: Block) => (b ? formatTime(minuteOfDay(b.start)) : "");
  /** Minutes from the day's first block to `minute`. */
  const offset = (blocks: Block[], minute: number) => (blocks.length ? minute - minuteOfDay(blocks[0].start) : 0);
  /** From the first block to the end of the last one, with the gaps between them. */
  const span = (blocks: Block[]) => offset(blocks, endOfDay(blocks));
  /** Block `i`'s part of its category's minutes: blocks of one category fill up in order, and the last one keeps the rest. */
  const spentOn = (blocks: Block[], i: number, minutes: number) => {
    const same = (b: Block) => b.category === blocks[i].category;
    const left = Math.max(0, minutes - total(blocks.slice(0, i).filter(same)));
    return blocks.slice(i + 1).some(same) ? Math.min(left, blocks[i].minutes) : left;
  };
  /** "1j 30m", for the narrow columns in the day bars. */
  const shortMinutes = (n: number) => formatMinutes(n).replace(" jam", "j").replace(" mnt", "m");
  const percent = (a: number, b: number) => (b ? Math.min(100, Math.round((a / b) * 100)) : null);

  const days = $derived(week.value ?? []);
  const todayIndex = $derived(days.findIndex((d) => d.date === h?.date));
  // Yesterday, today and tomorrow, or the nearest three days at either end of the week.
  const near = $derived(days.slice(Math.min(4, Math.max(0, todayIndex - 1))).slice(0, 3));

  // The chart counts hours from the start of each day's session, so evenings and Sunday morning share one scale.
  const chartHours = $derived(Math.max(2, Math.ceil(Math.max(0, ...days.map((d) => span(d.blocks))) / 60)));
  let laneWidth = $state(0);
  /** The block's name, or its first word, if it fits. The width is an estimate for 12px text plus the tag's padding. */
  const label = (b: { name: string; minutes: number }) => {
    const width = (b.minutes / 60 / chartHours) * laneWidth;
    return [b.name, b.name.split(" ")[0]].find((n) => n.length * 6 + ((n.match(/m/gi)?.length ?? 0) - (n.match(/[ijl]/g)?.length ?? 0)) * 3 + 19 <= width);
  };
  const elapsed = $derived(h?.start ? new Date(clock.now).getHours() * 60 + new Date(clock.now).getMinutes() - minuteOfDay(h.start) : -1);

  const current = $derived(hours.value?.at(-1));
  const stats = $derived([
    { name: "Jam belajar", color: "accent", value: current ? percent(sum(current.minutes), sum(current.target)) : null },
    { name: "Tugas selesai H-2", color: "leaf", value: onTime.value ? percent(onTime.value.on_time, onTime.value.total) : null },
    { name: "Video dan commit", color: "lime", value: output.value ? (Number(output.value.video > 0) + Number(output.value.commit > 0)) * 50 : null },
  ]);
</script>

<div class="page">
  <header>
    <h1>{h ? (h.minimum ? "Minggu minimum" : h.focus) : "Hari ini"}</h1>
    {#if h}<p class="muted">{h.day_off ? "Hari ini tidak ada jadwal belajar" : "Fokus belajar hari ini"}</p>{/if}
    {#if today.error}<p class="alert" role="alert">{today.error}</p>{/if}
  </header>

  {#if dueLabs.error || labError || dueLabs.value?.length || markedLabs.value?.length}
    <section class="panel-form stack" aria-label="Data praktikum">
      {#each [dueLabs.error, labError].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}
      <ul class="items">
        {#each dueLabs.value ?? [] as l (l.folder)}
          {const late = $derived(-daysLeft(l.date))}
          <li>
            <span class="mark"><Icon name="flask" /></span>
            <div>
              <p>{late > 0 ? "Data belum diolah" : "Olah datanya malam ini"}: {l.name}</p>
              <p class={["small", late > 0 ? "danger" : "muted"]}>{late > 0 ? `Lab ${formatDate(l.date, { weekday: "long" })}, ${late} hari lalu` : "Lab hari ini"}</p>
            </div>
            <span class="row">
              <button class="primary" disabled={markingLab} aria-label="Sudah diolah: {l.name}" onclick={() => markLab(l.folder, l.date, true)}>Sudah diolah</button>
              <button class="quiet" disabled={markingLab} aria-label="Tidak ada lab: {l.name}" onclick={() => markLab(l.folder, l.date, false)}>Tidak ada lab</button>
            </span>
          </li>
        {/each}
        {#each markedLabs.value ?? [] as l (`${l.folder} ${l.date}`)}
          <li>
            <span class="mark reached"><Icon name="check" /></span>
            <div>
              <p>{l.processed ? "Data sudah diolah" : "Tidak ada lab"}: {l.name}</p>
              <p class="small muted">Lab {formatDate(l.date, { weekday: "long", day: "numeric", month: "short" })}</p>
            </div>
            <button class="quiet" disabled={markingLab} aria-label="Batalkan tanda: {l.name}" onclick={() => unmarkLab(l.folder, l.date)}>Batalkan</button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  <div class="columns top">
    <section class="days" aria-label="Belajar per hari">
      {#if week.error}<p class="alert" role="alert">{week.error}</p>{/if}
      {#each near as d (d.date)}
        {const target = $derived(total(d.blocks))}
        {const done = $derived(percent(d.minutes, target))}
        {const when = $derived(d.date === h?.date ? "today" : d.date < (h?.date ?? "") ? "past" : "next")}
        <article class={["day", when]}>
          <p class="date"><span>{formatDate(d.date, { weekday: "short" })}</span><strong class="numeric">{formatDate(d.date, { day: "numeric" })}</strong></p>
          <div class="what">
            <p class="name" title={d.blocks.map((b) => b.name).join(", ")}>{d.blocks.map((b) => b.name).join(", ") || (h?.minimum ? "Minggu minimum" : "Tanpa jadwal")}</p>
            {#if done !== null && when !== "next"}
              <p class="done">
                <svg width="56" height="12" viewBox="0 0 56 12" aria-hidden="true">
                  <path d="M2 8c9 0 10-5 19-5s11 6 20 6 8-3 13-3" /><path d="M2 8c9 0 10-5 19-5s11 6 20 6 8-3 13-3" pathLength="100" stroke-dasharray="{done} 200" class={{ none: !done }} />
                </svg>
                <span class="percent numeric">{done}%</span>
              </p>
            {/if}
          </div>
          <dl class="numeric">
            {#if when === "next"}
              <div><dt>Mulai</dt><dd>{startOf(d.blocks[0]) || "–"}</dd></div>
            {:else}
              <div><dt>Belajar</dt><dd>{shortMinutes(d.minutes)}</dd></div>
            {/if}
            <div><dt>Target</dt><dd>{target ? shortMinutes(target) : "–"}</dd></div>
          </dl>
        </article>
      {/each}
    </section>

    <section class="stats">
      <h2>Statistik</h2>
      <svg width="104" height="104" viewBox="0 0 104 104" aria-hidden="true">
        <circle cx="52" cy="52" r="28" fill="var(--lime)" />
        <g fill="none" stroke-width="4" transform="rotate(-90 52 52)">
          {#each stats as s, i (s.name)}
            <circle cx="52" cy="52" r="48" pathLength="300" stroke="var(--track)" stroke-dasharray="95 205" stroke-dashoffset={-100 * i} />
            {#if s.value}<circle cx="52" cy="52" r="48" pathLength="300" stroke="var(--{s.color})" stroke-dasharray="{s.value * 0.95} 300" stroke-dashoffset={-100 * i} />{/if}
          {/each}
        </g>
        <path d="M43 52l-7 9v9l8-5zM61 52l7 9v9l-8-5z" fill="#01575c" />
        <path d="M52 24c9 8 11 19 11 28 0 6-2 11-4 15H45c-2-4-4-9-4-15 0-9 2-20 11-28z" fill="#5bb989" /><path d="M52 24c9 8 11 19 11 28 0 6-2 11-4 15h-7z" fill="#2f8f69" />
        <path d="M52 24c3.5 3 6 6.5 7.7 10.5H44.3C46 30.5 48.5 27 52 24z" fill="#01575c" /><circle cx="52" cy="45" r="5" fill="#fff" stroke="#01575c" stroke-width="2.5" />
        <path d="M47 67h10l-5 13z" fill="#f0a35c" />
      </svg>
      {#each [hours.error, onTime.error, output.error].filter(Boolean) as e, i (i)}<p class="alert small" role="alert">{e}</p>{/each}
      <ul>
        {#each stats as s (s.name)}
          <li>
            <span class="muted small">{s.name}</span><strong class="numeric small">{s.value === null ? "belum ada" : `${s.value}%`}</strong>
            <div class="track"><div style:width="{s.value ?? 0}%" style:background="var(--{s.color})"></div></div>
          </li>
        {/each}
      </ul>
    </section>
  </div>

  {#if urgent.length}
    <section class="stack urgent">
      <div class="row between">
        <h2>Tugas mendesak</h2>
        <button class="quiet" onclick={openAssignments}>Lihat semua tugas</button>
      </div>
      <ul class="items">
        {#each urgent as t (t.index)}
          <li>
            <span class="mark"><Icon name="bell" /></span>
            <div><p><strong>{t.name}</strong></p><p class="small muted">{t.course}{t.first_step ? ` · ${t.first_step}` : ""}</p></div>
            <span class={["small", daysLeft(t.personal_deadline) <= 0 ? "danger" : "muted"]}>{daysLeftText(t.personal_deadline)}</span>
            <button disabled={activeSession.value !== null} aria-label="Mulai: {t.name}" onclick={() => startAssignment(t)}>Mulai</button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  <div class="columns">
    <section class="stack">
      <div class="row between">
        <h2>Jadwal minggu ini</h2>
        {#if schedule.value}<button class="quiet" aria-expanded={editing} bind:this={editButton} onclick={() => (editing ? closeEditor() : (editing = true))}>Ubah jadwal</button>{/if}
      </div>
      {#if h?.minimum}<p class="muted">Minggu minimum tidak memakai jadwal. Perubahan di sini berlaku untuk minggu lain.</p>{/if}
      {#if days.some((d) => d.blocks.length)}
        <div class="chart" style:--hours={chartHours}>
          <div class="axis numeric" aria-hidden="true" bind:clientWidth={laneWidth}>
            {#each { length: chartHours + 1 }, i (i)}<span style:left="{(i / chartHours) * 100}%">{i ? `${i} jam` : "Mulai"}</span>{/each}
          </div>
          <ul>
            {#each days as d, row (d.date)}
              <li class={{ current: d.date === h?.date }}>
                <span class="weekday">{formatDate(d.date, { weekday: "short" })} <span class="numeric">{startOf(d.blocks[0])}</span></span>
                <div class="lane">
                  {const now = $derived(d.date === h?.date && elapsed >= 0 && elapsed <= span(d.blocks) ? `${(elapsed / 60 / chartHours) * 100}%` : "")}
                  <!-- The stem sits behind the blocks and runs down to the last row. -->
                  {#if now}<i class="stem" style:left={now} style:height="{(days.length - row) * 100}%"></i>{/if}
                  {#each d.blocks as b, i (i)}
                    {const details = $derived(`${b.name}, ${startOf(b)}, ${formatMinutes(b.minutes)}`)}
                    <span
                      class={["block", { icon: !label(b) }]} role="img" aria-label={details} title={details} style:background="var(--{COLORS[b.category ?? ""] ?? "track"})" style:color={b.category === "Rust" ? "var(--white)" : b.category ? "var(--ink)" : "var(--text)"}
                      style:left="{(offset(d.blocks, minuteOfDay(b.start)) / 60 / chartHours) * 100}%" style:width="{(b.minutes / 60 / chartHours) * 100}%">
                      {#if label(b)}{label(b)}{:else}<Icon name={ICONS[b.category ?? ""] ?? "clipboard"} size={14} />{/if}
                    </span>
                  {/each}
                  {#if now}<i class="now" title="Sekarang" style:left={now}></i>{/if}
                </div>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
      {#if editing}<Schedule onclose={closeEditor} />{/if}
      {#if schedule.value}<p class="small muted">Jadwal disimpan di Steady. Mengedit README.md atau rencana-persiapan.md tidak mengubahnya lagi.</p>{/if}
    </section>

    <div class="lists">
      {#if h && (h.minimum || h.blocks.length > 0)}
        <section class="stack">
          <h2>Rencana hari ini</h2>
          {#if h.minimum}
            <ul class="plain">{#each h.minimum as m, i (i)}<li>{m}</li>{/each}</ul>
          {:else}
            <ul class="items">
              {#each h.blocks as b, i (i)}
                {const spent = $derived(b.category && todaysMinutes.value ? spentOn(h.blocks, i, todaysMinutes.value[b.category] ?? 0) : null)}
                {const reached = $derived(spent !== null && spent >= b.minutes)}
                <li>
                  <span class={["mark", { reached }]}><Icon name={reached ? "check" : (ICONS[b.category ?? ""] ?? "clipboard")} /></span>
                  <div><p>{b.name}</p><p class="small muted numeric">{reached ? "Tercapai, " : ""}{spent === null ? "" : `${formatMinutes(spent)}${reached ? "" : " dari "}`}{reached ? "" : formatMinutes(b.minutes)}</p></div>
                  <span class="small muted numeric">{startOf(b)}</span>
                </li>
              {/each}
            </ul>
            {#if todaysMinutes.error}<p class="alert" role="alert">{todaysMinutes.error}</p>{/if}
            {#if criteria.length}
              <div class="small">
                <p class="muted">Selesai kalau:</p>
                <ul class="plain">{#each criteria as c, i (i)}<li>{c}</li>{/each}</ul>
              </div>
            {/if}
          {/if}
        </section>
      {/if}

      <English />

      {#if !urgent.length}
        <section class="stack">
          <h2>Tugas mendesak</h2>
          {#if assignments.error}
            <p class="alert" role="alert">{assignments.error}</p>
          {:else if assignments.value}
            <ul class="items">
              <li>
                <span class="mark reached"><Icon name="check" /></span>
                <div><p>Semua aman</p><p class="small muted">Tidak ada deadline pribadi dalam 3 hari</p></div>
              </li>
            </ul>
          {/if}
          <button class="primary all" onclick={openAssignments}>Lihat semua tugas</button>
        </section>
      {/if}
    </div>
  </div>
</div>

<style>
  .page { container-type: inline-size; gap: 28px; }
  ul, dl, dd { margin: 0; padding: 0; list-style: none; }
  .columns { display: grid; grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); gap: 36px 40px; align-items: start; }
  .top { grid-template-columns: minmax(0, 1fr) 190px; gap: 36px; }

  .days { display: grid; gap: 12px; }
  .day { display: flex; align-items: center; gap: 16px; min-height: 80px; padding: 10px 16px 10px 10px; border-radius: 16px; color: var(--ink); }
  .past { background: var(--lime); }
  .today { background: var(--teal); color: var(--white); }
  .next { background: var(--leaf); }
  .date { flex: none; display: grid; place-content: center; justify-items: center; width: 58px; height: 60px; padding-right: 8px; border-radius: 10px 0 0 10px; background: var(--white); color: var(--ink); clip-path: var(--pointed); font-size: 13px; line-height: 1.3; }
  .date strong { font-size: 20px; }
  .what { flex: 1; min-width: 0; display: grid; gap: 4px; }
  .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; font-size: 14px; line-height: 1.3; }
  .done { display: flex; align-items: center; gap: 8px; }
  .done path { fill: none; stroke: currentColor; stroke-width: 2; opacity: 0.3; }
  .done path + path { opacity: 1; }
  .today .done path + path { stroke: var(--lime); }
  .done path.none { display: none; }
  .percent { padding: 1px 8px; border-radius: 999px; background: var(--white); color: var(--ink); font-size: 12px; font-weight: 500; }
  .day dl { flex: none; display: grid; grid-template-columns: 72px 72px; gap: 8px; }
  .day dt { font-size: 13px; }
  .day dd { font-size: 15px; font-weight: 600; white-space: nowrap; }

  .stats { display: grid; gap: 14px; justify-items: center; }
  .stats h2 { font-size: 18px; }
  .stats ul { width: 100%; display: grid; gap: 14px; }
  .stats li { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 5px; }
  .stats .track { width: 100%; }

  .chart { font-size: 12px; }
  .axis { position: relative; height: 24px; margin-left: 76px; color: var(--muted); }
  .axis span { position: absolute; translate: -50%; white-space: nowrap; }
  .axis span:last-child { translate: -100%; }
  .axis span:first-child { translate: 0; }
  .chart li { display: grid; grid-template-columns: 76px 1fr; align-items: center; height: 36px; color: var(--muted); }
  .chart .current { color: var(--accent); font-weight: 600; }
  .lane { position: relative; height: 100%; background: repeating-linear-gradient(90deg, var(--border) 0 1px, transparent 1px calc((100% - 1px) / var(--hours))); }
  .block { position: absolute; top: 4px; bottom: 4px; padding: 0 10px 0 9px; border-radius: 7px 0 0 7px; clip-path: var(--pointed); font-weight: 500; line-height: 28px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .block.icon { display: grid; place-items: center; padding: 0 8px 0 2px; }
  .block :global(svg) { display: block; }
  .stem { position: absolute; top: 0; width: 2px; margin-left: -1px; background: linear-gradient(var(--text), var(--border)); }
  .now { position: absolute; top: -5px; width: 12px; height: 12px; margin-left: -6px; border: 2px solid var(--bg); border-radius: 50%; background: var(--text); }

  .lists { display: grid; gap: 22px; }
  .columns .stack, .urgent { gap: 12px; }
  .items li > .small { flex: none; }
  .panel-form { padding: 16px 20px; }
  .panel-form .row { flex: none; }
  .plain { display: grid; gap: 6px; }
  .plain li { display: flex; gap: 10px; }
  .plain li::before { content: ""; flex: none; width: 5px; height: 5px; margin-top: 0.6em; border-radius: 50%; background: var(--muted); }
  .all { justify-self: center; padding: 9px 28px; box-shadow: 0 8px 18px rgb(1 87 92 / 20%); }

  @container (max-width: 640px) {
    .columns:not(.top) { grid-template-columns: minmax(0, 1fr); }
  }
  @container (max-width: 600px) {
    .top { grid-template-columns: minmax(0, 1fr); }
    .stats { grid-template-columns: auto 1fr; gap: 6px 28px; }
    .stats h2 { grid-column: 2; justify-self: start; }
    .stats > svg { grid-row: 1 / span 2; }
  }
</style>
