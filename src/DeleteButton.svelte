<script lang="ts">
  import { runCommand } from "./data.svelte";

  /** Asks once before deleting. `name` says what is deleted, for screen readers and the confirmation. */
  let { name, label = "Hapus", command, args, onerror }: {
    name: string; label?: string; command: string; args: Record<string, unknown>; onerror: (message: string) => void;
  } = $props();

  let confirming = $state(false);
  let busy = $state(false);

  async function remove() {
    busy = true;
    onerror(await runCommand(command, args));
    busy = confirming = false;
  }
</script>

{#if confirming}
  <!-- "Batal" takes the place of the first button, so a double click never deletes. -->
  <button type="button" class="quiet" {@attach (b) => b.focus()} onclick={() => (confirming = false)}>Batal</button>
  <button type="button" class="danger" disabled={busy} onclick={remove}>Ya, hapus {name}</button>
{:else}
  <button type="button" class="quiet" aria-label="{label}: {name}" onclick={() => (confirming = true)}>{label}</button>
{/if}
