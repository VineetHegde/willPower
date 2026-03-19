import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';

// Initialize with a loading state. 
// Can be a string ("No battery", "Loading...") or a number (85)
export const batteryLevel = writable<string | number>("Loading...");

export async function fetchBattery() {
  try {
    const level: string = await invoke('get_battery_level');
    
    if (level === "No battery") {
      batteryLevel.set(level);
    } else {
      batteryLevel.set(Number(level));
    }
  } catch (error) {
    console.error("Failed to fetch battery:", error);
    batteryLevel.set("No battery");
  }
}

// Start polling immediately, then check every 10 seconds
fetchBattery();
setInterval(fetchBattery, 10000);