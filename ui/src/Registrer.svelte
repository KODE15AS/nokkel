<script>
  import { api } from './api.js'
  import { smuler } from './smuler.js'

  export let token

  let tilstand = 'klar'
  let feil = ''

  smuler.set([{ navn: 'Registrer telefonen' }])

  // Krever et trykk: forhåndsvisning av lenker i SMS-apper skal ikke bruke opp lenken.
  async function registrer() {
    tilstand = 'sender'
    try {
      await api('/api/registrer', { metode: 'POST', data: { token } })
      history.replaceState(null, '', '/')
      tilstand = 'ok'
    } catch (e) {
      tilstand = 'feil'
      feil = e.message
    }
  }
</script>

<section class="k15-card">
  <h1>Registrer telefonen</h1>
  {#if tilstand === 'ok'}
    <p>Telefonen er registrert. Legg gjerne Nøkkel på hjemskjermen.</p>
    <a class="k15-btn k15-btn-primary" href="/">Til mine dører</a>
  {:else if tilstand === 'feil'}
    <p class="melding feil">{feil}</p>
  {:else}
    <p>Trykk for å knytte denne telefonen til deg. Lenken virker én gang.</p>
    <button class="k15-btn k15-btn-primary" disabled={tilstand === 'sender'} on:click={registrer}>
      Registrer denne telefonen
    </button>
  {/if}
</section>
