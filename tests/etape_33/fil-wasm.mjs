// Joue le fil de l'essai (`docs/ecrasement.js`) sans navigateur pour les deux pièces de la scène 10 de la page (étape
// 33), et écrit ce qu'il renvoie, sur le modèle de `tests/etape_31/fil-wasm.mjs`.
//
// Usage : node fil-wasm.mjs <mycelium.wasm> <ecrasement.js>
//
// Le script lit le texte du fil et l'exécute avec un faux `self` : c'est le code du fil lui-même. Comme la page, il lui
// envoie le module déjà compilé, une scène, une graine, le pas 100 et l'empreinte de la colonie lue dans une autre
// instance du module ; pour chaque graine (244, puis 5014372, où la pièce ordinaire ne relie pas ses plaques), la pièce
// choisie (la scène 10) puis la pièce ordinaire (la scène 9), l'une après l'autre. Il écrit sur la sortie standard, une
// par ligne, `clé=valeur` :
//
//   fil_<scène>_<graine> : `issue,raideur,newtons,densite,tenus,pousses,ponts,termes,effort_max,delta,noeuds,poutres`,
//                          où `noeuds` et `poutres` sont les tailles des tableaux renvoyés (divisées par 3 et par 2) ;
//                          les f64 par les 16 chiffres de leurs bits ;
//   messages             : le nombre total de messages renvoyés (un par demande : 4).
//
// Aucune dépendance : les modules intégrés de Node seulement.

import { readFileSync } from "node:fs";

const [, , cheminModule, cheminFil] = process.argv;
if (!cheminModule || !cheminFil) {
  console.error("usage : node fil-wasm.mjs <mycelium.wasm> <ecrasement.js>");
  process.exit(1);
}
const compile = new WebAssembly.Module(readFileSync(cheminModule));
const source = readFileSync(cheminFil, "utf8");

const messages = [];
const faux = {
  onmessage: null,
  postMessage(donnees) {
    messages.push(donnees);
  },
};
new Function("self", "WebAssembly", "performance", "fetch", "importScripts", "XMLHttpRequest", source)(
  faux,
  WebAssembly,
  performance,
  undefined,
  undefined,
  undefined,
);

const tampon = new DataView(new ArrayBuffer(8));
function bits(valeur) {
  tampon.setFloat64(0, valeur);
  return tampon.getBigUint64(0).toString(16).padStart(16, "0");
}

/** L'empreinte de la colonie de cette scène et de cette graine, au pas `pas`, lue dans une instance à part. */
function empreinte(scene, graine, pas) {
  const m = new WebAssembly.Instance(compile, {}).exports;
  m.mycelium_colonie_choisir(scene);
  m.mycelium_colonie_demarrer(graine);
  m.mycelium_colonie_avancer(pas);
  let texte = "";
  for (let i = 0; i < 8; i++) texte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
  return texte;
}

const lignes = [];
for (const graine of [244, 5014372]) {
  for (const scene of [10, 9]) {
    const avant = messages.length;
    await faux.onmessage({ data: { module: compile, scene, graine, pas: 100, empreinte: empreinte(scene, graine, 100) } });
    if (messages.length !== avant + 1) {
      console.error(`le fil a renvoyé ${messages.length - avant} messages pour une demande`);
      process.exit(1);
    }
    const d = messages[messages.length - 1];
    if (d.erreur !== undefined) {
      console.error(`le fil rend une erreur pour la scène ${scene}, graine ${graine} : ${d.erreur}`);
      process.exit(1);
    }
    lignes.push(
      `fil_${scene}_${graine}=` +
        [
          d.issue,
          bits(d.raideur),
          bits(d.newtons),
          bits(d.densite),
          d.tenus,
          d.pousses,
          d.ponts,
          d.termes,
          bits(d.effortMax),
          bits(d.delta),
          d.noeuds.length / 3,
          d.bouts.length / 2,
        ].join(","),
    );
  }
}
lignes.push(`messages=${messages.length}`);
process.stdout.write(lignes.join("\n") + "\n");
