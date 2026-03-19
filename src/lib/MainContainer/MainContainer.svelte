<script lang="ts">
  import { isDarkMode } from '../../stores/theme.js';
  import LaptopModel from './LaptopModel.svelte';

  // 1. Updated Prop type to accept both numbers and strings
  let { batteryLevel = "Loading..." } = $props<{ batteryLevel?: number | string }>();
</script>

<div class="relative group w-full">
    
  <div class="
    relative z-10 w-full rounded-[2.5rem] p-4 shadow-2xl
    transition-all duration-300
    {$isDarkMode 
      ? 'bg-[#1a1a1a] border-t border-white/10 border-b border-black/50 shadow-black/50' 
      : 'bg-[#eef2f6] border-t border-white/80 border-b border-gray-300 shadow-gray-300/50'}
  ">
    
    <div class="
      rounded-[2rem] p-3
      transition-colors duration-300
      {$isDarkMode 
        ? 'bg-[#111] shadow-[inset_0_2px_4px_rgba(0,0,0,0.8),0_1px_0_rgba(255,255,255,0.05)]' 
        : 'bg-[#dde1e7] shadow-[inset_0_2px_4px_rgba(0,0,0,0.1),0_1px_0_rgba(255,255,255,0.8)]'}
    ">
      
      <div class="
        relative overflow-hidden rounded-[1.7rem] h-56 px-10
        flex flex-col justify-center
        transition-colors duration-300
        {$isDarkMode 
          ? 'bg-[#0a0a0a] shadow-[inset_0_0_20px_rgba(0,0,0,1)]' 
          : 'bg-[#f0f2f5] shadow-[inset_0_0_15px_rgba(0,0,0,0.05)]'}
      ">
        
        <div class="absolute inset-0 pointer-events-none transition-opacity duration-300"
             class:opacity-20={$isDarkMode}
             class:opacity-10={!$isDarkMode}
             style="background-image: radial-gradient({$isDarkMode ? '#555' : '#000'} 1px, transparent 1px); background-size: 4px 4px;">
        </div>

        <div class="absolute inset-0 flex justify-center items-center opacity-80 z-10 pointer-events-auto">
             <div class="w-5/6 h-full">
                 <LaptopModel />
             </div>
        </div>

        <div class="relative z-20 flex justify-between items-end pointer-events-none h-full py-6">
          
          <div class="space-y-4">
            <h2 class="text-3xl font-sans font-medium tracking-wide opacity-90 transition-colors duration-300 drop-shadow-md
              {$isDarkMode ? 'text-white' : 'text-gray-700'}"
            >
              ENERGY<br>STATUS
            </h2>

            <div class="flex items-end space-x-8">
              <div class="flex flex-col">
                <div class="flex items-center space-x-3 transition-colors duration-300 drop-shadow-lg
                  {$isDarkMode ? 'text-[#00ff88]' : 'text-[#0088cc]'}"
                >
                  <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                    <path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/>
                  </svg>
                  
                  <span class="font-bold font-mono tracking-tighter {typeof batteryLevel === 'number' ? 'text-4xl' : 'text-xl'}">
                    {#if typeof batteryLevel === 'number'}
                      {batteryLevel}%
                    {:else}
                      {batteryLevel}
                    {/if}
                  </span>

                </div>
                <span class="text-xs font-mono tracking-widest mt-1 transition-colors duration-300
                  {$isDarkMode ? 'text-gray-500' : 'text-gray-400'}"
                >
                  DATA - 4508
                </span>
              </div>
            </div>
          </div>

          <div class="text-right space-y-6">
            
             <div class="flex flex-col items-end pb-1">
              <div class="flex items-center space-x-2 transition-colors duration-300
                {$isDarkMode ? 'text-gray-400' : 'text-gray-500'}"
              >
                <span class="text-sm font-mono">0. ---</span>
              </div>
              <span class="text-xs font-mono tracking-widest mt-1 transition-colors duration-300
                {$isDarkMode ? 'text-gray-600' : 'text-gray-400'}"
              >
                DATA PORTS
              </span>
            </div>

            <div class="opacity-50 transition-colors duration-300
              {$isDarkMode ? 'text-gray-500' : 'text-gray-400'}"
            >
               <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                 <path d="M20.24 12.24a6 6 0 0 0-8.49-8.49L5 10.5V19h8.5z"></path>
                 <line x1="16" y1="8" x2="2" y2="22"></line>
                 <line x1="17.5" y1="15" x2="9" y2="15"></line>
               </svg>
            </div>
          </div>

        </div>
      </div>
    </div>

    <div class="
      absolute -bottom-1 left-12 right-12 h-4 rounded-b-xl
      blur-[8px] opacity-60
      transition-all duration-500
      group-hover:opacity-80 group-hover:blur-[10px]
      {$isDarkMode ? 'bg-[#00ff88]' : 'bg-[#0088cc]'}
    "></div>
    
    <div class="
      absolute bottom-[2px] left-14 right-14 h-1.5 rounded-full
      opacity-90 mix-blend-screen transition-colors duration-300
      {$isDarkMode ? 'bg-[#00ff88]' : 'bg-[#0088cc]'}
    "></div>

  </div>
</div>