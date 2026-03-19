<script lang="ts">
  import layoutData from '../data/component_layout.json';

  // 1. PROPS
  let { 
      fanConfig = { count: 1 }, 
      laptopSpecs = { battery_style: 'flat' }, 
      systemHealth = { fan: 'Good', battery: 'Good', cpu: 'Good' } 
  } = $props();

  // 2. HELPER: Calculate Fan Profile (Reactive)
  // We use 'as Record<string, ...>' to tell TS that looking up via string is safe.
  let activeFanProfile = $derived.by(() => {
      const count = fanConfig.count.toString();
      const profiles = layoutData.fan.profiles as Record<string, { css: string }[]>;
      return profiles[count] || profiles["1"];
  });

  // 3. HELPER: Calculate Battery Config (Reactive)
  let activeBatteryConfig = $derived.by(() => {
      const style = laptopSpecs.battery_style || 'flat';
      const variants = layoutData.battery.variants as Record<string, { css: string }>;
      return variants[style] || variants['flat'];
  });

  // 4. HELPER: Construct Image Path
  function getImgSrc(basePath: string, variant: string | null, status: string) {
      if (status === 'Good') return null; 
      
      const color = status === 'Critical' ? 'red' : 'yellow';
      
      if (variant) {
          return `${basePath}_${variant}_${color}.png`;
      }
      return `${basePath}_${color}.png`;
  }
</script>

{#if systemHealth.fan !== 'Good'}
    {#each activeFanProfile as pos}
        <img 
            src={getImgSrc(layoutData.fan.image_base_path, null, systemHealth.fan)}
            alt="Fan Issue"
            class="absolute opacity-90 drop-shadow-[0_0_10px_rgba(0,0,0,0.5)] transition-all duration-500 animate-pulse pointer-events-none {pos.css}"
        />
    {/each}
{/if}

{#if systemHealth.battery !== 'Good'}
    <img 
        src={getImgSrc(layoutData.battery.image_base_path, laptopSpecs.battery_style, systemHealth.battery)}
        alt="Battery Issue"
        class="absolute opacity-90 drop-shadow-md transition-all duration-500 animate-pulse pointer-events-none {activeBatteryConfig.css}"
    />
{/if}

{#if systemHealth.cpu && systemHealth.cpu !== 'Good'}
    <img 
        src={getImgSrc(layoutData.cpu.image_base_path, null, systemHealth.cpu)}
        alt="CPU Issue"
        class="absolute opacity-90 drop-shadow-md transition-all duration-500 animate-pulse pointer-events-none {layoutData.cpu.css}"
    />
{/if}