<script>
  import { api } from './api.js'

  let o = null
  let feil = ''
  api('/api/admin/oversikt').then((r) => (o = r)).catch((e) => (feil = e.message))
</script>

{#if feil}
  <p class="melding feil">{feil}</p>
{:else if o}
  <p class="ikke-utskrift">
    Én A6-etikett per dør. <button class="k15-btn k15-btn-primary" on:click={() => print()}>Skriv ut</button>
  </p>
  {#each o.dorer.filter((d) => d.aktiv) as d}
    <section class="etikett">
      <img class="logo" src="/kode15-app-logo.png" alt="KODE15.app" />
      <h2>{d.navn}</h2>
      <img class="qr" src="/api/admin/dorer/{d.id}/qr.svg" alt="QR-kode for {d.navn}" />
      <p>Skann med kameraet for å åpne</p>
      <small>{o.base_url.replace('https://', '')}/d/{d.id}</small>
    </section>
  {/each}
{/if}
