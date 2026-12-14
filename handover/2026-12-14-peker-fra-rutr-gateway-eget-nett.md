# Peker fra rutr-gateway: nokkel går over til eget nett i rutr (14.12.2026)

Jørn har besluttet at Øst-Vest ikke skal ha hemmeligheter (norm «rutr»
regel 2, norm «kontoer»). Rutr kjenner nå igjen hvem som kaller ut fra
drengens eget nett, sjekker tilgangslisten i drengregisteret og setter
`X-Rutr-Drengr`. Kontrakten står i `rutr-gateway/README.md` («Identitet i
rutr og `X-Rutr-Drengr`»). nokkel er første drengr som går over.

## Bestilling

- [ ] Bytt `drengr-nett` med `rutr-nokkel` i `docker-compose.yml`, og
      behold `enhetsnett`:

      networks:
        - rutr-nokkel
        - enhetsnett
      ...
      networks:
        rutr-nokkel:
          name: rutr-nokkel
          external: true

      Nettet finnes allerede (rutr-gateway eier det, `172.31.200.160/28`,
      rutr-gateway er `172.31.200.162`).
- [ ] `docker compose up -d`. Ingen kodeendring: `REGNSKAPSSJEF_API_URL`
      er fortsatt `http://regnskapssjef.rutr.kode15.app`. På `rutr-nokkel`
      slås navnet opp til rutr direkte.
- [ ] Prøv fra containeren:
      `http://rutr-gateway.rutr.kode15.app/rutr-hvem` skal svare `nokkel`,
      synken mot regnskapssjef skal virke som før, og
      `https://nokkel.kode15.app` skal svare 200.
- [ ] Tokenet `shared/regnskapssjef-nokkel` sendes **som før**. Det
      fjernes først når regnskapssjef har gått over og godtar headeren
      (egen peker).

Meld fra i `rutr-gateway/handover/` når nokkel står på `rutr-nokkel`.

## Senere (ikke nå)

- `nokkel/hendelser`: sikkerhetssjef henter ikke `/api/hendelser` ennå,
  og sikkerhetssjef bor på Ravto, der rutr ennå ikke ser hvilken drengr
  som kaller. Tokenet blir til Ravto har identitet, eller fjernes hvis
  hentingen aldri tas i bruk.
- Når nokkel skal ta imot Øst-Vest-kall: stol på `X-Rutr-Drengr` bare fra
  `172.31.200.162`.
