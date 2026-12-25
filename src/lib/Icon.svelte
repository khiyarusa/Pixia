<script lang="ts">
  interface Props {
    name:
      | 'play'
      | 'plus'
      | 'continue'
      | 'sparkle'
      | 'globe'
      | 'logo'
      | 'clock';
    size?: number;
  }

  let { name, size = 20 }: Props = $props();
</script>

<svg
  class="icon"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'play'}
    <path d="M8 5.5v13l10-6.5-10-6.5Z" fill="currentColor" stroke="none" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {:else if name === 'continue'}
    <path d="M4 12h14" />
    <path d="M12 6l6 6-6 6" />
  {:else if name === 'sparkle'}
    <path d="M12 3l1.7 4.8L18.5 9.5l-4.8 1.7L12 16l-1.7-4.8L5.5 9.5l4.8-1.7L12 3Z" />
    <path d="M18.5 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2Z" />
  {:else if name === 'globe'}
    <circle cx="12" cy="12" r="8.5" />
    <path d="M3.5 12h17M12 3.5c2.4 2.3 3.6 5.2 3.6 8.5s-1.2 6.2-3.6 8.5c-2.4-2.3-3.6-5.2-3.6-8.5S9.6 5.8 12 3.5Z" />
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 7.5V12l3 2" />
  {:else if name === 'logo'}
    <rect x="3" y="3" width="18" height="18" rx="5" fill="currentColor" stroke="none" />
    <path d="M9 7.8v8.4l6.2-4.2L9 7.8Z" fill="var(--bg)" stroke="none" />
    <circle cx="17" cy="7" r="1.4" fill="var(--bg)" stroke="none" />
  {/if}
</svg>

<style>
  .icon {
    display: block;
    flex: none;
  }
</style>
