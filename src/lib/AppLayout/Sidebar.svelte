<script lang="ts">
  import { isDarkMode } from '../../stores/theme.js';
  import './Sidebar.css';

  // Svelte 5 Runes
  let isExpanded = $state(false);
  let activeTab = $state('home');

  // Accept a prop for tab changes (Callback Prop)
  let { ontabChange } = $props<{ ontabChange?: (tab: string) => void }>();

  function toggleSidebar() {
    isExpanded = !isExpanded;
  }

  function setActive(tab: string) {
    activeTab = tab;
    // Call the parent function if it exists
    ontabChange?.(tab);
  }
</script>

<div class="sidebar-wrapper" class:light-mode={!$isDarkMode}>
  
  <nav class="sidebar" class:expanded={isExpanded}>
    
    <button onclick={toggleSidebar} class="nav-item toggle-btn" title="Expand Navigation">
      <div class="icon-box">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M3 8C3 7.44772 3.44772 7 4 7H20C20.5523 7 21 7.44772 21 8C21 8.55228 20.5523 9 20 9H4C3.44772 9 3 8.55228 3 8Z" fill="currentColor"/>
          <path d="M3 12C3 11.4477 3.44772 11 4 11H20C20.5523 11 21 11.4477 21 12C21 12.5523 20.5523 13 20 13H4C3.44772 13 3 12.5523 3 12Z" fill="currentColor"/>
          <path d="M4 15C3.44772 15 3 15.4477 3 16C3 16.5523 3.44772 17 4 17H20C20.5523 17 21 16.5523 21 16C21 15.4477 20.5523 15 20 15H4Z" fill="currentColor"/>
        </svg>
      </div>
    </button>

    <div class="nav-separator"></div>

    <button class="nav-item {activeTab === 'home' ? 'active' : ''}" onclick={() => setActive('home')} title="Home">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M10.707 2.293a1 1 0 0 0-1.414 0l-7 7a1 1 0 0 0 1.414 1.414L4 10.414V17a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h0a1 1 0 0 1 1 1v3a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-6.586l.293.293a1 1 0 0 0 1.414-1.414l-7-7Z"/>
        </svg>
      </div>
      <span class="nav-label">Home</span>
    </button>

    <button class="nav-item {activeTab === 'device' ? 'active' : ''}" onclick={() => setActive('device')} title="My Device">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M5.5 3A2.5 2.5 0 0 0 3 5.5v6A2.5 2.5 0 0 0 5.5 14h9a2.5 2.5 0 0 0 2.5-2.5v-6A2.5 2.5 0 0 0 14.5 3h-9ZM2 15.5A1.5 1.5 0 0 1 3.5 14h13a1.5 1.5 0 0 1 1.5 1.5v.5a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1v-.5Z"/>
        </svg>
      </div>
      <span class="nav-label">My Device</span>
    </button>

    <button class="nav-item {activeTab === 'data' ? 'active' : ''}" onclick={() => setActive('data')} title="My Device Data">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M10 2a8 8 0 0 1 8 8h-8V2Z"/>
          <path d="M9 11v7.938A8.001 8.001 0 0 1 9 3v8h7.938A8.004 8.004 0 0 1 9 18.938V11Z"/>
        </svg>
      </div>
      <span class="nav-label">My device data</span>
    </button>

    <button class="nav-item color-green {activeTab === 'repair' ? 'active' : ''}" onclick={() => setActive('repair')} title="Device Repair Data">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M4 4.5C4 3.12 6.69 2 10 2s6 1.12 6 2.5V6c0 1.38-2.69 2.5-6 2.5S4 7.38 4 6V4.5Z"/>
          <path d="M4 8.497v2.998C4 12.876 6.69 14 10 14s6-1.124 6-2.505V8.497A10.766 10.766 0 0 1 10 10 10.767 10.767 0 0 1 4 8.497Z"/>
          <path d="M4 13.497v2.003C4 16.88 6.69 18 10 18s6-1.12 6-2.5v-2.003A10.766 10.766 0 0 1 10 15a10.767 10.767 0 0 1-6-1.503Z"/>
        </svg>
      </div>
      <span class="nav-label">Device repair data</span>
    </button>

    <button class="nav-item color-purple {activeTab === 'dev' ? 'active' : ''}" onclick={() => setActive('dev')} title="Dev Mode">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M6.854 5.146a.5.5 0 0 0-.708.708L9.293 9l-3.147 3.146a.5.5 0 0 0 .708.708l3.5-3.5a.5.5 0 0 0 0-.708l-3.5-3.5Z"/>
          <path d="M11.5 13a.5.5 0 0 0 0 1h4a.5.5 0 0 0 0-1h-4Z"/>
          <path d="M3.5 2A1.5 1.5 0 0 0 2 3.5v13A1.5 1.5 0 0 0 3.5 18h13a1.5 1.5 0 0 0 1.5-1.5v-13A1.5 1.5 0 0 0 16.5 2h-13Z"/>
        </svg>
      </div>
      <span class="nav-label">Dev mode</span>
    </button>

    <div class="nav-separator"></div>

    <button class="nav-item {activeTab === 'appliances' ? 'active' : ''}" onclick={() => setActive('appliances')} title="Home Appliances">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M10 2a5 5 0 0 1 2.905 9.072.5.5 0 0 0-.173.228l-.527 1.22A2.5 2.5 0 0 1 9.916 14h-.832a2.5 2.5 0 0 1-2.29-1.48l-.526-1.22a.5.5 0 0 0-.173-.228A5 5 0 0 1 10 2Z"/>
          <path d="M8.5 14.5V16a1 1 0 0 0 1 1h1a1 1 0 0 0 1-1v-1.5h-3Z"/>
          <path d="M10.5 18.5a.5.5 0 0 0-.5-.5h-1a.5.5 0 0 0-.5.5v.5a.5.5 0 0 0 .5.5h1a.5.5 0 0 0 .5-.5v-.5Z"/>
        </svg>
      </div>
      <span class="nav-label">Home appliances</span>
    </button>

    <button class="nav-item color-orange {activeTab === 'industrial' ? 'active' : ''}" onclick={() => setActive('industrial')} title="Industrial Appliances">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M3 18V9h3V6h3V3h5v3h3v12H3Z"/>
          <path d="M6 11h2v2H6v-2Zm3 0h2v2H9v-2Zm3 0h2v2h-2v-2Z"/>
          <path d="M6 14h2v2H6v-2Zm3 0h2v2H9v-2Zm3 0h2v2h-2v-2Z"/>
        </svg>
      </div>
      <span class="nav-label">Industrial Appliances</span>
    </button>

    <div class="nav-spacer"></div>

    <button class="nav-item {activeTab === 'settings' ? 'active' : ''}" onclick={() => setActive('settings')} title="Settings">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M10.002 3.154a6.85 6.85 0 0 1 1.875.265.623.623 0 0 1 .46.538l.142 1.258a1.14 1.14 0 0 0 1.589.92l1.157-.507a.623.623 0 0 1 .706.145 8.121 8.121 0 0 1 1.828 3.145.621.621 0 0 1-.224.684l-1.027.757a1.14 1.14 0 0 0 0 1.835l1.027.757a.622.622 0 0 1 .224.684 8.121 8.121 0 0 1-1.828 3.145.623.623 0 0 1-.706.145l-1.163-.51a1.14 1.14 0 0 0-1.588.918l-.14 1.26a.622.622 0 0 1-.475.535 7.89 7.89 0 0 1-3.654 0 .622.622 0 0 1-.475-.536l-.139-1.258a1.14 1.14 0 0 0-1.588-.916l-1.163.509a.623.623 0 0 1-.706-.145 8.121 8.121 0 0 1-1.828-3.145.621.621 0 0 1 .224-.684l1.027-.757a1.14 1.14 0 0 0 0-1.835l-1.027-.757a.621.621 0 0 1-.224-.684 8.121 8.121 0 0 1 1.828-3.145.623.623 0 0 1 .706-.145l1.157.508a1.14 1.14 0 0 0 1.589-.921l.14-1.258a.623.623 0 0 1 .46-.538 6.86 6.86 0 0 1 1.895-.265h.007ZM10 7.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5Z"/>
        </svg>
      </div>
      <span class="nav-label">Settings</span>
    </button>

    <button class="nav-item {activeTab === 'account' ? 'active' : ''}" onclick={() => setActive('account')} title="Account">
      <div class="icon-box">
        <svg width="20" height="20" viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg">
          <path d="M10 2a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z"/>
          <path d="M5 13a3 3 0 0 0-3 3v1.5a.5.5 0 0 0 .5.5h15a.5.5 0 0 0 .5-.5V16a3 3 0 0 0-3-3H5Z"/>
        </svg>
      </div>
      <span class="nav-label">Account</span>
    </button>

  </nav>
</div>