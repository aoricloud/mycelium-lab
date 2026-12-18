// Lit le classement de la recherche et la scène 10 (la pièce choisie) par le module WebAssembly de la page (étape 33).
//
// Usage : node recherche-wasm.mjs <fichier.wasm>
//
// Le script charge le module (sans aucune importation), puis écrit sur la sortie standard, une par ligne, `clé=valeur`,
// la suite de l'étape 33, dans cet ordre :
//
//   lignes           : le nombre de lignes du classement ;
//   ligne_<i>        : pour chaque ligne, la variante, puis les huit champs de la pièce (`k` de 0 à 7), les dix champs
//                      du bilan sur les graines de la recherche, et les dix du bilan sur les graines neuves ;
//   superiorites     : la supériorité de chaque ligne sur chaque autre, `i` lent, `j` rapide ;
//   scenes           : la ligne de chaque scène, de 0 à 12, puis de 4294967295 ;
//   bords            : `variante(n)`, `variante(4294967295)`, `piece(n,0)`, `piece(0,8)`, `bilan(n,0,0)`,
//                      `bilan(0,2,0)`, `bilan(0,0,10)`, `superiorite(n,0)`, `superiorite(0,n)`, avec `n` lignes ;
//   choix            : `choisir(10)`, `choisir(11)`, `choisir(4294967295)` ;
//   contact_<g>      : la scène 10 démarrée avec la graine `g` (1 puis 101) et avancée pas à pas jusqu'au pas 100 : le
//                      premier pas où `plaques_touchees` vaut 3 (0 s'il n'y en a pas) ;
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
  "mycelium_recherche_lignes",
  "mycelium_recherche_variante",
  "mycelium_recherche_piece",
  "mycelium_recherche_bilan",
  "mycelium_recherche_superiorite",
  "mycelium_recherche_ligne_de_la_scene",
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
  console.error(`recherche-wasm : ${message}`);
  process.exit(1);
}

const chemin = process.argv[2];
if (!chemin) echouer("usage : node recherche-wasm.mjs <fichier.wasm>");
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
const n = entier("mycelium_recherche_lignes");
lignes.push(`lignes=${n}`);
for (let i = 0; i < n; i++) {
  const champs = [entier("mycelium_recherche_variante", i)];
  for (let k = 0; k < 8; k++) champs.push(bits(m.mycelium_recherche_piece(i, k)));
  for (const partie of [0, 1]) {
    for (let k = 0; k < 10; k++) champs.push(bits(m.mycelium_recherche_bilan(i, partie, k)));
  }
  lignes.push(`ligne_${i}=${champs.join(",")}`);
}
const superiorites = [];
for (let i = 0; i < n; i++) {
  for (let j = 0; j < n; j++) superiorites.push(bits(m.mycelium_recherche_superiorite(i, j)));
}
lignes.push(`superiorites=${superiorites.join(",")}`);
const scenes = [];
for (let s = 0; s <= 12; s++) scenes.push(entier("mycelium_recherche_ligne_de_la_scene", s));
scenes.push(entier("mycelium_recherche_ligne_de_la_scene", MAX_U32));
lignes.push(`scenes=${scenes.join(",")}`);
lignes.push(
  "bords=" +
    [
      entier("mycelium_recherche_variante", n),
      entier("mycelium_recherche_variante", MAX_U32),
      bits(m.mycelium_recherche_piece(n, 0)),
      bits(m.mycelium_recherche_piece(0, 8)),
      bits(m.mycelium_recherche_bilan(n, 0, 0)),
      bits(m.mycelium_recherche_bilan(0, 2, 0)),
      bits(m.mycelium_recherche_bilan(0, 0, 10)),
      bits(m.mycelium_recherche_superiorite(n, 0)),
      bits(m.mycelium_recherche_superiorite(0, n)),
    ].join(","),
);

lignes.push(
  `choix=${entier("mycelium_colonie_choisir", 10)},${entier("mycelium_colonie_choisir", 11)},` +
    `${entier("mycelium_colonie_choisir", MAX_U32)}`,
);
for (const graine of [1, 101]) {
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
