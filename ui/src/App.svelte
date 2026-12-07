<script>
  import Hjem from './Hjem.svelte'
  import Dor from './Dor.svelte'
  import Registrer from './Registrer.svelte'
  import Admin from './Admin.svelte'
  import Etiketter from './Etiketter.svelte'
  import { api } from './api.js'
  import { smuler } from './smuler.js'

  const [side, param] = location.pathname.split('/').filter(Boolean)

  let meg = null
  let megFeil = ''
  api('/api/meg').then((m) => (meg = m)).catch((e) => (megFeil = e.message))
</script>

{#if side === 'admin' && param === 'etiketter'}
  <Etiketter />
{:else}
  <header class="k15-header k-topp">
    <a href="https://kode15.app" aria-label="Til KODE15s startside">
      <img class="k15-logo" src="/kode15-app-logo.png" alt="KODE15.app" />
    </a>
    <nav class="k-meny" aria-label="Hovedmeny">
      <a href="/">Mine dører</a>
      {#if meg?.admin}<a href="/admin">Admin</a>{/if}
      <a class="k-meny-ekstra" href="https://kode15.app">kode15.app</a>
    </nav>
  </header>

  <div class="k-smuler-rad">
    <nav class="k15-smuler" aria-label="Brødsmuler">
      <a href="https://kode15.app">Startside</a>
      <span class="skille">/</span>
      {#if $smuler.length === 0}
        <span class="naa" aria-current="page">Nøkkel</span>
      {:else}
        <a href="/">Nøkkel</a>
        {#each $smuler as ledd, i}
          <span class="skille">/</span>
          {#if i < $smuler.length - 1 && ledd.href}
            <a href={ledd.href}>{ledd.navn}</a>
          {:else}
            <span class="naa" aria-current="page">{ledd.navn}</span>
          {/if}
        {/each}
      {/if}
    </nav>
  </div>

  <main class="k-main">
    {#if side === 'd' && param}
      <Dor id={param} />
    {:else if side === 'r' && param}
      <Registrer token={param} />
    {:else if side === 'admin'}
      <Admin />
    {:else}
      <Hjem {meg} feil={megFeil} />
    {/if}
  </main>

  <footer class="k15-footer">KODE 15 · Sagveien 15B · 1890 Rakkestad</footer>
  <div class="k15-footer-bottom">Adgang til dører og porter hos KODE15 AS · nokkel.kode15.app</div>
{/if}
