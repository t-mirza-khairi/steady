<script lang="ts">
  /** Asks once before doing something that cannot be undone. `confirm` says what is lost, `name` tells buttons with the same label apart. */
  let { label, name, confirm, disabled = false, onconfirm }: {
    label: string; name?: string; confirm: string; disabled?: boolean; onconfirm: () => unknown;
  } = $props();

  let confirming = $state(false);
  let busy = $state(false);
  let width = $state(0);

  function ask(e: MouseEvent & { currentTarget: HTMLButtonElement }) {
    width = e.currentTarget.offsetWidth;
    confirming = true;
  }
  async function run() {
    busy = true;
    await onconfirm();
    busy = confirming = false;
  }
</script>

{#if confirming}
  <!-- "Batal" takes the place of the first button and is at least as wide, so a double click never confirms where the first button keeps its left edge. -->
  <button type="button" class="quiet" style:min-width="{width}px" {@attach (b) => b.focus()} onclick={() => (confirming = false)}>Batal</button>
  <button type="button" class="danger numeric" disabled={disabled || busy} onclick={run}>{confirm}</button>
{:else}
  <button type="button" class="quiet" aria-label={name && `${label}: ${name}`} {disabled} onclick={ask}>{label}</button>
{/if}
