import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';

// Define the shape of our new Capabilities
interface Capabilities {
  supports_battery_limit: boolean;
  limit_value: number;
  supports_thermal: boolean;
}

interface SystemInfo {
  manufacturer: string;
  model: string;
  capabilities: Capabilities;
}

// Initialize with safe default fallbacks
export const systemInfo = writable<SystemInfo>({ 
  manufacturer: "Detecting...", 
  model: "...",
  capabilities: {
    supports_battery_limit: false,
    limit_value: 100,
    supports_thermal: false
  }
});

export async function fetchSystemInfo() {
  try {
    // 1. Ask Rust who made this laptop
    const info: { manufacturer: string, model: string } = await invoke('get_system_info');
    
    // 2. Pass that name right back to Rust to get the specific capabilities
    const caps: Capabilities = await invoke('get_capabilities', { manufacturer: info.manufacturer });
    
    // 3. Save it all to the global store
    systemInfo.set({
      manufacturer: info.manufacturer,
      model: info.model,
      capabilities: caps
    });
    
    console.log("Hardware:", info.manufacturer);
    console.log("Capabilities Loaded:", caps);
    
  } catch (error) {
    console.error("Failed to load system profile:", error);
  }
}

fetchSystemInfo();