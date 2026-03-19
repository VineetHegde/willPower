// src/stores/theme.js
import { writable } from 'svelte/store';

// Default to 'true' (Dark Mode)
export const isDarkMode = writable(true);