<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  let sample: any = null;
  async function refresh() {
    const raw = await invoke<string>('get_sample');
    sample = JSON.parse(raw);
  }
  refresh();
  setInterval(refresh, 2000);
</script>

<main>
  <h1>trim</h1>
  {#if sample}
    <p>ram: {(sample.mem.total_kb - sample.mem.available_kb) / 1024 / 1024} of {sample.mem.total_kb / 1024 / 1024} gib</p>
    <p>pressure: {sample.pressure.some_avg10}</p>
    <p>cpu: {sample.cpu.usage_percent} temp: {sample.cpu.temp_c}</p>
    <p>swap free: {sample.mem.swap_free_kb} kb</p>
  {:else}
    <p>loading...</p>
  {/if}
</main>

<style>
  :global(html) { background: #0f1011; color: #f7f8f8; font-family: 'SF Pro Display', system-ui, sans-serif; font-size: 13px; }
  main { padding: 24px; }
</style>
