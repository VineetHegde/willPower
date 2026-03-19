<script lang="ts">
  import { isDarkMode } from '../../../stores/theme.js';
  import HoloPanel from './HoloPanel.svelte'; 
  import { batteryLevel } from '../../../stores/battery.js';
  import { invoke } from '@tauri-apps/api/core';
  // --- LOGIC LAYER ---
  let isSelected = $state(false);
  let isHolding = $state(false);
  let showPanel = $state(false); 
  let holdTimer: any;
  let heldLongEnough = $state(false); // Fixes the click/hold overlap

  // function toggleSelect() {
  //   if (heldLongEnough) {
  //     heldLongEnough = false;
  //     return; 
  //   }
  //   isSelected = !isSelected;
  // }



  async function toggleSelect() {
    if (heldLongEnough) {
      heldLongEnough = false;
      return; 
    }
    
    // Toggle the UI state
    isSelected = !isSelected;
    
    // Tell Rust to execute the hardware commands!
    try {
      const response = await invoke('toggle_battery_optimization', { enable: isSelected });
      console.log("Hardware Response:", response);
    } catch (error) {
      console.error("Failed to optimize battery:", error);
      // If it fails, revert the button visually
      isSelected = !isSelected; 
    }
  }


  function startHold() {
    isHolding = true;
    heldLongEnough = false;
    
    // Start the 3-second timer
    holdTimer = setTimeout(() => {
      showPanel = true; // Open the panel after 3 seconds
      isHolding = false; 
      heldLongEnough = true;
    }, 3000);
  }

  function endHold() {
    isHolding = false;
    clearTimeout(holdTimer); 
  }
  
  function closePanel() {
    showPanel = false;
  }
</script>

<HoloPanel
  {isSelected}
  {isHolding}
  {showPanel}
  onmousedown={startHold}
  onmouseup={endHold}
  onmouseleave={endHold}
  onclick={toggleSelect}
  onClosePanel={closePanel}
  themeColorDark="#00ffcc"
  themeColorLight="#0066ff"
>
  
  <img 
    src={$isDarkMode ? "/battery-shield-dark.png" : "/battery-shield-light.png"}
    alt="Optimize Battery"
    class="w-9 h-9 object-contain transition-all duration-300
      {isSelected ? 'scale-90' : 'scale-100'}
      {$isDarkMode && isSelected ? 'drop-shadow-[0_0_8px_rgba(0,255,204,0.8)]' : ''}
      {!$isDarkMode && isSelected ? 'drop-shadow-[0_0_8px_rgba(0,102,255,0.5)]' : ''}
    "
  />

  <div class="flex flex-col items-center leading-none mt-1">
    <span class="
      font-sans font-bold tracking-[0.1em] text-[10px]
      transition-all duration-300
      {$isDarkMode
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-500')
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.3)]' : 'text-gray-400')
      }
    ">
      OPTIMIZE
    </span>
    <span class="
      font-sans font-bold tracking-[0.1em] text-[10px]
      transition-all duration-300
      {$isDarkMode
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-500')
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.3)]' : 'text-gray-400')
      }
    ">
      BATTERY
    </span>
  </div>
  
</HoloPanel>