// Découpe des fichiers STL par le fil de la page (`docs/decoupe.js`), sans navigateur, puis fait pousser une colonie dans
// chaque objet comme la page le fait, dans une autre instance du module (étape 38).
//
// Usage : node objet-wasm.mjs <mycelium.wasm> <decoupe.js> <fichier.stl>…
//
// Le texte du fil est exécuté avec un faux `self`, sans `fetch` ni `XMLHttpRequest`. Pour chaque fichier, une ligne sur la
// sortie standard : `code detail` pour un refus ; pour un objet, `1`, ses trois dimensions, ses cases, ses triangles, le côté
// d'une case (les 16 chiffres de ses bits), ses arêtes ouvertes, ses morceaux, puis l'empreinte de la
// colonie de graine 1 après 20 pas. La dernière ligne : l'empreinte de l'exemple du module, graine 1, à la fin de la scène.
// Aucune dépendance : les modules intégrés de Node seulement.

import { readFileSync } from "node:fs";

const [, , cheminModule, cheminFil, ...fichiers] = process.argv;
if (!cheminModule || !cheminFil) {
  console.error("usage : node objet-wasm.mjs <mycelium.wasm> <decoupe.js> <fichier.stl>…");
  process.exit(1);
}
const compile = new WebAssembly.Module(readFileSync(cheminModule));
const messages = [];
const faux = { onmessage: null, postMessage: (donnees) => messages.push(donnees) };
new Function("self", "fetch", "importScripts", "XMLHttpRequest", readFileSync(cheminFil, "utf8"))(faux);

const tampon = new DataView(new ArrayBuffer(8));
function bits(valeur) {
  tampon.setFloat64(0, valeur);
  return tampon.getBigUint64(0).toString(16).padStart(16, "0");
}
function empreinte(m, pas) {
  if (m.mycelium_colonie_choisir(11) >>> 0 !== 1) return "pas de scène 11";
  m.mycelium_colonie_demarrer(1);
  m.mycelium_colonie_avancer(pas ?? m.mycelium_colonie_duree());
  let texte = "";
  for (let i = 0; i < 8; i++) texte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
  return texte;
}

for (const chemin of fichiers) {
  const octets = readFileSync(chemin);
  const fichier = { arrayBuffer: async () => octets.buffer.slice(octets.byteOffset, octets.byteOffset + octets.length) };
  await faux.onmessage({ data: { module: compile, fichier } });
  const d = messages.pop();
  if (messages.length > 0 || d.erreur) {
    console.error(`${chemin} : ${d.erreur ?? "plusieurs réponses"}`);
    process.exit(1);
  }
  if (d.code !== 1) {
    console.log(`${d.code} ${d.detail}`);
    continue;
  }
  const m = new WebAssembly.Instance(compile, {}).exports;
  const [largeur, hauteur, profondeur] = d.dimensions;
  m.mycelium_objet_poser(largeur, hauteur, profondeur);
  d.rangees.forEach((mot, i) => m.mycelium_objet_poser_rangee(i % hauteur, Math.floor(i / hauteur), mot));
  const nombres = [...d.dimensions, d.cases, d.triangles, bits(d.coteDeCase), d.aretesOuvertes, d.morceaux];
  console.log(`1 ${nombres.join(" ")} ${empreinte(m, 20)}`);
}
const m = new WebAssembly.Instance(compile, {}).exports;
if (m.mycelium_colonie_choisir(11) >>> 0 !== 0) {
  console.error("un module neuf a déjà une scène 11");
  process.exit(1);
}
m.mycelium_objet_exemple();
console.log(empreinte(m));
