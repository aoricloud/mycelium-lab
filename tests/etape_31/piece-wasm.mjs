// Lit la pièce écrasée et le nuage de la pièce par le module WebAssembly de la page (étape 31).
//
// Usage : node piece-wasm.mjs <fichier.wasm>
//
// Le script charge le module (sans aucune importation), puis écrit sur la sortie standard, une par ligne, `clé=valeur`,
// la suite de l'étape 31, dans cet ordre :
//
//   avant            : les seize lectures de la pièce avant tout démarrage, puis ce que rend `mycelium_colonie_ecraser` ;
//   choix            : `choisir(10)`, `choisir(4294967295)` (chacun rend 0 et ne change aucune des seize lectures), puis
//                      `choisir(9)` ;
//   etat_<t>         : `temps,duree,largeur,hauteur,profondeur,nb_segments,plaques_touchees,densite,empreinte` ;
//   essai_<t>        : ce que rend `mycelium_colonie_ecraser`, puis `issue,raideur,newtons,piece_noeuds,piece_poutres,
//                      tenus,pousses,ponts,termes,effort_max,piece_epaisseur,piece_delta,noeuds_sha,poutres_sha` ;
//   bords_<t>        : les huit lectures hors de portée, toutes au bord ;
//   garde            : `avancer(0)` puis `issue`, `avancer(1)` puis `issue` et `raideur` ;
//   oubli=...        : l'essai au pas 101, puis `choisir(9)`, puis `demarrer(1)` et ses lectures ;
//   nuage            : `colonies,points,ecartees,droite(0),droite(1),droite(2),droite(3),facteur_des_ponts` ;
//   nuage_points     : le SHA-256 des six champs de chaque point ;
//   nuage_ecartees   : le SHA-256 des trois champs de chaque écartée ;
//   nuage_bords      : cinq lectures hors de portée du nuage.
//
// Les entiers passent par `>>> 0` du résultat rendu (les `u32` du module sont des `i32` en JavaScript). Un `f64` est
// écrit par un `DataView` (`setFloat64` puis `getBigUint64`), en seize chiffres hexadécimaux minuscules ; `NaN` donne
// `7ff8000000000000`. `noeuds_sha` couvre, par nœud, `x, y, z` (f64 petit-boutistes), sa plaque (u32 petit-boutiste : 0
// libre, 1 bas, 2 haut) et ses six déplacements (f64 ; `NaN` sans solution). `poutres_sha` couvre, par poutre, ses bouts
// `a` et `b` (u32) et son effort normal (f64 ; `NaN` sans solution).
//
// Si une exportation manque, si un numéro refusé est accepté ou change l'état, le script écrit un message sur la sortie
// d'erreur et sort avec le code 1. Aucune dépendance : les modules intégrés de Node seulement.

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const EXPORTATIONS = [
  "mycelium_colonie_choisir",
  "mycelium_colonie_demarrer",
  "mycelium_colonie_avancer",
  "mycelium_colonie_temps",
  "mycelium_colonie_duree",
  "mycelium_colonie_dimension",
  "mycelium_colonie_nb_segments",
  "mycelium_colonie_plaques_touchees",
  "mycelium_colonie_densite",
  "mycelium_colonie_empreinte_mot",
  "mycelium_colonie_ecraser",
  "mycelium_colonie_issue",
  "mycelium_colonie_raideur",
  "mycelium_colonie_raideur_newtons_par_metre",
  "mycelium_colonie_piece_noeuds",
  "mycelium_colonie_piece_noeud",
  "mycelium_colonie_piece_plaque",
  "mycelium_colonie_piece_deplacement",
  "mycelium_colonie_piece_poutres",
  "mycelium_colonie_piece_bout",
  "mycelium_colonie_piece_effort",
  "mycelium_colonie_piece_effort_max",
  "mycelium_colonie_piece_tenus",
  "mycelium_colonie_piece_pousses",
  "mycelium_colonie_piece_ponts",
  "mycelium_colonie_piece_termes",
  "mycelium_colonie_piece_epaisseur",
  "mycelium_colonie_piece_delta",
  "mycelium_nuage_colonies",
  "mycelium_nuage_points",
  "mycelium_nuage_point",
  "mycelium_nuage_ecartees",
  "mycelium_nuage_ecartee",
  "mycelium_nuage_droite",
  "mycelium_nuage_facteur_des_ponts",
];
const MAX_U32 = 4294967295;
const GRAINE = 1;
const SCENE = 9;

/** Écrit le message sur la sortie d'erreur et sort avec le code 1. */
function echouer(message) {
  console.error(`piece-wasm : ${message}`);
  process.exit(1);
}

const [, , cheminModule] = process.argv;
if (!cheminModule) {
  echouer("usage : node piece-wasm.mjs <fichier.wasm>");
}

const module = new WebAssembly.Module(readFileSync(cheminModule));
const m = new WebAssembly.Instance(module, {}).exports;
for (const nom of EXPORTATIONS) {
  if (typeof m[nom] !== "function") {
    echouer(`le module n'exporte pas la fonction ${nom}`);
  }
}

/** Un entier `u32` du module, ramené à sa valeur non signée. */
function entier(nom, ...arguments_) {
  return m[nom](...arguments_) >>> 0;
}

/** Un `f64` du module. */
function reel(nom, ...arguments_) {
  return m[nom](...arguments_);
}

const vue = new DataView(new ArrayBuffer(8));

/** Les seize chiffres hexadécimaux minuscules du motif de bits d'un `f64`. */
function bits(valeur) {
  vue.setFloat64(0, valeur, true);
  return vue.getBigUint64(0, true).toString(16).padStart(16, "0");
}

/** Les huit octets petit-boutistes d'un `f64`, à partir de son motif de bits. */
function octetsF64(valeur) {
  vue.setFloat64(0, valeur, true);
  const motif = vue.getBigUint64(0, true);
  const sortie = new Uint8Array(8);
  for (let i = 0; i < 8; i++) {
    sortie[i] = Number((motif >> BigInt(8 * i)) & 0xffn);
  }
  return sortie;
}

/** Les quatre octets petit-boutistes d'un `u32`. */
function octetsU32(valeur) {
  const valeurU32 = valeur >>> 0;
  return new Uint8Array([valeurU32 & 0xff, (valeurU32 >>> 8) & 0xff, (valeurU32 >>> 16) & 0xff, (valeurU32 >>> 24) & 0xff]);
}

/** Le SHA-256 des morceaux d'octets, en hexadécimal minuscule. */
function hacher(morceaux) {
  const empreinte = createHash("sha256");
  for (const morceau of morceaux) {
    empreinte.update(morceau);
  }
  return empreinte.digest("hex");
}

/** Les huit mots de l'empreinte de la colonie en cours, en 64 chiffres hexadécimaux minuscules. */
function empreinte() {
  let texte = "";
  for (let i = 0; i < 8; i++) {
    texte += entier("mycelium_colonie_empreinte_mot", i).toString(16).padStart(8, "0");
  }
  return texte;
}

/** Les seize lectures de la pièce gardée, dans l'ordre de la suite. */
function lectures() {
  return [
    entier("mycelium_colonie_issue").toString(),
    bits(reel("mycelium_colonie_raideur")),
    bits(reel("mycelium_colonie_raideur_newtons_par_metre")),
    entier("mycelium_colonie_piece_noeuds").toString(),
    entier("mycelium_colonie_piece_poutres").toString(),
    entier("mycelium_colonie_piece_plaque", 0).toString(),
    entier("mycelium_colonie_piece_bout", 0, 0).toString(),
    bits(reel("mycelium_colonie_piece_deplacement", 0, 0)),
    bits(reel("mycelium_colonie_piece_effort", 0)),
    bits(reel("mycelium_colonie_piece_effort_max")),
    entier("mycelium_colonie_piece_tenus").toString(),
    entier("mycelium_colonie_piece_pousses").toString(),
    entier("mycelium_colonie_piece_ponts").toString(),
    entier("mycelium_colonie_piece_termes").toString(),
    bits(reel("mycelium_colonie_densite")),
    entier("mycelium_colonie_plaques_touchees").toString(),
  ];
}

/** Les octets des nœuds de l'essai : `x, y, z`, la plaque, puis les six déplacements. */
function octetsNoeuds(n) {
  const morceaux = [];
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < 3; k++) {
      morceaux.push(octetsF64(reel("mycelium_colonie_piece_noeud", i, k)));
    }
    morceaux.push(octetsU32(entier("mycelium_colonie_piece_plaque", i)));
    for (let k = 0; k < 6; k++) {
      morceaux.push(octetsF64(reel("mycelium_colonie_piece_deplacement", i, k)));
    }
  }
  return morceaux;
}

/** Les octets des poutres de l'essai : les deux bouts, puis l'effort normal. */
function octetsPoutres(p) {
  const morceaux = [];
  for (let i = 0; i < p; i++) {
    morceaux.push(octetsU32(entier("mycelium_colonie_piece_bout", i, 0)));
    morceaux.push(octetsU32(entier("mycelium_colonie_piece_bout", i, 1)));
    morceaux.push(octetsF64(reel("mycelium_colonie_piece_effort", i)));
  }
  return morceaux;
}

const lignes = [];

// 1. Les lectures avant tout démarrage, puis l'essai (qui ne fait rien et rend 0).
{
  const releves = lectures();
  const ecrase = entier("mycelium_colonie_ecraser");
  lignes.push(`avant=${releves.join(",")},${ecrase}`);
}

// 2. Les deux numéros refusés rendent 0 et ne changent aucune des seize lectures ; le 9 est accepté.
{
  const avant = lectures().join(",");
  const rendus = [];
  for (const numero of [10, MAX_U32]) {
    const rendu = entier("mycelium_colonie_choisir", numero);
    if (rendu !== 0) {
      echouer(`le module accepte le numéro de scène ${numero}`);
    }
    if (lectures().join(",") !== avant) {
      echouer(`choisir(${numero}) a changé l'état alors qu'il devait rendre 0 sans rien changer`);
    }
    rendus.push(rendu);
  }
  rendus.push(entier("mycelium_colonie_choisir", SCENE));
  lignes.push(`choix=${rendus.join(",")}`);
}

/** Écrit la ligne d'état au temps courant, avec le nom donné (`etat_<t>`). */
function lireEtat() {
  const temps = entier("mycelium_colonie_temps");
  const valeurs = [
    temps.toString(),
    entier("mycelium_colonie_duree").toString(),
    entier("mycelium_colonie_dimension", 0).toString(),
    entier("mycelium_colonie_dimension", 1).toString(),
    entier("mycelium_colonie_dimension", 2).toString(),
    entier("mycelium_colonie_nb_segments").toString(),
    entier("mycelium_colonie_plaques_touchees").toString(),
    bits(reel("mycelium_colonie_densite")),
    empreinte(),
  ];
  lignes.push(`etat_${temps}=${valeurs.join(",")}`);
}

/** Écrit la ligne de l'essai : il est fait ici, puis toutes ses lectures sont prises. */
function lireEssai() {
  const temps = entier("mycelium_colonie_temps");
  const code = entier("mycelium_colonie_ecraser");
  const noeuds = entier("mycelium_colonie_piece_noeuds");
  const poutres = entier("mycelium_colonie_piece_poutres");
  const valeurs = [
    code.toString(),
    entier("mycelium_colonie_issue").toString(),
    bits(reel("mycelium_colonie_raideur")),
    bits(reel("mycelium_colonie_raideur_newtons_par_metre")),
    noeuds.toString(),
    poutres.toString(),
    entier("mycelium_colonie_piece_tenus").toString(),
    entier("mycelium_colonie_piece_pousses").toString(),
    entier("mycelium_colonie_piece_ponts").toString(),
    entier("mycelium_colonie_piece_termes").toString(),
    bits(reel("mycelium_colonie_piece_effort_max")),
    entier("mycelium_colonie_piece_epaisseur").toString(),
    bits(reel("mycelium_colonie_piece_delta")),
    hacher(octetsNoeuds(noeuds)),
    hacher(octetsPoutres(poutres)),
  ];
  lignes.push(`essai_${temps}=${valeurs.join(",")}`);
}

/** Écrit les huit lectures au bord de l'essai gardé (`bords_<t>`). */
function lireBords() {
  const temps = entier("mycelium_colonie_temps");
  const noeuds = entier("mycelium_colonie_piece_noeuds");
  const poutres = entier("mycelium_colonie_piece_poutres");
  const valeurs = [
    bits(reel("mycelium_colonie_piece_noeud", noeuds, 0)),
    bits(reel("mycelium_colonie_piece_noeud", 0, 3)),
    entier("mycelium_colonie_piece_plaque", noeuds).toString(),
    bits(reel("mycelium_colonie_piece_deplacement", noeuds, 0)),
    bits(reel("mycelium_colonie_piece_deplacement", 0, 6)),
    entier("mycelium_colonie_piece_bout", poutres, 0).toString(),
    entier("mycelium_colonie_piece_bout", 0, 2).toString(),
    bits(reel("mycelium_colonie_piece_effort", poutres)),
  ];
  lignes.push(`bords_${temps}=${valeurs.join(",")}`);
}

// 3. La scène 9, graine 1, par morceaux : 10, 55, 1 puis 34 pas.
m.mycelium_colonie_demarrer(GRAINE);
lireEtat();
m.mycelium_colonie_avancer(10);
lireEtat();
lireEssai();
lireBords();
m.mycelium_colonie_avancer(55);
lireEtat();
m.mycelium_colonie_avancer(1);
lireEtat();
m.mycelium_colonie_avancer(34);
lireEtat();
lireEssai();
lireBords();

// 4. `avancer(0)` ne touche pas à l'essai gardé ; `avancer(1)` l'oublie.
{
  m.mycelium_colonie_avancer(0);
  const issueZero = entier("mycelium_colonie_issue");
  m.mycelium_colonie_avancer(1);
  lignes.push(`garde=${issueZero},${entier("mycelium_colonie_issue")},${bits(reel("mycelium_colonie_raideur"))}`);
}

// 5. Au pas 101 : l'essai aboutit, `choisir(9)` ne le touche pas, `demarrer(1)` l'oublie.
{
  const ecrase = entier("mycelium_colonie_ecraser");
  if (entier("mycelium_colonie_choisir", SCENE) !== 1) {
    echouer(`le module refuse la scène ${SCENE} au pas 101`);
  }
  const issue = entier("mycelium_colonie_issue");
  m.mycelium_colonie_demarrer(GRAINE);
  lignes.push(
    `oubli=${ecrase},${issue},${entier("mycelium_colonie_issue")},${entier("mycelium_colonie_piece_noeuds")},` +
      `${bits(reel("mycelium_colonie_raideur"))}`,
  );
}

// 6. Le nuage de la pièce, embarqué dans le module, et ses lectures.
{
  const colonies = entier("mycelium_nuage_colonies");
  const points = entier("mycelium_nuage_points");
  const ecartees = entier("mycelium_nuage_ecartees");
  const droite = (k) => bits(reel("mycelium_nuage_droite", k));
  lignes.push(
    `nuage=${colonies},${points},${ecartees},${droite(0)},${droite(1)},${droite(2)},${droite(3)},` +
      `${bits(reel("mycelium_nuage_facteur_des_ponts"))}`,
  );

  const champsPoints = [];
  for (let i = 0; i < points; i++) {
    for (let k = 0; k < 6; k++) {
      champsPoints.push(octetsF64(reel("mycelium_nuage_point", i, k)));
    }
  }
  lignes.push(`nuage_points=${hacher(champsPoints)}`);

  const champsEcartees = [];
  for (let i = 0; i < ecartees; i++) {
    for (let k = 0; k < 3; k++) {
      champsEcartees.push(octetsF64(reel("mycelium_nuage_ecartee", i, k)));
    }
  }
  lignes.push(`nuage_ecartees=${hacher(champsEcartees)}`);

  const bords = [
    bits(reel("mycelium_nuage_point", points, 0)),
    bits(reel("mycelium_nuage_point", 0, 6)),
    bits(reel("mycelium_nuage_ecartee", ecartees, 0)),
    bits(reel("mycelium_nuage_ecartee", 0, 3)),
    droite(4),
  ];
  lignes.push(`nuage_bords=${bords.join(",")}`);
}

process.stdout.write(lignes.join("\n") + "\n");
