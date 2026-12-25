// Écrase la pièce de la scène 10 comme la page le fait, par le fil de l'essai (`docs/ecrasement.js`), dans une instance neuve
// du module, et écrit la mémoire que ce fil dit avoir prise (étape 36), sur le modèle de `tests/etape_33/fil-wasm.mjs`. La
// mémoire d'un module ne rétrécit pas : sa taille à la fin est la plus haute.
//
// Usage : node memoire-wasm.mjs <mycelium.wasm> <ecrasement.js> <graine>
//
// Il écrit sur la sortie standard six nombres séparés par une espace : l'issue de l'essai, les nœuds du réseau écrasé, les
// termes de sa factorisation, la mémoire du module en Mo, la durée de l'essai que le fil dit, et la durée du fil entier mesurée
// ici, en secondes. Aucune dépendance : les modules intégrés de Node seulement.

import { readFileSync } from "node:fs";

const [, , cheminModule, cheminFil, graine] = process.argv;
if (!cheminModule || !cheminFil || !/^[0-9]+$/.test(graine ?? "")) {
  console.error("usage : node memoire-wasm.mjs <mycelium.wasm> <ecrasement.js> <graine>");
  process.exit(1);
}
const compile = new WebAssembly.Module(readFileSync(cheminModule));

// L'empreinte de la colonie, que le fil vérifie : lue dans une autre instance, comme la page.
const m = new WebAssembly.Instance(compile, {}).exports;
m.mycelium_colonie_choisir(10);
m.mycelium_colonie_demarrer(Number(graine));
m.mycelium_colonie_avancer(100);
let empreinte = "";
for (let i = 0; i < 8; i++) empreinte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");

// Le texte du fil, exécuté avec un faux `self`.
const messages = [];
const faux = { onmessage: null, postMessage: (donnees) => messages.push(donnees) };
new Function("self", "WebAssembly", "performance", "fetch", "importScripts", "XMLHttpRequest", readFileSync(cheminFil, "utf8"))(
  faux,
  WebAssembly,
  performance,
);
const debut = performance.now();
await faux.onmessage({ data: { module: compile, scene: 10, graine: Number(graine), pas: 100, empreinte } });
const secondes = (performance.now() - debut) / 1000;
const [d] = messages;
if (messages.length !== 1 || d.erreur !== undefined) {
  console.error(`le fil rend ${messages.length} message(s) : ${d?.erreur}`);
  process.exit(1);
}
process.stdout.write(`${d.issue} ${d.noeuds.length / 3} ${d.termes} ${d.memoire} ${d.duree} ${secondes}\n`);
