<script lang="ts">
  import { tick } from "svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import { daysLeft, daysLeftText, formatDate, assignments, runCommand, type Assignment } from "./data.svelte";

  const empty = { course: "", name: "", real_deadline: "", first_step: "" };
  let form = $state({ ...empty });
  let editing = $state<Assignment>();
  let open = $state(false);
  let busy = $state(false);
  let error = $state("");
  let courseInput = $state<HTMLInputElement>();
  let addButton = $state<HTMLButtonElement>();
  let opener: HTMLElement;

  const courses = $derived([...new Set((assignments.value ?? []).map((t) => t.course))]);

  async function openForm(e: MouseEvent & { currentTarget: HTMLElement }, t?: Assignment) {
    opener = e.currentTarget;
    editing = t;
    form = t
      ? { course: t.course, name: t.name, real_deadline: t.real_deadline, first_step: t.first_step }
      : { ...empty };
    error = "";
    open = true;
    await tick();
    courseInput?.focus();
  }
  async function close() {
    open = false;
    error = "";
    await tick();
    // "Tambah tugas" is a new element after the form closes.
    (opener.isConnected ? opener : addButton)?.focus();
  }
  async function send(command: string, args: Record<string, unknown>) {
    busy = true;
    error = await runCommand(command, args);
    busy = false;
    return !error;
  }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const saved = editing
      ? await send("update_assignment", { index: editing.index, line: editing.line, form })
      : await send("add_assignment", { form });
    if (saved) return close();
    // "Simpan" lost focus while it was disabled.
    await tick();
    if (document.activeElement === document.body) e.submitter?.focus();
  }
  async function deleted(message: string) {
    error = message;
    if (error) return;
    open = false;
    await tick();
    // The row of the opener is gone, or shows another assignment.
    addButton?.focus();
  }
  async function mark(e: Event, t: Assignment) {
    const checkbox = e.currentTarget as HTMLInputElement;
    if (!(await send("mark_assignment", { index: t.index, line: t.line, done: checkbox.checked })))
      checkbox.checked = t.done;
  }
</script>

<div class="page">
  <div class="row between">
    <h1>Tugas</h1>
    {#if !open}<button class="primary" disabled={!!assignments.error} bind:this={addButton} onclick={openForm}>Tambah tugas</button>{/if}
  </div>
  {#if assignments.error}<p class="alert" role="alert">{assignments.error} File tidak diubah.</p>{/if}
  {#if error}<p class="alert" role="alert">{error}</p>{/if}

  {#if open}
    <form class="panel-form stack" onsubmit={save}>
      <h2>{editing ? "Ubah tugas" : "Tugas baru"}</h2>
      <div class="two-columns">
        <label class="field"><span>Mata kuliah</span><input required list="courses" bind:this={courseInput} bind:value={form.course} /></label>
        <label class="field"><span>Deadline asli{form.real_deadline ? "" : " (belum diisi)"}</span><input type="date" required oninvalid={() => (error = "Deadline asli belum diisi. Ketik tanggal, bulan, dan tahunnya.")} bind:value={form.real_deadline} /></label>
      </div>
      <datalist id="courses">{#each courses as m (m)}<option value={m}></option>{/each}</datalist>
      <label class="field"><span>Tugas</span><input required bind:value={form.name} /></label>
      <label class="field"><span>Langkah pertama (5 menit)</span><input bind:value={form.first_step} /></label>
      <div class="row">
        <button class="primary" disabled={busy}>Simpan</button>
        <button type="button" class="quiet" disabled={busy} onclick={close}>Tutup</button>
        {#if editing}
          <!-- Opening another assignment must not keep the confirmation. -->
          {#key editing}
            <DeleteButton name={editing.name} command="delete_assignment" args={{ index: editing.index, line: editing.line }} onerror={deleted} />
          {/key}
        {/if}
        <span class="small muted">Deadline pribadi otomatis 2 hari lebih awal.</span>
      </div>
    </form>
  {/if}

  {#if assignments.value}
    <section>
      {#if assignments.value.length}
        <table>
          <thead><tr><th><span class="visually-hidden">Selesai</span></th><th>Tugas</th><th>Deadline pribadi</th><th>Deadline asli</th><th><span class="visually-hidden">Ubah</span></th></tr></thead>
          <tbody>
            {#each assignments.value as t (t.index)}
              <tr class={{ muted: t.done }}>
                <td><input type="checkbox" aria-label={`Selesai: ${t.name}`} checked={t.done} disabled={busy} onchange={(e) => mark(e, t)} /></td>
                <td>
                  <strong>{t.name}</strong>
                  <div class="small muted">{t.course}{t.first_step ? ` · ${t.first_step}` : ""}</div>
                </td>
                <td>
                  {formatDate(t.personal_deadline)}
                  <div class={["small", { danger: !t.done && daysLeft(t.personal_deadline) <= 0 }]}>
                    {t.done ? (t.done_date ? `selesai ${formatDate(t.done_date)}` : "selesai") : daysLeftText(t.personal_deadline)}
                  </div>
                </td>
                <td>{formatDate(t.real_deadline)}</td>
                <td><button class="quiet" aria-label={`Ubah: ${t.name}`} onclick={(e) => openForm(e, t)}>Ubah</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="muted">Belum ada tugas. Tambahkan yang pertama dengan tombol di atas.</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  td:first-child { width: 32px; padding-top: 11px; }
  td:last-child { padding: 3px 0; text-align: right; }
</style>
