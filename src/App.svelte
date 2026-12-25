<script lang="ts">
  import { onMount } from 'svelte';
  import Home from './lib/Home.svelte';
  import { bridgeInfo } from './lib/bridge';
  import type { Lang } from './lib/i18n';

  interface Props {
    initialLang?: Lang;
  }

  let { initialLang = 'fa' }: Props = $props();

  onMount(() => {
    // Touch the typed Tauri bridge on boot (browser preview has no Tauri host).
    void bridgeInfo().catch(() => undefined);
  });
</script>

<Home {initialLang} />
