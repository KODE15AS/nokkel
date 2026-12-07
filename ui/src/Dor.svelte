<script>
  import { api } from './api.js'
  import { smuler } from './smuler.js'

  export let id

  let dor = null
  let tilstand = 'laster'
  let feil = ''

  smuler.set([{ navn: 'Dør' }])

  async function apne() {
    tilstand = 'apner'
    feil = ''
    try {
      await api(`/api/dorer/${id}/apne`, { metode: 'POST' })
      tilstand = 'apnet'
    } catch (e) {
      tilstand = 'feil'
      feil = e.message
    }
  }

  // QR-skanning åpner døren med én gang for registrerte telefoner med adgang.
  api(`/api/dorer/${id}`)
    .then((d) => {
      dor = d
      smuler.set([{ navn: d.navn }])
      if (d.tilgang) apne()
      else tilstand = 'ingen'
    })
    .catch((e) => {
      tilstand = 'feil'
      feil = e.message
    })
</script>

<section class="dorside">
  <p class="k15-kicker">Dør</p>
  <h1>{dor ? dor.navn : 'Dør'}</h1>
  {#if tilstand === 'laster'}
    <p>Laster …</p>
  {:else if tilstand === 'apner'}
    <div class="sirkel">Åpner …</div>
  {:else if tilstand === 'apnet'}
    <div class="sirkel ok">Åpnet</div>
    <p>Lampen ved porten lyser når kommandoen er mottatt.</p>
    <button class="k15-btn k15-btn-secondary" on:click={apne}>Åpne igjen</button>
  {:else if tilstand === 'ingen'}
    <p class="melding">Denne telefonen har ikke adgang til {dor.navn}. Be en admin om adgang.</p>
  {:else}
    <p class="melding feil">{feil}</p>
    {#if dor && dor.tilgang}
      <button class="k15-btn k15-btn-primary" on:click={apne}>Prøv igjen</button>
    {/if}
  {/if}
  <p class="lenker"><a href="/">Mine dører</a></p>
</section>
