<script lang="ts">
  import Home from './lib/Home.svelte';
  import type { Lang } from './lib/i18n';

  interface Props {
    initialLang?: Lang;
  }

  let { initialLang = 'fa' }: Props = $props();
</script>

<Home {initialLang} />
