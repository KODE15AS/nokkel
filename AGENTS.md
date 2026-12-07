# AGENTS.md — nokkel-drengen

Følg RAVEN-normene i `raven-platform/README.md`. Start hver chat med å lese
`handover/HANDOVER.md`.

## Denne drengen

`nokkel` eier hele adgangskjeden selv: innlogging (registrert mobil),
roller, dører/porter, gjestelenker og hendelseslogg. Andre drenger brukes
slik:

| Behov | Eier | Hvordan |
|---|---|---|
| Personregister (navn, mobil, nokkel-JSON i «Adresse 2») | `regnskapssjef` (Fiken) | API hos regnskapssjef — `nokkel` har ingen Fiken-nøkkel |
| Offentlig navn og TLS | `web-gateway` | Én Caddy-blokk, ren videresending |
| DNS | `deploi-dns` | A-post for `nokkel.kode15.app` |
| Shelly-releer | `enhetsnett` | Direkte RPC fra containeren |
| SMS | GatewayAPI (`raven-platform/docs/kontoer/gatewayapi.md`) | Egen nøkkel i `.env` |
| Tilsyn | `sikkerhetssjef` | Henter `GET /api/hendelser` |

Behov hos andre drenger meldes som peker i eier-repoet (norm «eksponering»).
Secrets (Shelly-passord, SMS-nøkkel, sesjonsnøkkel) bor i `.env`, chmod 600.
