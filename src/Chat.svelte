<script lang="ts">
  import { tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { loadAll } from "./data.svelte";

  type Ask = { type: "ask"; id: string; title: string; fields: [string, string][]; input: unknown; allowed?: boolean };
  type ChatEvent = { type: "text"; text: string } | Ask | { type: "end"; error: string | null };
  type Item = { type: "user" | "text" | "error"; text: string } | Ask;

  let items = $state<Item[]>([]);
  let draft = $state("");
  let busy = $state(false);
  let end: HTMLElement;

  const waiting = $derived(items.some((i) => i.type === "ask" && i.allowed === undefined));

  async function add(item: Item) {
    items.push(item);
    await tick();
    end.scrollIntoView();
  }

  function fail(error: unknown) {
    busy = false;
    add({ type: "error", text: String(error) });
  }

  $effect(() => {
    const listening = listen<ChatEvent>("chat", ({ payload }) => {
      if (payload.type !== "end") return void add(payload);
      busy = false;
      if (payload.error) fail(payload.error);
      loadAll();
    });
    return () => void listening.then((stop) => stop());
  });

  async function send(e?: Event) {
    e?.preventDefault();
    const text = draft.trim();
    if (!text || busy) return;
    busy = true;
    draft = "";
    add({ type: "user", text });
    await invoke("chat_send", { text }).catch(fail);
  }

  async function answer(ask: Ask, allow: boolean) {
    ask.allowed = allow;
    await invoke("chat_answer", { id: ask.id, input: ask.input, allow }).catch(fail);
  }

  async function reset() {
    await invoke("chat_reset");
    items = [];
    busy = false;
    loadAll();
  }
</script>

<div class="page">
  <header class="row between">
    <h1>Asisten</h1>
    {#if items.length}<button onclick={reset}>Percakapan baru</button>{/if}
  </header>

  <div class="stack" role="log" aria-label="Percakapan">
    {#each items as item, i (i)}
      {#if item.type === "ask"}
        <section class="panel-form ask">
          <h2>{item.title}?</h2>
          <dl>
            {#each item.fields as [label, value]}<dt>{label}</dt><dd>{value}</dd>{/each}
          </dl>
          {#if item.allowed === undefined}
            <div class="row">
              <button class="primary" onclick={() => answer(item, true)}>Izinkan</button>
              <button onclick={() => answer(item, false)}>Tolak</button>
            </div>
          {:else}
            <p class="small muted">{item.allowed ? "Kamu izinkan" : "Kamu tolak"}</p>
          {/if}
        </section>
      {:else if item.type === "error"}
        <p class="alert" role="alert">{item.text}</p>
      {:else}
        <p class={["message", item.type]}>{item.text}</p>
      {/if}
    {:else}
      <p class="muted">Tanya soal jadwal, tugas, atau progresmu. Setiap perubahan data minta izinmu dulu. Pesan dan data yang dibaca dikirim ke Claude.</p>
    {/each}
    {#if busy && !waiting}<p class="muted" role="status">Sedang menjawab...</p>{/if}
  </div>

  <form onsubmit={send}>
    <textarea
      rows="2" aria-label="Pesan" placeholder="Tulis pesan" bind:value={draft}
      onkeydown={(e) => e.key === "Enter" && !e.shiftKey && !e.isComposing && send(e)}
    ></textarea>
    <button class="primary" disabled={busy || !draft.trim()}>Kirim</button>
  </form>
  <div bind:this={end}></div>
</div>

<style>
  .page { gap: 20px; }
  .message { max-width: 85%; white-space: pre-wrap; overflow-wrap: anywhere; }
  .user { justify-self: end; padding: 10px 16px; border-radius: 16px; background: var(--mint); color: var(--ink); }
  .ask { display: grid; gap: 14px; }
  dl { display: grid; grid-template-columns: minmax(120px, auto) 1fr; gap: 4px 14px; margin: 0; }
  dt { color: var(--muted); }
  dd { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  form { position: sticky; bottom: 0; display: flex; gap: 10px; align-items: end; padding: 12px 0 20px; background: var(--bg); }
  textarea { resize: none; }
</style>
