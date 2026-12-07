# nokkel

Drengen som eier KODE15s **adgang og identifisering**: hvem som er
registrert, hvilken mobiltelefon som er deres nøkkel, og hvilke dører og
porter de får åpne. Dørene styres av Shelly-releer i `enhetsnett`; brukerne
åpner med mobilen via QR-kode på døra, og gjester får tidsbegrensede
lenker på SMS. Drengr under Sikkerhetssjefen (norm «organisasjon»).

## Lenker

| Hva | Tilgang | URL |
|---|---|---|
| Dette repoet på GitHub (privat) | 🌐 Krever innlogging | https://github.com/KODE15AS/nokkel |
| Webflaten (planlagt) | 🌐 Offentlig | https://nokkel.kode15.app |
| Webflaten under test | 🔒 Tailscale | http://100.65.19.39:8110 |
| Admin under test | 🔒 Tailscale | http://100.65.19.39:8110/admin |
| web-gateway (navn, TLS, ruting) | 🌐 Katalog | https://web-gateway.kode15.app |

🌐 = internett · 🔒 = internt (Tailscale/web-gateway)

## Status: etappe 1 bygget, i test på Tailscale

Se [`handover/HANDOVER.md`](handover/HANDOVER.md) for beslutningene,
drift («Slik kjører det») og etappene. Maskinvare med datablad: [`docs/hw/`](docs/hw/).
