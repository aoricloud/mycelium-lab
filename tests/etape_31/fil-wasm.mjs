// Joue le fil de l'essai (`docs/ecrasement.js`) sans navigateur, et écrit ce qu'il renvoie (étape 31, proposé par le
// juge pour `tests/etape_31/fil-wasm.mjs`).
//
// Usage : node fil-wasm.mjs <mycelium.wasm> <ecrasement.js>
//
// Le script lit le texte du fil et l'exécute avec un faux `self` (un objet qui garde `onmessage` et note ce que
// `postMessage` reçoit) : c'est le code du fil lui-même, pas une copie. Il lui envoie le module déjà compilé, comme la
// page, et écrit sur la sortie standard, une par ligne, `clé=valeur` :
//
//   fil_<t>     : pour la scène 9, la graine 1 et le pas `t` (10 puis 100), avec l'empreinte lue dans une autre instance
//                 du module : `issue,raideur,newtons,densite,tenus,pousses,ponts,termes,effort_max,delta,noeuds,poutres,
//                 noeuds_sha,deplacements_sha,bouts_sha,efforts_sha,mesures`, où `noeuds` et `poutres` sont les tailles
//                 des tableaux (divisées par 3 et par 2), chaque `_sha` le SHA-256 des octets du tableau renvoyé (f64 ou
//                 u32 petit-boutistes), et `mesures` vaut 1 si `duree` et `memoire` sont deux nombres finis, `duree`
//                 positive ou nulle et `memoire` strictement positive ; les f64 par les 16 chiffres de leurs bits ;
//   transferts_<t> : le nombre de tampons que le fil transfère (4) ;
//   fil_faux    : ce que le fil renvoie pour une empreinte fausse (64 zéros) : le texte de son erreur ;
//   fil_refus   : ce que le fil renvoie pour la scène 10 : le texte de son erreur ;
//   messages    : le nombre total de messages renvoyés (un par demande : 4).
//
// Aucune dépendance : les modules intégrés de Node seulement.

import { createHash } from "node:crypto";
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
  postMessage(donnees, transferts) {
    messages.push({ donnees, transferts: transferts ?? [] });
  },
};
// Le fil ne connaît que `self`, `WebAssembly` et `performance` : tout autre nom global qu'il emploierait manque ici.
new Function("self", "WebAssembly", "performance", "fetch", "importScripts", "XMLHttpRequest", source)(
  faux,
  WebAssembly,
  performance,
  undefined,
  undefined,
  undefined,
);
if (typeof faux.onmessage !== "function") {
  console.error("le fil ne pose pas self.onmessage");
  process.exit(1);
}

const tampon = new DataView(new ArrayBuffer(8));
function bits(valeur) {
  tampon.setFloat64(0, valeur);
  return tampon.getBigUint64(0).toString(16).padStart(16, "0");
}
function sha(tableau) {
  // Les tableaux typés sont petit-boutistes sur toutes les machines que Node vise.
  return createHash("sha256").update(new Uint8Array(tableau.buffer, tableau.byteOffset, tableau.byteLength)).digest("hex");
}

/** L'empreinte de la colonie de la scène 9, graine 1, au pas `pas`, lue dans une instance à part. */
function empreinte(pas) {
  const m = new WebAssembly.Instance(compile, {}).exports;
  m.mycelium_colonie_choisir(9);
  m.mycelium_colonie_demarrer(1);
  m.mycelium_colonie_avancer(pas);
  let texte = "";
  for (let i = 0; i < 8; i++) texte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
  return texte;
}

async function demander(message) {
  const avant = messages.length;
  await faux.onmessage({ data: message });
  if (messages.length !== avant + 1) {
    console.error(`le fil a renvoyé ${messages.length - avant} messages pour une demande`);
    process.exit(1);
  }
  return messages[messages.length - 1];
}

const lignes = [];
for (const pas of [10, 100]) {
  const { donnees: d, transferts } = await demander({ module: compile, scene: 9, graine: 1, pas, empreinte: empreinte(pas) });
  if (d.erreur !== undefined) {
    console.error(`le fil rend une erreur au pas ${pas} : ${d.erreur}`);
    process.exit(1);
  }
  const mesures =
    Number.isFinite(d.duree) && d.duree >= 0 && Number.isFinite(d.memoire) && d.memoire > 0 ? 1 : 0;
  lignes.push(
    `fil_${pas}=` +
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
        sha(d.noeuds),
        sha(d.deplacements),
        sha(d.bouts),
        sha(d.efforts),
        mesures,
      ].join(","),
  );
  lignes.push(`transferts_${pas}=${transferts.length}`);
}
const fausse = await demander({ module: compile, scene: 9, graine: 1, pas: 10, empreinte: "0".repeat(64) });
lignes.push(`fil_faux=${fausse.donnees.erreur}`);
const refus = await demander({ module: compile, scene: 10, graine: 1, pas: 10, empreinte: "0".repeat(64) });
lignes.push(`fil_refus=${refus.donnees.erreur}`);
lignes.push(`messages=${messages.length}`);
process.stdout.write(lignes.join("\n") + "\n");
