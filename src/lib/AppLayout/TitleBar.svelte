<script>
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { isDarkMode } from '../../stores/theme.js';
  import { onMount } from 'svelte';

  const appWindow = getCurrentWindow();
  let isMaximized = false;

  async function checkMaximizeState() {
    isMaximized = await appWindow.isMaximized();
  }

  function toggleTheme() {
    $isDarkMode = !$isDarkMode;
  }

  function minimize() { appWindow.minimize(); }
  
  async function toggleMaximize() {
    await appWindow.toggleMaximize();
    checkMaximizeState();
  }

  function close() { appWindow.close(); }

  // CORRECTED ONMOUNT
onMount(() => {
    // FIX: Initialize with an empty dummy function.
    // This tells the compiler: "This variable holds a function."
    // It also prevents crashes if cleanup runs before the listener is ready.
    let unlisten = () => {};

    const setupListener = async () => {
      await checkMaximizeState();
      // Now we overwrite the dummy function with the real Tauri listener
      unlisten = await appWindow.listen('tauri://resize', checkMaximizeState);
    };

    setupListener();

    // Cleanup
    return () => {
      unlisten();
    };
  });
</script>

<div class="titlebar" class:light-mode={!$isDarkMode} data-tauri-drag-region>
  
  <div class="title-drag-area" data-tauri-drag-region>
    <svg width="12" height="18" viewBox="0 0 12 18" fill="none" style="margin-right: 10px; color: #ff9500;">
      <path d="M19.836 10.486a.9.9 0 0 1-.21.47l-9.75 10.71a.94.94 0 0 1-.49.33q-.125.015-.25 0a1 1 0 0 1-.41-.09a.92.92 0 0 1-.45-.46a.9.9 0 0 1-.07-.58l.86-6.86h-3.63a1.7 1.7 0 0 1-.6-.15a1.29 1.29 0 0 1-.68-.99a1.3 1.3 0 0 1 .09-.62l3.78-9.45c.1-.239.266-.444.48-.59a1.3 1.3 0 0 1 .72-.21h7.24c.209.004.414.055.6.15c.188.105.349.253.47.43c.112.179.18.38.2.59a1.2 1.2 0 0 1-.1.61l-2.39 5.57h3.65a1 1 0 0 1 .51.16a1 1 0 0 1 .43 1z" fill="currentColor" transform="translate(-4 -2) scale(0.8)"/>
    </svg>
    <span>willPower</span>
  </div>

  <div class="window-controls">
    
    <button onclick={toggleTheme} class="control-btn theme-btn" title="Toggle Theme">
      {#if !$isDarkMode} 
        <svg class="icon-moon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
        </svg>
      {:else}
        <svg class="icon-sun" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <circle cx="12" cy="12" r="5"></circle>
          <line x1="12" y1="1" x2="12" y2="3"></line>
          <line x1="12" y1="21" x2="12" y2="23"></line>
          <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line>
          <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line>
          <line x1="1" y1="12" x2="3" y2="12"></line>
          <line x1="21" y1="12" x2="23" y2="12"></line>
          <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line>
          <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>
        </svg>
      {/if}
    </button>

    <button onclick={minimize} class="control-btn native-btn" title="Minimize">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <line x1="1" y1="5" x2="9" y2="5" stroke="currentColor" stroke-width="1"/>
      </svg>
    </button>

    <button onclick={toggleMaximize} class="control-btn native-btn" title="Maximize">
      {#if isMaximized}
        <svg class="icon-restore" width="10" height="10" viewBox="0 0 10 10">
          <rect x="1.5" y="3.5" width="6" height="6" rx="1" fill="none" stroke="currentColor" stroke-width="1"/>
          <path d="M 3.5,3.5 V 2.5 a 1,1 0 0 1 1,-1 h 4 a 1,1 0 0 1 1,1 v 4 a 1,1 0 0 1 -1,1 H 7.5" fill="none" stroke="currentColor" stroke-width="1"/>
        </svg>
      {:else}
        <svg class="icon-max" width="10" height="10" viewBox="0 0 10 10">
          <rect x="1.5" y="1.5" width="7" height="7" rx="1" fill="none" stroke="currentColor" stroke-width="1"/>
        </svg>
      {/if}
    </button>

    <button onclick={close} class="control-btn native-btn close-btn" title="Close">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <path d="M1,1 L9,9 M9,1 L1,9" stroke="currentColor" stroke-width="1"/>
      </svg>
    </button>

  </div>
</div>

<style>
  /* =====================================================
     YOUR ORIGINAL CSS (Adapted for Component Scope)
     ===================================================== */

  .titlebar {
    height: 32px;
    position: fixed;
    top: 0; left: 0; right: 0;
    display: flex;
    justify-content: space-between;
    align-items: center;
    z-index: 9999;
    /* Default Dark Mode Colors */
    background-color: rgba(0, 0, 0, 0.9); 
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    color: #ccc;
    /* Critical: Allow Dragging */
    /* Note: In Tauri v2, data-tauri-drag-region handles the logic, 
       but we keep app-region for legacy CSS consistency */
    -webkit-app-region: drag; 
    user-select: none;
    transition: background-color 0.3s, border-color 0.3s;
  }

  /* Light Mode Override */
  .titlebar.light-mode {
    background-color: rgba(243, 243, 243, 0.9); 
    border-bottom: 1px solid #e5e5e5;
    color: #202020;
  }

  /* === DRAG AREA === */
  .title-drag-area {
    flex-grow: 1;
    height: 100%;
    display: flex;
    align-items: center;
    font-size: 12px;
    padding-left: 12px; 
    font-family: 'Segoe UI', sans-serif;
  }

  /* === WINDOW CONTROLS === */
  .window-controls { 
    display: flex; 
    height: 100%; 
    /* Critical: No Drag on Buttons */
    -webkit-app-region: no-drag; 
  }

  .control-btn {
    background: transparent; 
    border: none; 
    color: inherit; /* Inherit from titlebar color */
    width: 46px; 
    height: 32px;
    display: flex; 
    justify-content: center; 
    align-items: center;
    cursor: default; 
    transition: background-color 0.1s;
  }

  .theme-btn { 
    width: 32px; 
    cursor: pointer; 
  }

  /* Hover Effects */
  .theme-btn:hover { 
    background-color: rgba(128, 128, 128, 0.2); 
  }

  .native-btn:hover { 
    background-color: rgba(128, 128, 128, 0.15); 
  }

  /* Special Close Button Hover */
  .close-btn:hover { 
    background-color: #c42b1c !important; 
    color: white !important; 
  }

  /* === THEME TOGGLE ICONS === */
  .icon-sun { 
    color: #FFD700; /* Golden Sun */
    transition: filter 0.2s; 
  }

  /* Glow Effect on Hover */
  .theme-btn:hover .icon-sun { 
    filter: drop-shadow(0 0 4px #FFD700); 
  }

  .icon-moon { 
    color: #4169E1; /* Royal Blue Moon */
    transition: filter 0.2s; 
  }

  .theme-btn:hover .icon-moon { 
    filter: drop-shadow(0 0 4px #4169E1); 
  }
</style>