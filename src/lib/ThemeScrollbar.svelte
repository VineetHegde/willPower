<script lang="ts">
  import { onMount } from 'svelte';
  import { isDarkMode } from '../stores/theme.js'; // Import theme to handle UI swaps

  let contentNode: HTMLDivElement;
  let trackNode: HTMLDivElement;
  
  let thumbHeight = 80;
  let thumbTop = 12; 
  let isDragging = false;
  let startY = 0;
  let startScrollTop = 0;

  function handleScroll() {
    if (!contentNode || !trackNode) return;
    const { scrollTop, scrollHeight, clientHeight } = contentNode;
    if (scrollHeight <= clientHeight) return;

    const scrollRatio = clientHeight / scrollHeight;
    thumbHeight = Math.max(scrollRatio * trackNode.clientHeight, 40);
    const maxScrollTop = scrollHeight - clientHeight;
    const maxThumbTop = trackNode.clientHeight - thumbHeight - 24; 
    
    if (maxScrollTop > 0) {
      thumbTop = 12 + (scrollTop / maxScrollTop) * maxThumbTop;
    }
  }

  function onThumbPointerDown(e: PointerEvent) {
    if (!contentNode) return;
    isDragging = true;
    startY = e.clientY;
    startScrollTop = contentNode.scrollTop;
    window.addEventListener('pointermove', onPointerMove);
    window.addEventListener('pointerup', onPointerUp);
  }

  function onPointerMove(e: PointerEvent) {
    if (!isDragging || !contentNode || !trackNode) return;
    e.preventDefault();
    const deltaY = e.clientY - startY;
    const maxScrollTop = contentNode.scrollHeight - contentNode.clientHeight;
    const maxThumbTop = trackNode.clientHeight - thumbHeight - 24;
    
    if (maxThumbTop > 0) {
      const scrollAmount = (deltaY / maxThumbTop) * maxScrollTop;
      contentNode.scrollTop = startScrollTop + scrollAmount;
    }
  }

  function onPointerUp() {
    isDragging = false;
    window.removeEventListener('pointermove', onPointerMove);
    window.removeEventListener('pointerup', onPointerUp);
  }

  function scrollUp() { if (contentNode) contentNode.scrollBy({ top: -150, behavior: 'smooth' }); }
  function scrollDown() { if (contentNode) contentNode.scrollBy({ top: 150, behavior: 'smooth' }); }

  onMount(() => {
    handleScroll();
    if (!contentNode) return;
    const resizeObserver = new ResizeObserver(() => handleScroll());
    resizeObserver.observe(contentNode);
    return () => {
      resizeObserver.disconnect();
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', onPointerUp);
    };
  });
</script>

<div class="scroll-wrapper {$isDarkMode ? 'is-dark' : 'is-light'}">
  <div class="content-container" bind:this={contentNode} on:scroll={handleScroll}>
    <slot /> 
  </div>

  <div class="custom-scrollbar-wrapper">
    <div class="scrollbar-main">
      
      {#if $isDarkMode}
        <div class="scrollbar-btn-group">
          <span class="btn-label">TOP</span>
          <button class="scroll-btn top-cap" on:click={scrollUp}>
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#6eebaa" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 14 12 9 7 14"></polyline><polyline points="17 8 12 3 7 8"></polyline></svg>
          </button>
        </div>
      {:else}
        <button class="scroll-btn" on:click={scrollUp}>
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#a0a5aa" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="18 15 12 9 6 15"></polyline></svg>
        </button>
      {/if}

      <div class="scrollbar-track" bind:this={trackNode}>
        {#if !$isDarkMode} <div class="track-groove"></div> {/if}
        
        <div 
          class="scrollbar-thumb {isDragging ? 'dragging' : ''}" 
          style="height: {thumbHeight}px; top: {thumbTop}px;"
          on:pointerdown={onThumbPointerDown}
        ></div>
      </div>

      {#if $isDarkMode}
        <div class="scrollbar-btn-group">
          <span class="btn-label">BOT</span>
          <button class="scroll-btn bot-cap" on:click={scrollDown}>
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#6eebaa" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="7 10 12 15 17 10"></polyline><polyline points="7 16 12 21 17 16"></polyline></svg>
          </button>
        </div>
      {:else}
        <button class="scroll-btn" on:click={scrollDown}>
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#a0a5aa" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"></polyline></svg>
        </button>
      {/if}
      
    </div>
  </div>
</div>

<style>
  /* === Shared / Structure === */
  :root {
    --primary-cyan: #33ffcc;
    --primary-mint: #00eeaa;
    --glass-dark-track: rgba(10, 30, 25, 0.6);
  }

  .scroll-wrapper { position: relative; width: 100%; height: 100%; overflow: hidden; }
  .content-container { height: 100%; overflow-y: auto; scrollbar-width: none; -ms-overflow-style: none; }
  .content-container::-webkit-scrollbar { display: none; }
  .custom-scrollbar-wrapper { position: absolute; right: 16px; top: 0; bottom: 0; display: flex; align-items: center; gap: 12px; padding: 24px 0; pointer-events: none; }

  /* =======================================
     LIGHT MODE STYLES (.is-light)
     ======================================= */
  .is-light .scrollbar-main {
    display: flex; flex-direction: column; align-items: center; height: 100%; width: 28px;
    background: #f8f9fa; border-radius: 9999px; border: 1px solid #ffffff; pointer-events: auto; overflow: hidden;
    box-shadow: 4px 4px 10px rgba(0, 0, 0, 0.06), -4px -4px 10px rgba(255, 255, 255, 1);
  }
  .is-light .scroll-btn {
    width: 100%; height: 40px; background-color: transparent; border: none; display: flex; justify-content: center; align-items: center; cursor: pointer; transition: all 0.2s ease; z-index: 10;
  }
  .is-light .scroll-btn svg { width: 16px; height: 16px; transition: stroke 0.2s ease; }
  .is-light .scroll-btn:hover { background-color: rgba(0,0,0,0.03); }
  .is-light .scroll-btn:hover svg { stroke: #70757a; }
  
  .is-light .scrollbar-track { width: 100%; flex-grow: 1; position: relative; background: transparent; }
  .is-light .track-groove { position: absolute; top: 4px; bottom: 4px; left: 50%; transform: translateX(-50%); width: 6px; background: #eef0f3; border-radius: 9999px; box-shadow: inset 1px 1px 3px rgba(0, 0, 0, 0.1); }
  
  .is-light .scrollbar-thumb {
    width: 20px; left: 4px; position: absolute; border-radius: 9999px; cursor: grab; border: 1px solid rgba(255, 255, 255, 0.8); transition: background 0.2s, box-shadow 0.2s;
    background: linear-gradient(135deg, #f0f7ff 0%, #d6ebff 100%);
    box-shadow: 0 4px 10px rgba(130, 190, 255, 0.4), inset 0 2px 4px rgba(255, 255, 255, 0.9);
  }
  .is-light .scrollbar-thumb:hover, .is-light .scrollbar-thumb.dragging {
    background: linear-gradient(135deg, #e6f3ff 0%, #c2e0ff 100%); cursor: grabbing;
    box-shadow: 0 4px 12px rgba(100, 170, 255, 0.5), inset 0 2px 4px rgba(255, 255, 255, 1);
  }

  /* =======================================
     DARK MODE STYLES (.is-dark)
     ======================================= */
  .is-dark .scrollbar-main { display: flex; flex-direction: column; align-items: center; height: 100%; pointer-events: auto; }
  .is-dark .scrollbar-btn-group { display: flex; align-items: center; gap: 8px; position: relative; z-index: 10; }
  .is-dark .btn-label { position: absolute; right: 100%; margin-right: 12px; color: var(--primary-cyan); font-size: 10px; font-weight: bold; letter-spacing: 1px; text-shadow: 0 0 8px rgba(50, 255, 150, 0.6); }
  
  .is-dark .scroll-btn {
    width: 28px; height: 40px; background-color: #1a1c1a; border: 1px solid rgba(50, 255, 150, 0.2); display: flex; justify-content: center; align-items: center; cursor: pointer; transition: all 0.2s ease; box-shadow: 0 0 10px rgba(50, 255, 150, 0.1);
  }
  .is-dark .scroll-btn.top-cap { border-radius: 9999px 9999px 0 0; border-bottom: none; }
  .is-dark .scroll-btn.bot-cap { border-radius: 0 0 9999px 9999px; border-top: none; }
  .is-dark .scroll-btn svg { width: 16px; height: 16px; stroke: var(--primary-cyan); filter: drop-shadow(0 0 8px rgba(50, 255, 150, 0.9)); }
  .is-dark .scroll-btn:hover { background-color: #242824; box-shadow: 0 0 15px rgba(50, 255, 150, 0.6); }

  .is-dark .scrollbar-track {
    width: 28px; flex-grow: 1; background: var(--glass-dark-track); border-radius: 0; margin: 0; position: relative; overflow: hidden;
    border-left: 1px solid rgba(50, 255, 150, 0.2); border-right: 1px solid rgba(50, 255, 150, 0.2); border-top: none; border-bottom: none;
    box-shadow: inset 0 0 15px rgba(0,0,0,0.7), inset 0 0 3px var(--primary-mint);
  }
  
  .is-dark .scrollbar-thumb {
    width: 20px; margin: 0 4px; background: var(--primary-mint); border-radius: 9999px; cursor: grab; position: absolute; transition: background 0.2s, box-shadow 0.2s;
    box-shadow: inset 0 3px 5px rgba(255, 255, 255, 0.6), inset 0 -3px 5px rgba(0, 0, 0, 0.4), 0 0 12px var(--primary-mint), 0 0 30px rgba(50, 255, 150, 0.7);
  }
  .is-dark .scrollbar-thumb:hover, .is-dark .scrollbar-thumb.dragging {
    background: #00ffcc; cursor: grabbing;
    box-shadow: inset 0 3px 5px rgba(255, 255, 255, 0.8), inset 0 -3px 5px rgba(0, 0, 0, 0.5), 0 0 15px #00ffcc, 0 0 40px rgba(100, 255, 200, 0.9);
  }
</style>