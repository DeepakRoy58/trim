<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  let page = 'overview';
  let sample: any = null;
  let cmdOpen = false;
  let paused = false;
  async function refresh() {
    const raw = await invoke<string>('get_sample');
    sample = JSON.parse(raw);
  }
  refresh();
  setInterval(refresh, 2000);
  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); cmdOpen = !cmdOpen; }
    if (e.key === 'Escape') cmdOpen = false;
  }
  async function togglePause() { paused = !paused; }
</script>

<svelte:window on:keydown={onKey} />

<div class="layout">
  <aside class="sidebar">
    <div class="brand">trim</div>
    <button class="nav" class:active={page==='overview'} on:click={() => page='overview'}>overview</button>
    <button class="nav" class:active={page==='crash'} on:click={() => page='crash'}>crash reports</button>
    <button class="nav" class:active={page==='setup'} on:click={() => page='setup'}>setup</button>
    <div class="profiles">
      <div class="group">profiles</div>
      {#each ['ide','docker','browse','saver'] as p}
        <button class="radio">{p}</button>
      {/each}
    </div>
    <div class="status">trim is {paused ? 'paused' : 'on'}</div>
  </aside>
  <main class="main">
    <header class="header">
      <span class="title">{page}</span>
      <button on:click={togglePause}>{paused ? 'resume trim' : 'pause trim'}</button>
    </header>
    <div class="content">
      {#if page === 'overview'}
        {#if sample}
          <div class="big">{((sample.mem.total_kb - sample.mem.available_kb)/1024/1024).toFixed(2)} <span class="unit">gib</span></div>
          <div class="sub">of {(sample.mem.total_kb/1024/1024).toFixed(2)} gib in use</div>
          <div class="props">
            <span>free {(sample.mem.available_kb/1024/1024).toFixed(2)} gib</span>
            <span>pressure {sample.pressure.some_avg10}</span>
            <span>swap {(sample.mem.swap_free_kb/1024).toFixed(0)} mb free</span>
            <span>cpu {sample.cpu.usage_percent.toFixed(1)}%</span>
            <span>temp {sample.cpu.temp_c ?? 'n/a'} c</span>
          </div>
          <div class="bar"><div class="fill" style="width:{((sample.mem.total_kb-sample.mem.available_kb)/sample.mem.total_kb*100).toFixed(1)}%"></div></div>
        {:else}
          <p>loading...</p>
        {/if}
      {:else if page === 'crash'}
        <p>no crash reports yet. trim records a black box; after an unclean shutdown a report appears here.</p>
      {:else if page === 'setup'}
        <div class="row"><div><strong>zram</strong><p>about 60 percent of ram as compressed swap.</p></div><button>enable</button></div>
        <div class="row"><div><strong>earlyoom</strong><p>kill runaway processes before the system freezes.</p></div><button>enable</button></div>
        <div class="row"><div><strong>intellij heap cap</strong><p>cap idea.vmoptions heap.</p></div><button>apply</button></div>
        <div class="row"><div><strong>cpu controller delegation</strong><p>delegate cpu to user manager.</p></div><button>fix</button></div>
      {/if}
    </div>
  </main>
</div>

{#if cmdOpen}
  <div class="overlay" on:click={() => cmdOpen=false}>
    <div class="menu" on:click|stopPropagation>
      <input placeholder="filter commands..." autofocus />
      <ul>
        <li on:click={() => {page='overview'; cmdOpen=false;}}>go to overview</li>
        <li on:click={() => {page='crash'; cmdOpen=false;}}>go to crash reports</li>
        <li on:click={() => {page='setup'; cmdOpen=false;}}>go to setup</li>
        <li on:click={() => {togglePause(); cmdOpen=false;}}>pause or resume trim</li>
      </ul>
    </div>
  </div>
{/if}

<style>
  :global(html), :global(body) { background: #0f1011; color: #f7f8f8; font-family: 'SF Pro Display', system-ui, sans-serif; font-size: 13px; margin:0; height:100%; }
  .layout { display: flex; height: 100vh; }
  .sidebar { width: 220px; background: #0b0c0d; padding: 16px 12px; display: flex; flex-direction: column; gap: 4px; }
  .brand { font-weight: 500; font-size: 15px; margin-bottom: 12px; }
  .nav { background: transparent; border: none; color: #8a8f98; text-align: left; padding: 6px 8px; border-radius: 4px; cursor: pointer; }
  .nav.active { background: #1c1d20; color: #f7f8f8; }
  .profiles { margin-top: 16px; }
  .group { color: #62666d; font-size: 12px; margin-bottom: 4px; }
  .radio { background: transparent; border: none; color: #8a8f98; text-align: left; padding: 4px 8px; cursor: pointer; width: 100%; }
  .status { margin-top: auto; color: #8a8f98; font-size: 12px; }
  .main { flex: 1; display: flex; flex-direction: column; }
  .header { height: 44px; border-bottom: 1px solid #232427; display: flex; align-items: center; justify-content: space-between; padding: 0 16px; }
  .title { font-weight: 500; }
  .content { padding: 24px; }
  .big { font-size: 48px; font-weight: 500; font-variant-numeric: tabular-nums; }
  .unit { font-size: 16px; color: #8a8f98; }
  .sub { color: #8a8f98; margin-bottom: 12px; }
  .props { display: flex; gap: 16px; color: #8a8f98; font-size: 12px; margin-bottom: 12px; flex-wrap: wrap; }
  .bar { height: 6px; background: #232427; border-radius: 3px; overflow: hidden; }
  .fill { height: 100%; background: #5e6ad2; }
  .row { display: flex; justify-content: space-between; align-items: center; padding: 12px 0; border-bottom: 1px solid #232427; }
  .row p { color: #8a8f98; font-size: 12px; margin: 2px 0 0; }
  button { background: #5e6ad2; color: #fff; border: none; padding: 6px 12px; border-radius: 4px; cursor: pointer; font-size: 13px; }
  .overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.5); display: flex; justify-content: center; padding-top: 80px; }
  .menu { background: #16171a; border: 1px solid #232427; border-radius: 8px; width: 560px; padding: 12px; box-shadow: 0 20px 60px rgba(0,0,0,0.5); }
  input { width: 100%; background: #0f1011; border: 1px solid #232427; color: #f7f8f8; padding: 8px; border-radius: 4px; }
  ul { list-style: none; padding: 0; margin: 8px 0 0; }
  li { padding: 6px 8px; border-radius: 4px; cursor: pointer; }
  li:hover { background: #1c1d20; }
</style>
