<script lang="ts">
  import { isDarkMode } from '../../../stores/theme.js';
  import HoloPanel from './HoloPanel.svelte';

  // The Logic
  let isSelected = $state(false);
  let isHolding = $state(false);
  let showPanel = $state(false); 
  let heldLongEnough = $state(false);
  let holdTimer: any;

  function toggleSelect() {
    if (heldLongEnough) {
      heldLongEnough = false;
      return; 
    }
    isSelected = !isSelected;
  }

  function startHold() {
    isHolding = true;
    heldLongEnough = false;
    holdTimer = setTimeout(() => {
      showPanel = true; 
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
  themeColorDark="#ff3366" 
>
  <svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
    class="transition-all duration-300
      {isSelected ? 'scale-90' : 'scale-100'}
      {$isDarkMode 
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-400') 
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.5)]' : 'text-gray-600')}
    "
  >
    <circle cx="12" cy="12" r="10"></circle>
    <line x1="12" y1="8" x2="12" y2="16"></line>
    <line x1="8" y1="12" x2="16" y2="12"></line>
  </svg>

  <div class="flex flex-col items-center leading-none mt-1">
    <span class="font-sans font-bold tracking-[0.1em] text-[10px] transition-all duration-300
      {$isDarkMode
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-500')
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.3)]' : 'text-gray-400')}
    ">
      BUTTON 2
    </span>
  </div>
</HoloPanel>