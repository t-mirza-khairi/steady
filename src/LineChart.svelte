<script lang="ts">
  import { formatPastDate } from "./data.svelte";

  type Point = { date: string; value: number; note?: string };
  /** One value over time. `points` are oldest first, one per date. */
  let { label, points, format }: { label: string; points: Point[]; format: (n: number) => string } = $props();

  const HEIGHT = 190;
  const [TOP, BOTTOM, LEFT, RIGHT] = [12, HEIGHT - 28, 52, 72];
  let width = $state(0);
  let active = $state<number>();

  const scale = $derived.by(() => {
    const values = points.map((p) => p.value);
    const [min, max] = [Math.min(...values), Math.max(...values)];
    // Steps of at least 1, so tiny changes do not look dramatic.
    const rough = Math.max(1, (max - min) / 3);
    const power = 10 ** Math.floor(Math.log10(rough));
    const step = [1, 2, 2.5, 5, 10].map((n) => n * power).find((n) => n >= rough)!;
    let low = Math.floor(min / step) * step;
    let high = Math.ceil(max / step) * step;
    if (high === low) [low, high] = [Math.max(0, low - step), high + step];
    return { low, high, ticks: Array.from({ length: Math.round((high - low) / step) + 1 }, (_, i) => low + i * step) };
  });
  const y = (v: number) => BOTTOM - ((v - scale.low) / (scale.high - scale.low)) * (BOTTOM - TOP);
  const time = (s: string) => Date.parse(s);
  // Distances follow the calendar, so a missed week shows as a gap in the dots.
  const dots = $derived.by(() => {
    const [first, last] = [time(points[0].date), time(points[points.length - 1].date)];
    return points.map((p) => ({ ...p, x: LEFT + ((time(p.date) - first) / (last - first || 1)) * (width - LEFT - RIGHT), y: y(p.value) }));
  });
  const end = $derived(dots[dots.length - 1]);
  const shown = $derived(active === undefined ? undefined : dots[active]);

  function point(e: PointerEvent & { currentTarget: SVGSVGElement }) {
    const x = e.clientX - e.currentTarget.getBoundingClientRect().left;
    active = dots.reduce((best, d, i) => (Math.abs(d.x - x) < Math.abs(dots[best].x - x) ? i : best), 0);
  }
</script>

{#if points.length < 2}
  <p class="small muted">Grafik muncul setelah ada catatan di dua tanggal</p>
{:else}
  <div class="chart numeric" bind:clientWidth={width}>
    {#if width}
      <!-- Every value is also in a table on the page, so hovering is only a shortcut. -->
      <svg {width} height={HEIGHT} role="img" onpointermove={point} onpointerdown={point} onpointerleave={() => (active = undefined)}
        aria-label="{label}: {format(points[0].value)} pada {formatPastDate(points[0].date)}, {format(end.value)} pada {formatPastDate(end.date)}">
        {#each scale.ticks as t (t)}
          <line class="grid" x1={LEFT} x2={width - RIGHT} y1={y(t)} y2={y(t)} />
          <text x={LEFT - 12} y={y(t)} dy="0.35em" text-anchor="end">{t.toLocaleString("id-ID")}</text>
        {/each}
        <text x={LEFT} y={HEIGHT - 6}>{formatPastDate(points[0].date)}</text>
        <text x={width - RIGHT} y={HEIGHT - 6} text-anchor="end">{formatPastDate(end.date)}</text>
        {#if shown}<line class="cross" x1={shown.x} x2={shown.x} y1={TOP} y2={BOTTOM} />{/if}
        <polyline points={dots.map((d) => `${d.x},${d.y}`).join(" ")} />
        {#each dots as d, i (d.date)}
          {#if dots.length <= 30 || i === active || d === end}<circle cx={d.x} cy={d.y} r={i === active ? 6 : 4} />{/if}
        {/each}
        <text class="end" x={end.x + 12} y={end.y} dy="0.35em">{format(end.value)}</text>
      </svg>
      {#if shown}
        <div class={["tip small", { below: shown.y < 70 }]} style:left="{Math.min(Math.max(shown.x, 60), width - 60)}px" style:top="{shown.y}px">
          <strong>{format(shown.value)}</strong>{shown.note ? `, ${shown.note}` : ""}<br />{formatPastDate(shown.date)}
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .chart { position: relative; min-width: 0; height: 190px; }
  svg { display: block; position: absolute; touch-action: pan-y; }
  text { font-size: 12px; fill: var(--muted); }
  .end { font-size: 13px; font-weight: 600; fill: var(--text); }
  .grid { stroke: var(--border); }
  .cross { stroke: var(--field-border); }
  polyline { fill: none; stroke: var(--accent); stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  circle { fill: var(--accent); stroke: var(--bg); stroke-width: 2; }
  .tip {
    position: absolute; transform: translate(-50%, calc(-100% - 12px)); padding: 4px 12px; border-radius: 8px; background: var(--teal); color: var(--white);
    line-height: 1.4; text-align: center; white-space: nowrap; pointer-events: none;
  }
  .tip.below { transform: translate(-50%, 12px); }
</style>
