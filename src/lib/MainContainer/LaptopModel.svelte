<script lang="ts">
  import { isDarkMode } from '../../stores/theme.js'; 
  import { systemInfo } from '../../stores/system.js'; // <-- This wakes up the detection engine!

  // STATE
  let isTopDown = $state(false);
  let isTransparent = $state(false);
  
  // Temporary static fallbacks since we cleared the old backend
  let fanConfig = $state({ count: 1, positions: [{ top: "-5%", right: "43%", left: "auto" }] }); 
  let batteryStyle = $state('flat'); 
  let fanStatus = $state('Good');

  // --- DEBUG: TOGGLE BATTERY STYLE ---
  function toggleBatteryTest() {
      batteryStyle = batteryStyle === 'flat' ? 'stick' : 'flat';
      // Console log our hardware detection so we can finally see it!
  }

  function getFanImage(status: string): string {
      switch (status) {
          case 'Critical': return '/assets/internals/fan/fan_red.png';
          case 'Maintenance': return '/assets/internals/fan/fan_yellow.png';
          default: return ''; 
      }
  }

  // View Logic
  const standardOrbit = "0deg 75deg 65%"; 
  const topDownOrbit = "0deg 0deg 65%";
  let currentOrbit = $derived(isTopDown ? topDownOrbit : standardOrbit);
  function toggleView() { isTopDown = !isTopDown; if (!isTopDown) isTransparent = false; }
  function toggleTransparency() { if (!isTopDown) { isTopDown = true; setTimeout(() => isTransparent = !isTransparent, 300); } else isTransparent = !isTransparent; }
</script>

<div class="w-full h-full flex items-center justify-center relative z-0 group/container">
  
  <model-viewer 
    src="/models/laptop.glb" 
    alt="System Digital Twin"
    disable-zoom
    shadow-intensity="1"
    exposure={$isDarkMode ? 0.8 : 1.2} 
    camera-orbit={currentOrbit}
    interaction-prompt="none"
    class="w-full h-full"
    style="--poster-color: transparent; background-color: transparent;"
  >
  </model-viewer>

  <div 
      class="absolute top-[31%] left-1/2 -translate-x-1/2 w-[32%] h-[62%] z-10 pointer-events-none transition-all duration-500 ease-in-out rounded-sm overflow-hidden flex items-center justify-center border
      {isTransparent && isTopDown 
          ? ($isDarkMode ? 'bg-black/75 border-white/10 opacity-100' : 'bg-white/60 border-black/10 opacity-100 backdrop-blur-[1px]') 
          : 'opacity-0 border-transparent'}"
      style="transform: perspective(400px) rotateX(20deg);"
  >
      {#if isTransparent && isTopDown}
        
        <img 
            src={batteryStyle === 'stick' 
                ? '/assets/internals/battery/battery_stick_red.png' 
                : '/assets/internals/battery/battery_flat_red.png'} 
            alt="Main Battery"
            class="absolute opacity-90 drop-shadow-md transition-all duration-500
            {batteryStyle === 'stick' 
                ? 'top-[2%] left-1/2 -translate-x-1/2 w-[85%]'   /* STICK: Top Center */
                : 'bottom-[-15%] right-[5%] w-[50%]' 
            }"
        />

        {#if fanStatus !== 'Good'}
            {#each fanConfig.positions as pos, i}
                <img 
                    src={getFanImage(fanStatus)} 
                    alt="Alert Fan"
                    class="absolute w-[55%] opacity-90 drop-shadow-[0_0_10px_rgba(0,0,0,0.5)] transition-all duration-500 animate-pulse"
                    style="top: {pos.top}; right: {pos.right}; left: {pos.left};"
                />
            {/each}
        {/if}

        <span class="text-xs font-mono tracking-widest relative z-10 mt-12 transition-colors duration-300"
            class:text-red-400={fanStatus === 'Critical'}
            class:text-yellow-400={fanStatus === 'Maintenance'}
            class:text-white-30={fanStatus === 'Good' && $isDarkMode}
            class:text-black-40={fanStatus === 'Good' && !$isDarkMode}
        >
            {fanStatus === 'Good' ? 'INTERNAL VIEW: OK' : fanStatus === 'Critical' ? 'HARDWARE FAULT' : 'CLEANING REQ.'}
        </span>
      {/if}
  </div>

  <div class="absolute bottom-4 z-50 flex gap-4">
      <button onclick={toggleView} class="px-3 py-1 rounded-sm text-[10px] pointer-events-auto transition uppercase font-mono tracking-wider backdrop-blur-md border {$isDarkMode ? 'bg-white/5 border-white/20 text-white/70 hover:bg-white/10' : 'bg-black/5 border-black/20 text-black/70 hover:bg-black/10'}">{isTopDown ? 'Side View' : 'Top View'}</button>
      <button onclick={toggleTransparency} class="px-3 py-1 rounded-sm text-[10px] pointer-events-auto transition uppercase font-mono tracking-wider backdrop-blur-md flex items-center gap-2 border {isTransparent ? 'bg-orange-500/20 border-orange-500/50 text-orange-400' : ($isDarkMode ? 'bg-white/5 border-white/20 text-white/70' : 'bg-black/5 border-black/20 text-black/70')}"><div class="w-1.5 h-1.5 rounded-full transition-colors duration-300" class:bg-orange-500={isTransparent} class:animate-pulse={isTransparent} class:bg-white={!isTransparent && $isDarkMode} class:bg-black={!isTransparent && !$isDarkMode} class:opacity-30={!isTransparent}></div> X-RAY MODE</button>
      
      <button 
          onclick={toggleBatteryTest}
          class="px-3 py-1 rounded-sm text-[10px] pointer-events-auto transition uppercase font-mono tracking-wider backdrop-blur-md border border-dashed border-gray-500 text-gray-400 hover:text-white hover:border-white"
      >
          TEST BATTERY ({batteryStyle})
      </button>
  </div>
</div>

<style>
  model-viewer { width: 100%; height: 100%; outline: none; }
</style>