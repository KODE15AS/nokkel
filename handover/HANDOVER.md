# HANDOVER nokkel — levende dokument

Dato: 2026-12-07. Skrevet av Cursor-agent etter utredning med Jørn (chat 0,
startet i `raven-platform` og flyttet hit). Utviklingen har ikke startet.

## Bakgrunn

Utgangspunktet var to utkast fra Jørn, evaluert etter norm «mythbusters»:

- 2026-11-26 «Design Spec Innlogging, Autentisering og Kontrollplan i
  KODE15» — felles identitetsmotor i `web-gateway`, `github-portvakt`,
  kontrollpanel og Swarm. Forkastet som helhet.
- 2026-12-07 «Oppdatert nøkkel-spec for kode15.app» — denne drengen.
  Produktet og webflaten beholdt; identitetsgrunnmuren forenklet etter
  beslutningene under.

KODE15 er en liten organisasjon med små konsekvenser ved brudd og aktiv
overvåking fra Sikkerhetssjefen. Løsningen er derfor **bevisst forenklet**;
forenklingene er beslutninger, ikke glemte risikoer.

## Beslutninger (2026-12-07 — ikke re-diskuter uten grunn)

1. **Alt samles i `nokkel`.** Ingen felles innloggingsdrengr, ingen
   identitet i `web-gateway`, ingen injiserte aktørheadere. `nokkel` setter
   egen sesjonscookie (`HttpOnly`, `Secure`, `SameSite=Strict`).
2. **Ingen GitHub i `nokkel`.** Admin er en rolle på en registrert mobil.
3. **Fiken er personregisteret.** Bare Jørn, Regnskapssjefen og
   Sikkerhetssjefen har Fiken-tilgang. To slags personer (2026-12-07):
   **ansatte og studenter** er egen kontakt som privatperson og
   leverandør (Fikens råd uten lønnsmodul; Jørn lagt inn slik) — JSON i
   «Adresse 2» på kontakten; **leietagere** er kontaktpersoner under
   firmaet (kunde) — JSON i «Adresse 2» på kontaktpersonen, så den ikke
   havner på fakturaer. Notatfeltet er forkastet: `notes` er read-only i
   API-et og en logg, ikke et felt. «Adresse 2» (`streetAddressLine2`,
   maks 250 tegn) holder en kompakt
   JSON med header om at den kun redigeres maskinelt, f.eks.
   `{"_":"MASKINELT – IKKE REDIGER","v":1,"r":["admin"],"d":["d1","p2"]}`.
   Ingen hemmeligheter i JSON-en. Mobilnummer er påkrevd for leietagere.
4. **Registrert mobil er nøkkelen.** Admin sender registreringslenke på SMS
   til nummeret i Fiken; åpnes den på telefonen, utstedes et langlivet
   enhetstoken (cookie; kun hash lagres). Tilbaketrekking i `/admin`.
   Passkeys kan erstatte enhetstokenet senere.
5. **Gjester** får tidsbegrenset lenke (`/g/<token>`) per Shelly-enhet på
   SMS. Utstedes av admin og av registrerte leietagere for egne eller
   dedikerte dører. Ruten er åpen; token er tilfeldig, kortlivet, lagres
   som hash, og ruten har forespørselsgrense.
6. **QR-kode per dør først** (`/d/<port-id>`); NFC senere. Siden åpner
   automatisk via JavaScript-`POST` etter lasting — aldri på `GET` — slik
   at lenkeforhåndsvisninger ikke åpner dører. Fjernåpning fra `/admin`.
7. **Shelly i `enhetsnett`, sikkerhet som en portåpner-puck.** Ingen
   fortigate-bestilling. Lokalt passord på hver Shelly og auto-av-timer i
   selve releet. *Passord utsatt (Jørn 2026-12-07): ikke passord ennå.*
8. **Åpen/lukket-signal** (magnetkontakt på Shelly-inngangen) på dører og
   porter, for å verifisere at de er lukket.
9. **Ingen brannliste** i denne drengen.
10. **Feilsituasjoner:** alle dører og porter kan åpnes manuelt innenfra.
11. **Ingen avhengighet til Journalen, dorkiosk eller meldingsbroker.**
    Sikkerhetssjefen henter `GET /api/hendelser`; webhook og Journalen
    kobles på senere.
12. **Stack:** Rust-backend (Python bare der nødvendig), SvelteKit-PWA
    (mobil først, mørkt tema, høy kontrast), SQLite på `/data`. Én
    container på raven uten publiserte porter. Ingen Swarm.

## Arkitektur i korte trekk

- Lokal kopi av Fiken-data i SQLite, synket jevnlig via `regnskapssjef`,
  slik at dørene virker når Fiken er nede. Avsluttet kontakt i Fiken
  stenger tilgang ved neste synk.
- Ruter: `/` (mine dører), `/d/<port-id>`, `/g/<token>`, `/admin`,
  `/logg`, `/api/hendelser`.
- Hendelser: åpning forsøkt/innvilget/avvist, dør åpnet/lukket (fra
  magnetkontakt), gjestenøkkel brukt, admin-handlinger.

## Avhengigheter som må meldes

- [x] **regnskapssjef: skrivetest av «Adresse 2»** (ordre
      `2026-12-07-nokkel-adresse2-test`): **maks 250 tegn** på kontakt og
      kontaktperson; JSON med æøå lagres uendret; for lang verdi avvises
      (HTTP 400), kuttes ikke. JSON-formatet må holdes under 250 tegn.
- [ ] **regnskapssjef:** API for å lese personer og bestille «Adresse 2»
      — peker levert 2026-12-07
      (`regnskapssjef/handover/2026-12-07-peker-fra-nokkel-person-api.md`).
- [ ] **web-gateway:** Caddy-blokk for `nokkel.kode15.app`.
- [x] **deploi-dns:** A-post `nokkel.kode15.app` → 62.92.43.149
      (deploi-dns `9e74252`, 2026-12-07, Jørn-klarsignal). Trengs for
      GatewayAPI-hvitelisten.
- [ ] **raven-platform:** fjern Docker Swarm fra norm «stack».

## Etapper (grov skisse, 2026-12-07)

### Etappe 1 — Ny bruker, verifisert mobil, admin og QR-koder

Test med Jørn, Jørns mobil og én Shelly 2PM Gen4 på «Testrigg port»
(`docs/hw/shelly-2pm-gen4/`).

- [x] **Shelly for «Testrigg port» satt opp og benktestet** (2026-12-07):
      10.10.0.18, fw 2.1.1, switch-profil, skript, AP/Cloud/Matter av,
      passord av inntil videre (Jørn); nås fra `enhetsnett`. LED-kvittering og S2 → O1 → LED
      verifisert på benken.
      Gjenstår ved porten: måle felles = 0 V, koble O1 og S2, teste
      steglogikk og gangtid (`docs/hw/testrigg-port/README.md`).
- [ ] Drengr-skjelett: Rust-backend, SvelteKit-PWA, SQLite på `/data`,
      compose på raven i `enhetsnett`, `.env.example`.
- [ ] Første admin: engangs oppstartslenke laget på raven
      (kommandolinje), siden ingen admin finnes ennå.
- [ ] **Ny bruker** i `/admin`: navn, mobil, rolle (admin/leietager/
      student), dørgrupper. Personen legges i Fiken som kontaktperson med
      nokkel-JSON i «Adresse 2» via ordre i `regnskapssjef` (godkjennes
      med knappen der), og speiles i lokal SQLite.
- [ ] **Verifisering av mobil:** SMS med registreringslenke (GatewayAPI);
      åpnes den på telefonen, utstedes enhetstoken. Tilbaketrekking.
- [ ] **Dører og porter** i `/admin`: navn, Shelly-adresse, kanal,
      pulslengde, dørgruppe. Første: «Testrigg port».
- [ ] **QR-koder:** utskriftsside per dør (A6-etikett: dørnavn, KODE15-
      logo, QR til `https://nokkel.kode15.app/d/<port-id>`).
- [ ] **Åpning:** `/` (mine dører) og `/d/<port-id>` med JavaScript-`POST`;
      fjernåpning fra `/admin`. Enkel hendelseslogg.
- [ ] Tilgang under test: Tailscale/kontor-wifi først; offentlig navn
      (peker til `deploi-dns` og `web-gateway`) når testen er grønn.
- [ ] **Ferdig når:** Jørn registrerer seg selv som ny bruker, verifiserer
      mobilen på SMS, skriver ut QR-koden for «Testrigg port», skanner den
      og releet klikker — og fjernåpning fra `/admin` virker.

### Etappe 2 — Dørstatus, logg og tilsyn

- [ ] Magnetkontakt på S1 (åpen/lukket), status i `/` og `/logg`.
- [ ] 24 V LED-lampe på O2: tennes ved hver puls på O1 og lyser i
      gangtiden (`docs/hw/testrigg-port/shelly-skript.js`).
- [ ] Trykknapp innside på S2: én puls på O1, styrekortets steglogikk gjør
      åpne – stopp – lukke – stopp – motsatt.
- [ ] Shelly-passord og auto-av-timer satt og verifisert.
- [ ] `GET /api/hendelser` for sikkerhetssjef.

### Etappe 3 — De ni bachelorstudentene

- [ ] Flere brukere, dørgrupper i praksis, tilbaketrekking testet.
- [ ] Ekte dører/porter (vurder Shelly 1 Gen4 der porten krever
      potensialfri kontakt).

### Etappe 4 — Gjester og leietagere

- [ ] Gjestelenker på SMS per Shelly, tidsbegrenset.
- [ ] Leietagere utsteder gjestelenker for egne/dedikerte dører.

### Etappe 5 — Senere

- [ ] NFC, passkeys, wifiomada-tilstedeværelse, dorkiosk, Journalen.
