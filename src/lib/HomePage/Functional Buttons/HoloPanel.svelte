<script lang="ts">
  import { isDarkMode } from '../../../stores/theme.js';
  import { fly } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import type { Snippet } from 'svelte';

  let { 
    isSelected, 
    isHolding,
    showPanel,
    onmousedown,
    onmouseup,
    onmouseleave,
    onclick,
    onClosePanel,
    themeColorDark = "#00ffcc",
    themeColorLight = "#0066ff",
    children
  } = $props<{
    isSelected: boolean;
    isHolding: boolean;
    showPanel: boolean;
    onmousedown: () => void;
    onmouseup: () => void;
    onmouseleave: () => void;
    onclick: () => void;
    onClosePanel: () => void;
    themeColorDark?: string;
    themeColorLight?: string;
    children: Snippet;
  }>();
</script>

<div 
  class="relative flex items-center justify-center w-32 h-32 transition-all duration-300 ease-out" 
  style="margin-right: {showPanel ? '14.5rem' : '0'};"
>
  
  {#if showPanel}
    <div 
      transition:fly={{ x: -30, duration: 300, opacity: 0, easing: cubicOut }}
      class="absolute left-full top-1/2 -translate-y-1/2 ml-2 z-50 w-56 perspective-1000"
      role="dialog"
    >
      <div 
        class="relative overflow-hidden p-1 backdrop-blur-md origin-left
        { $isDarkMode ? 'bg-[#001a20]/90 shadow-[0_0_30px_rgba(0,255,255,0.15)]' : 'bg-[#e0f7fa]/95 shadow-[0_0_30px_rgba(0,100,255,0.15)]' }"
        style="clip-path: polygon(0 0, 100% 0, 100% 88%, 92% 100%, 0 100%);"
      >
        
        <div class="absolute inset-0 opacity-15 pointer-events-none" 
          style="background-image: linear-gradient(to right, {$isDarkMode ? '#00ffcc' : '#0088cc'} 1px, transparent 1px),
                                   linear-gradient(to bottom, {$isDarkMode ? '#00ffcc' : '#0088cc'} 1px, transparent 1px);
                 background-size: 12px 12px;">
        </div>

        <div class="absolute left-1.5 top-2 bottom-2 w-1 rounded-full shadow-[0_0_10px_currentColor] transition-colors duration-500
          {isSelected ? ($isDarkMode ? 'bg-[#00ffcc] text-[#00ffcc]' : 'bg-[#0088cc] text-[#0088cc]') : 'bg-gray-500 text-gray-500 opacity-50'}">
        </div>

        <div class="relative pl-5 pr-3 py-2 flex flex-col space-y-2">
          
          <div class="flex items-start justify-between border-b pb-1 {$isDarkMode ? 'border-[#00ffcc]/20' : 'border-[#0088cc]/20'}">
            <h3 class="font-sans text-xs font-bold tracking-wider {$isDarkMode ? 'text-white drop-shadow-[0_0_5px_rgba(0,255,204,0.5)]' : 'text-gray-800'}">
              MANUAL OVERRIDE
            </h3>

            <button onclick={onClosePanel} aria-label="Close Panel"
              class="group p-0.5 rounded-md transition-colors duration-200 {$isDarkMode ? 'hover:bg-[#00ffcc]/20 text-[#00ffcc]' : 'hover:bg-[#0088cc]/20 text-[#0088cc]'}">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <line x1="18" y1="6" x2="6" y2="18"></line>
                <line x1="6" y1="6" x2="18" y2="18"></line>
              </svg>
            </button>
          </div>

          <p class="text-[9px] font-mono leading-relaxed opacity-90 {$isDarkMode ? 'text-[#aaddff]' : 'text-[#004466]'}">
            Warning: Manual control engaged. Regulating energy output.
          </p>

          <div class="flex items-center pt-1">
            <span class="text-[9px] font-bold tracking-widest mr-2 {$isDarkMode ? 'text-gray-400' : 'text-gray-500'}">
              STATUS:
            </span>
            <span class="text-[9px] font-bold tracking-widest uppercase transition-colors duration-300
              {isSelected ? ($isDarkMode ? 'text-[#00ffcc] drop-shadow-[0_0_5px_rgba(0,255,204,0.8)]' : 'text-[#0088cc]') : 'text-gray-500'}">
              {isSelected ? 'ACTIVE' : 'INACTIVE'}
            </span>
          </div>

        </div>

        <div class="absolute bottom-1 right-1 opacity-50">
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
            <path d="M10 0 L10 10 L0 10" stroke="currentColor" stroke-width="2" class="{$isDarkMode ? 'text-[#00ffcc]' : 'text-[#0088cc]'}" />
          </svg>
        </div>

      </div>
    </div>
  {/if}

  <div class="absolute inset-[-40px] z-0 pointer-events-none">
    <svg 
      class="w-full h-full transition-all ease-linear duration-[3000ms]"
      class:opacity-100={isHolding}
      class:opacity-0={!isHolding}
      viewBox="0 0 300 300" fill="none" xmlns="http://www.w3.org/2000/svg"
    >
      <circle cx="150" cy="150" r="120" fill={$isDarkMode ? "url(#glowGradientDark)" : "url(#glowGradientLight)"} filter="url(#blurFilter)" opacity="0.6" />
      <g stroke={$isDarkMode ? "url(#lineGradientDark)" : "url(#lineGradientLight)"} stroke-width="2" stroke-linecap="round">
        <path d="M150 50 V 20" />
        <path d="M150 250 V 280" />
        <path d="M50 150 H 20" />
        <path d="M250 150 H 280" />
        <path d="M80 80 L 50 50" />
        <path d="M220 220 L 250 250" />
        <path d="M220 80 L 250 50" />
        <path d="M80 220 L 50 250" />
        <circle cx="150" cy="150" r="130" stroke-opacity="0.3" stroke-dasharray="10 10" />
        <circle cx="150" cy="150" r="140" stroke-opacity="0.1" />
      </g>
      <defs>
        <filter id="blurFilter"><feGaussianBlur stdDeviation="15" /></filter>
        <radialGradient id="glowGradientDark" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(150 150) rotate(90) scale(120)">
          <stop stop-color="#00ffcc" stop-opacity="0.6"/>
          <stop offset="1" stop-color="#00ffcc" stop-opacity="0"/>
        </radialGradient>
        <linearGradient id="lineGradientDark" x1="0" y1="0" x2="300" y2="300">
          <stop stop-color="#00ffcc" />
          <stop offset="1" stop-color="#0088cc" />
        </linearGradient>
        <radialGradient id="glowGradientLight" cx="0" cy="0" r="1" gradientUnits="userSpaceOnUse" gradientTransform="translate(150 150) rotate(90) scale(120)">
          <stop stop-color="#0066ff" stop-opacity="0.5"/>
          <stop offset="1" stop-color="#0066ff" stop-opacity="0"/>
        </radialGradient>
        <linearGradient id="lineGradientLight" x1="0" y1="0" x2="300" y2="300">
          <stop stop-color="#0066ff" />
          <stop offset="1" stop-color="#00ccff" />
        </linearGradient>
      </defs>
    </svg>
  </div>

  <div class="relative z-10 w-full h-full rounded-[1.8rem] flex items-center justify-center transition-all duration-500 border
    {$isDarkMode ? 'bg-gradient-to-br from-[#555] via-[#2a2a2a] to-[#111] shadow-[0_10px_30px_rgba(0,0,0,0.8),inset_0_1px_1px_rgba(255,255,255,0.2)] border-white/5' : 'bg-gradient-to-br from-[#ffffff] via-[#e6e6e6] to-[#d1d1d1] shadow-[0_10px_25px_rgba(0,0,0,0.15),inset_0_1px_1px_rgba(255,255,255,1)] border-white/50'}">
    
    <button
      {onmousedown} {onmouseup} {onmouseleave} {onclick}
      class="relative w-24 h-24 rounded-[1.3rem] transition-all duration-300 ease-out flex flex-col items-center justify-center overflow-hidden cursor-pointer group border-2 hover:-translate-y-1
        {$isDarkMode
          ? (isSelected ? 'scale-95 shadow-[inset_0_10px_20px_rgba(0,0,0,0.8)] border-[#005544]/50 bg-[#0a0a0a]' : 'scale-100 shadow-[0_10px_20px_rgba(0,0,0,0.5),inset_0_0_20px_rgba(255,255,255,0.05)] border-white/10 bg-[#151515] hover:shadow-[0_15px_30px_rgba(0,255,204,0.15)]')
          : (isSelected ? 'scale-95 shadow-[inset_0_8px_15px_rgba(0,0,0,0.15)] border-[#0066ff]/30 bg-[#f0f5ff]' : 'scale-100 shadow-[0_10px_20px_rgba(0,0,0,0.08),inset_0_0_20px_rgba(255,255,255,0.8)] border-white/60 bg-[#fafafa] hover:shadow-[0_15px_30px_rgba(0,102,255,0.15)]')
        }"
    >
      <div class="absolute inset-0 bg-gradient-to-br from-white/20 to-transparent pointer-events-none opacity-40"></div>

      {#if isSelected}
        <div class="absolute inset-0 opacity-20 blur-lg pointer-events-none {$isDarkMode ? 'bg-[#00ffcc]' : 'bg-[#0066ff]'}"></div>
      {/if}

      <div class="relative z-20 flex flex-col items-center space-y-1 pointer-events-none">
        {@render children()}
      </div>
      
    </button>
  </div>
</div>

<style>
  .perspective-1000 {
    perspective: 1000px;
  }
</style>