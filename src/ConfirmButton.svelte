<script lang="ts">
  /** Asks once before doing something that cannot be undone. `confirm` says what is lost or left empty, `name` tells buttons with the same label apart.
   *  `primary` is for saving the form around it, which must be valid first. */
  let { label, name, confirm, primary = false, disabled = false, onconfirm }: {
    label: string; name?: string; confirm: string; primary?: boolean; disabled?: boolean; onconfirm: () => unknown;
  } = $props();

  let confirming = $state(false);
  let busy = $state(false);
  let width = $state(0);

  type Click = MouseEvent & { currentTarget: HTMLButtonElement };
  const invalid = (e: Click) => primary && !e.currentTarget.form?.reportValidity();

  function ask(e: Click) {
    if (invalid(e)) return;
    width = e.currentTarget.offsetWidth;
    confirming = true;
  }
  async function run(e: Click) {
    if (invalid(e)) return;
    busy = true;
    await onconfirm();
    busy = confirming = false;
  }
</script>

{#if confirming}
  <!-- "Batal" takes the place of the first button and is at least as wide, so a double click never confirms as long as the layout keeps it there. -->
  <button type="button" class="quiet" style:min-width="{width}px" {@attach (b) => b.focus()} onclick={() => (confirming = false)}>Batal</button>
  <button type="button" class="danger numeric" disabled={disabled || busy} onclick={run}>{confirm}</button>
{:else}
  <button type="button" class={primary ? "primary" : "quiet"} aria-label={name && `${label}: ${name}`} {disabled} onclick={ask}>{label}</button>
{/if}
