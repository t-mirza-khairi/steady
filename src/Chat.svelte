<script lang="ts">
  import { tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { fits, readAttachment, type Attachment } from "./attachment";
  import { loadAll } from "./data.svelte";
  import Icon from "./Icon.svelte";

  type List = { start: number | null; items: { text: string; children: Block[] }[] };
  type Block = { text: string } | List;
  type Answer = { type: "text"; blocks: Block[] };
  type Ask = { type: "ask"; id: string; title: string; warning: string | null; fields: [string, string[]][]; input: unknown; outcome?: string };
  type ChatEvent = Answer | Ask | { type: "note"; text: string } | { type: "end"; error: string | null; stopped: boolean };
  type Item = { type: "user"; text: string; files: Attachment[] } | { type: "error" | "note" | "restart"; text: string } | Answer | Ask;

  const BOLD = /\*\*(\S(?:.*?\S)?)\*\*/s;

  const CLAUDE_MODELS = [["claude:", "Claude (bawaan)"], ["claude:fable", "Claude Fable"], ["claude:opus", "Claude Opus"], ["claude:sonnet", "Claude Sonnet"], ["claude:haiku", "Claude Haiku"]];
  const ANTIGRAVITY = "antigravity:";

  let items = $state<Item[]>([]);
  let model = $state(CLAUDE_MODELS[0][0]);
  let antigravityModels = $state.raw([[ANTIGRAVITY, "Antigravity (bawaan)"]]);
  /** The model that got the last message. */
  let current: string;
  let draft = $state("");
  let files = $state.raw<Attachment[]>([]);
  let fileErrors = $state<string[]>([]);
  let reading = $state(false);
  let busy = $state(false);
  let stopping = $state(false);
  let confirming = $state(false);
  let answering = false;
  /** The first item that arrived while another page was open. */
  let unseen: number | undefined;
  let log: HTMLElement;
  let page: HTMLElement;
  let field: HTMLTextAreaElement;
  let picker: HTMLInputElement;

  const waiting = $derived(items.some((i) => i.type === "ask" && !i.outcome));

  const focusField = () => field.focus({ preventScroll: true });
  const atEnd = () => page.getBoundingClientRect().bottom < innerHeight + 80;

  async function reveal() {
    await tick();
    log.lastElementChild?.scrollIntoView();
  }

  /** Shows a new item from its start, unless the user is reading further up. */
  function add(item: Item, follow = atEnd()) {
    items.push(item);
    if (!page.offsetParent) unseen ??= items.length - 1;
    else if (follow) reveal();
  }

  /** Called when this page opens, because a hidden page cannot scroll. */
  export function opened() {
    if (unseen !== undefined) log.children[unseen]?.scrollIntoView();
    unseen = undefined;
    // Without the list, Antigravity's default can still be picked; sending then reports what is wrong.
    if (antigravityModels.length === 1) invoke<string[][]>("chat_models").then((list) => (antigravityModels = [antigravityModels[0], ...list])).catch(() => {});
  }

  function finish() {
    busy = stopping = false;
    for (const i of items) if (i.type === "ask") i.outcome ??= "Dibatalkan";
  }

  function fail(error: unknown) {
    finish();
    add({ type: "error", text: String(error) });
  }

  /** Puts a message that never arrived back in the field, before anything typed since. */
  function takeBack(index: number) {
    const item = items[index];
    if (item?.type !== "user") return;
    // A restart that never answered did not happen for the user; the next message marks it again.
    const from = items[index - 1]?.type === "restart" ? index - 1 : index;
    items.splice(from, index - from + 1);
    draft = [item.text, draft].filter(Boolean).join("\n");
    files = [...item.files, ...files];
  }

  async function attach() {
    const chosen = [...(picker.files ?? [])];
    // Lets the same file be chosen again after it was removed.
    picker.value = "";
    reading = true;
    fileErrors = [];
    for (const f of chosen) {
      try {
        const file = await readAttachment(f);
        if (!fits([...files, file])) throw `${f.name} tidak muat. Semua file dalam satu pesan paling banyak 20 MB.`;
        files = [...files, file];
      } catch (error) {
        fileErrors.push(String(error));
      }
    }
    reading = false;
    focusField();
  }

  function detach(file: Attachment) {
    files = files.filter((f) => f !== file);
    focusField();
  }

  $effect(() => {
    const listening = listen<ChatEvent>("chat", ({ payload }) => {
      // The only note says that Antigravity took over at Claude's limit.
      if (payload.type === "note") model = current = ANTIGRAVITY;
      if (payload.type !== "end") return add(payload);
      if (payload.stopped) takeBack(items.length - 1);
      if (stopping && payload.error && !payload.stopped) {
        finish();
        add({ type: "note", text: "Jawaban dihentikan." });
      } else if (payload.error) fail(payload.error);
      else finish();
      loadAll();
    });
    return () => void listening.then((stop) => stop());
  });

  async function send(e?: Event) {
    e?.preventDefault();
    const text = draft.trim();
    if ((!text && !files.length) || busy || reading) return;
    const sent = files;
    const chosen = model;
    busy = true;
    draft = "";
    files = [];
    fileErrors = [];
    const index = items.length;
    add({ type: "user", text, files: sent }, true);
    focusField();
    try {
      const isNew = await invoke<boolean>("chat_send", { text, files: sent, model: chosen });
      if (isNew && items[index]?.type === "user" && items.slice(0, index).some((i) => i.type !== "error")) {
        items.splice(index, 0, { type: "restart", text: "Percakapan dimulai ulang. Asisten tidak ingat pesan di atas." });
        reveal();
      } else if (!isNew && chosen !== current && items[index]?.type === "user") {
        const name = [...CLAUDE_MODELS, ...antigravityModels].find(([value]) => value === chosen)![1];
        const lost = items.slice(0, index).some((i) => i.type === "user" && i.files.length);
        items.splice(index, 0, { type: "note", text: `Dilanjutkan dengan ${name}.${lost ? " Lampiran sebelumnya tidak ikut, jadi lampirkan lagi kalau masih perlu." : ""}` });
        reveal();
      }
      current = chosen;
    } catch (error) {
      takeBack(index);
      fail(error);
    }
  }

  async function answer(ask: Ask, allow: boolean) {
    if (answering || stopping) return;
    answering = true;
    try {
      await invoke("chat_answer", { id: ask.id, input: ask.input, allow });
      ask.outcome ??= allow ? "Kamu izinkan" : "Kamu tolak";
      // The buttons are about to disappear, and focus with them.
      focusField();
    } catch (error) {
      fail(error);
    }
    answering = false;
  }

  async function stop() {
    stopping = true;
    focusField();
    await invoke("chat_stop").catch(fail);
  }

  async function reset() {
    await invoke("chat_reset");
    items = [];
    busy = stopping = confirming = false;
    focusField();
    loadAll();
  }

  function keep() {
    confirming = false;
    focusField();
  }

  function showAsk() {
    const ask = log.querySelector<HTMLElement>(".pending")!;
    ask.scrollIntoView();
    ask.focus({ preventScroll: true });
  }
</script>

{#snippet rich(text: string)}{#each text.split(BOLD) as part, i}{#if i % 2}<strong>{part}</strong>{:else}{part}{/if}{/each}{/snippet}

{#snippet content(blocks: Block[])}
  {#each blocks as block}
    {#if "text" in block}
      <p>{@render rich(block.text)}</p>
    {:else}
      <svelte:element this={block.start === null ? "ul" : "ol"} start={block.start ?? undefined}>
        {#each block.items as item}<li><p>{@render rich(item.text)}</p>{@render content(item.children)}</li>{/each}
      </svelte:element>
    {/if}
  {/each}
{/snippet}

<div class="page" bind:this={page}>
  <header class="row between">
    <h1>Asisten</h1>
    {#if confirming}
      <div class="row" role="group" aria-label="Hapus percakapan ini?">
        <button class="danger" onclick={reset}>Ya, hapus percakapan ini</button>
        <button class="quiet" onclick={keep} {@attach (b) => b.focus()}>Batal</button>
      </div>
    {:else if items.length}
      <button onclick={() => (confirming = true)}>Percakapan baru</button>
    {/if}
  </header>

  <div class="stack" role="log" aria-label="Percakapan" bind:this={log}>
    {#each items as item, i (i)}
      {#if item.type === "ask"}
        <section class={["panel-form", "ask", { pending: !item.outcome }]} tabindex="-1" aria-label="Permintaan izin">
          <h2>{item.title}?</h2>
          {#if item.warning}<p class="danger"><strong>Akibatnya:</strong> {item.warning}</p>{/if}
          {#if item.fields.length}
            <dl>
              {#each item.fields as [label, lines]}
                <dt>{label}</dt>
                <dd>{#if lines.length > 1}<ul>{#each lines as line}<li>{line}</li>{/each}</ul>{:else}{lines[0]}{/if}</dd>
              {/each}
            </dl>
          {/if}
          {#if item.outcome}
            <p class="small muted">{item.outcome}</p>
          {:else}
            <div class="row">
              <button class="primary" disabled={stopping} onclick={() => answer(item, true)}>Izinkan</button>
              <button disabled={stopping} onclick={() => answer(item, false)}>Tolak</button>
            </div>
          {/if}
        </section>
      {:else if item.type === "text"}
        <div class="message answer"><span class="visually-hidden">Asisten:</span>{@render content(item.blocks)}</div>
      {:else if item.type === "user"}
        <div class="message user">
          <span class="visually-hidden">Kamu:</span>
          {#if item.files.length}
            <ul class="files" aria-label="File terlampir">{#each item.files as f}<li><Icon name="file" size={16} />{f.name}</li>{/each}</ul>
          {/if}
          {#if item.text}<p>{item.text}</p>{/if}
        </div>
      {:else if item.type === "error"}
        <p class="alert" role="alert">{item.text}</p>
      {:else}
        <p class={["small", "muted", item.type]}>{item.text}</p>
      {/if}
    {:else}
      <p class="muted intro">Tanya soal jadwal, tugas, atau progresmu. Setiap perubahan data minta izinmu dulu. Pesan, file yang kamu lampirkan, dan data yang dibaca dikirim ke Claude, atau ke Antigravity (Google) kalau kamu memilih modelnya atau limit Claude habis.</p>
    {/each}
  </div>

  <form onsubmit={send}>
    <div class="row status">
      <p class="small muted" role="status">{stopping ? "Menghentikan..." : waiting ? "Menunggu izinmu." : reading ? "Membaca file..." : busy ? "Sedang menjawab..." : ""}</p>
      {#if waiting && !stopping}<button type="button" class="quiet small" onclick={showAsk}>Lihat permintaan</button>{/if}
      <select class="small muted" aria-label="Model" disabled={busy} bind:value={model}>
        <optgroup label="Claude">{#each CLAUDE_MODELS as [value, name]}<option {value}>{name}</option>{/each}</optgroup>
        <optgroup label="Antigravity (Google)">{#each antigravityModels as [value, name]}<option {value}>{name}</option>{/each}</optgroup>
      </select>
    </div>
    {#each fileErrors as e}<p class="alert" role="alert">{e}</p>{/each}
    {#if files.length}
      <ul class="files" aria-label="File yang akan dikirim">
        {#each files as f (f)}
          <li><Icon name="file" size={16} />{f.name}<button type="button" class="quiet small" aria-label={`Hapus lampiran: ${f.name}`} onclick={() => detach(f)}>Hapus</button></li>
        {/each}
      </ul>
    {/if}
    <input type="file" multiple hidden bind:this={picker} onchange={attach} />
    <div class="box">
      <button type="button" class="quiet" aria-label="Lampirkan file" title="Lampirkan gambar, PDF, atau file teks" disabled={reading} onclick={() => picker.click()}><Icon name="plus" size={20} /></button>
      <textarea
        rows="1" aria-label="Pesan" placeholder="Tulis pesan" bind:value={draft} bind:this={field}
        onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && send(e)}
      ></textarea>
      {#if busy}
        <button type="button" class="primary" aria-label="Berhenti" title="Berhenti" disabled={stopping} onclick={stop}><Icon name="stop" /></button>
      {:else}
        <button class="primary" aria-label="Kirim" title="Kirim" disabled={reading || (!draft.trim() && !files.length)}><Icon name="up" /></button>
      {/if}
    </div>
  </form>
</div>

<style>
  /* Fills the window and covers main's bottom padding, so the message field sits on the window's edge.
     Not a grid: a sticky grid item cannot leave its own row. */
  .page { display: flex; flex-direction: column; gap: 20px; min-height: calc(100vh - 28px); margin-bottom: -40px; }
  .stack { flex: 1; }
  /* Leaves the end of the previous message in view above a new one. */
  .stack > * { scroll-margin-top: 80px; }
  .message { position: relative; overflow-wrap: anywhere; }
  .message, .message p { white-space: pre-wrap; }
  .user { max-width: min(85%, 60ch); justify-self: end; padding: 10px 16px; border-radius: 16px; background: var(--mint); color: var(--ink); }
  .user { display: grid; gap: 6px; }
  .files { display: flex; flex-wrap: wrap; gap: 4px 16px; padding: 0; list-style: none; }
  .files li { display: flex; align-items: center; gap: 6px; min-width: 0; overflow-wrap: anywhere; }
  .files button { padding: 3px 10px; }
  .answer, .intro { max-width: 60ch; }
  .answer { display: grid; gap: 12px; white-space: normal; }
  .answer p { text-wrap: pretty; }
  ul, ol { display: grid; gap: 8px; margin: 0; padding-left: 24px; }
  li > :global(:is(ul, ol)) { margin-top: 8px; }
  li::marker { color: var(--muted); font-variant-numeric: tabular-nums; }
  /* Less above a card, so its buttons are more often in view. */
  .stack > .ask { scroll-margin-top: 20px; }
  .ask { display: grid; gap: 14px; }
  .ask .danger { max-width: 60ch; }
  dl { display: grid; grid-template-columns: fit-content(45%) 1fr; gap: 4px 14px; margin: 0; }
  dt { color: var(--muted); }
  dd { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  dd ul { gap: 4px; padding-left: 18px; }
  .restart { display: flex; align-items: center; gap: 14px; }
  .restart::before, .restart::after { content: ""; flex: 1; border-top: 1px solid var(--border); }
  form { position: sticky; bottom: -40px; display: grid; gap: 6px; padding: 8px 0 20px; background: var(--bg); }
  .status { min-height: 28px; }
  .box { display: flex; align-items: end; gap: 4px; padding: 7px; border: 1px solid var(--field-border); border-radius: 26px; }
  .box:has(textarea:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .box button { flex: none; display: grid; place-items: center; width: 38px; height: 38px; padding: 0; }
  .status button { padding: 3px 12px; }
  .status select { width: auto; max-width: 100%; margin-left: auto; padding: 3px 8px; }
  /* Grows with the text, then scrolls. */
  textarea { flex: 1; min-width: 0; max-height: 180px; padding: 7px 6px; border: 0; outline: none; background: none; resize: none; field-sizing: content; }
  textarea::placeholder { color: var(--muted); opacity: 1; }
  form .primary:disabled { opacity: 1; background: var(--track); color: var(--muted); }
  @media (max-width: 940px) {
    /* Here .shell scrolls, without main's padding. */
    .page { min-height: calc(100vh - 20px); }
    form { bottom: 0; }
  }
</style>
