<script lang="ts">
  const TREES = [[206, 168, 44], [222, 172, 62], [241, 170, 50], [258, 174, 78], [276, 172, 58]];
  const FERN = [-172, -150, -128, -108, -88, -66, -44, -20, 4];
  const tree = (x: number, y: number, h: number) =>
    [0, 0.24, 0.48].map((t) => `M${x} ${y - h + h * t}l${h * (0.13 + t * 0.22)} ${h * 0.44}h${-2 * h * (0.13 + t * 0.22)}z`).join("");
</script>

<svg viewBox="0 0 280 330" preserveAspectRatio="xMidYMin slice" aria-hidden="true">
  <defs>
    <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#176a7a" stop-opacity="0" /><stop offset=".55" stop-color="#4d9f93" /><stop offset="1" stop-color="#a5d096" /></linearGradient>
    <linearGradient id="lake" x2="0" y2="1"><stop stop-color="#79dcb9" /><stop offset=".45" stop-color="#3fb9b3" /><stop offset="1" stop-color="#1c8f9d" /></linearGradient>
    <linearGradient id="glass" x2="1" y2="1"><stop stop-color="#27c0c9" /><stop offset="1" stop-color="#0c7f97" /></linearGradient>
    <linearGradient id="gold" x2="1"><stop stop-color="#5f7f51" /><stop offset=".5" stop-color="#c2c878" /><stop offset="1" stop-color="#6d8a55" /></linearGradient>
    <linearGradient id="spire" x2="1"><stop stop-color="#8fe0ee" /><stop offset="1" stop-color="#2f86b8" /></linearGradient>
    <pattern id="floors" width="6" height="5" patternUnits="userSpaceOnUse"><path d="M0 .5h6" stroke="#06485e" stroke-opacity=".45" /></pattern>
    <pattern id="grid" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M0 .5h8M.5 0v8" stroke="#0a5a55" stroke-opacity=".7" /></pattern>
    <pattern id="columns" width="4" height="6" patternUnits="userSpaceOnUse"><path d="M.5 0v6" stroke="#33503a" stroke-opacity=".55" /></pattern>
    <g id="city">
      <path d="M0 74h58v100H0z" fill="#23836f" /><path d="M0 74h58v100H0z" fill="url(#grid)" />
      <path d="M70 26l44 14v134H70z" fill="url(#glass)" /><path d="M70 26l44 14v134H70z" fill="url(#floors)" />
      <path d="M114 40l10 8v126h-10z" fill="#075f78" />
      <path d="M154 12h32v162h-32z" fill="url(#gold)" /><path d="M154 12h32v162h-32z" fill="url(#columns)" />
      <path d="M118 86l38-6v94h-38z" fill="#5fc7dd" /><path d="M118 86l38-6v94h-38z" fill="url(#floors)" />
      <path d="M205 62l19 112h-36z" fill="url(#spire)" /><path d="M205 62l4 112h-21z" fill="#c7f2f5" opacity=".45" />
      <path d="M0 128l36-10 44 56H0z" fill="#64893f" /><path d="M0 142l30-8 32 40H0z" fill="#155e72" /><path d="M0 142l30-8 32 40H0z" fill="url(#grid)" />
    </g>
  </defs>
  <path d="M0 0h280v176H0z" fill="url(#sky)" />
  <path d="M0 104q50-12 110-3t170-8v10q-90 14-160 7T0 116zM0 136q80-10 150-1t130-6v9q-70 10-140 5T0 146z" fill="#e2f3cf" opacity=".28" />
  <g fill="#c9e8d8" opacity=".5">
    <path d="M22 50q12-8 24 0 10-5 16 2H14q2-3 8-2z" /><path d="M224 32q12-9 24 0 12-5 18 3h-52q3-4 10-3z" />
  </g>
  <path d="M0 150q40-22 84-8t96-6 100 2v40H0z" fill="#2f8d84" opacity=".7" />
  <use href="#city" />
  <path d={TREES.map(([x, y, h]) => tree(x, y, h)).join("")} fill="#0f6a62" />
  <path d="M174 176q30-14 62-9t44-3v14H174z" fill="#2c7f4c" />
  <path d="M0 172h280v8H0z" fill="#064a5c" /><path d="M0 179h280v2H0z" fill="#e8a58c" />
  <path d="M0 181h280v149H0z" fill="url(#lake)" />
  <use href="#city" transform="matrix(1 0 0 -.55 0 278)" opacity=".2" />
  <path d="M104 212q26-14 58-11 24-12 58-7 34-3 60 6v14q-70 8-176-2z" fill="#3d8f3f" /><path d="M104 212q26-14 58-11 24-12 58-7 34-3 60 6v4q-30-8-60-5-30-4-56 6-30-3-60 7z" fill="#8cc152" /><path d="M104 212q90 10 176 2v5q-90 6-176-7z" fill="#15707a" opacity=".55" />
  <path d="M168 238h64M42 226h38M120 262h52" stroke="#d6fff0" stroke-width="2" stroke-linecap="round" opacity=".45" />
  <path d="M0 246q42-8 66 6t38 20 62 14 114 8v36H0z" fill="#e8a58c" /><path d="M0 250q40-8 63 6t38 20 63 14 116 8v32H0z" fill="#4d9f4a" />
  <path d="M0 286q50-8 92 14t104 12 84 4v14H0z" fill="#2a7a47" />
  <g fill="#07485a">
    {#each FERN as a (a)}<path d="M0 0Q34-11 66 5 32-2 0 0z" transform="translate(28 274) rotate({a})" />{/each}
    <path d="M27 272q4 26-3 58h9q5-30-1-58z" />
  </g>
  <g fill="none" stroke="#3f9a8a" stroke-width="1">
    {#each FERN as a (a)}<path d="M8-1Q34-7 58 2" transform="translate(28 274) rotate({a})" />{/each}
  </g>
  <g fill="#0b5b52">
    {#each [-150, -120, -92, -64, -36] as a (a)}<path d="M0 0Q24-17 52 0 24 17 0 0z" transform="translate(262 336) rotate({a})" />{/each}
  </g>
  <g fill="none" stroke="#7fc27a" stroke-width="1.5" opacity=".7">
    {#each [-150, -120, -92, -64, -36] as a (a)}<path d="M4 0h42" transform="translate(262 336) rotate({a})" />{/each}
  </g>
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; }
</style>
