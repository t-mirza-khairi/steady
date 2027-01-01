<script lang="ts">
  import { tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { fits, materialFile, readAttachment, type Attachment } from "./attachment";
  import { formatPastDate, iso, loadAll } from "./data.svelte";
  import { questionsDraft, suggestions } from "./suggestions";
  import { ALLOWED, CANCELLED, DENIED, history, restore, serialize, type Answer, type Ask, type Block, type Item, type List } from "./transcript";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon from "./Icon.svelte";

  type ChatEvent = { type: "partial" | "text"; blocks: Block[] } | Ask | { type: "note"; text: string } | { type: "end"; error: string | null; stopped: boolean };

  type Saved = { id: number; title: string; updated: string };

  const BOLD = /\*\*(\S(?:.*?\S)?)\*\*/s;

  /** `name` and `effort` are "Gemini Neon" and "High". The same name appears once per effort. */
  type Model = { value: string; name: string; effort: string };
  const EFFORTS = ["", "Low", "Medium", "High", "XHigh", "Max"];
  const DEFAULT_EFFORT = "Effort bawaan";
  const CLAUDE_MODELS: Model[] = [["", "bawaan"], ["fable", "Fable"], ["opus", "Opus"], ["sonnet", "Sonnet"], ["haiku", "Haiku"]].flatMap(([id, name]) =>
    EFFORTS.map((effort) => ({ value: `claude:${id}${effort && `:${effort.toLowerCase()}`}`, name: `Claude ${name}`, effort })));
  const ANTIGRAVITY = "antigravity:";

  let items = $state<Item[]>([]);
  const serialized = $derived(serialize(items));
  /** A new chat gets its id here, and is in the database from its first message on. */
  let chatId = $state(Date.now());
  /** What the database has of this chat. */
  let saved = $state<string | null>(null);
  /** False while another chat is being opened. Until then nothing can be sent, and late answers are dropped. */
  let loaded = $state(false);
  /** The list of saved chats, while it is shown. */
  let chats = $state.raw<Saved[]>();
  let listing = $state(false);
  let chatError = $state("");
  let saveError = $state("");
  /** The last save, which may still fail. */
  let saving: Promise<void> | undefined;
  let model = $state(CLAUDE_MODELS[0].value);
  let antigravityModels = $state.raw<Model[]>([{ value: ANTIGRAVITY, name: "Antigravity bawaan", effort: "" }]);
  /** The model that got the last message. */
  let current: string;
  let draft = $state("");
  let files = $state.raw<Attachment[]>([]);
  let fileErrors = $state<string[]>([]);
  /** How many attach actions are still reading files. */
  let reading = $state(0);
  let busy = $state(false);
  let stopping = $state(false);
  let confirming = $state(false);
  let answering = false;
  /** The answer whose words are still appearing. */
  let live = $state<Answer>();
  /** The first item that arrived while another page was open. */
  let unseen: number | undefined;
  let log: HTMLElement;
  let page: HTMLElement;
  let list = $state<HTMLElement>();
  let field: HTMLTextAreaElement;
  let picker: HTMLInputElement;

  const allModels = $derived([...CLAUDE_MODELS, ...antigravityModels]);
  const find = (value: string) => allModels.find((m) => m.value === value)!;
  const picked = $derived(find(model));
  // Both makers offer a Claude Opus, so the name alone is not enough.
  const family = (m: Model) => `${m.value.split(":")[0]}:${m.name}`;
  const variants = (key: string) => allModels.filter((m) => family(m) === key);
  const efforts = $derived(variants(family(picked)).sort((a, b) => EFFORTS.indexOf(a.effort) - EFFORTS.indexOf(b.effort)));

  /** Keeps the effort if the new model has it. */
  function pickFamily(key: string) {
    const all = variants(key);
    model = (all.find((m) => m.effort === picked.effort) ?? all[0]).value;
  }

  function parseModel([value, label]: [string, string]): Model {
    const [, name, effort] = label.match(/^(.*) \((Low|Medium|High|XHigh|Max)\)$/) ?? [, label, ""];
    return { value, name: name!, effort: effort! };
  }

  /** True until a message arrives, so a failed suggestion can be clicked again. */
  const empty = $derived(loaded && items.every((i) => i.type === "error"));
  const waiting = $derived(items.some((i) => i.type === "ask" && !i.outcome));

  const focusField = () => field.focus({ preventScroll: true });
  const atEnd = () => page.getBoundingClientRect().bottom < innerHeight + 80;

  async function reveal() {
    await tick();
    log.lastElementChild?.scrollIntoView();
  }

  /** Shows a new item from its start, unless the user is reading further up. */
  function add(item: Item, follow = atEnd()) {
    if (live) Object.assign(live, { shown: Infinity, whole: true });
    live = undefined;
    items.push(item);
    if (!page.offsetParent) unseen ??= items.length - 1;
    else if (follow) reveal();
  }

  // Keeps the space that ends each word.
  const words = (text: string) => text.split(/(?<=\s)(?=\S)/);
  const count = (blocks: Block[]): number =>
    blocks.reduce((n, b) => n + ("text" in b ? words(b.text).length : b.items.reduce((m, i) => m + words(i.text).length + count(i.children), 0)), 0);

  /** The first `limit` words. */
  function firstWords(blocks: Block[], limit: number): Block[] {
    if (limit === Infinity) return blocks;
    const cut = (text: string) => {
      const all = words(text);
      const part = all.slice(0, limit).join("").trimEnd();
      limit -= all.length;
      // Closes bold text that is not complete yet.
      return part.split("**").length % 2 ? part : `${part}**`;
    };
    const walk = (blocks: Block[]): Block[] => {
      const result: Block[] = [];
      for (const b of blocks) {
        if (limit <= 0) break;
        if ("text" in b) result.push({ text: cut(b.text) });
        else {
          const items: List["items"] = [];
          for (const i of b.items) if (limit > 0) items.push({ text: cut(i.text), children: walk(i.children) });
          result.push({ start: b.start, items });
        }
      }
      return result;
    };
    return walk(blocks);
  }

  function write(blocks: Block[], whole: boolean) {
    if (live && !live.whole) Object.assign(live, { blocks, whole });
    // The last word may still be incomplete, so an answer starts at its second.
    else if (whole || count(blocks) > 1) {
      add({ type: "text", blocks, shown: 1, whole });
      live = items.at(-1) as Answer;
    }
  }

  /** Shows the next words, more at once when many are waiting. */
  async function showWords(answer: Answer) {
    const total = count(answer.blocks);
    const waiting = total - (answer.whole ? 0 : 1) - answer.shown;
    if (waiting > 0) {
      const follow = atEnd();
      answer.shown += Math.ceil(waiting / 12);
      await tick();
      const element = log.children[items.indexOf(answer)];
      // Follows the text until the answer's start reaches the top, where `reveal` would put it.
      if (follow && element?.getBoundingClientRect().top > 80) element.scrollIntoView();
    } else if (answer.whole) {
      // After the last word has faded in.
      setTimeout(() => (answer.shown = Infinity), 250);
      if (live === answer) live = undefined;
    }
  }

  $effect(() => {
    if (!live) return;
    const answer = live;
    const timer = setInterval(() => showWords(answer), 40);
    return () => clearInterval(timer);
  });

  /** Called when this page opens, because a hidden page cannot scroll. */
  export function opened() {
    if (unseen !== undefined) log.children[unseen]?.scrollIntoView();
    unseen = undefined;
    // Without the list, Antigravity's default can still be picked; sending then reports what is wrong.
    if (antigravityModels.length === 1) invoke<[string, string][]>("chat_models").then((list) => (antigravityModels = [antigravityModels[0], ...list.map(parseModel)])).catch(() => {});
  }

  function finish() {
    busy = stopping = false;
    if (live) live.whole = true;
    for (const i of items) if (i.type === "ask") i.outcome ??= CANCELLED;
  }

  /** Whether what belongs to this chat may still change the page. */
  const isOpen = (id: number) => id === chatId && loaded;

  /** `from` is the chat that the error belongs to. */
  function fail(error: unknown, from: number) {
    if (!isOpen(from)) return;
    finish();
    add({ type: "error", text: String(error) });
  }

  /** Puts a message that never arrived back in the field, before anything typed since. A suggestion gets its button back instead. */
  function takeBack(index: number) {
    const item = items[index];
    if (item?.type !== "user") return;
    items.splice(index, 1);
    if (item.suggested) return;
    draft = [item.text, draft].filter(Boolean).join("\n");
    files = [...item.files, ...files];
  }

  async function attach() {
    const chosen = [...(picker.files ?? [])];
    // Lets the same file be chosen again after it was removed.
    picker.value = "";
    await addFiles(chosen);
    focusField();
  }

  /** Adds a file from semester_4/ to the draft. Sends nothing. */
  export function attachMaterial(path: string) {
    focusField();
    return addFiles([invoke<ArrayBuffer>("read_material", { path }).then((content) => materialFile(path, content))]);
  }

  /** Attaches the file and drafts a request for practice questions about it. Sends nothing. */
  export async function draftQuestions(path: string) {
    const before = draft;
    const { text, start, end } = questionsDraft(draft, path.split("/").pop()!);
    // Before the file is read, so the number is not replaced by something typed meanwhile.
    draft = text;
    await tick();
    const added = attachMaterial(path);
    field.setSelectionRange(start, end);
    if (!(await added) && draft === text) draft = before;
  }

  /** Returns whether every file was added. */
  async function addFiles(chosen: (File | Promise<File>)[]) {
    reading++;
    fileErrors = [];
    let added = true;
    for (const f of chosen) {
      try {
        const file = await readAttachment(await f);
        if (!fits([...files, file])) throw `${file.name} tidak muat. Semua file dalam satu pesan paling banyak 20 MB.`;
        files = [...files, file];
      } catch (error) {
        fileErrors.push(String(error));
        added = false;
      }
    }
    reading--;
    return added;
  }

  function detach(file: Attachment) {
    files = files.filter((f) => f !== file);
    focusField();
  }

  function show(id: number, next: Item[]) {
    chatId = id;
    items = next;
    saved = serialized;
    live = unseen = undefined;
    confirming = false;
    saveError = "";
    if (!items.length) return;
    if (page.offsetParent) reveal();
    else unseen = items.length - 1;
  }

  const load = async (id: number) => restore(await invoke<string>("chat_load", { id }));

  invoke<Saved[]>("chat_list")
    .then(async ([last]) => last && show(last.id, await load(last.id)))
    .catch((error) => (chatError = `Percakapan terakhir tidak bisa dibuka. ${error}`))
    .finally(() => (loaded = true));

  async function save() {
    const text = serialized;
    saved = text;
    try {
      await invoke("chat_save", { id: chatId, items: text });
      saveError = "";
    } catch (error) {
      saveError = `Perubahan percakapan belum tersimpan. ${error}`;
    }
    if (listing) loadList();
  }

  $effect(() => {
    if (serialized !== saved) saving = save();
  });

  async function loadList() {
    try {
      chats = await invoke<Saved[]>("chat_list");
    } catch (error) {
      chatError = `Daftar percakapan tidak bisa dibuka. ${error}`;
    }
  }

  function toggleList() {
    listing = !listing;
    chats = undefined;
    chatError = "";
    if (listing) loadList();
  }

  /** Opens a saved chat, or a new one without `id`. An answer that is being written ends, and what it has so far is kept. */
  async function change(id?: number) {
    if (!loaded) return;
    chatError = "";
    if (id !== chatId) {
      try {
        const next = id === undefined ? [] : await load(id);
        if (!loaded) return;
        loaded = false;
        if (busy) {
          finish();
          add({ type: "note", text: "Jawaban dihentikan." });
        }
        // The assistant only remembers this chat. The next message starts one that gets the other chat as text.
        await invoke("chat_reset");
        if (serialized !== saved || saveError) saving = save();
        await saving;
        // A chat that is not saved stays open, because leaving would lose it.
        if (!saveError) show(id ?? Date.now(), next);
      } catch (error) {
        chatError = `Percakapan itu tidak bisa dibuka. ${error}`;
      }
      loaded = true;
      loadAll();
      if (chatError || saveError) return;
    }
    listing = confirming = false;
    focusField();
  }

  async function remove(id: number) {
    // The chat may be the one that is being opened.
    if (!loaded) return;
    const open = id === chatId;
    chatError = "";
    try {
      if (open) {
        loaded = false;
        finish();
        await invoke("chat_reset");
      }
      await invoke("chat_save", { id, items: null });
      if (open) show(Date.now(), []);
    } catch (error) {
      chatError = `Percakapan belum terhapus. ${error}`;
    }
    if (open) {
      loaded = true;
      loadAll();
    }
    await loadList();
    await tick();
    // The pressed button is gone, and focus with it.
    list?.focus();
  }

  $effect(() => {
    const listening = listen<[number, ChatEvent]>("chat", ({ payload: [from, payload] }) => {
      if (!isOpen(from)) return;
      // The only note says that Antigravity took over at Claude's limit.
      if (payload.type === "note") model = current = ANTIGRAVITY;
      if ("blocks" in payload) return write(payload.blocks, payload.type === "text");
      if (payload.type !== "end") return add(payload);
      if (payload.stopped) takeBack(items.length - 1);
      if (stopping && payload.error && !payload.stopped) {
        finish();
        add({ type: "note", text: "Jawaban dihentikan." });
      } else if (payload.error) fail(payload.error, from);
      else finish();
      loadAll();
    });
    return () => void listening.then((stop) => stop());
  });

  function sendDraft(e: Event) {
    e.preventDefault();
    const text = draft.trim();
    if ((!text && !files.length) || busy || reading || !loaded) return;
    const sent = files;
    draft = "";
    files = [];
    fileErrors = [];
    send(text, sent, false);
  }

  /** Leaves the draft and its files alone, so a suggestion can be sent before them. */
  async function send(text: string, sent: Attachment[], suggested: boolean) {
    if (busy) return;
    const chosen = model;
    const from = chatId;
    busy = true;
    const index = items.length;
    const earlier = history(items);
    add({ type: "user", text, files: sent, suggested }, true);
    focusField();
    try {
      const isNew = await invoke<boolean>("chat_send", { chatId: from, text, files: sent, model: chosen, history: earlier });
      if (!isOpen(from)) return;
      if (isNew) {
        for (const i of items.slice(0, index)) if (i.type === "user") i.lost = i.files.length > 0;
      } else if (chosen !== current && items[index]?.type === "user") {
        const { name, effort } = find(chosen);
        const lost = items.slice(0, index).some((i) => i.type === "user" && i.files.length);
        items.splice(index, 0, { type: "note", text: `Dilanjutkan dengan ${name}${effort && ` (${effort})`}.${lost ? " Lampiran sebelumnya tidak ikut, jadi lampirkan lagi kalau masih perlu." : ""}` });
        reveal();
      }
      current = chosen;
    } catch (error) {
      if (isOpen(from)) takeBack(index);
      fail(error, from);
    }
  }

  async function answer(ask: Ask, allow: boolean) {
    if (answering || stopping) return;
    answering = true;
    const from = chatId;
    try {
      await invoke("chat_answer", { id: ask.id, input: ask.input, allow });
      ask.outcome ??= allow ? ALLOWED : DENIED;
      // The buttons are about to disappear, and focus with them.
      focusField();
    } catch (error) {
      fail(error, from);
    }
    answering = false;
  }

  async function stop() {
    stopping = true;
    focusField();
    const from = chatId;
    await invoke("chat_stop").catch((error) => fail(error, from));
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

{#snippet spans(text: string)}{#each words(text) as word}<span>{word}</span>{/each}{/snippet}
{#snippet rich(text: string)}{#each text.split(BOLD) as part, i}{#if i % 2}<strong>{@render spans(part)}</strong>{:else}{@render spans(part)}{/if}{/each}{/snippet}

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
      <div class="row" role="group" aria-labelledby="new-chat">
        <span class="small muted" id="new-chat">Percakapan ini tetap tersimpan.{busy ? " Jawabannya dihentikan." : ""}</span>
        <button disabled={!loaded} onclick={() => change()}>Ya, mulai yang baru</button>
        <button class="quiet" onclick={keep} {@attach (b) => b.focus()}>Batal</button>
      </div>
    {:else}
      <div class="row">
        <button class="quiet" aria-expanded={listing} onclick={toggleList}>Percakapan lama</button>
        {#if items.length}<button onclick={() => (confirming = true)}>Percakapan baru</button>{/if}
      </div>
    {/if}
  </header>

  {#if chatError}<p class="alert" role="alert">{chatError}</p>{/if}
  {#if listing}
    <section class="panel-form" aria-label="Percakapan lama" tabindex="-1" bind:this={list}>
      {#if chats?.length}
        {#if busy}<p class="small muted">Membuka percakapan lain menghentikan jawaban yang sedang ditulis.</p>{/if}
        <ul class="chats">
          {#each chats as c (c.id)}
            <li>
              <button class="quiet" aria-current={c.id === chatId || undefined} disabled={!loaded} onclick={() => change(c.id)}>
                <span>{c.title}</span>
                <span class="small muted numeric">{c.id === chatId ? "Sedang dibuka, " : ""}{formatPastDate(iso(new Date(c.updated)))}</span>
              </button>
              <ConfirmButton label="Hapus" name={c.title} confirm="Ya, hapus percakapan ini" disabled={!loaded} onconfirm={() => remove(c.id)} />
            </li>
          {/each}
        </ul>
      {:else if chats}
        <p class="muted">Belum ada percakapan. Percakapan tersimpan di sini setelah pesan pertama.</p>
      {/if}
    </section>
  {/if}

  <div class="stack" role="log" aria-label="Percakapan" aria-busy={!!live} bind:this={log}>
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
        <div class={["message", "answer", { live: item.shown < Infinity }]}><span class="visually-hidden">Asisten:</span>{@render content(firstWords(item.blocks, item.shown))}</div>
      {:else if item.type === "user"}
        <div class="message user">
          <span class="visually-hidden">Kamu:</span>
          {#if item.files.length}
            <ul class="files" aria-label="File terlampir">{#each item.files as f}<li><Icon name="file" size={16} />{f.name}</li>{/each}</ul>
          {/if}
          {#if item.lost}<p class="small">Isi file tidak disimpan. Lampirkan lagi kalau masih perlu.</p>{/if}
          {#if item.text}<p>{item.text}</p>{/if}
        </div>
      {:else if item.type === "error"}
        <p class="alert" role="alert">{item.text}</p>
      {:else}
        <p class="small muted">{item.text}</p>
      {/if}
    {/each}
    {#if empty}
      <p class="muted intro">Tanya soal jadwal, tugas, atau progresmu. Setiap perubahan data minta izinmu dulu. Pesan, file yang kamu lampirkan, dan data yang dibaca dikirim ke Claude, atau ke Antigravity (Google) kalau kamu memilih modelnya atau limit Claude habis.</p>
    {/if}
  </div>

  {#if empty}
    <!-- Outside the log, so a screen reader does not announce every change in the data. -->
    <div class="row" role="group" aria-label="Saran pertanyaan">
      {#each suggestions() as text (text)}<button class="suggestion" onclick={() => send(text, [], true)}>{text}</button>{/each}
    </div>
  {/if}

  <form onsubmit={sendDraft}>
    <div class="row status">
      {#if busy && !waiting && !stopping}<span class="dots" aria-hidden="true"><i></i><i></i><i></i></span>{/if}
      <p class="small muted" role="status">{stopping ? "Menghentikan..." : waiting ? "Menunggu izinmu." : reading ? "Membaca file..." : busy ? "Sedang menjawab..." : ""}</p>
      {#if waiting && !stopping}<button type="button" class="quiet small" onclick={showAsk}>Lihat permintaan</button>{/if}
    </div>
    {#if saveError}<p class="alert" role="alert">{saveError}</p>{/if}
    {#each fileErrors as e}<p class="alert" role="alert">{e}</p>{/each}
    {#if files.length}
      <ul class="files" aria-label="File yang akan dikirim">
        {#each files as f (f)}
          <li><Icon name="file" size={16} />{f.name}<button type="button" class="quiet small" aria-label={`Hapus lampiran: ${f.name}`} onclick={() => detach(f)}>Hapus</button></li>
        {/each}
      </ul>
      {#if files.some((f) => f.office)}<p class="small muted" role="status">Dari Word dan PowerPoint hanya teksnya yang dikirim. Gambar, diagram, dan grafik di dalam file tidak ikut.</p>{/if}
    {/if}
    <input type="file" multiple hidden bind:this={picker} onchange={attach} />
    <div class="box">
      <!-- Focus moves here from the buttons in Materi, so a held Enter must not send. -->
      <textarea
        rows="1" aria-label="Pesan" placeholder="Tulis pesan" bind:value={draft} bind:this={field}
        onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && (e.repeat ? e.preventDefault() : sendDraft(e))}
      ></textarea>
      <button type="button" class="quiet" aria-label="Lampirkan file" title="Lampirkan gambar, PDF, Word, PowerPoint, atau file teks" disabled={!!reading} onclick={() => picker.click()}><Icon name="plus" size={20} /></button>
      <!-- Each select is invisible on top of its label, because it cannot show an icon or its own colors. -->
      <div class="picker">
        {#if picked.name.startsWith("Claude")}
          <svg width="18" height="18" viewBox="0 0 24 24" stroke="#d97757" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M12 2v20M2 12h20M4.9 4.9l14.2 14.2M19.1 4.9 4.9 19.1M8.2 2.8l7.6 18.4M2.8 15.8l18.4-7.6" /></svg>
        {:else}
          <span class="gemini"></span>
        {/if}
        <span aria-hidden="true">{picked.name}</span>
        <Icon name="down" size={16} />
        <select aria-label="Model" disabled={busy} bind:value={() => family(picked), pickFamily}>
          {#each [["Claude", CLAUDE_MODELS], ["Antigravity (Google)", antigravityModels]] as const as [label, models]}
            <optgroup {label}>{#each models.filter((m, i) => models.findIndex((o) => o.name === m.name) === i) as m}<option value={family(m)}>{m.name}</option>{/each}</optgroup>
          {/each}
        </select>
      </div>
      {#if efforts.length > 1}
        <div class="picker muted">
          <span aria-hidden="true">{picked.effort || DEFAULT_EFFORT}</span>
          <Icon name="down" size={16} />
          <select aria-label="Effort" disabled={busy} bind:value={model}>
            {#each efforts as m}<option value={m.value}>{m.effort || DEFAULT_EFFORT}</option>{/each}
          </select>
        </div>
      {/if}
      {#if busy}
        <button type="button" class="primary" aria-label="Berhenti" title="Berhenti" disabled={stopping} onclick={stop}><Icon name="stop" /></button>
      {:else}
        <button class="primary" aria-label="Kirim" title="Kirim" disabled={!loaded || !!reading || (!draft.trim() && !files.length)}><Icon name="up" /></button>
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
  /* Only while words appear, because reopening the page would play it again. */
  .live :is(p, strong) > :global(span) { animation: appear 250ms ease-out; }
  @keyframes appear { from { opacity: 0; } }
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
  .chats { max-height: 50vh; margin: 0 -14px; padding: 4px; gap: 2px; overflow-y: auto; list-style: none; }
  .chats li { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; }
  .chats li > button:first-child { flex: 1 1 200px; display: grid; min-width: 0; padding: 7px 10px; border-radius: 10px; color: var(--text); text-align: left; }
  .chats li > :global(button:hover:not(:disabled)) { background: var(--track); }
  .chats button span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .suggestion { border-radius: 20px; text-align: left; overflow-wrap: anywhere; }
  form { position: sticky; bottom: -40px; display: grid; gap: 6px; padding: 8px 0 20px; background: var(--bg); }
  .status { min-height: 28px; }
  .dots { display: flex; gap: 4px; }
  .dots i { width: 6px; height: 6px; border-radius: 50%; background: var(--accent); animation: bounce 1.2s ease-in-out infinite; }
  .dots i:nth-child(2) { animation-delay: 150ms; }
  .dots i:nth-child(3) { animation-delay: 300ms; }
  @keyframes bounce { 0%, 60%, 100% { transform: none; opacity: 0.4; } 30% { transform: translateY(-4px); opacity: 1; } }
  @media (prefers-reduced-motion: reduce) { .dots i, .live :is(p, strong) > :global(span) { animation: none; } }
  .box { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 8px; border: 1px solid var(--field-border); border-radius: 20px; background: var(--tint); }
  .box .quiet:hover:not(:disabled) { background: var(--track); }
  .box:has(textarea:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .box button { flex: none; display: grid; place-items: center; width: 38px; height: 38px; padding: 0; }
  .box .primary { margin-left: auto; }
  .picker { position: relative; display: flex; align-items: center; gap: 8px; min-width: 0; height: 38px; padding: 0 12px; border-radius: 999px; transition: background-color 150ms; }
  .picker:hover:not(:has(:disabled)) { background: var(--track); }
  .picker:has(:disabled) { opacity: 0.5; }
  .picker:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .picker select { position: absolute; inset: 0; height: 100%; opacity: 0; cursor: pointer; }
  .picker select:disabled { cursor: default; }
  .gemini { width: 18px; height: 18px; background: conic-gradient(#ea4335, #4285f4 25% 45%, #34a853 60%, #fbbc04 75%, #ea4335); clip-path: path("M9 0C9.6 5.4 12.6 8.4 18 9C12.6 9.6 9.6 12.6 9 18C8.4 12.6 5.4 9.6 0 9C5.4 8.4 8.4 5.4 9 0z"); }
  .status button { padding: 3px 12px; }
  /* Grows with the text, then scrolls. */
  textarea { flex: 1 0 100%; max-height: 180px; padding: 7px 8px; border: 0; outline: none; background: none; resize: none; field-sizing: content; }
  textarea::placeholder { color: var(--muted); opacity: 1; }
  form .primary:disabled { opacity: 1; background: var(--track); color: var(--muted); }
  @media (max-width: 940px) {
    /* Here .shell scrolls, without main's padding. */
    .page { min-height: calc(100vh - 20px); }
    form { bottom: 0; }
  }
</style>
