<script lang="ts">
  import { filledIcons, icons, type IconName } from './icons';

  let { name, size = 16, color = 'currentColor', title }: { name: IconName; size?: number; color?: string; title?: string } = $props();

  const isFilled = $derived(filledIcons.has(name));
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={isFilled ? color : 'none'}
  stroke={isFilled ? 'none' : color}
  stroke-width={isFilled ? undefined : name === 'more' || name === 'more_vert' ? 2.6 : 1.85}
  stroke-linecap="round"
  stroke-linejoin="round"
  role={title ? 'img' : undefined}
  aria-hidden={title ? undefined : true}
  aria-label={title}
  style="flex:none;display:block"><path d={icons[name]} /></svg
>
