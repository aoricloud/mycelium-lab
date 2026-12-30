// Joue le vrai fil de l'essai (`docs/ecrasement.js`) sur des objets posés, avec le vrai module (étape 39).
//
// Usage : node ecrasement-wasm.mjs <docs/mycelium.wasm> <docs/ecrasement.js> <demande>…
//
// Une demande : `<largeur>,<hauteur>,<profondeur>:<rangées en hexadécimal, séparées par des virgules>:<graine>:<pas>:<empreinte>`.
// Pour chacune, une ligne : `<issue> <bits de la raideur> <tenus> <poussés> <ponts> <poutres> <nœuds>`, ou `erreur <texte>`.

import { readFileSync } from "node:fs";

const [, , chemin, fil, ...demandes] = process.argv;
const module = await WebAssembly.compile(readFileSync(chemin));
const source = readFileSync(fil, "utf8");
for (const demande of demandes) {
  const [boite, rangees, graine, pas, empreinte] = demande.split(":");
  const reponse = await new Promise((rendre) => {
    const faux = { onmessage: null, postMessage: rendre };
    new Function("self", source)(faux);
    const cases = Uint32Array.from(rangees.split(","), (r) => parseInt(r, 16));
    faux.onmessage({ data: { objet: { dimensions: boite.split(",").map(Number), rangees: cases } } });
    faux.onmessage({ data: { module, scene: 11, graine: Number(graine), pas: Number(pas), empreinte } });
  });
  if (reponse.erreur) {
    console.log(`erreur ${reponse.erreur}`);
    continue;
  }
  const bits = new DataView(new ArrayBuffer(8));
  bits.setFloat64(0, reponse.raideur);
  const { issue, tenus, pousses, ponts, bouts, noeuds } = reponse;
  console.log([issue, bits.getBigUint64(0).toString(16).padStart(16, "0"), tenus, pousses, ponts, bouts.length / 2, noeuds.length / 3].join(" "));
}
