<script lang="ts">
  interface Props {
    name:
      | 'play'
      | 'plus'
      | 'minus'
      | 'continue'
      | 'sparkle'
      | 'globe'
      | 'logo'
      | 'clock'
      | 'home'
      | 'undo'
      | 'redo'
      | 'export'
      | 'scene'
      | 'assets'
      | 'behaviour'
      | 'sound'
      | 'ai'
      | 'close'
      | 'grid'
      | 'reset';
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
  {:else if name === 'minus'}
    <path d="M5 12h14" />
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
  {:else if name === 'home'}
    <path d="M4 11.5 12 4l8 7.5" />
    <path d="M6.5 10v9h11v-9" />
    <path d="M10 19v-5h4v5" />
  {:else if name === 'undo'}
    <path d="M9 7 4 12l5 5" />
    <path d="M4 12h9a5 5 0 0 1 5 5v1.5" />
  {:else if name === 'redo'}
    <path d="M15 7l5 5-5 5" />
    <path d="M20 12h-9a5 5 0 0 0-5 5v1.5" />
  {:else if name === 'export'}
    <path d="M12 15V4" />
    <path d="M8 8l4-4 4 4" />
    <path d="M5 14v4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-4" />
  {:else if name === 'scene'}
    <rect x="3" y="5" width="18" height="14" rx="2.5" />
    <circle cx="8.5" cy="9.5" r="1.4" />
    <path d="M4.5 17.5 9.5 12l4 4 2.5-2.5 3.5 4" />
  {:else if name === 'assets'}
    <path d="M12 3 3 8l9 5 9-5-9-5Z" />
    <path d="M3 12.5 12 17.5l9-5" />
    <path d="M3 17 12 22l9-5" />
  {:else if name === 'behaviour'}
    <rect x="3" y="4" width="18" height="7" rx="2" />
    <rect x="3" y="13" width="18" height="7" rx="2" />
    <path d="M7 7.5h2M7 16.5h5" />
  {:else if name === 'sound'}
    <path d="M4 10v4h3.5L12 18V6L7.5 10H4Z" />
    <path d="M15.5 9a4.2 4.2 0 0 1 0 6" />
    <path d="M18 6.5a8 8 0 0 1 0 11" />
  {:else if name === 'ai'}
    <path d="M11 4l1.5 4.2L16.7 9.7l-4.2 1.5L11 15.4l-1.5-4.2L5.3 9.7l4.2-1.5L11 4Z" />
    <path d="M18 14l.9 2.4 2.4.9-2.4.9L18 20.6l-.9-2.4-2.4-.9 2.4-.9L18 14Z" />
  {:else if name === 'close'}
    <path d="M6 6l12 12M18 6 6 18" />
  {:else if name === 'grid'}
    <rect x="4" y="4" width="16" height="16" rx="2" />
    <path d="M4 10h16M4 14h16M10 4v16M14 4v16" />
  {:else if name === 'reset'}
    <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />
    <circle cx="12" cy="12" r="2" />
  {/if}
</svg>

<style>
  .icon {
    display: block;
    flex: none;
  }
</style>
