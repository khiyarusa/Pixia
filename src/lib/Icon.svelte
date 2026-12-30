<script lang="ts">
  interface Props {
    name:
      | 'play'
      | 'stop'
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
      | 'enemies'
      | 'effects'
      | 'story'
      | 'sound'
      | 'code'
      | 'ai'
      | 'close'
      | 'grid'
      | 'reset'
      | 'cursor'
      | 'brush'
      | 'bucket'
      | 'rect'
      | 'line'
      | 'animation'
      | 'ui'
      | 'onion'
      | 'eraser'
      | 'eyedropper'
      | 'magnet'
      | 'trash'
      | 'heart'
      | 'coin'
      | 'potion'
      | 'sword'
      | 'key'
      | 'settings'
      | 'lock'
      | 'star'
      | 'mobile';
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
  {#if name === 'mobile'}
    <rect x="7" y="2.8" width="10" height="18.4" rx="2.4" />
    <path d="M10.5 5.8h3" />
    <circle cx="12" cy="18" r="0.9" fill="currentColor" stroke="none" />
  {:else if name === 'play'}
    <path d="M8 5.5v13l10-6.5-10-6.5Z" fill="currentColor" stroke="none" />
  {:else if name === 'lock'}
    <rect x="5" y="10.5" width="14" height="9.5" rx="2" />
    <path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" />
    <circle cx="12" cy="15.2" r="1.1" fill="currentColor" stroke="none" />
  {:else if name === 'star'}
    <path d="M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.2-4.1 5.8-.8L12 3.6Z" fill="currentColor" stroke="none" />
  {:else if name === 'stop'}
    <rect x="6.5" y="6.5" width="11" height="11" rx="2" fill="currentColor" stroke="none" />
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
  {:else if name === 'ui'}
    <rect x="3" y="4" width="18" height="16" rx="2.5" />
    <path d="M3 9h18M7 13h4M7 16h7" />
  {:else if name === 'behaviour'}
    <rect x="3" y="4" width="18" height="7" rx="2" />
    <rect x="3" y="13" width="18" height="7" rx="2" />
    <path d="M7 7.5h2M7 16.5h5" />
  {:else if name === 'enemies'}
    <path d="M12 3.5c-4.4 0-8 3-8 7.2 0 2.7 1.4 4.9 3.5 6.1v2.7c0 .8.6 1.4 1.4 1.4h6.2c.8 0 1.4-.6 1.4-1.4v-2.7c2.1-1.2 3.5-3.4 3.5-6.1 0-4.2-3.6-7.2-8-7.2Z" />
    <circle cx="9" cy="11" r="1.4" fill="currentColor" stroke="none" />
    <circle cx="15" cy="11" r="1.4" fill="currentColor" stroke="none" />
    <path d="M10 15h4" />
  {:else if name === 'effects'}
    <path d="M5 17c1-4 3-7 5-7s3 2 4 5" />
    <circle cx="7" cy="8" r="1.4" fill="currentColor" stroke="none" />
    <circle cx="13" cy="5.5" r="1.2" fill="currentColor" stroke="none" />
    <circle cx="17.5" cy="9" r="1.6" fill="currentColor" stroke="none" />
    <path d="M4 20h16" />
  {:else if name === 'story'}
    <path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H12v16H6.5A2.5 2.5 0 0 0 4 21.5v-16Z" />
    <path d="M20 5.5A2.5 2.5 0 0 0 17.5 3H12v16h5.5a2.5 2.5 0 0 1 2.5 2.5v-16Z" />
    <path d="M7.5 7.5h2M14.5 7.5h2M7.5 10.5h1M14.5 10.5h2" />
  {:else if name === 'sound'}
    <path d="M4 10v4h3.5L12 18V6L7.5 10H4Z" />
    <path d="M15.5 9a4.2 4.2 0 0 1 0 6" />
    <path d="M18 6.5a8 8 0 0 1 0 11" />
  {:else if name === 'code'}
    <path d="M9 7 4 12l5 5M15 7l5 5-5 5" />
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
  {:else if name === 'cursor'}
    <path d="M6 3.5 18.5 11l-5.3 1.4 2.8 6-2.6 1.2-2.8-6L6 17.5v-14Z" />
  {:else if name === 'brush'}
    <path d="M14.5 4.5 19 9l-7.5 7.5-4.5-4.5L14.5 4.5Z" />
    <path d="M7 12c-2 1-3 3-3 6 2.5 0 4.5-1 5.5-3" />
  {:else if name === 'bucket'}
    <path d="M5 11 11 5l7 7-6 6a2 2 0 0 1-3 0l-4-4a2 2 0 0 1 0-3Z" />
    <path d="M9 7l2-2M19 14c1 1.5 1.5 2.5 1.5 3.2a1.5 1.5 0 0 1-3 0c0-.7.5-1.7 1.5-3.2Z" />
  {:else if name === 'rect'}
    <rect x="4" y="6" width="16" height="12" rx="1.5" stroke-dasharray="3 2.5" />
  {:else if name === 'line'}
    <path d="M5 19 19 5" />
    <circle cx="5" cy="19" r="1.4" fill="currentColor" stroke="none" />
    <circle cx="19" cy="5" r="1.4" fill="currentColor" stroke="none" />
  {:else if name === 'animation'}
    <rect x="3.5" y="6" width="17" height="12" rx="2" />
    <path d="M8 6v12M16 6v12M3.5 9.5h4.5M16 9.5h4.5M3.5 14.5h4.5M16 14.5h4.5" />
  {:else if name === 'onion'}
    <path d="M12 4c3.2 0 6 2.7 6 6.2 0 3.9-2.6 7.8-6 9.8-3.4-2-6-5.9-6-9.8C6 6.7 8.8 4 12 4Z" />
    <path d="M12 8c1.5 0 2.7 1.2 2.7 2.7 0 1.7-1.1 3.4-2.7 4.3-1.6-.9-2.7-2.6-2.7-4.3C9.3 9.2 10.5 8 12 8Z" />
  {:else if name === 'eraser'}
    <path d="M8 19h11" />
    <path d="M5.5 14.5 13 7l4 4-7.5 7.5H7L5.5 17v-2.5Z" />
  {:else if name === 'eyedropper'}
    <path d="M14.5 4.5a2.1 2.1 0 0 1 3 3L9 16l-4 1 1-4 8.5-8.5Z" />
    <path d="M12.5 6.5l5 5" />
  {:else if name === 'magnet'}
    <path d="M6 4v8a6 6 0 0 0 12 0V4h-4v8a2 2 0 0 1-4 0V4H6Z" />
    <path d="M6 8h4M14 8h4" />
  {:else if name === 'trash'}
    <path d="M5 7h14M9 7V5h6v2M7 7l1 12h8l1-12" />
    <path d="M10 11v5M14 11v5" />
  {:else if name === 'heart'}
    <path d="M12 20s-7-4.4-7-9.4A4.1 4.1 0 0 1 12 8a4.1 4.1 0 0 1 7 2.6c0 5-7 9.4-7 9.4Z" />
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3" />
    <path d="M12 3.5v2M12 18.5v2M3.5 12h2M18.5 12h2M6 6l1.4 1.4M16.6 16.6 18 18M18 6l-1.4 1.4M7.4 16.6 6 18" />
  {:else if name === 'coin'}
    <circle cx="12" cy="12" r="7.5" />
    <path d="M12 8v8M9.5 10.2h4a1.6 1.6 0 0 1 0 3.2h-3a1.6 1.6 0 0 0 0 3.2h4" />
  {:else if name === 'potion'}
    <path d="M10 4h4M11 4v4l-4.5 6.5A3.5 3.5 0 0 0 9.4 20h5.2a3.5 3.5 0 0 0 2.9-5.5L13 8V4" />
    <path d="M8.5 14h7" />
  {:else if name === 'sword'}
    <path d="M19 5 9 15M14 5h5v5M7 13l4 4M5 19l3-3" />
    <path d="M7 15 9 17" />
  {:else if name === 'key'}
    <circle cx="8" cy="12" r="3.5" />
    <path d="M11.5 12H21M17 12v3M20 12v2.5" />
  {/if}
</svg>

<style>
  .icon {
    display: block;
    flex: none;
  }
</style>
