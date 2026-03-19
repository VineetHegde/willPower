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
  themeColorDark="#00ffcc" 
  themeColorLight="#0066ff"
>
  <svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
    class="transition-all duration-300
      {isSelected ? 'scale-90' : 'scale-100'}
      {$isDarkMode 
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.8)]' : 'text-gray-400') 
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.5)]' : 'text-gray-600')}
    "
  >
    <rect x="4" y="4" width="16" height="16" rx="2" ry="2"></rect>
    <rect x="9" y="9" width="6" height="6"></rect>
    <line x1="9" y1="1" x2="9" y2="4"></line>
    <line x1="15" y1="1" x2="15" y2="4"></line>
    <line x1="9" y1="20" x2="9" y2="23"></line>
    <line x1="15" y1="20" x2="15" y2="23"></line>
    <line x1="20" y1="9" x2="23" y2="9"></line>
    <line x1="20" y1="14" x2="23" y2="14"></line>
    <line x1="1" y1="9" x2="4" y2="9"></line>
    <line x1="1" y1="14" x2="4" y2="14"></line>
  </svg>

  <div class="flex flex-col items-center leading-none mt-1">
    <span class="font-sans font-bold tracking-[0.1em] text-[10px] transition-all duration-300
      {$isDarkMode
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-500')
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.3)]' : 'text-gray-400')}
    ">
      BUTTON 4
    </span>
  </div>
</HoloPanel>