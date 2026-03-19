<script lang="ts">
  import { isDarkMode } from '../../../stores/theme.js';
  import HoloPanel from './HoloPanel.svelte';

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
  <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
    class="transition-all duration-300
      {isSelected ? 'scale-90' : 'scale-100'}
      {$isDarkMode 
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.8)]' : 'text-gray-400') 
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.5)]' : 'text-gray-600')}
    "
  >
    <path d="M5 12.55a11 11 0 0 1 14.08 0"></path>
    <path d="M1.42 9a16 16 0 0 1 21.16 0"></path>
    <path d="M8.53 16.11a6 6 0 0 1 6.95 0"></path>
    <line x1="12" y1="20" x2="12.01" y2="20"></line>
  </svg>

  <div class="flex flex-col items-center leading-none mt-1">
    <span class="font-sans font-bold tracking-[0.1em] text-[10px] transition-all duration-300
      {$isDarkMode
        ? (isSelected ? 'text-[#00ffcc] drop-shadow-[0_0_8px_rgba(0,255,204,0.6)]' : 'text-gray-500')
        : (isSelected ? 'text-[#0066ff] drop-shadow-[0_0_8px_rgba(0,102,255,0.3)]' : 'text-gray-400')}
    ">
      NETWORK
    </span>
  </div>
</HoloPanel>