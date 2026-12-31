<script lang="ts" generics="T extends { id: number }, F">
  import { tick, type Snippet } from "svelte";
  import DeleteButton from "./DeleteButton.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import { runCommand } from "./data.svelte";

  type Command = [command: string, args: Record<string, unknown>];
  /** Saved records that can each be corrected or deleted. `row` shows one, and `fields` edits its copy made by `toForm`. */
  let { items, icon, name, row, toForm, fields, update, remove }: {
    items: T[]; icon: IconName; name: (item: T) => string; row: Snippet<[T]>; toForm: (item: T) => F; fields: Snippet<[F, T]>;
    update: (item: T, form: F) => Command; remove: (item: T) => Command;
  } = $props();

  const SHOWN = 8;
  let list = $state<HTMLElement>();
  let editing = $state<number>();
  let form = $state<F>();
  let showAll = $state(false);
  let busy = $state(false);
  let error = $state("");

  function open(item: T) {
    form = toForm(item);
    editing = item.id;
    error = "";
  }
  async function close(id: number) {
    editing = undefined;
    await tick();
    list?.querySelector<HTMLElement>(`[data-id="${id}"]`)?.focus();
  }
  async function save(e: SubmitEvent, item: T) {
    e.preventDefault();
    busy = true;
    error = await runCommand(...update(item, form!));
    busy = false;
    if (!error) await close(item.id);
  }
</script>

<ul class="items" bind:this={list}>
  {#each showAll ? items : items.slice(0, SHOWN) as item (item.id)}
    {#if editing === item.id}
      {const [command, args] = $derived(remove(item))}
      <li>
        <form class="panel-form stack" onsubmit={(e) => save(e, item)} {@attach (f) => f.querySelector<HTMLElement>("input, select")?.focus()}>
          {@render fields(form!, item)}
          {#if error}<p class="alert" role="alert">{error}</p>{/if}
          <div class="row">
            <button disabled={busy}>Simpan perubahan</button>
            <button type="button" class="quiet" onclick={() => close(item.id)}>Tutup</button>
            <DeleteButton name={name(item)} {command} {args} onerror={(e) => (error = e)} />
          </div>
        </form>
      </li>
    {:else}
      <li>
        <span class="mark"><Icon name={icon} /></span>
        {@render row(item)}
        <button class="quiet" data-id={item.id} aria-label="Ubah: {name(item)}" onclick={() => open(item)}>Ubah</button>
      </li>
    {/if}
  {/each}
</ul>
{#if items.length > SHOWN && !showAll}
  <div class="row"><button class="quiet" onclick={() => (showAll = true)}>Tampilkan semua ({items.length})</button></div>
{/if}

<style>
  form { flex: 1; min-width: 0; }
</style>
