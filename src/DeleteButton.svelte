<script lang="ts">
  import ConfirmButton from "./ConfirmButton.svelte";
  import { runCommand } from "./data.svelte";

  /** Asks once before deleting. `name` says what is deleted, for screen readers and the confirmation. */
  let { name, label = "Hapus", command, args, onerror }: {
    name: string; label?: string; command: string; args: Record<string, unknown>; onerror: (message: string) => void;
  } = $props();
</script>

<ConfirmButton {label} {name} confirm="Ya, hapus {name}" onconfirm={async () => onerror(await runCommand(command, args))} />
