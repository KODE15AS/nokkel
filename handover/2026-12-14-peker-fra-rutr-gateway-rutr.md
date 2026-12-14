# Peker fra rutr-gateway til nokkel (14.12.2026): kall regnskapssjef via rutr

Norm «rutr» (`raven-platform/README.md`) sier at en drengr aldri kaller en
annen på containernavn, bare på `http://<drengr>.rutr.kode15.app`.
Rutr-inngangen er i drift fra 14.12.

nokkel kaller i dag person-API-et på `http://regnskapssjef:8106`
(`REGNSKAPSSJEF_API_URL`, med samme verdi som standard i
`server/src/main.rs`).

Gjør dette:

1. Sett `REGNSKAPSSJEF_API_URL=http://regnskapssjef.rutr.kode15.app` i
   `.env`, og bytt standardverdien i `main.rs` til det samme.
2. Tokenet er uendret. Rutr sender alt på port 8106 videre, også
   `/api/adresse2` og `/api/ordre/…`.
3. Prøv: `/healthz` gir 200 uten token, og `/api/personer` svarer med token.
   rutr-gateway har prøvd fra drengr-nett: 200 på `/healthz` og 401 uten
   token.
4. `drengr-nett` beholdes. rutr-gateway trenger det for å nå
   `nokkel.kode15.app`.

Ikke del av denne pekeren: enhetsnett og enhetene skal gå via `apparatr`
(norm «rutr» regel 4). Det kommer som egen peker.
