<script>
  import "../app.css";
  import { isDarkMode } from "../stores/theme.js";
  import Sidebar from "$lib/AppLayout/Sidebar.svelte"; 
  import TitleBar from "$lib/AppLayout/TitleBar.svelte"; 
  
  // Import the new unified scrollbar
  import ThemeScrollbar from "$lib/ThemeScrollbar.svelte"; 
</script>

<div class={$isDarkMode ? 'dark' : ''}>
  <div class="h-screen w-screen bg-gray-100 dark:bg-black/90 text-black dark:text-white transition-colors duration-300 border border-white/10 overflow-hidden flex flex-col">
    
    <TitleBar />

    <div class="flex-1 flex overflow-hidden pt-8">
      <Sidebar />
      <main class="flex-1 relative p-4">
        
        <ThemeScrollbar>
          <slot />
        </ThemeScrollbar>
        
      </main>
    </div>

  </div>
</div>