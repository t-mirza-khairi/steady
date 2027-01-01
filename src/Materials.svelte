<script lang="ts">
  import { tick } from "svelte";
  import { addMaterial, formatDate, iso, materials, labs, today, runCommand } from "./data.svelte";
  import Icon from "./Icon.svelte";

  let { askAbout, practiceQuestions }: { askAbout: (path: string) => void; practiceQuestions: (path: string) => void } = $props();

  const DAYS = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];
  let labError = $state("");
  let busy = $state(false);
  let error = $state("");
  let adding = $state(false);
  let folder = $state("");
  let files = $state<FileList>();
  let form = $state<HTMLFormElement>();

  const filled = $derived((materials.value ?? []).filter((c) => c.files.length));
  const empty = $derived((materials.value ?? []).filter((c) => !c.files.length));

  /** The start date, only while a lab day is set but its reminders have not begun. */
  const prepNote = $derived((labs.value ?? []).map((l) => l.since).filter((s) => s && today.value && s > today.value.date).sort()[0]);

  async function setLabDay(folder: string, select: HTMLSelectElement) {
    busy = true;
    labError = await runCommand("set_lab_day", { folder, day: select.value || null });
    busy = false;
    // Show the saved day again if the change failed.
    select.value = labs.value?.find((l) => l.folder === folder)?.day ?? "";
  }
  async function showForm(course = "") {
    folder = course;
    adding = true;
    await tick();
    form?.scrollIntoView({ block: "nearest" });
    form?.querySelector<HTMLElement>(course ? "input" : "select")?.focus();
  }
  async function open(path: string) {
    busy = true;
    error = await runCommand("open_material", { path });
    busy = false;
  }
  async function add(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    const errors = [];
    for (const f of files ?? []) errors.push(await addMaterial(folder, f));
    error = errors.filter(Boolean).join(" ");
    busy = false;
    files = undefined;
    adding = false;
  }
</script>

<div class="page">
  <header class="row between">
    <div>
      <h1>Materi</h1>
      <p class="muted">Isi folder semester_4. Klik file untuk membukanya di aplikasi Mac.</p>
    </div>
    {#if !adding}<button class="primary" disabled={!materials.value?.length} onclick={() => showForm()}>Tambah materi</button>{/if}
  </header>
  {#if materials.error}<p class="alert" role="alert">{materials.error}</p>{/if}
  {#if error}<p class="alert" role="alert">{error}</p>{/if}

  {#if adding}
    <form class="panel-form stack" bind:this={form} onsubmit={add}>
      <h2>Materi baru</h2>
      <div class="two-columns">
        <label class="field"><span>Mata kuliah</span>
          <select required bind:value={folder}>
            <option value="" disabled>Pilih mata kuliah</option>
            {#each materials.value ?? [] as c (c.folder)}<option value={c.folder}>{c.name}</option>{/each}
          </select>
        </label>
        <label class="field"><span>File (boleh lebih dari satu)</span><input type="file" multiple required bind:files /></label>
      </div>
      <div class="row">
        <button class="primary" disabled={busy}>{busy ? "Menyimpan..." : "Simpan"}</button>
        <button type="button" disabled={busy} onclick={() => (adding = false)}>Batal</button>
        <span class="small muted">File asli tetap di tempatnya.</span>
      </div>
    </form>
  {/if}

  {#each filled as c (c.name)}
    <section class="stack">
      <h2>{c.name} <span class="small muted">{c.files.length} file</span></h2>
      <ul class="files">
        {#each c.files as f (f.path)}
          <li>
            <button class="quiet" disabled={busy} onclick={() => open(f.path)}>
              <span class="mark"><Icon name="file" /></span>
              <span class="name">{f.name}</span>
              <span class="small muted numeric">{formatDate(iso(new Date(f.modified)), { day: "numeric", month: "short", year: "numeric" })}</span>
            </button>
            <button class="quiet small ask" aria-label={`Latihan soal: ${f.name}`} onclick={() => practiceQuestions(f.path)}>Latihan soal</button>
            <button class="quiet small ask" aria-label={`Tanya Asisten: ${f.name}`} onclick={() => askAbout(f.path)}>Tanya Asisten</button>
          </li>
        {/each}
      </ul>
    </section>
  {/each}

  {#if empty.length}
    <section class="stack">
      <div>
        <h2>Belum ada file</h2>
        <p class="muted">Klik mata kuliah untuk menambah file, atau taruh langsung di subfoldernya.</p>
      </div>
      <ul class="empty">
        {#each empty as c (c.name)}
          <li>
            <button class="quiet" disabled={busy} aria-label={`Tambah materi: ${c.name}`} onclick={() => showForm(c.folder)}>
              <span class="mark"><Icon name="plus" /></span>
              <span class="name">{c.name}</span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {:else if materials.value && !filled.length}
    <p class="muted">Belum ada subfolder mata kuliah di semester_4.</p>
  {/if}

  {#if labs.error || labs.value?.length}
    <section class="stack">
      <div>
        <h2>Hari lab</h2>
        <p class="muted">Pada hari lab, Hari ini mengingatkan untuk mengolah datanya malam itu juga.{prepNote ? ` Pengingat dimulai ${formatDate(prepNote, { day: "numeric", month: "long" })}.` : ""}</p>
      </div>
      {#each [labs.error, labError].filter(Boolean) as e, i (i)}<p class="alert" role="alert">{e}</p>{/each}
      <ul class="items labs">
        {#each labs.value ?? [] as l (l.folder)}
          <li>
            <span class="mark"><Icon name="flask" /></span>
            <label><span>{l.name}</span>
              <select disabled={busy} value={l.day ?? ""} onchange={(e) => setLabDay(l.folder, e.currentTarget)}>
                <option value="">Belum diatur</option>
                {#each DAYS as d (d)}<option>{d}</option>{/each}
              </select>
            </label>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</div>

<style>
  ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 2px; }
  section.stack { gap: 10px; }
  h2 .small { margin-left: 6px; font-weight: 400; }
  .empty { grid-template-columns: 1fr 1fr; gap: 2px 36px; }
  /* Rows reach 8px past the text column, so their icons line up with the headings. */
  li button { display: flex; align-items: center; gap: 14px; width: calc(100% + 16px); height: 100%; margin: 0 -8px; padding: 6px 8px; border: 0; border-radius: 28px; text-align: left; }
  .files li { display: flex; align-items: center; gap: 4px; }
  .files button { flex: 1; min-width: 0; margin-right: 0; }
  .files .ask { flex: none; width: auto; height: auto; margin: 0; padding: 7px 14px; }
  .files .ask:last-child { margin-right: -8px; }
  .labs label { flex: 1; min-width: 0; display: flex; align-items: center; justify-content: space-between; gap: 16px; }
  .labs select { flex: none; width: 170px; }
  .name { flex: 1; min-width: 0; color: var(--text); line-height: 1.35; overflow-wrap: anywhere; }
  li button .small { flex: none; }
  .mark { background: var(--bg); }
  .empty .mark { border-style: dashed; border-color: var(--field-border); color: var(--muted); }
  .empty button:hover:not(:disabled) .mark { border-color: var(--accent); color: var(--accent); }
</style>
