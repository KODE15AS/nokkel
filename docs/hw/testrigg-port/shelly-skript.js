// nokkel — Testrigg port (Shelly 2PM Gen4, 24 V DC)
// Krever: input:1 (S2) type "button"; switch:0 og switch:1 in_mode "detached".
// Styrekortets steglogikk gjør åpne – stopp – lukke – stopp – motsatt på én puls.

let PULS_S = 1;
let GANGTID_S = 20;

Shelly.addEventHandler(function (e) {
  if (e.component === "input:1" && e.info.event === "single_push") {
    Shelly.call("Switch.Set", { id: 0, on: true, toggle_after: PULS_S });
  }
});

Shelly.addStatusHandler(function (s) {
  if (s.component === "switch:0" && s.delta && s.delta.output === true) {
    Shelly.call("Switch.Set", { id: 1, on: true, toggle_after: GANGTID_S });
  }
});
