# Peker fra raven-platform til nokkel (13.12.2026): norm «rutr»

Jørn besluttet 13.12.2026 norm «rutr» (`raven-platform/README.md`): all
trafikk mellom drengene (Øst-Vest) går via `rutr-gateway` på
`http://<drengr>.rutr.kode15.app`, og drengen `apparatr` overtar
`enhetsnett` og alle fysiske enheter.

Det som berører nokkel:

- `REGNSKAPSSJEF_API_URL=http://regnskapssjef:8106` skal bli
  `http://regnskapssjef.rutr.kode15.app` når rutr-inngangen er bygget.
- Shelly-releene på dørene styres i dag med direkte RPC fra containeren
  over `enhetsnett`. Målbildet er at nokkel går via `apparatr`s API, og
  forlater `enhetsnett`. Overgangen avtales med `apparatr`
  (`apparatr/handover/HANDOVER.md`, etappe 2).
- Lenken til katalogen i README-en flyttes til `rutr-gateway.kode15.app`
  når A-posten er på plass.
