<script lang="ts">
  import MainContainer from '$lib/MainContainer/MainContainer.svelte';
  import OptimizeBattery from '$lib/HomePage/Functional Buttons/OptimizeBattery.svelte';
  import Button2 from '$lib/HomePage/Functional Buttons/Button2.svelte'; 
  import Button3 from '$lib/HomePage/Functional Buttons/Button3.svelte';
  import Button4 from '$lib/HomePage/Functional Buttons/Button4.svelte';
  import Button5 from '$lib/HomePage/Functional Buttons/Button5.svelte';
  import Button6 from '$lib/HomePage/Functional Buttons/Button6.svelte';
  import Button7 from '$lib/HomePage/Functional Buttons/Button7.svelte';

  import { batteryLevel } from '../stores/battery.js'; 
  
  // 1. Import our new hardware capabilities store
  import { systemInfo } from '../stores/system.js'; 
</script>

<div class="w-full flex flex-col justify-start pt-1 px-8 transition-colors duration-500">
  
  <div class="w-full flex justify-center transition-all duration-500">
    <div class="w-full max-w-4xl">
      <MainContainer batteryLevel={$batteryLevel} />
    </div>
  </div>

  <div class="w-full flex flex-row flex-wrap gap-8 justify-start items-start mt-16 pb-20">
    
    {#if $systemInfo.capabilities.supports_battery_limit}
      <OptimizeBattery />
    {/if}

    <Button2 />
    <Button3 />
    <Button4 />

    {#if $systemInfo.capabilities.supports_thermal}
      <Button5 />
    {/if}

    <Button6 />
    <Button7 />
  </div>

</div>