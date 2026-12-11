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
| SMS | GatewayAPI (`raven-platform/docs/kontoer/gatewayapi.md`) | Delt nøkkel fra Bitvordr (`shared/gatewayapi`) |
| Tilsyn | `sikkerhetssjef` | Henter `GET /api/hendelser` |

Behov hos andre drenger meldes som peker i eier-repoet (norm «eksponering»).
Hemmelighetene (GatewayAPI, regnskapssjef-tokenet, hendelser-tokenet) har
masterkopi i Bitwarden og leveres av Bitvordr som filer til `secrets/`
(gitignorert, 600). `docker-compose.yml` monterer dem som Compose-secrets.
Ny verdi: roter i Bitvordr, lever, og start containeren på nytt.
