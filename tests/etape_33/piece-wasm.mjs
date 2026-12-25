// Joue la scène 10 (la pièce choisie) par le module WebAssembly de la page (étape 33).
//
// Usage : node piece-wasm.mjs <fichier.wasm>
//
// Le script charge le module (sans aucune importation), puis écrit sur la sortie standard, une par ligne, `clé=valeur`,
// la suite de l'étape 33, dans cet ordre :
//
//   choix            : `choisir(10)`, `choisir(11)`, `choisir(4294967295)` ;
//   contact_<g>      : la scène 10 démarrée avec la graine `g` (1, puis 244, puis 5032440) et avancée pas à pas jusqu'au
//                      pas 100 : le premier pas où `plaques_touchees` vaut 3 (0 s'il n'y en a pas) ;
//   etat_<g>         : au pas 100, `temps,nb_segments,densite,empreinte` ;
//   essai_<g>        : ce que rend `ecraser`, puis `issue,raideur,piece_noeuds,piece_poutres,tenus,pousses,ponts,termes,
//                      effort_max`.
//
// Les entiers passent par `>>> 0` du résultat rendu (les `u32` du module sont des `i32` en JavaScript). Un `f64` est
// écrit par un `DataView` (`setFloat64` puis `getBigUint64`), en seize chiffres hexadécimaux minuscules ; `NaN` donne
// `7ff8000000000000`. Si une exportation manque, le script écrit un message sur la sortie d'erreur et sort avec le
// code 1. Aucune dépendance : les modules intégrés de Node seulement.

import { readFileSync } from "node:fs";

const EXPORTATIONS = [
  "mycelium_colonie_choisir",
  "mycelium_colonie_demarrer",
  "mycelium_colonie_avancer",
  "mycelium_colonie_temps",
  "mycelium_colonie_nb_segments",
  "mycelium_colonie_densite",
  "mycelium_colonie_plaques_touchees",
  "mycelium_colonie_empreinte_mot",
  "mycelium_colonie_ecraser",
  "mycelium_colonie_issue",
  "mycelium_colonie_raideur",
  "mycelium_colonie_piece_noeuds",
  "mycelium_colonie_piece_poutres",
  "mycelium_colonie_piece_tenus",
  "mycelium_colonie_piece_pousses",
  "mycelium_colonie_piece_ponts",
  "mycelium_colonie_piece_termes",
  "mycelium_colonie_piece_effort_max",
];
const MAX_U32 = 4294967295;

function echouer(message) {
  console.error(`piece-wasm : ${message}`);
  process.exit(1);
}

const chemin = process.argv[2];
if (!chemin) echouer("usage : node piece-wasm.mjs <fichier.wasm>");
const { instance } = await WebAssembly.instantiate(readFileSync(chemin), {});
const m = instance.exports;
for (const nom of EXPORTATIONS) {
  if (typeof m[nom] !== "function") echouer(`l'exportation ${nom} manque`);
}

const tampon = new DataView(new ArrayBuffer(8));
function bits(valeur) {
  tampon.setFloat64(0, valeur);
  return tampon.getBigUint64(0).toString(16).padStart(16, "0");
}
const entier = (nom, ...args) => m[nom](...args) >>> 0;

const lignes = [];
lignes.push(
  `choix=${entier("mycelium_colonie_choisir", 10)},${entier("mycelium_colonie_choisir", 11)},` +
    `${entier("mycelium_colonie_choisir", MAX_U32)}`,
);
for (const graine of [1, 244, 5032440]) {
  m.mycelium_colonie_demarrer(graine);
  let contact = 0;
  for (let pas = 1; pas <= 100; pas++) {
    m.mycelium_colonie_avancer(1);
    if (contact === 0 && entier("mycelium_colonie_plaques_touchees") === 3) contact = pas;
  }
  lignes.push(`contact_${graine}=${contact}`);
  let empreinte = "";
  for (let i = 0; i < 8; i++) empreinte += entier("mycelium_colonie_empreinte_mot", i).toString(16).padStart(8, "0");
  lignes.push(
    `etat_${graine}=${entier("mycelium_colonie_temps")},${entier("mycelium_colonie_nb_segments")},` +
      `${bits(m.mycelium_colonie_densite())},${empreinte}`,
  );
  const code = entier("mycelium_colonie_ecraser");
  lignes.push(
    `essai_${graine}=` +
      [
        code,
        entier("mycelium_colonie_issue"),
        bits(m.mycelium_colonie_raideur()),
        entier("mycelium_colonie_piece_noeuds"),
        entier("mycelium_colonie_piece_poutres"),
        entier("mycelium_colonie_piece_tenus"),
        entier("mycelium_colonie_piece_pousses"),
        entier("mycelium_colonie_piece_ponts"),
        entier("mycelium_colonie_piece_termes"),
        bits(m.mycelium_colonie_piece_effort_max()),
      ].join(","),
  );
}
process.stdout.write(lignes.join("\n") + "\n");
