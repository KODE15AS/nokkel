import { writable } from 'svelte/store'

// Ledd etter «Startside / Nøkkel». Sidene setter sitt eget: [{ navn, href? }].
export const smuler = writable([])
