// La page de la colonie dans le cube (étapes 21 et 25 de Mycelium Lab, la deuxième marche de la 3D).
//
// Elle charge le module WebAssembly `mycelium.wasm`, celui des autres pages, et n'emploie que ses exportations
// `mycelium_*` : le moteur calcule, la page ne fait que dessiner. Le dessin passe par three.js, copié dans
// `bibliotheques/three/` : aucune ressource ne vient d'un autre site.
//
// La colonie est un seul objet `LineSegments`, dont les tampons de positions et de couleurs sont réservés une fois
// par démarrage, à la taille finale de la scène, puis remplis au fil des pas : seuls les nouveaux segments sont
// écrits, et `setDrawRange` montre ce qui est rempli. Le dernier pas joué pousse en douceur : ses segments
// s'allongent de 0 à leur longueur pendant le temps d'un pas, puis restent tels que le moteur les a laissés. Les
// soudures (le lieu de chaque anastomose, lu dans le module) sont un objet `Points` tenu de la même façon : celles du
// dernier pas paraissent quand ses segments ont fini de s'allonger. Les obstacles du scénario sont des pavés
// translucides, posés à chaque démarrage.
//
// Les axes : le moteur compte en cases, de 0 à la largeur (x), la hauteur (y) et la profondeur (z). Le cube est
// centré sur l'origine de son groupe, et la verticale de three.js est le z du moteur : X = x − L/2, Y = z − P/2,
// Z = H/2 − y. C'est une rotation (d'un quart de tour autour de x), pas un miroir : la colonie n'est pas inversée.
//
// La pièce écrasée (étape 31, la quatrième marche) : la scène 9 a deux plaques, au plancher et au plafond. Le bouton
// « Écraser » fait l'essai dans un fil à part (`ecrasement.js`, un Worker qui reçoit le module déjà compilé) : la page
// continue de tourner, la mémoire du calcul est rendue quand le fil s'arrête, et un calcul qui manquerait de mémoire
// n'arrête que lui. Le fil rejoue la même colonie (même scène, même graine, même pas), vérifie son empreinte, l'écrase
// et renvoie les nombres du moteur ; la page dessine la pièce élaguée, ses poutres teintées selon leur effort, et
// descend la plaque du haut de la descente de l'essai, chaque nœud de son déplacement calculé. Le nuage raideur contre
// densité est lu dans le module (`mycelium_nuage_*`) : calculé d'avance par le même code, vérifié par les tests.
//
// La pièce choisie (étapes 33 et 36, la cinquième marche) : la scène 10 est une pièce choisie dans une recherche pour sa
// raideur (la variante 9850), montrée à côté de la pièce ordinaire (la scène 9). Chaque colonie est un « étage » : un
// groupe three.js avec tout ce qui la dessine. L'étage principal montre la scène du `<select>` ; le second, la pièce
// ordinaire, dans une seconde instance du même module compilé (sa propre mémoire, sa propre colonie), poussée avec la
// même graine, pas pour pas. « Écraser les deux » fait les deux essais l'un après l'autre, chacun dans son fil. Pourquoi
// cette pièce, et combien de fois elle échoue : le bloc `bloc-choix` de colonie.html le dit, et les tests refont chacun
// de ses nombres depuis `references/choix-piece.txt`.
//
// L'objet déposé (étape 38, la sixième marche) : la scène 11 est la colonie qui pousse dans un objet lu dans un fichier STL.
// Le fichier d'un visiteur est lu dans le navigateur, par un fil à part (`decoupe.js`) : il n'est envoyé nulle part, et un
// fichier trop lourd n'arrête que ce fil. Le fil renvoie les cases de l'objet, que la page pose dans son instance du module
// (`mycelium_objet_poser_rangee`). Avant tout dépôt, l'objet est un champignon, embarqué dans le module.
//
// L'objet écrasé (étape 39) : deux colonies peuvent pousser dans l'objet, celle qui le remplit et celle qu'on écrase, qui se
// soude (`mycelium_objet_a_ecraser`). « Écraser » fait pousser la seconde ; à la fin de sa croissance, elle part dans le fil de
// l'essai (`ecrasement.js`), avec les cases de l'objet.
//
// Le bord du cube est un mur (étape 36) : dans les scènes qui ont un thigmotropisme, une pointe qui le touche le longe,
// ou s'y arrête et se partage.

import * as THREE from "./bibliotheques/three/three.module.min.js";

// Une description par scène, dans l'ordre des numéros du module (0 à 11).
const DESCRIPTIONS = [
  "La spore au centre d'un cube où la nourriture est partout la même. Rien n'oriente les filaments : ils marchent " +
    "au hasard et se ramifient. Partie d'une seule pointe, la colonie s'ouvre en éventail du côté où celle-ci est " +
    "partie, et atteint la paroi avant de s'ouvrir tout à fait.",
  "Peu de nourriture partout, et une goutte de 3 000 unités à 10 cases de la spore. Un filament avance d'autant " +
    "moins qu'il a peu à manger : la colonie s'étend du côté de la goutte.",
  "La même goutte, mais les pointes la sentent : à chaque pas, une pointe se penche d'au plus 10 degrés vers le " +
    "côté où il y a plus de nourriture (le chimiotropisme). La colonie file vers la goutte et s'y nourrit : avec la " +
    "graine 1, elle laisse quatre fois plus de filaments que sans.",
  "Un mur de deux cases d'épaisseur coupe le cube, percé en son centre d'une fenêtre de 4 × 4 cases. La spore est " +
    "d'un côté, une goutte de l'autre, qui ne diffuse que par la fenêtre. Une pointe qui touche le mur, ou le bord du " +
    "cube, sous moins de 35 degrés le longe ; plus de face, elle s'arrête et jusqu'à deux pointes repartent le long. " +
    "Le passage dépend beaucoup de la graine : avec la 1, 19 % des filaments finissent de l'autre côté ; avec la 38, " +
    "aucun.",
  "La nourriture partout, et une règle de plus : une pointe qui arrive à une demi-case au plus d'un filament laissé " +
    "par une autre pointe il y a 10 pas ou plus s'y soude et cesse de pousser (l'anastomose). En volume, deux " +
    "filaments se croisent rarement : avec la graine 1, la première soudure vient au pas 43 sur 50.",
  "La colonie dans un moule en boule de 14 cases de rayon : tout le reste du cube est bloqué. Partie du centre, " +
    "elle atteint la paroi et la longe ; avec la graine 1, elle atteint les trois quarts de la boule en 100 pas.",
  "Le moule est un anneau couché, de 10 cases de rayon et de section ronde. La spore est dans l'anneau, d'un " +
    "côté : la colonie part dans les deux sens et en fait le tour ; avec la graine 1, elle atteint 82 % de " +
    "l'anneau en 130 pas, jusqu'au côté opposé.",
  "Une brique creuse : seules les parois, de 3 cases d'épaisseur, sont libres ; le cœur et le dehors sont bloqués. " +
    "Partie d'une paroi, la colonie gagne les cinq autres par les arêtes.",
  "Un labyrinthe de 3 × 3 × 3 chambres reliées par des passages, un seul chemin d'une chambre à l'autre, dans un " +
    "cube de 16 cases de côté. La spore est dans la première chambre, une goutte de nourriture dans la dernière, " +
    "que les pointes sentent : avec la graine 1, la colonie atteint la dernière chambre au pas 70.",
  "Une pièce : la colonie pousse dans un cube de 16 cases de côté depuis une spore posée au plancher, et ses " +
    "filaments se soudent. Le bord du cube est un mur : une pointe qui le touche le longe, ou s'arrête et se " +
    "partage. Une plaque couvre le plancher, une autre le plafond ; avec la graine 1, la colonie touche le plafond " +
    "au pas 65. Écrasez-la dès lors, ou à la fin : le bloc « La pièce écrasée » donne sa raideur.",
  "Deux pièces côte à côte, poussées avec la même graine. À gauche, la 9850, choisie dans une recherche pour sa " +
    "raideur : une boîte fermée et creuse de 14 × 16 cases, haute de 16, aux parois de 2 cases. Le champignon pousse " +
    "dans l'épaisseur des parois, pas dans le creux. Chaque case y a 1,94 fois la nourriture de l'ordinaire, et deux " +
    "gouttes s'y ajoutent ; avec la graine 1, elle touche ses deux plaques au pas 59. À droite, la pièce ordinaire, " +
    "celle de la scène précédente. Écrasez-les : le bloc « La pièce choisie » compare leurs raideurs. Plus bas, la " +
    "page dit pourquoi cette pièce, et combien de fois elle échoue.",
  "Un objet lu dans un fichier STL et changé en cases : la colonie part de son cœur et pousse dedans, sans en sortir. " +
    "La nourriture y est partout la même. Déposez votre fichier dans le bloc « Votre objet », ou n'importe où sur la " +
    "page ; avant cela, l'objet est un champignon.",
];

// Les scènes dont les obstacles viennent d'un moule (une ligne `moule` du scénario) : leur moule se dessine par sa
// surface, d'un seul tenant, au lieu d'un pavé par obstacle.
const MOULES = [false, false, false, false, false, true, true, true, true, false, true, true];

// La scène de la pièce écrasée : la première qui a des plaques et le bouton « Écraser ».
const SCENE_PIECE = 9;
// La scène de la pièce choisie : elle a ses plaques, et la pièce ordinaire (la scène 9) à côté d'elle.
const SCENE_CHOISIE = 10;
// La scène de l'objet déposé : elle n'existe qu'une fois un objet posé dans le module.
const SCENE_OBJET = 11;
// Le délai de garde de la découpe, en secondes.
const GARDE_DECOUPE = 20;
// La longueur d'une case dans le modèle, en micromètres (celle du moteur) : la page s'en sert pour dire la hauteur.
const CASE_EN_MICROMETRES = 7;
// L'écart entre les deux cubes de la scène 10, en cases.
const ECART = 8;
// Le temps que met la plaque du haut à descendre, à l'écran, en secondes.
const DESCENTE = 1.4;
// Le délai de garde de l'essai, en secondes : un fil qui n'a pas répondu après ce délai est arrêté.
const GARDE = 60;

// Les empreintes de la fin de chaque scène avec la graine 1, celles du moteur natif (`references/colonie-*.empreinte`),
// dans l'ordre des scènes.
const REFERENCES = [
  "2dc3370c51912df291e0f96fbd9dadc7a5b2d04719d6a51f909c768ebf935440",
  "4d9a09776ecd70f555878e4284e7e7431bbccde24a1ec104ec54657cd4555e51",
  "1c09aab224ddb44605c0bb297ea200d337f217d35a2e90e54c94cae24aee6cc4",
  "48b6b836a2fa5418e4642bc847a9c297671dfbf0f7ce53f287e534e74299068a",
  "eea0dcebb30da120d56dbb18fa2fda4d3cd412d3d9a17c6f8cf67bfa04f72f09",
  "f9e4d0d2375ff8799794cb48d98fc8b5d42dfab78afced65d9e5392ed063a7ad",
  "b70ef3b46813057f3e9fc647cef2397c1d2b709878f85327ec38b78090b3e55b",
  "36e4488ae709728b7cec8b0abd2a774cea667481f1da82008e976334ac683b9a",
  "38a3112219c69761060f93f0de2c721efcbf472f36dc671040b16c094cb06883",
  "14cb5005ff5867fb33aa3cf6e759b52f04f6e056b50df688b6f47f536d05de64",
  "e0188507d135bd37146f8a2e2921b828f3d42befeea24855d06bb24d8b0e2d8e",
  "847fbd75ab074174df82007f8a1b43f92221b8fdcb504a38b9613222257ed5cd",
];
const GRAINE_DE_REFERENCE = 1;
const GRAINE_MAX = 4294967295;

// La rampe de couleur du temps de naissance, du bleu profond (le premier pas) au jaune-vert (le dernier). Le bleu
// est plus clair que celui de cube.js : un filament doit se voir sur le fond sombre.
const RAMPE = [
  [44, 78, 190],
  [40, 150, 190],
  [110, 210, 120],
  [228, 246, 110],
];

const teinte = new THREE.Color();

function couleur(t) {
  const u = Math.min(1, Math.max(0, t)) * (RAMPE.length - 1);
  const i = Math.min(RAMPE.length - 2, Math.floor(u));
  const f = u - i;
  const a = RAMPE[i];
  const b = RAMPE[i + 1];
  // three.js mélange les couleurs en linéaire : la rampe, écrite en sRGB comme en CSS, y est convertie.
  teinte.setRGB(
    (a[0] + (b[0] - a[0]) * f) / 255,
    (a[1] + (b[1] - a[1]) * f) / 255,
    (a[2] + (b[2] - a[2]) * f) / 255,
    THREE.SRGBColorSpace,
  );
  return [teinte.r, teinte.g, teinte.b];
}

// La teinte d'une poutre selon son effort normal `n` (positif quand elle est tirée) : du gris (un effort mille fois
// plus petit que le plus grand, ou moins) au bleu (comprimée) ou au rouge (tirée), sur trois ordres de grandeur.
const GRIS = [122, 134, 140];
const BLEU = [77, 150, 255];
const ROUGE = [255, 92, 72];

function couleurEffort(n, plusGrand) {
  const part = plusGrand > 0 ? Math.min(1, Math.max(0, 1 + Math.log10(Math.abs(n) / plusGrand) / 3)) : 0;
  const cible = n < 0 ? BLEU : ROUGE;
  teinte.setRGB(
    (GRIS[0] + (cible[0] - GRIS[0]) * part) / 255,
    (GRIS[1] + (cible[1] - GRIS[1]) * part) / 255,
    (GRIS[2] + (cible[2] - GRIS[2]) * part) / 255,
    THREE.SRGBColorSpace,
  );
  return [teinte.r, teinte.g, teinte.b];
}

// Dans un objet, les poutres sont trop nombreuses pour se voir toutes : ce qui porte peu s'efface. La part montrée d'une poutre,
// de 0,03 à 1, selon son effort `n` rapporté à `fort`, l'effort que seule une poutre sur cent dépasse.
function opaciteEffort(n, fort) {
  const part = fort > 0 ? Math.min(1, Math.abs(n) / fort) : 1;
  return Math.max(0.03, part);
}

// Un nombre en français, avec `chiffres` chiffres significatifs (l'affichage seulement : le nombre vient du moteur).
function enFrancais(valeur, chiffres = 3) {
  return valeur.toLocaleString("fr-FR", { maximumSignificantDigits: chiffres });
}

function entier(valeur) {
  return valeur.toLocaleString("fr-FR");
}

const etat = document.getElementById("etat");
const toile = document.getElementById("volume");
const choixScene = document.getElementById("scene");
const description = document.getElementById("description");
const boutonLecture = document.getElementById("lecture");
const boutonRecommencer = document.getElementById("recommencer");
const curseurVitesse = document.getElementById("vitesse");
const vitesseLue = document.getElementById("vitesse-lue");
const champGraine = document.getElementById("graine");
const legendeGoutte = document.getElementById("legende-goutte");
const legendeMur = document.getElementById("legende-mur");
const legendeSoudure = document.getElementById("legende-soudure");
const legendeMoule = document.getElementById("legende-moule");
const sortiePart = document.getElementById("part");
const sortiePas = document.getElementById("pas");
const sortieFilaments = document.getElementById("filaments");
const sortiePointes = document.getElementById("pointes");
const sortieRamifications = document.getElementById("ramifications");
const sortieSoudures = document.getElementById("soudures");
const sortieMasse = document.getElementById("masse");
const sortieEmpreinte = document.getElementById("empreinte");
const verdict = document.getElementById("verdict");
const legendeTemps = document.getElementById("legende-temps");
const legendePlaques = document.getElementById("legende-plaques");
const legendeEfforts = document.getElementById("legende-efforts");
const legendeCote = document.getElementById("legende-cote");
const blocPiece = document.getElementById("bloc-piece");
const boutonEcraser = document.getElementById("ecraser");
const etatPiece = document.getElementById("etat-piece");
const sortieRaideur = document.getElementById("raideur");
const sortieRaideurSi = document.getElementById("raideur-si");
const sortieAppuis = document.getElementById("appuis");
const sortiePoutres = document.getElementById("poutres");
const sortiePonts = document.getElementById("ponts");
const sortieEffortMax = document.getElementById("effort-max");
const toileNuage = document.getElementById("nuage");
const legendeNuage = document.getElementById("legende-nuage");
const verdictNuage = document.getElementById("verdict-nuage");
const sortieFacteur = document.getElementById("facteur-ponts");
const blocChoisie = document.getElementById("bloc-choisie");
const boutonEcraserDeux = document.getElementById("ecraser-deux");
const blocObjetEcrase = document.getElementById("bloc-objet-ecrase");
const boutonEcraserObjet = document.getElementById("ecraser-objet");
const boutonRemplirObjet = document.getElementById("remplir-objet");
const etatObjetEcrase = document.getElementById("etat-objet-ecrase");
const blocFichier = document.getElementById("bloc-fichier");
const boutonTelecharger = document.getElementById("telecharger");
const etatFichier = document.getElementById("etat-fichier");
const sortieRaideurObjet = document.getElementById("raideur-objet");
const sortieRaideurSiObjet = document.getElementById("raideur-si-objet");
const sortieHauteurObjet = document.getElementById("hauteur-objet");
const sortieAppuisObjet = document.getElementById("appuis-objet");
const sortiePoutresObjet = document.getElementById("poutres-objet");
const sortiePontsObjet = document.getElementById("ponts-objet");
const sortieEffortObjet = document.getElementById("effort-objet");
const etatChoisie = document.getElementById("etat-choisie");
const verdictOrdinaire = document.getElementById("verdict-ordinaire");
const blocChoix = document.getElementById("bloc-choix");
const blocObjet = document.getElementById("bloc-objet");
const zoneDepot = document.getElementById("depot");
const champFichier = document.getElementById("fichier");
const boutonExemple = document.getElementById("exemple");
const etatObjet = document.getElementById("etat-objet");
const sortieNomObjet = document.getElementById("nom-objet");
const sortieBoiteObjet = document.getElementById("boite-objet");
const sortieCasesObjet = document.getElementById("cases-objet");
const sortieCoteObjet = document.getElementById("cote-objet");
const sortieTrianglesObjet = document.getElementById("triangles-objet");
const sortieSurfaceObjet = document.getElementById("surface-objet");
const sortieMorceauxObjet = document.getElementById("morceaux-objet");
// Les sorties de la comparaison : pour chaque mesure, celle de la pièce choisie puis celle de l'ordinaire.
const COMPARAISON = {
  raideur: [document.getElementById("raideur-choisie"), document.getElementById("raideur-ordinaire")],
  si: [document.getElementById("si-choisie"), document.getElementById("si-ordinaire")],
  appuis: [document.getElementById("appuis-choisie"), document.getElementById("appuis-ordinaire")],
  poutres: [document.getElementById("poutres-choisie"), document.getElementById("poutres-ordinaire")],
  ponts: [document.getElementById("ponts-choisie"), document.getElementById("ponts-ordinaire")],
  effort: [document.getElementById("effort-choisie"), document.getElementById("effort-ordinaire")],
};

const vue = {
  module: null,
  // Vrai si la colonie de l'objet (la scène 11) est celle qu'on écrase.
  aEcraser: false,
  // Le module compilé, que le fil de l'essai et la seconde instance instancient à leur tour.
  compile: null,
  // Le nuage lu dans le module, une fois, et le point de la colonie écrasée ici (ou null).
  nuage: null,
  pointVif: null,
  // Le numéro de la scène en cours.
  numero: 0,
  // Le plus grand côté du cube, sur 32 : la caméra et le brouillard s'éloignent d'autant.
  echelle: 1,
  graine: GRAINE_DE_REFERENCE,
  enLecture: true,
  cadence: 6,
  // La part du pas en cours déjà dessinée, de 0 à 1 ; le pas suivant se joue quand elle atteint 1.
  avance: 0,
  avant: null,
  lacet: -0.62,
  tangage: 0.38,
  distance: 88,
  tourneSeul: !window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  pointeurs: new Map(),
  ecart: 0,
  empreinteLue: false,
  // Vrai tant que l'objet posé est le champignon de l'exemple ; faux avant de le poser, et pour un objet déposé.
  exemple: false,
  // Le nom de l'objet, le côté d'une case et le coin de la première, dans le repère de son fichier.
  place: null,
  // Le fil de la découpe en cours (un Worker), ou null, et son délai de garde.
  decoupe: null,
  garde: 0,
  // La taille du dessin en pixels CSS et le rapport de pixels, pour ne redimensionner qu'au besoin.
  taille: 0,
  ratio: 0,
};

// La scène three.js : le fond, la caméra, et un groupe par étage (voir plus bas).
let rendu;
try {
  rendu = new THREE.WebGLRenderer({ canvas: toile, antialias: true });
} catch (erreur) {
  rendu = null;
}
const scene = new THREE.Scene();
// Un brouillard léger, de la couleur du fond : le loin s'assombrit, et l'œil lit la profondeur.
scene.fog = new THREE.Fog(0x040607, 60, 130);
const camera = new THREE.PerspectiveCamera(35, 1, 0.5, 600);

// Les matières, partagées par les étages.
const matiereAretes = new THREE.LineBasicMaterial({ color: 0xcde2cb, transparent: true, opacity: 0.3 });
// Les obstacles : un pavé translucide par ligne `obstacle` du scénario, et ses arêtes plus nettes.
const matiereMur = new THREE.MeshBasicMaterial({
  color: 0x6f8796,
  transparent: true,
  opacity: 0.2,
  depthWrite: false,
  side: THREE.DoubleSide,
});
const matiereAretesMur = new THREE.LineBasicMaterial({ color: 0xa9bfcc, transparent: true, opacity: 0.6 });
// L'opacité du moule, et celle du moule de l'objet une fois écrasé : on y cherche ce qui porte.
const OPACITE_MOULE = 0.16;
const OPACITE_MOULE_ECRASE = 0.05;
// Le moule : chaque face a une teinte selon son orientation (sans lumière, c'est ce qui donne le relief).
const matiereMoule = new THREE.MeshBasicMaterial({
  vertexColors: true,
  transparent: true,
  opacity: OPACITE_MOULE,
  depthWrite: false,
  side: THREE.DoubleSide,
});
const matiereColonie = new THREE.LineBasicMaterial({
  vertexColors: true,
  transparent: true,
  opacity: 0.92,
  depthWrite: false,
});
const matiereSoudures = new THREE.PointsMaterial({
  map: texteRonde(),
  color: 0xff3dd6,
  size: 2.4,
  sizeAttenuation: true,
  transparent: true,
  // Dessinées par-dessus les filaments, sans mélange additif : sur une colonie dense et claire, une soudure doit
  // rester magenta.
  depthTest: false,
  depthWrite: false,
});
const matiereGoutte = new THREE.SpriteMaterial({
  map: texteRonde(),
  color: 0xf2a65a,
  transparent: true,
  depthWrite: false,
  blending: THREE.AdditiveBlending,
});
const matierePlaque = new THREE.MeshBasicMaterial({
  color: 0xe8d6aa,
  transparent: true,
  opacity: 0.13,
  depthWrite: false,
  side: THREE.DoubleSide,
});
const matiereAretesPlaque = new THREE.LineBasicMaterial({ color: 0xe8d6aa, transparent: true, opacity: 0.55 });
const matierePiece = new THREE.LineBasicMaterial({
  vertexColors: true,
  transparent: true,
  opacity: 0.95,
  depthWrite: false,
});
const matieresLettres = ["x", "y", "z"].map(
  (nom) => new THREE.SpriteMaterial({ map: texteLettre(nom), transparent: true }),
);

// Un étage : une colonie montrée, dans son groupe three.js (centré sur son cube), avec ce qui la dessine — les arêtes
// du cube et le nom des axes, le mur ou le moule, les filaments, les soudures, les gouttes, les deux plaques, la pièce
// écrasée — et ce que la page en retient entre deux images. `m` est l'instance du module qui calcule sa colonie, et
// `scene` le numéro de sa scène.
function creerEtage() {
  const groupe = new THREE.Group();
  const aretes = new THREE.LineSegments(new THREE.BufferGeometry(), matiereAretes);
  const mur = new THREE.Group();
  const moule = new THREE.Mesh(new THREE.BufferGeometry(), matiereMoule);
  moule.visible = false;
  const colonie = new THREE.LineSegments(new THREE.BufferGeometry(), matiereColonie);
  colonie.frustumCulled = false;
  const soudures = new THREE.Points(new THREE.BufferGeometry(), matiereSoudures);
  soudures.frustumCulled = false;
  soudures.renderOrder = 2;
  const gouttes = new THREE.Group();
  // Les deux plaques de la pièce : un pavé translucide chacune, de la largeur du cube et de l'épaisseur de l'essai.
  const plaques = new THREE.Group();
  const plaqueDuBas = new THREE.Group();
  const plaqueDuHaut = new THREE.Group();
  plaques.add(plaqueDuBas, plaqueDuHaut);
  plaques.visible = false;
  // La pièce écrasée : une ligne par poutre du réseau élagué, teintée selon son effort.
  const piece = new THREE.LineSegments(new THREE.BufferGeometry(), matierePiece);
  piece.frustumCulled = false;
  piece.visible = false;
  const etiquettes = matieresLettres.map((matiere) => {
    const sprite = new THREE.Sprite(matiere);
    sprite.scale.set(2.4, 2.4, 1);
    return sprite;
  });
  groupe.add(aretes, mur, moule, colonie, soudures, gouttes, plaques, piece, ...etiquettes);
  scene.add(groupe);
  return {
    groupe,
    aretes,
    mur,
    moule,
    colonie,
    soudures,
    gouttes,
    plaques,
    plaqueDuBas,
    plaqueDuHaut,
    piece,
    etiquettes,
    m: null,
    scene: 0,
    dimensions: [32, 32, 32],
    // Les segments déjà écrits dans les tampons, et le premier segment du dernier pas joué.
    ecrits: 0,
    debutDernierPas: 0,
    // Les arrivées vraies des segments du dernier pas, pour les allonger sans relire le module.
    arrivees: new Float32Array(0),
    // La part déjà montrée des segments du dernier pas (elle ne fait que croître), et la dernière part écrite.
    croissance: 1,
    allonge: -1,
    // Les places réservées aux soudures, les soudures déjà écrites, et celles d'avant le dernier pas (les seules
    // montrées tant qu'il s'allonge).
    places: 0,
    souduresEcrites: 0,
    souduresAvantDernierPas: 0,
    // Le fil de l'essai en cours (un Worker), ou null.
    calcul: null,
    // La pièce écrasée montrée (les nombres renvoyés par le fil), ou null ; `descente` va de 0 à 1 à l'écran.
    donnees: null,
    descente: 0,
  };
}

// L'étage principal montre la scène du `<select>` ; l'ordinaire, la pièce de la scène 9 à côté de la scène 10.
const principal = creerEtage();
const ordinaire = creerEtage();
ordinaire.groupe.visible = false;

// Les étages montrés : le principal, et l'ordinaire dans la scène 10.
function etages() {
  return vue.numero === SCENE_CHOISIE ? [principal, ordinaire] : [principal];
}

// Une tache ronde et floue, pour la goutte et les soudures.
function texteRonde() {
  const c = document.createElement("canvas");
  c.width = c.height = 64;
  const ctx = c.getContext("2d");
  const degrade = ctx.createRadialGradient(32, 32, 0, 32, 32, 32);
  degrade.addColorStop(0, "rgba(255, 255, 255, 1)");
  degrade.addColorStop(0.35, "rgba(255, 255, 255, 0.55)");
  degrade.addColorStop(1, "rgba(255, 255, 255, 0)");
  ctx.fillStyle = degrade;
  ctx.fillRect(0, 0, 64, 64);
  return new THREE.CanvasTexture(c);
}

// Une lettre claire sur fond transparent, pour nommer un axe.
function texteLettre(nom) {
  const c = document.createElement("canvas");
  c.width = c.height = 64;
  const ctx = c.getContext("2d");
  ctx.fillStyle = "rgba(233, 239, 230, 0.75)";
  ctx.font = "600 44px ui-sans-serif, system-ui, sans-serif";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(nom, 32, 34);
  const texture = new THREE.CanvasTexture(c);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

// Le passage des cases du moteur à l'espace du groupe de l'étage `e` (voir l'en-tête du fichier).
function versScene(e, x, y, z, sortie, j) {
  const [l, h, p] = e.dimensions;
  sortie[j] = x - l / 2;
  sortie[j + 1] = z - p / 2;
  sortie[j + 2] = h / 2 - y;
}

function poserAretes(e) {
  const [l, h, p] = e.dimensions;
  e.aretes.geometry.dispose();
  e.aretes.geometry = new THREE.EdgesGeometry(new THREE.BoxGeometry(l, p, h));
  const point = new Float32Array(3);
  const reperes = [
    [l + 2.5, 0, 0],
    [0, h + 2.5, 0],
    [0, 0, p + 2.5],
  ];
  reperes.forEach(([x, y, z], k) => {
    versScene(e, x, y, z, point, 0);
    e.etiquettes[k].position.set(point[0], point[1], point[2]);
  });
}

// Le moule d'une scène qui en a un : les cases bloquées sont relues dans les pavés d'obstacle du module ; pour chaque
// case libre et chacune de ses six voisines dans le cube qui est bloquée, un carré sur leur face commune.
function poserMoule(e) {
  const m = e.m;
  e.moule.geometry.dispose();
  e.moule.geometry = new THREE.BufferGeometry();
  e.moule.visible = MOULES[e.scene];
  if (!e.moule.visible) return;
  const [l, h, p] = e.dimensions;
  const bloquee = new Uint8Array(l * h * p);
  const n = m.mycelium_colonie_nb_obstacles();
  for (let i = 0; i < n; i++) {
    const [x0, y0, z0, x1, y1, z1] = [0, 1, 2, 3, 4, 5].map((k) => m.mycelium_colonie_obstacle(i, k));
    for (let z = z0; z <= z1; z++) {
      for (let y = y0; y <= y1; y++) {
        for (let x = x0; x <= x1; x++) bloquee[(z * h + y) * l + x] = 1;
      }
    }
  }
  // Un objet touche les bords de sa boîte : ses faces s'y dessinent aussi.
  const dehors = e.scene === SCENE_OBJET;
  const estBloquee = (x, y, z) =>
    x >= 0 && y >= 0 && z >= 0 && x < l && y < h && z < p ? bloquee[(z * h + y) * l + x] === 1 : dehors;
  // Les six faces d'une case : la direction de la voisine, les quatre coins de la face commune (en cases) et la teinte.
  const faces = [
    [1, 0, 0, [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]], 0.95],
    [-1, 0, 0, [[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]], 0.95],
    [0, 1, 0, [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]], 0.7],
    [0, -1, 0, [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], 0.7],
    [0, 0, 1, [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]], 0.5],
    [0, 0, -1, [[0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]], 0.5],
  ];
  const positions = [];
  const couleurs = [];
  const coin = new Float32Array(3);
  for (let z = 0; z < p; z++) {
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < l; x++) {
        if (bloquee[(z * h + y) * l + x] === 1) continue;
        for (const [dx, dy, dz, coins, t] of faces) {
          if (!estBloquee(x + dx, y + dy, z + dz)) continue;
          // Deux triangles : les coins 0, 1, 2 puis 0, 2, 3.
          for (const k of [0, 1, 2, 0, 2, 3]) {
            versScene(e, x + coins[k][0], y + coins[k][1], z + coins[k][2], coin, 0);
            positions.push(coin[0], coin[1], coin[2]);
            couleurs.push(0.62 * t, 0.78 * t, 0.86 * t);
          }
        }
      }
    }
  }
  e.moule.geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  e.moule.geometry.setAttribute("color", new THREE.Float32BufferAttribute(couleurs, 3));
}

// Les obstacles du scénario : chaque pavé va de la case (x0, y0, z0) à la case (x1, y1, z1), bornes comprises, donc
// de x0 à x1 + 1 en cases, et de même en y et z. Une scène qui a un moule le dessine par `poserMoule`.
function poserMur(e) {
  const m = e.m;
  for (const objet of e.mur.children) objet.geometry.dispose();
  e.mur.clear();
  const n = MOULES[e.scene] ? 0 : m.mycelium_colonie_nb_obstacles();
  const centre = new Float32Array(3);
  for (let i = 0; i < n; i++) {
    const [x0, y0, z0, x1, y1, z1] = [0, 1, 2, 3, 4, 5].map((k) => m.mycelium_colonie_obstacle(i, k));
    const [dx, dy, dz] = [x1 + 1 - x0, y1 + 1 - y0, z1 + 1 - z0];
    versScene(e, x0 + dx / 2, y0 + dy / 2, z0 + dz / 2, centre, 0);
    // Dans three.js, la largeur suit x, la hauteur le z du moteur et la profondeur son y.
    const boite = new THREE.BoxGeometry(dx, dz, dy);
    const plein = new THREE.Mesh(boite, matiereMur);
    const bords = new THREE.LineSegments(new THREE.EdgesGeometry(boite), matiereAretesMur);
    plein.position.set(centre[0], centre[1], centre[2]);
    bords.position.copy(plein.position);
    e.mur.add(plein, bords);
  }
}

// Les deux plaques des scènes de la pièce (9 et 10), et de l'objet qu'on écrase : celle du bas couvre les couches de 0 à l'épaisseur de l'essai,
// celle du haut les dernières, sur toute la largeur et la hauteur de la boîte. Les autres scènes n'en ont pas.
function poserPlaques(e) {
  const m = e.m;
  for (const groupe of [e.plaqueDuBas, e.plaqueDuHaut]) {
    for (const objet of groupe.children) objet.geometry.dispose();
    groupe.clear();
    groupe.position.set(0, 0, 0);
  }
  e.plaques.visible = e.scene === SCENE_PIECE || e.scene === SCENE_CHOISIE || (e.scene === SCENE_OBJET && vue.aEcraser);
  if (!e.plaques.visible) return;
  const [l, h, p] = e.dimensions;
  const epaisseur = m.mycelium_colonie_piece_epaisseur();
  const centre = new Float32Array(3);
  [
    [0, epaisseur, e.plaqueDuBas],
    [p - epaisseur, p, e.plaqueDuHaut],
  ].forEach(([z0, z1, groupe]) => {
    const boite = new THREE.BoxGeometry(l, z1 - z0, h);
    const plein = new THREE.Mesh(boite, matierePlaque);
    const bords = new THREE.LineSegments(new THREE.EdgesGeometry(boite), matiereAretesPlaque);
    versScene(e, l / 2, h / 2, (z0 + z1) / 2, centre, 0);
    plein.position.set(centre[0], centre[1], centre[2]);
    bords.position.copy(plein.position);
    groupe.add(plein, bords);
  });
}

// Les gouttes : une tache douce au centre de la case de chaque nourriture du scénario.
function poserGouttes(e) {
  const m = e.m;
  e.gouttes.clear();
  const point = new Float32Array(3);
  for (let i = 0; i < m.mycelium_colonie_nb_depots(); i++) {
    const [x, y, z] = [0, 1, 2].map((k) => m.mycelium_colonie_depot(i, k) + 0.5);
    const goutte = new THREE.Sprite(matiereGoutte);
    goutte.scale.set(4.5, 4.5, 1);
    versScene(e, x, y, z, point, 0);
    goutte.position.set(point[0], point[1], point[2]);
    e.gouttes.add(goutte);
  }
}

// Les légendes du cube : ce que montre au moins un étage.
function poserLegendes() {
  const montres = etages();
  legendeGoutte.hidden = !montres.some((e) => e.gouttes.children.length > 0);
  legendeMur.hidden = !montres.some((e) => e.mur.children.length > 0);
  legendeMoule.hidden = !montres.some((e) => e.moule.visible);
  legendePlaques.hidden = !montres.some((e) => e.plaques.visible);
  legendeSoudure.hidden = !montres.some((e) => e.places > 0);
  const piece = montres.some((e) => e.piece.visible);
  legendeEfforts.hidden = !piece;
  legendeTemps.hidden = montres.every((e) => e.piece.visible);
  legendeCote.hidden = vue.numero !== SCENE_CHOISIE;
  matiereMoule.opacity = vue.numero === SCENE_OBJET && principal.piece.visible ? OPACITE_MOULE_ECRASE : OPACITE_MOULE;
}

// Oublie la pièce de l'étage `e` (et arrête son essai en cours) : sa colonie se montre de nouveau, sa plaque remonte.
function oublierPieceDe(e) {
  if (e.calcul) {
    e.calcul.terminate();
    e.calcul = null;
  }
  e.donnees = null;
  e.descente = 0;
  e.piece.visible = false;
  e.colonie.visible = true;
  e.soudures.visible = true;
  e.plaqueDuHaut.position.set(0, 0, 0);
}

// Oublie les pièces montrées (et arrête les essais en cours) : les colonies se montrent de nouveau, les plaques
// remontent, les nombres des deux blocs s'effacent.
function oublierPiece() {
  for (const e of [principal, ordinaire]) oublierPieceDe(e);
  for (const sortie of [sortieRaideur, sortieAppuis, sortiePoutres, sortiePonts, sortieEffortMax]) {
    sortie.textContent = "—";
    sortie.removeAttribute("title");
  }
  sortieRaideurSi.textContent = "";
  for (const sortie of [sortieRaideurObjet, sortieAppuisObjet, sortiePoutresObjet, sortiePontsObjet, sortieEffortObjet]) {
    sortie.textContent = "—";
    sortie.removeAttribute("title");
  }
  sortieRaideurSiObjet.textContent = "";
  etatFichier.textContent = "";
  etatObjetEcrase.className = "etat";
  for (const sorties of Object.values(COMPARAISON)) {
    for (const sortie of sorties) {
      sortie.textContent = "—";
      sortie.removeAttribute("title");
    }
  }
  etatPiece.className = "etat";
  etatChoisie.className = "etat";
  poserLegendes();
  dessinerNuage(null);
}

// Vrai si un essai est en cours, dans un étage ou l'autre.
function enCalcul() {
  return principal.calcul !== null || ordinaire.calcul !== null;
}

// Lance l'essai de la colonie de l'étage `e` au pas `temps` dans un fil à part (un Worker), qui reçoit le module déjà
// compilé, rejoue la même colonie, vérifie son empreinte, l'écrase et renvoie les nombres du moteur : `rendre` les
// reçoit. Si le fil s'arrête sur une erreur, ou ne répond pas avant le délai de garde, `echouer` reçoit la phrase qui
// le dit. Le fil est arrêté dès qu'il a répondu, et sa mémoire est rendue.
function lancerFil(e, temps, rendre, echouer) {
  const fil = new Worker("ecrasement.js");
  let garde = 0;
  e.calcul = fil;
  fil.onmessage = (evenement) => {
    if (e.calcul !== fil) return;
    clearTimeout(garde);
    fil.terminate();
    e.calcul = null;
    rendre(evenement.data);
  };
  fil.onerror = (evenement) => {
    if (e.calcul !== fil) return;
    clearTimeout(garde);
    evenement.preventDefault();
    fil.terminate();
    e.calcul = null;
    echouer(
      `Le calcul s'est arrêté (${evenement.message || "une erreur du fil"}) : la mémoire a peut-être manqué. ` +
        "La page reste utilisable.",
    );
  };
  // Un fil qui meurt sans rien dire (tué par le système) ne laisse pas « Calcul en cours » à l'écran : passé le délai
  // de garde, la page l'arrête et le dit. Un fil qui a déjà répondu, ou qu'on a arrêté, n'est plus `e.calcul`.
  garde = setTimeout(() => {
    if (e.calcul !== fil) return;
    fil.terminate();
    e.calcul = null;
    echouer(`Le calcul n'a pas répondu en ${GARDE} secondes : il est arrêté. La page reste utilisable.`);
  }, GARDE * 1000);
  // L'objet part devant : sans lui, le fil n'a pas de scène 11.
  if (e.scene === SCENE_OBJET) fil.postMessage({ objet: casesDeLObjet(e.m) });
  fil.postMessage({ module: vue.compile, scene: e.scene, graine: vue.graine, pas: temps, empreinte: empreinte(e.m) });
}

// Le bouton « Écraser » de la scène 9 : la croissance s'arrête, et la colonie montrée part dans un fil à part, qui
// l'écrase.
function ecraser() {
  const m = vue.module;
  if (!m || !vue.compile || enCalcul() || m.mycelium_colonie_plaques_touchees() !== 3) return;
  vue.enLecture = false;
  vue.avance = 0;
  const temps = m.mycelium_colonie_temps();
  etatPiece.className = "etat calcul";
  etatPiece.textContent =
    `Calcul en cours : la colonie du pas ${temps} est écrasée dans un fil à part.`;
  lancerFil(
    principal,
    temps,
    (d) => {
      afficherPiece(d, temps);
      mettreAJourMesures();
    },
    (phrase) => {
      etatPiece.className = "etat refus";
      etatPiece.textContent = phrase;
      mettreAJourMesures();
    },
  );
  mettreAJourMesures();
}

// Montre ce que le fil a renvoyé pour la scène 9 : les nombres du moteur, la pièce élaguée et le point dans le nuage.
function afficherPiece(d, temps) {
  if (d.erreur) {
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Le calcul n'a pas abouti : ${d.erreur}.`;
    return;
  }
  if (d.issue === 1 || d.issue === 2) {
    // La pièce se dessine quand elle relie les plaques ; sinon la colonie reste montrée, avec ses comptes.
    if (d.issue === 1) construirePiece(principal, d);
    sortieAppuis.textContent = `${entier(d.tenus)} / ${entier(d.pousses)}`;
    sortiePoutres.textContent = `${entier(d.bouts.length / 2)} (${entier(d.noeuds.length / 3)} nœuds)`;
    sortiePonts.textContent = entier(d.ponts);
  }
  if (d.issue === 1) {
    sortieRaideur.textContent = `${enFrancais(d.raideur)} µN par case`;
    sortieRaideur.title = `${d.raideur} µN par case : le nombre du moteur, entier`;
    sortieRaideurSi.textContent = ` soit ${enFrancais(d.newtons)} N/m`;
    sortieEffortMax.textContent = `${enFrancais(d.effortMax)} µN`;
    etatPiece.className = "etat";
    etatPiece.textContent =
      `Écrasée au pas ${temps} : la plaque du haut descend d'une case. Calcul fait en ` +
      `${enFrancais(d.duree, 2)} s dans un fil à part, ${Math.round(d.memoire)} Mo de mémoire (mesurés par la page).`;
  } else if (d.issue === 2) {
    sortieRaideur.textContent = "0";
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Au pas ${temps}, la colonie ne relie pas les deux plaques : sa raideur est nulle.`;
  } else {
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Au pas ${temps}, ${raisonDuRefus(d)}.`;
  }
  dessinerNuage(d.issue === 1 ? { densite: d.densite, raideur: d.raideur } : null);
}

// Ce que dit un refus du calcul (une issue 3, 4 ou 5).
function raisonDuRefus(d) {
  const raisons = {
    3: "le calcul refuse cette pièce : son réseau est un mécanisme (une partie bouge sans résister)",
    4: `cette pièce est trop grande pour le calcul (${entier(d.termes)} termes à factoriser, plus que son plafond)`,
    5: "le calcul refuse cette pièce (une donnée hors de ses bornes)",
  };
  return raisons[d.issue] ?? `une issue inconnue (${d.issue})`;
}

// Le bouton « Écraser les deux » de la scène 10 : la croissance s'arrête, et les deux colonies montrées sont écrasées
// l'une après l'autre, la choisie puis l'ordinaire, chacune dans son fil : un seul essai à la fois, pour que la
// mémoire de la page ne monte pas plus haut qu'avec la plus lourde des deux.
function ecraserLesDeux() {
  const m = vue.module;
  if (!m || !vue.compile || enCalcul() || m.mycelium_colonie_plaques_touchees() !== 3) return;
  vue.enLecture = false;
  vue.avance = 0;
  const temps = m.mycelium_colonie_temps();
  const faits = [];
  const suivant = (rang) => {
    const e = [principal, ordinaire][rang];
    etatChoisie.className = "etat calcul";
    etatChoisie.textContent =
      `Calcul en cours : la pièce ${rang === 0 ? "choisie" : "ordinaire"} du pas ${temps} est écrasée dans un fil ` +
      `à part (${rang + 1} sur 2).`;
    const fin = (d) => {
      faits.push(d);
      afficherComparaison(e, rang, d);
      if (rang === 0) suivant(1);
      else conclureComparaison(faits, temps);
      mettreAJourMesures();
    };
    lancerFil(e, temps, fin, (phrase) => fin({ erreur: phrase }));
  };
  suivant(0);
  mettreAJourMesures();
}

// Écrit dans la colonne `rang` de la comparaison (0 la choisie, 1 l'ordinaire) ce que le fil a renvoyé pour l'étage
// `e`, et dessine sa pièce si elle relie ses plaques.
function afficherComparaison(e, rang, d) {
  const ecrire = (cle, texte) => {
    COMPARAISON[cle][rang].textContent = texte;
  };
  if (d.erreur) {
    ecrire("raideur", "pas de calcul");
    return;
  }
  if (d.issue === 1 || d.issue === 2) {
    if (d.issue === 1) construirePiece(e, d);
    ecrire("appuis", `${entier(d.tenus)} / ${entier(d.pousses)}`);
    ecrire("poutres", `${entier(d.bouts.length / 2)} (${entier(d.noeuds.length / 3)} nœuds)`);
    ecrire("ponts", entier(d.ponts));
  }
  if (d.issue === 1) {
    ecrire("raideur", `${enFrancais(d.raideur)} µN par case`);
    COMPARAISON.raideur[rang].title = `${d.raideur} µN par case : le nombre du moteur, entier`;
    ecrire("si", `${enFrancais(d.newtons)} N/m`);
    ecrire("effort", `${enFrancais(d.effortMax)} µN`);
  } else if (d.issue === 2) {
    ecrire("raideur", "0 : elle ne relie pas ses deux plaques");
    ecrire("si", "0");
  } else {
    ecrire("raideur", "refusée par le calcul");
  }
  poserLegendes();
}

// La phrase de la fin des deux essais : qui est la plus raide, et ce que les calculs ont coûté (mesuré par la page).
function conclureComparaison(faits, temps) {
  const [deLaChoisie, deLOrdinaire] = faits;
  const noms = ["la pièce choisie", "la pièce ordinaire"];
  const fautes = faits.flatMap((d, i) => (d.erreur ? [`${noms[i]} : ${d.erreur.replace(/\.$/, "")}`] : []));
  if (fautes.length > 0) {
    etatChoisie.className = "etat refus";
    etatChoisie.textContent = `Au pas ${temps}, le calcul n'a pas abouti pour ${fautes.join(" ; ")}.`;
    return;
  }
  const refus = faits.flatMap((d, i) => (d.issue > 2 ? [`pour ${noms[i]}, ${raisonDuRefus(d)}`] : []));
  if (refus.length > 0) {
    etatChoisie.className = "etat refus";
    etatChoisie.textContent = `Au pas ${temps}, ${refus.join(" ; ")}.`;
    return;
  }
  // Une pièce qui ne relie pas ses plaques (issue 2) a une raideur nulle : la comparaison la compte zéro.
  const ki = deLaChoisie.issue === 1 ? deLaChoisie.raideur : 0;
  const ko = deLOrdinaire.issue === 1 ? deLOrdinaire.raideur : 0;
  const laPlusRaide =
    ki > ko
      ? "la pièce choisie est la plus raide"
      : ko > ki
        ? "la pièce ordinaire est la plus raide"
        : ki === 0
          ? "aucune des deux ne relie ses deux plaques"
          : "elles sont aussi raides";
  // Le coût des essais qui relient : un essai qui ne relie pas s'arrête avant le calcul, sa durée ne dit rien.
  const couts = faits.flatMap((d, i) =>
    d.issue === 1 ? [`${noms[i]} en ${enFrancais(d.duree, 2)} s, avec ${Math.round(d.memoire)} Mo de mémoire`] : [],
  );
  etatChoisie.className = deLaChoisie.issue === 1 ? "etat" : "etat refus";
  etatChoisie.textContent =
    `Écrasées au pas ${temps}, avec la graine ${vue.graine} : ${laPlusRaide}.` +
    (couts.length > 0
      ? ` Calculs faits l'un après l'autre, chacun dans un fil à part : ${couts.join(" ; ")} (mesurés par la page).`
      : "");
}

// Les cases de l'objet posé dans l'instance `m`, telles que le fil de l'essai les repose : une rangée par nombre, `y` rapide.
function casesDeLObjet(m) {
  const dimensions = [0, 1, 2].map((k) => m.mycelium_objet_dimension(k));
  const [, hauteur, profondeur] = dimensions;
  const rangees = new Uint32Array(hauteur * profondeur);
  for (let i = 0; i < rangees.length; i++) rangees[i] = m.mycelium_objet_rangee(i % hauteur, Math.floor(i / hauteur));
  return { dimensions, rangees };
}

// Choisit la colonie qui pousse dans l'objet, celle qu'on écrase (`oui`) ou celle qui le remplit, au prochain démarrage. Rend
// faux si l'objet est trop plat pour être écrasé.
function choisirColonieDeLObjet(oui) {
  if (vue.module.mycelium_objet_a_ecraser(oui ? 1 : 0) !== 1) return false;
  vue.aEcraser = oui;
  return true;
}

// Le bouton « Écraser » de la scène 11. D'abord, la colonie qu'on écrase pousse à la place de celle qui remplit l'objet ; elle
// sera écrasée à la fin. Pendant qu'elle pousse, le bouton l'écrase tout de suite, dès qu'elle touche les deux plaques.
function ecraserObjet() {
  if (!vue.module || !vue.compile || vue.numero !== SCENE_OBJET || vue.decoupe || enCalcul()) return;
  if (vue.aEcraser) {
    calculerObjet();
  } else if (choisirColonieDeLObjet(true)) {
    demarrer();
    // Sur un écran étroit, le bouton est loin sous le dessin : la page y remonte, si le dessin n'est pas déjà tout à l'écran.
    toile.scrollIntoView({ block: "nearest", behavior: "smooth" });
  } else {
    etatObjetEcrase.className = "etat refus";
    etatObjetEcrase.textContent =
      "Cet objet est trop plat pour être écrasé : il lui faut trois couches de cases en hauteur, une pour chaque plaque et " +
      "une entre les deux.";
  }
}

// Écrase la colonie montrée dans l'objet : la croissance s'arrête, et le fil de l'essai calcule. Sans effet si elle ne touche
// pas les deux plaques.
function calculerObjet() {
  const m = vue.module;
  if (enCalcul() || m.mycelium_colonie_plaques_touchees() !== 3) return;
  // Déjà écrasée : le calcul rendrait les mêmes nombres. La plaque remonte et redescend.
  if (principal.donnees) {
    principal.descente = 0;
    return;
  }
  vue.enLecture = false;
  vue.avance = 0;
  const temps = m.mycelium_colonie_temps();
  etatObjetEcrase.className = "etat calcul";
  etatObjetEcrase.textContent = `Calcul en cours : la colonie du pas ${temps} est écrasée dans un fil à part.`;
  lancerFil(
    principal,
    temps,
    (d) => {
      afficherObjetEcrase(d, temps);
      mettreAJourMesures();
    },
    (phrase) => {
      etatObjetEcrase.className = "etat refus";
      etatObjetEcrase.textContent = phrase;
      mettreAJourMesures();
    },
  );
  mettreAJourMesures();
}

// Montre ce que le fil a renvoyé pour l'objet : les nombres du moteur, et le réseau qui porte, teinté selon ses efforts.
function afficherObjetEcrase(d, temps) {
  etatObjetEcrase.className = "etat refus";
  if (d.erreur) {
    etatObjetEcrase.textContent = `Le calcul n'a pas abouti : ${d.erreur}.`;
    return;
  }
  if (d.issue !== 1 && d.issue !== 2) {
    etatObjetEcrase.textContent = `Au pas ${temps}, ${raisonDuRefus(d).replace("cette pièce", "cette colonie")}.`;
    return;
  }
  sortieAppuisObjet.textContent = `${entier(d.tenus)} / ${entier(d.pousses)}`;
  sortiePoutresObjet.textContent = `${entier(d.bouts.length / 2)} (${entier(d.noeuds.length / 3)} nœuds)`;
  sortiePontsObjet.textContent = entier(d.ponts);
  if (d.issue === 2) {
    sortieRaideurObjet.textContent = "0";
    etatObjetEcrase.textContent = `Au pas ${temps}, la colonie ne relie pas les deux plaques : sa raideur est nulle.`;
    return;
  }
  construirePiece(principal, d);
  sortieRaideurObjet.textContent = `${enFrancais(d.raideur)} µN par case`;
  sortieRaideurObjet.title = `${d.raideur} µN par case : le nombre exact du moteur, sans arrondi`;
  sortieRaideurSiObjet.textContent = ` soit ${enFrancais(d.newtons)} N/m`;
  sortieEffortObjet.textContent = `${enFrancais(d.effortMax)} µN`;
  etatObjetEcrase.className = "etat";
  etatObjetEcrase.textContent =
    `Écrasée au pas ${temps}, avec la graine ${vue.graine} : la plaque du haut descend d'une case. Calcul fait en ` +
    `${enFrancais(d.duree, 2)} s dans un fil à part, ${Math.round(d.memoire)} Mo de mémoire (mesurés par la page).`;
}

// Le bloc « Écraser la colonie » : visible dans la scène de l'objet seulement. Il dit où en est la colonie qu'on écrase.
function mettreAJourObjetEcrase() {
  blocObjetEcrase.hidden = vue.numero !== SCENE_OBJET;
  if (blocObjetEcrase.hidden) return;
  const m = vue.module;
  const temps = m.mycelium_colonie_temps();
  const fini = temps >= m.mycelium_colonie_duree();
  const touche = m.mycelium_colonie_plaques_touchees() === 3;
  boutonRemplirObjet.hidden = !vue.aEcraser;
  boutonEcraserObjet.disabled = vue.decoupe !== null || enCalcul() || (vue.aEcraser && !touche);
  const couches = m.mycelium_objet_dimension(2);
  sortieHauteurObjet.textContent =
    `${couches} case${couches > 1 ? "s" : ""}, soit ${enFrancais((couches * CASE_EN_MICROMETRES) / 1000)} mm`;
  if (enCalcul() || principal.donnees || etatObjetEcrase.className === "etat refus") return;
  etatObjetEcrase.textContent = !vue.aEcraser
    ? "« Écraser » fait pousser une autre colonie dans l'objet, puis l'écrase à la fin."
    : touche
      ? `Au pas ${temps}, la colonie touche les deux plaques` +
        (fini ? " : vous pouvez l'écraser." : " : elle sera écrasée à la fin, ou dès que vous appuyez.")
      : fini
        ? `Avec la graine ${vue.graine}, la colonie ne va pas d'une plaque à l'autre à la fin : sa raideur est nulle. ` +
          "Essayez une autre graine."
        : "La colonie qu'on écrase pousse : elle ne touche pas encore les deux plaques.";
}

// La pièce de l'étage `e` : une ligne par poutre, de la teinte de son effort ; sa colonie et ses soudures se cachent.
function construirePiece(e, d) {
  e.donnees = d;
  e.descente = 0;
  e.piece.geometry.dispose();
  const p = d.bouts.length / 2;
  const geometrie = new THREE.BufferGeometry();
  const positions = new THREE.BufferAttribute(new Float32Array(Math.max(1, p) * 6), 3);
  positions.setUsage(THREE.DynamicDrawUsage);
  // Dans un objet, chaque sommet a une quatrième composante : son opacité.
  const composantes = e.scene === SCENE_OBJET ? 4 : 3;
  const tailles = composantes === 4 ? Float64Array.from(d.efforts, Math.abs).sort() : null;
  const fort = tailles && p > 0 ? tailles[Math.floor(0.99 * (p - 1))] : 0;
  const couleurs = new Float32Array(Math.max(1, p) * 2 * composantes);
  for (let i = 0; i < p; i++) {
    const teintes = couleurEffort(d.efforts[i], d.effortMax);
    if (tailles) teintes.push(opaciteEffort(d.efforts[i], fort));
    couleurs.set(teintes, i * 2 * composantes);
    couleurs.set(teintes, (i * 2 + 1) * composantes);
  }
  geometrie.setAttribute("position", positions);
  geometrie.setAttribute("color", new THREE.BufferAttribute(couleurs, composantes));
  geometrie.setDrawRange(0, p * 2);
  e.piece.geometry = geometrie;
  e.piece.visible = true;
  e.colonie.visible = false;
  e.soudures.visible = false;
  poserLegendes();
  deformerPiece(e, 0);
}

// Pose chaque nœud de la pièce de l'étage `e` à sa place plus la part `f` (de 0 à 1) de son déplacement calculé, et
// la plaque du haut plus bas de la même part de la descente : à `f` = 1, la pièce est dessinée telle que le moteur l'a
// calculée, à sa vraie taille.
function deformerPiece(e, f) {
  const d = e.donnees;
  const attribut = e.piece.geometry.getAttribute("position");
  const sortie = attribut.array;
  const p = d.bouts.length / 2;
  for (let i = 0; i < p; i++) {
    for (let bout = 0; bout < 2; bout++) {
      const n = 3 * d.bouts[2 * i + bout];
      versScene(
        e,
        d.noeuds[n] + f * d.deplacements[n],
        d.noeuds[n + 1] + f * d.deplacements[n + 1],
        d.noeuds[n + 2] + f * d.deplacements[n + 2],
        sortie,
        6 * i + 3 * bout,
      );
    }
  }
  attribut.needsUpdate = true;
  e.plaqueDuHaut.position.set(0, -f * d.delta, 0);
}

// Les blocs des pièces : chacun visible dans sa scène seulement ; le bouton s'allume quand la colonie (dans la scène
// 10, la pièce choisie) touche les deux plaques.
function mettreAJourPiece() {
  const m = vue.module;
  blocPiece.hidden = vue.numero !== SCENE_PIECE;
  blocChoisie.hidden = vue.numero !== SCENE_CHOISIE;
  blocChoix.hidden = vue.numero !== SCENE_CHOISIE;
  if (vue.numero !== SCENE_PIECE && vue.numero !== SCENE_CHOISIE) return;
  const touche = m.mycelium_colonie_plaques_touchees() === 3;
  boutonEcraser.disabled = vue.numero !== SCENE_PIECE || !touche || enCalcul();
  boutonEcraserDeux.disabled = vue.numero !== SCENE_CHOISIE || !touche || enCalcul();
  if (vue.numero === SCENE_PIECE) {
    if (enCalcul() || principal.donnees || etatPiece.className === "etat refus") return;
    etatPiece.textContent = touche
      ? `Au pas ${m.mycelium_colonie_temps()}, la colonie touche les deux plaques : vous pouvez l'écraser.`
      : m.mycelium_colonie_temps() >= m.mycelium_colonie_duree()
        ? `Avec la graine ${vue.graine}, la colonie ne touche pas le plafond à la fin de la scène : elle ne tient pas, ` +
          "sa raideur est nulle."
        : "La colonie ne touche pas encore le plafond : le bouton s'allume quand elle y arrive.";
    return;
  }
  if (enCalcul() || principal.donnees || ordinaire.donnees || etatChoisie.className === "etat refus") return;
  if (!touche) {
    etatChoisie.textContent =
      m.mycelium_colonie_temps() >= m.mycelium_colonie_duree()
        ? `Avec la graine ${vue.graine}, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : ` +
          "elle ne tient pas, sa raideur est nulle."
        : "La pièce choisie ne touche pas encore ses deux plaques : le bouton s'allume quand elle y arrive.";
    return;
  }
  const ordinaireTouche = ordinaire.m.mycelium_colonie_plaques_touchees() === 3;
  etatChoisie.textContent =
    `Au pas ${m.mycelium_colonie_temps()}, la pièce choisie touche ses deux plaques : vous pouvez écraser les deux.` +
    (ordinaireTouche ? "" : " L'ordinaire ne les touche pas à ce pas : sa raideur sera nulle.");
}

// Pose le champignon de l'exemple, que le module porte déjà découpé.
function poserExemple() {
  const m = vue.module;
  m.mycelium_objet_exemple();
  vue.aEcraser = false;
  vue.exemple = true;
  retenirPlace("champignon", m.mycelium_objet_cote_de_case(), [0, 1, 2].map((k) => m.mycelium_objet_origine(k)));
  decrireObjet("un champignon, l'exemple de la page", {
    dimensions: [0, 1, 2].map((k) => m.mycelium_objet_dimension(k)),
    cases: m.mycelium_objet_cases(),
    triangles: m.mycelium_objet_triangles(),
    coteDeCase: m.mycelium_objet_cote_de_case(),
    aretesOuvertes: m.mycelium_objet_aretes_ouvertes(),
    morceaux: m.mycelium_objet_morceaux(),
  });
}

// Écrit dans le bloc « Votre objet » ce que la découpe a vu : `d` a les nombres du moteur. Le nom d'un fichier est un texte
// venu d'un inconnu : il ne s'écrit que par `textContent`.
function decrireObjet(nom, d) {
  sortieNomObjet.textContent = nom;
  sortieBoiteObjet.textContent = d.dimensions.join(" × ");
  sortieCasesObjet.textContent = entier(d.cases);
  sortieCoteObjet.textContent = `${enFrancais(d.coteDeCase, 4)} unité${d.coteDeCase >= 2 ? "s" : ""} du fichier`;
  sortieTrianglesObjet.textContent = entier(d.triangles);
  sortieSurfaceObjet.textContent =
    d.aretesOuvertes === 0
      ? "fermée"
      : `mal fermée (${entier(d.aretesOuvertes)} arête${d.aretesOuvertes > 1 ? "s" : ""} en défaut) : le dedans est ` +
        "deviné, à la majorité de trois directions";
  sortieMorceauxObjet.textContent =
    d.morceaux === 1
      ? "oui"
      : `non : ${entier(d.morceaux)} morceaux une fois découpé ; seul le plus grand est gardé`;
}

// Ce que dit un refus de la découpe, selon le code du moteur (`src/vitrine_objet3d.rs`).
function raisonDuRefusDeLObjet(code, detail) {
  const raisons = {
    0: "il est vide",
    2: "il est trop gros : 32 Mo au plus",
    3: "il ne se lit pas comme un STL : il est coupé, abîmé ou d'un autre format",
    4: `il commence comme un STL en texte, et ne se lit plus à la ligne ${entier(detail)}`,
    5: `son triangle ${entier(detail)} a un sommet qui n'est pas un nombre`,
    6: "il ne contient aucun triangle",
    7: "l'objet est trop mince : découpé en 32 cases, il n'en reste rien",
    8: "sa surface a trop de trous, ou de triangles à l'envers, pour dire où est le dedans ; réparez-le dans le logiciel qui l'a fait",
    9: "ses triangles sont trop grands et trop nombreux pour être découpés ici",
  };
  return raisons[code] ?? "le moteur ne l'a pas lu";
}

// Arrête la découpe en cours, s'il y en a une : la mémoire du fil est rendue, et son délai de garde ne court plus.
function arreterDecoupe() {
  clearTimeout(vue.garde);
  if (vue.decoupe) vue.decoupe.terminate();
  vue.decoupe = null;
}

// Lit un fichier donné par le visiteur et, s'il est bon, le montre dans la scène 11. Un fichier refusé laisse l'objet
// d'avant, et le bloc dit pourquoi.
function deposer(fichier) {
  const m = vue.module;
  if (!m || !vue.compile || !fichier) return;
  arreterDecoupe();
  if (vue.numero !== SCENE_OBJET) {
    choixScene.value = String(SCENE_OBJET);
    demarrer();
  }
  const refuser = (raison) => {
    etatObjet.className = "etat refus";
    etatObjet.textContent = `« ${fichier.name} » est refusé : ${raison}. L'objet d'avant reste montré.`;
    // La croissance a pu finir pendant la lecture : le bouton « Écraser » se rallume.
    mettreAJourMesures();
  };
  // La taille se vérifie avant de lire un seul octet.
  if (fichier.size > m.mycelium_objet_octets_max()) {
    refuser(raisonDuRefusDeLObjet(2, 0));
    return;
  }
  etatObjet.className = "etat calcul";
  etatObjet.textContent = `Lecture de « ${fichier.name} »…`;
  const fil = new Worker("decoupe.js");
  vue.decoupe = fil;
  // Le bouton « Écraser » s'éteint le temps de la lecture, même si plus rien ne pousse.
  mettreAJourMesures();
  fil.onmessage = (evenement) => {
    // Un fil qu'un autre dépôt a remplacé ne dit plus rien.
    if (vue.decoupe !== fil) return;
    arreterDecoupe();
    const d = evenement.data;
    if (d.erreur) refuser(`le navigateur n'a pas pu le lire (${d.erreur})`);
    else if (d.code !== 1) refuser(raisonDuRefusDeLObjet(d.code, d.detail));
    else {
      const [largeur, hauteur, profondeur] = d.dimensions;
      m.mycelium_objet_poser(largeur, hauteur, profondeur);
      d.rangees.forEach((mot, i) => m.mycelium_objet_poser_rangee(i % hauteur, Math.floor(i / hauteur), mot));
      vue.aEcraser = false;
      vue.exemple = false;
      retenirPlace(fichier.name.replace(/\.stl$/i, ""), d.coteDeCase, d.origine);
      decrireObjet(fichier.name, d);
      choixScene.value = String(SCENE_OBJET);
      demarrer();
    }
  };
  fil.onerror = (evenement) => {
    evenement.preventDefault();
    if (vue.decoupe !== fil) return;
    arreterDecoupe();
    refuser("sa lecture s'est arrêtée ; la mémoire a peut-être manqué");
  };
  vue.garde = setTimeout(() => {
    arreterDecoupe();
    refuser(`sa lecture n'a pas abouti en ${GARDE_DECOUPE} secondes`);
  }, GARDE_DECOUPE * 1000);
  fil.postMessage({ module: vue.compile, fichier });
}

// Retient le nom de l'objet, le côté d'une case et le coin de la première dans son fichier : le fichier téléchargé s'y pose.
function retenirPlace(nom, cote, origine) {
  vue.place = { nom, cote, origine };
}

// Le bouton « Télécharger » : les traits du dessin (la colonie, ou le réseau écrasé, sans ses déplacements) sont donnés au
// moteur, qui en fait un STL, rendu morceau par morceau. Un mot de 32 bits a son premier octet en poids faible, comme la mémoire
// des machines usuelles.
function telecharger() {
  const m = vue.module;
  if (!m || vue.numero !== SCENE_OBJET) return;
  const { nom, cote, origine } = vue.place;
  const d = principal.donnees;
  m.mycelium_fichier_commencer(cote, ...origine);
  if (d) {
    const bout = (i) => d.noeuds.subarray(3 * d.bouts[i], 3 * d.bouts[i] + 3);
    for (let i = 0; i < d.bouts.length; i += 2) m.mycelium_fichier_trait(...bout(i), ...bout(i + 1));
  } else {
    const s = (i, k) => m.mycelium_colonie_segment(i, k);
    const n = m.mycelium_colonie_nb_segments();
    for (let i = 0; i < n; i++) m.mycelium_fichier_trait(s(i, 0), s(i, 1), s(i, 2), s(i, 3), s(i, 4), s(i, 5));
  }
  const triangles = m.mycelium_fichier_finir() >>> 0;
  const morceaux = [];
  for (let n = m.mycelium_fichier_suite(); n > 0; n = m.mycelium_fichier_suite()) {
    const mots = new Uint32Array(n);
    for (let i = 0; i < n; i++) mots[i] = m.mycelium_fichier_mot(i);
    morceaux.push(mots);
  }
  const fichier = new Blob(morceaux, { type: "model/stl" });
  const lien = document.createElement("a");
  lien.href = URL.createObjectURL(fichier);
  lien.download = `${nom}-${d ? "ecrase" : "colonie"}-${vue.graine}.stl`;
  lien.click();
  // Le navigateur a pris le fichier : sa mémoire est rendue un peu plus tard.
  setTimeout(() => URL.revokeObjectURL(lien.href), 60000);
  etatFichier.textContent =
    `« ${lien.download} » : ${d ? "le réseau écrasé" : "la colonie"} au pas ${m.mycelium_colonie_temps()}, ` +
    `${entier(triangles)} triangles, ${enFrancais(fichier.size / 1e6)} Mo.`;
}

// Le bloc « Repartir avec un fichier » : visible dans la scène de l'objet seulement, éteint tant que rien n'a poussé.
function mettreAJourFichier() {
  blocFichier.hidden = vue.numero !== SCENE_OBJET;
  boutonTelecharger.disabled = enCalcul() || vue.module.mycelium_colonie_nb_segments() === 0;
  boutonTelecharger.textContent = principal.donnees ? "Télécharger le réseau écrasé" : "Télécharger la colonie";
}

// Le bloc « Votre objet » : visible dans sa scène seulement ; à la fin, il dit si la colonie est morte près de sa spore.
function mettreAJourObjet() {
  blocObjet.hidden = vue.numero !== SCENE_OBJET;
  if (blocObjet.hidden || vue.decoupe || etatObjet.className === "etat refus") return;
  const m = vue.module;
  const fini = m.mycelium_colonie_temps() >= m.mycelium_colonie_duree();
  const morte = fini && m.mycelium_colonie_pointes() === 0 && m.mycelium_colonie_part_remplie() < 0.1;
  etatObjet.className = "etat";
  etatObjet.textContent = morte
    ? `Avec la graine ${vue.graine}, la colonie s'est arrêtée près de sa spore${vue.aEcraser ? "" : ", contre une paroi"} : essayez une autre graine.`
    : fini
      ? `À la fin, la colonie atteint ${(100 * m.mycelium_colonie_part_remplie()).toFixed(0)} % des cases de l'objet.`
      : "La colonie part du cœur de l'objet.";
}

// Le nuage, lu une fois dans le module : ses points, ses colonies écartées, sa droite et le facteur des ponts.
function lireNuage() {
  const m = vue.module;
  const points = [];
  for (let i = 0; i < m.mycelium_nuage_points(); i++) {
    const [graine, pas, densite, raideur] = [0, 1, 2, 3].map((k) => m.mycelium_nuage_point(i, k));
    points.push({ graine, pas, densite, raideur });
  }
  const ecartees = [];
  for (let i = 0; i < m.mycelium_nuage_ecartees(); i++) {
    const [graine, pas, issue] = [0, 1, 2].map((k) => m.mycelium_nuage_ecartee(i, k));
    ecartees.push({ graine, pas, issue });
  }
  vue.nuage = {
    points,
    ecartees,
    pente: m.mycelium_nuage_droite(0),
    ordonnee: m.mycelium_nuage_droite(1),
    r2: m.mycelium_nuage_droite(2),
    facteur: m.mycelium_nuage_facteur_des_ponts(),
  };
  if (points.length === 0) {
    legendeNuage.textContent = "Le nuage n'a pas pu se lire dans le moteur.";
    return;
  }
  const graines = points.map((p) => p.graine).concat(ecartees.map((e) => e.graine));
  const nonReliees = ecartees.filter((e) => e.issue === 2).length;
  const refusees = ecartees.length - nonReliees;
  sortieFacteur.textContent = entier(Math.round(vue.nuage.facteur));
  legendeNuage.textContent =
    `Un point par colonie : les graines ${Math.min(...graines)} à ${Math.max(...graines)}, écrasées au pas ` +
    `${points[0].pas}. ` +
    (ecartees.length === 0
      ? "Toutes relient les deux plaques. "
      : `${points.length} relient les deux plaques ; ${nonReliees} ne les relient pas` +
        `${refusees > 0 ? `, ${refusees} sont refusées par le calcul` : ""} et n'ont pas de point. `) +
    "Leurs densités se ressemblent trop pour en tirer une loi. La droite donne la raideur comme la densité " +
    `à la puissance ${enFrancais(vue.nuage.pente)} (R² = ${enFrancais(vue.nuage.r2, 2)}) : elle suit mal les points. ` +
    "Ces essais sont calculés d'avance par le même moteur, et les tests les refont au bit près ; le point cerclé " +
    "est la colonie écrasée ici.";
}

// Les graduations d'un axe logarithmique entre 10^a et 10^b : 1, 2 et 5 fois chaque puissance de 10.
function graduations(a, b) {
  const valeurs = [];
  for (let e = Math.floor(a); e <= Math.ceil(b); e++) {
    for (const f of [1, 2, 5]) {
      const v = f * 10 ** e;
      const l = Math.log10(v);
      if (l >= a - 1e-9 && l <= b + 1e-9) valeurs.push(v);
    }
  }
  return valeurs;
}

// Dessine le nuage en échelle logarithmique : les points, la droite, et le point `vif` (la colonie écrasée ici) cerclé.
function dessinerNuage(vif) {
  vue.pointVif = vif;
  const n = vue.nuage;
  if (!vif) verdictNuage.textContent = "";
  const largeur = Math.round(toileNuage.clientWidth);
  if (!n || n.points.length === 0 || largeur < 2) return;
  const hauteur = Math.round((largeur * 3) / 4);
  const ratio = Math.min(2, window.devicePixelRatio || 1);
  toileNuage.width = largeur * ratio;
  toileNuage.height = hauteur * ratio;
  const ctx = toileNuage.getContext("2d");
  ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
  ctx.clearRect(0, 0, largeur, hauteur);

  const xs = n.points.map((p) => Math.log10(p.densite));
  const ys = n.points.map((p) => Math.log10(p.raideur));
  if (vif) {
    xs.push(Math.log10(vif.densite));
    ys.push(Math.log10(vif.raideur));
  }
  // Les bornes : des demi-puissances de 10 autour des points.
  const [xa, xb] = [Math.floor(Math.min(...xs) * 2) / 2, Math.ceil(Math.max(...xs) * 2) / 2];
  const [ya, yb] = [Math.floor(Math.min(...ys) * 2) / 2, Math.ceil(Math.max(...ys) * 2) / 2];
  const cadre = { gauche: 44, droite: largeur - 10, haut: 10, bas: hauteur - 38 };
  const versX = (l) => cadre.gauche + ((l - xa) / (xb - xa)) * (cadre.droite - cadre.gauche);
  const versY = (l) => cadre.bas - ((l - ya) / (yb - ya)) * (cadre.bas - cadre.haut);

  ctx.font = "11px ui-sans-serif, system-ui, sans-serif";
  ctx.lineWidth = 1;
  ctx.fillStyle = "#9fb0a4";
  ctx.strokeStyle = "rgba(205, 226, 203, 0.1)";
  ctx.textAlign = "center";
  ctx.textBaseline = "top";
  for (const v of graduations(xa, xb)) {
    const x = versX(Math.log10(v));
    ctx.beginPath();
    ctx.moveTo(x, cadre.haut);
    ctx.lineTo(x, cadre.bas);
    ctx.stroke();
    ctx.fillText(enFrancais(v), x, cadre.bas + 4);
  }
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  for (const v of graduations(ya, yb)) {
    const y = versY(Math.log10(v));
    ctx.beginPath();
    ctx.moveTo(cadre.gauche, y);
    ctx.lineTo(cadre.droite, y);
    ctx.stroke();
    ctx.fillText(enFrancais(v), cadre.gauche - 5, y);
  }
  ctx.textAlign = "center";
  ctx.textBaseline = "bottom";
  ctx.fillText("densité : longueur de filaments par case libre (cases⁻²)", (cadre.gauche + cadre.droite) / 2, hauteur - 2);
  ctx.save();
  ctx.translate(11, (cadre.haut + cadre.bas) / 2);
  ctx.rotate(-Math.PI / 2);
  ctx.textBaseline = "middle";
  ctx.fillText("raideur K (µN par case)", 0, 0);
  ctx.restore();

  // La droite du moteur, log K = ordonnée + pente · log ρ en logarithmes naturels, tracée dans le cadre.
  ctx.save();
  ctx.beginPath();
  ctx.rect(cadre.gauche, cadre.haut, cadre.droite - cadre.gauche, cadre.bas - cadre.haut);
  ctx.clip();
  if (Number.isFinite(n.pente)) {
    const surDroite = (l) => (n.ordonnee + n.pente * l * Math.LN10) / Math.LN10;
    ctx.strokeStyle = "rgba(207, 230, 166, 0.8)";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(versX(xa), versY(surDroite(xa)));
    ctx.lineTo(versX(xb), versY(surDroite(xb)));
    ctx.stroke();
  }
  ctx.fillStyle = "rgba(159, 210, 190, 0.7)";
  for (const p of n.points) {
    ctx.beginPath();
    ctx.arc(versX(Math.log10(p.densite)), versY(Math.log10(p.raideur)), 3, 0, 2 * Math.PI);
    ctx.fill();
  }
  if (vif) {
    const [x, y] = [versX(Math.log10(vif.densite)), versY(Math.log10(vif.raideur))];
    ctx.strokeStyle = "#f2a65a";
    ctx.fillStyle = "#f2a65a";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(x, y, 7, 0, 2 * Math.PI);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(x, y, 2.5, 0, 2 * Math.PI);
    ctx.fill();
  }
  ctx.restore();
  if (vif) {
    const meme = n.points.find((p) => p.densite === vif.densite && p.raideur === vif.raideur);
    verdictNuage.textContent = meme
      ? ` Son point est celui de la graine ${meme.graine} du nuage, au bit près.`
      : " Cette colonie n'est pas dans le nuage (une autre graine ou un autre pas) : son point est calculé ici.";
  } else {
    verdictNuage.textContent = "";
  }
}

// Réserve les tampons de la colonie de l'étage `e` pour `capacite` segments, et ceux des soudures pour `places`
// soudures, vides.
function reserver(e, capacite, places) {
  e.colonie.geometry.dispose();
  const geometrie = new THREE.BufferGeometry();
  const positions = new THREE.BufferAttribute(new Float32Array(Math.max(1, capacite) * 6), 3);
  const couleurs = new THREE.BufferAttribute(new Float32Array(Math.max(1, capacite) * 6), 3);
  positions.setUsage(THREE.DynamicDrawUsage);
  couleurs.setUsage(THREE.DynamicDrawUsage);
  geometrie.setAttribute("position", positions);
  geometrie.setAttribute("color", couleurs);
  geometrie.setDrawRange(0, 0);
  e.colonie.geometry = geometrie;
  e.ecrits = 0;
  e.debutDernierPas = 0;
  e.arrivees = new Float32Array(0);

  e.soudures.geometry.dispose();
  const lieux = new THREE.BufferGeometry();
  const points = new THREE.BufferAttribute(new Float32Array(Math.max(1, places) * 3), 3);
  points.setUsage(THREE.DynamicDrawUsage);
  lieux.setAttribute("position", points);
  lieux.setDrawRange(0, 0);
  e.soudures.geometry = lieux;
  e.places = places;
  e.souduresEcrites = 0;
  e.souduresAvantDernierPas = 0;
}

// Écrit dans les tampons de l'étage `e` les segments nés depuis le dernier appel ; ils forment le dernier pas joué.
function ecrireNouveaux(e) {
  const m = e.m;
  const n = m.mycelium_colonie_nb_segments();
  const positions = e.colonie.geometry.getAttribute("position");
  const couleurs = e.colonie.geometry.getAttribute("color");
  const capacite = positions.count / 2;
  const fin = Math.min(n, capacite);
  const debut = e.ecrits;
  if (fin <= debut) return;
  const duree = Math.max(1, m.mycelium_colonie_duree() - 1);
  const p = positions.array;
  const c = couleurs.array;
  e.arrivees = new Float32Array((fin - debut) * 3);
  const s = (i, k) => m.mycelium_colonie_segment(i, k);
  for (let i = debut; i < fin; i++) {
    const j = i * 6;
    versScene(e, s(i, 0), s(i, 1), s(i, 2), p, j);
    versScene(e, s(i, 3), s(i, 4), s(i, 5), p, j + 3);
    e.arrivees.set(p.subarray(j + 3, j + 6), (i - debut) * 3);
    const rgb = couleur((m.mycelium_colonie_segment_temps(i) - 1) / duree);
    c.set(rgb, j);
    c.set(rgb, j + 3);
  }
  e.croissance = 0;
  e.allonge = -1;
  positions.addUpdateRange(debut * 6, (fin - debut) * 6);
  couleurs.addUpdateRange(debut * 6, (fin - debut) * 6);
  positions.needsUpdate = true;
  couleurs.needsUpdate = true;
  e.debutDernierPas = debut;
  e.ecrits = fin;
  e.colonie.geometry.setDrawRange(0, fin * 2);
}

// Écrit les soudures de l'étage `e` nées depuis le dernier appel ; elles sont celles du dernier pas joué.
function ecrireSoudures(e) {
  const m = e.m;
  const points = e.soudures.geometry.getAttribute("position");
  const fin = Math.min(m.mycelium_colonie_anastomoses(), points.count);
  const debut = e.souduresEcrites;
  e.souduresAvantDernierPas = debut;
  if (fin <= debut) return;
  for (let i = debut; i < fin; i++) {
    versScene(
      e,
      m.mycelium_colonie_soudure(i, 0),
      m.mycelium_colonie_soudure(i, 1),
      m.mycelium_colonie_soudure(i, 2),
      points.array,
      i * 3,
    );
  }
  points.addUpdateRange(debut * 3, (fin - debut) * 3);
  points.needsUpdate = true;
  e.souduresEcrites = fin;
}

// Allonge les segments du dernier pas de l'étage `e` à la part `f` (de 0 à 1) de leur longueur vraie ; ses soudures
// paraissent quand il est entier.
function allongerDernierPas(e, f) {
  e.soudures.geometry.setDrawRange(0, f >= 1 ? e.souduresEcrites : e.souduresAvantDernierPas);
  const positions = e.colonie.geometry.getAttribute("position");
  const p = positions.array;
  const debut = e.debutDernierPas;
  const fin = e.ecrits;
  if (fin <= debut || f === e.allonge) return;
  e.allonge = f;
  for (let i = debut; i < fin; i++) {
    const j = i * 6;
    const a = (i - debut) * 3;
    for (let k = 0; k < 3; k++) p[j + 3 + k] = p[j + k] + (e.arrivees[a + k] - p[j + k]) * f;
  }
  positions.addUpdateRange(debut * 6, (fin - debut) * 6);
  positions.needsUpdate = true;
}

// Démarre la colonie de l'étage `e` sur sa scène, avec la graine de la page. Une première partie, jouée sans rien
// dessiner, donne le nombre final de segments et de soudures : les tampons se réservent à cette taille, une fois. La
// colonie repart ensuite du pas 0 avec la même graine, donc à l'identique.
function demarrerEtage(e) {
  const m = e.m;
  m.mycelium_colonie_choisir(e.scene);
  m.mycelium_colonie_demarrer(vue.graine);
  m.mycelium_colonie_avancer(m.mycelium_colonie_duree());
  const capacite = m.mycelium_colonie_nb_segments();
  const places = m.mycelium_colonie_anastomoses();
  m.mycelium_colonie_demarrer(vue.graine);
  e.dimensions = [0, 1, 2].map((k) => m.mycelium_colonie_dimension(k));
  poserAretes(e);
  poserMur(e);
  poserMoule(e);
  poserPlaques(e);
  reserver(e, capacite, places);
  poserGouttes(e);
}

function demarrer(pasDeDepart = 0) {
  const m = vue.module;
  const numero = Number(choixScene.value);
  vue.numero = numero;
  // La scène 11 a toujours un objet : le champignon, tant que rien n'est déposé.
  if (numero === SCENE_OBJET && m.mycelium_objet_cases() === 0) poserExemple();
  // Quitter la scène 11 revient à la colonie qui remplit l'objet.
  if (numero !== SCENE_OBJET && vue.aEcraser) choisirColonieDeLObjet(false);
  if (etatObjet.className === "etat refus") etatObjet.className = "etat";
  oublierPiece();
  principal.m = m;
  principal.scene = numero;
  demarrerEtage(principal);
  const deux = numero === SCENE_CHOISIE;
  ordinaire.groupe.visible = deux;
  if (deux) {
    ordinaire.scene = SCENE_PIECE;
    demarrerEtage(ordinaire);
  }
  // Deux cubes côte à côte, à ECART cases l'un de l'autre : chacun tourne sur lui-même, et la caméra recule pour les
  // voir tous les deux (leur largeur, deux côtés et l'écart, vue comme un cube de 32 cases à 40 cases près).
  const cote = Math.max(...principal.dimensions);
  const decalage = deux ? (cote + ECART) / 2 : 0;
  principal.groupe.position.set(-decalage, 0, 0);
  ordinaire.groupe.position.set(decalage, 0, 0);
  vue.echelle = deux ? (2 * cote + ECART) / 40 : cote / 32;
  poserLegendes();
  description.textContent = DESCRIPTIONS[numero];
  vue.empreinteLue = false;
  vue.avance = 0;
  verdictOrdinaire.textContent = "";
  if (pasDeDepart > 0) {
    for (const e of etages()) {
      e.m.mycelium_colonie_avancer(Math.min(pasDeDepart, e.m.mycelium_colonie_duree()));
      ecrireNouveaux(e);
      ecrireSoudures(e);
      // Les pas sautés par l'adresse se montrent entiers.
      e.croissance = 1;
    }
  }
  vue.enLecture = m.mycelium_colonie_temps() < m.mycelium_colonie_duree();
  mettreAJourMesures();
  // Le nuage se dessine quand son bloc est visible (un canvas caché n'a pas de largeur).
  dessinerNuage(null);
}

// Les huit mots de l'empreinte de la colonie de l'instance `m` (par défaut celle de la page), en 64 chiffres
// hexadécimaux.
function empreinte(m = vue.module) {
  let texte = "";
  for (let i = 0; i < 8; i++) {
    texte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
  }
  return texte;
}

function mettreAJourMesures() {
  const m = vue.module;
  const temps = m.mycelium_colonie_temps();
  const duree = m.mycelium_colonie_duree();
  const fini = temps >= duree;
  sortiePas.textContent = `${temps} / ${duree}`;
  sortieFilaments.textContent = String(m.mycelium_colonie_nb_segments());
  sortiePointes.textContent = String(m.mycelium_colonie_pointes());
  sortieRamifications.textContent = String(m.mycelium_colonie_ramifications());
  sortieSoudures.textContent = String(m.mycelium_colonie_anastomoses());
  sortieMasse.textContent = m.mycelium_colonie_nourriture_masse().toFixed(1);
  sortiePart.textContent = `${(100 * m.mycelium_colonie_part_remplie()).toFixed(1)} %`;
  if (fini && !vue.empreinteLue) {
    vue.empreinteLue = true;
    const e = empreinte();
    sortieEmpreinte.textContent = e;
    if (vue.numero === SCENE_OBJET && !vue.exemple) {
      verdict.textContent = "Pas de référence pour un objet déposé.";
      verdict.className = "";
    } else if (vue.numero === SCENE_OBJET && vue.aEcraser) {
      verdict.textContent = "La page ne compare pas cette colonie à une référence ; les tests le font, pour la graine 1.";
      verdict.className = "";
    } else if (vue.graine !== GRAINE_DE_REFERENCE) {
      verdict.textContent = "Pas de référence pour cette graine : celle des tests est la graine 1.";
      verdict.className = "";
    } else if (e === REFERENCES[Number(choixScene.value)]) {
      verdict.textContent = "C'est l'empreinte de référence : la colonie du moteur natif, au bit près.";
      verdict.className = "juste";
    } else {
      verdict.textContent = "Ce n'est pas l'empreinte de référence.";
      verdict.className = "faux";
    }
    if (vue.numero === SCENE_CHOISIE) {
      // La pièce ordinaire, à droite, est la colonie de la scène 9 avec la même graine : son empreinte le prouve.
      const eo = empreinte(ordinaire.m);
      verdictOrdinaire.textContent =
        vue.graine !== GRAINE_DE_REFERENCE
          ? "La pièce ordinaire est la colonie de la scène 9 avec la même graine."
          : eo === REFERENCES[SCENE_PIECE]
            ? "La pièce ordinaire est la colonie de la scène 9 avec la même graine : c'est son empreinte de " +
              "référence, au bit près."
            : "La pièce ordinaire n'a pas l'empreinte de référence de la scène 9.";
    }
  } else if (!fini) {
    sortieEmpreinte.textContent = "—";
    verdict.textContent = "Elle s'affiche à la fin de la scène.";
    verdict.className = "";
    verdictOrdinaire.textContent = "";
  }
  if (fini && !vue.enLecture) {
    etat.textContent = `Fin de la scène, au pas ${duree}. Glissez sur le cube pour le tourner.`;
  } else if (vue.enLecture) {
    etat.textContent = "La colonie pousse. Glissez sur le cube pour le tourner ; molette ou deux doigts pour zoomer.";
  } else {
    etat.textContent = "En pause.";
  }
  boutonLecture.textContent = vue.enLecture ? "Pause" : "Lecture";
  mettreAJourPiece();
  mettreAJourObjet();
  mettreAJourObjetEcrase();
  mettreAJourFichier();
}

// Une image : jouer les pas dus à la cadence (pour chaque étage montré, pas pour pas), allonger le dernier, tourner,
// dessiner.
function image(maintenant) {
  const m = vue.module;
  const dt = vue.avant === null ? 0 : Math.min(0.1, (maintenant - vue.avant) / 1000);
  vue.avant = maintenant;
  if (vue.enLecture) {
    vue.avance += dt * vue.cadence;
    while (vue.avance >= 1) {
      vue.avance -= 1;
      if (m.mycelium_colonie_temps() >= m.mycelium_colonie_duree()) {
        vue.enLecture = false;
        vue.avance = 0;
        break;
      }
      for (const e of etages()) {
        allongerDernierPas(e, 1);
        e.m.mycelium_colonie_avancer(1);
        ecrireNouveaux(e);
        ecrireSoudures(e);
      }
      mettreAJourMesures();
    }
    if (!vue.enLecture) {
      mettreAJourMesures();
      // La colonie qu'on écrase l'est dès la fin de sa croissance, si elle touche les deux plaques.
      if (vue.numero === SCENE_OBJET && vue.aEcraser) calculerObjet();
    }
  }
  for (const e of etages()) {
    // Le dernier pas ne fait que s'allonger : une pause, ou la fin, le montre entier, et il le reste.
    e.croissance = vue.enLecture ? Math.max(e.croissance, vue.avance) : 1;
    allongerDernierPas(e, e.croissance);
    // La plaque du haut descend, et la pièce se déforme avec elle, jusqu'au déplacement calculé.
    if (e.donnees && e.donnees.issue === 1 && e.descente < 1) {
      const sansMouvement = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      e.descente = sansMouvement ? 1 : Math.min(1, e.descente + dt / DESCENTE);
      const t = e.descente;
      deformerPiece(e, t * t * (3 - 2 * t));
    }
  }
  if (vue.tourneSeul && vue.pointeurs.size === 0) vue.lacet += 0.0025;
  dessiner();
  requestAnimationFrame(image);
}

// La caméra ne tourne pas autour des cubes : chaque étage tourne sur lui-même, du même angle (pour un seul cube centré,
// c'est la même image), et deux cubes côte à côte restent côte à côte.
function dessiner() {
  if (!rendu) return;
  const largeur = Math.max(1, Math.round(toile.clientWidth));
  const ratio = Math.min(2, window.devicePixelRatio || 1);
  if (vue.taille !== largeur || vue.ratio !== ratio) {
    vue.taille = largeur;
    vue.ratio = ratio;
    rendu.setPixelRatio(ratio);
    rendu.setSize(largeur, largeur, false);
  }
  for (const e of [principal, ordinaire]) e.groupe.rotation.y = -vue.lacet;
  const d = vue.distance * vue.echelle;
  camera.position.set(0, d * Math.sin(vue.tangage), d * Math.cos(vue.tangage));
  camera.lookAt(0, 0, 0);
  scene.fog.near = d;
  scene.fog.far = d + 70 * vue.echelle;
  rendu.render(scene, camera);
}

// Tourner : un doigt ou la souris ; s'approcher : deux doigts qui s'écartent, ou la molette.
function zoomer(facteur) {
  vue.distance = Math.max(40, Math.min(170, vue.distance * facteur));
}

function ecartDesDoigts() {
  const [a, b] = Array.from(vue.pointeurs.values());
  return Math.hypot(a[0] - b[0], a[1] - b[1]);
}

toile.addEventListener("pointerdown", (evenement) => {
  vue.pointeurs.set(evenement.pointerId, [evenement.clientX, evenement.clientY]);
  if (vue.pointeurs.size === 2) vue.ecart = ecartDesDoigts();
  vue.tourneSeul = false;
  toile.setPointerCapture(evenement.pointerId);
  toile.classList.add("tenu");
});
toile.addEventListener("pointermove", (evenement) => {
  const avant = vue.pointeurs.get(evenement.pointerId);
  if (!avant) return;
  vue.pointeurs.set(evenement.pointerId, [evenement.clientX, evenement.clientY]);
  if (vue.pointeurs.size === 1) {
    vue.lacet -= (evenement.clientX - avant[0]) * 0.008;
    vue.tangage = Math.max(-1.45, Math.min(1.45, vue.tangage + (evenement.clientY - avant[1]) * 0.008));
  } else if (vue.pointeurs.size === 2) {
    const ecart = ecartDesDoigts();
    if (vue.ecart > 0 && ecart > 0) zoomer(vue.ecart / ecart);
    vue.ecart = ecart;
  }
});
for (const fin of ["pointerup", "pointercancel"]) {
  toile.addEventListener(fin, (evenement) => {
    vue.pointeurs.delete(evenement.pointerId);
    vue.ecart = vue.pointeurs.size === 2 ? ecartDesDoigts() : 0;
    if (vue.pointeurs.size === 0) toile.classList.remove("tenu");
  });
}
toile.addEventListener(
  "wheel",
  (evenement) => {
    evenement.preventDefault();
    zoomer(Math.exp(evenement.deltaY * 0.001));
  },
  { passive: false },
);

boutonLecture.addEventListener("click", () => {
  const m = vue.module;
  if (!m) return;
  if (m.mycelium_colonie_temps() >= m.mycelium_colonie_duree() && !vue.enLecture) {
    demarrer();
    return;
  }
  // Reprendre la croissance oublie la pièce : l'essai portait sur la colonie de ce pas-ci.
  if (!vue.enLecture && vue.numero === SCENE_PIECE) oublierPiece();
  // De même pour les deux pièces de la scène 10.
  if (!vue.enLecture && vue.numero === SCENE_CHOISIE) oublierPiece();
  // Et pour l'objet.
  if (!vue.enLecture && vue.numero === SCENE_OBJET) oublierPiece();
  vue.enLecture = !vue.enLecture;
  vue.avance = 0;
  mettreAJourMesures();
});
boutonRecommencer.addEventListener("click", () => vue.module && demarrer());
boutonEcraser.addEventListener("click", ecraser);
boutonEcraserDeux.addEventListener("click", ecraserLesDeux);
boutonEcraserObjet.addEventListener("click", ecraserObjet);
boutonRemplirObjet.addEventListener("click", () => {
  if (vue.module && choisirColonieDeLObjet(false)) demarrer();
});
boutonTelecharger.addEventListener("click", telecharger);
champFichier.addEventListener("change", () => {
  deposer(champFichier.files[0]);
  // Le même fichier, corrigé, peut se choisir de nouveau.
  champFichier.value = "";
});
boutonExemple.addEventListener("click", () => {
  if (!vue.module) return;
  arreterDecoupe();
  poserExemple();
  demarrer();
});
// Un fichier lâché n'importe où sur la page est déposé ; sans cela, le navigateur quitterait la page pour l'ouvrir.
for (const type of ["dragenter", "dragover", "dragleave", "drop"]) {
  window.addEventListener(type, (evenement) => {
    if (!evenement.dataTransfer || !Array.from(evenement.dataTransfer.types).includes("Files")) return;
    evenement.preventDefault();
    zoneDepot.classList[type === "dragenter" || type === "dragover" ? "add" : "remove"]("survole");
    if (type === "drop") deposer(evenement.dataTransfer.files[0]);
  });
}
window.addEventListener("resize", () => dessinerNuage(vue.pointVif));
choixScene.addEventListener("change", () => vue.module && demarrer());
curseurVitesse.addEventListener("input", () => {
  vue.cadence = Number(curseurVitesse.value);
  vitesseLue.textContent = vue.cadence === 1 ? "1 pas par seconde" : `${vue.cadence} pas par seconde`;
});

// Lit un texte en graine : l'entier de 0 à GRAINE_MAX qu'il écrit en chiffres, ou null.
function lireGraine(texte) {
  if (typeof texte !== "string" || !/^[0-9]+$/.test(texte.trim())) return null;
  const valeur = Number(texte.trim());
  return Number.isSafeInteger(valeur) && valeur <= GRAINE_MAX ? valeur : null;
}
champGraine.addEventListener("change", () => {
  const graine = lireGraine(champGraine.value);
  champGraine.setAttribute("aria-invalid", String(graine === null));
  if (graine === null || !vue.module) return;
  vue.graine = graine;
  demarrer();
});

// L'adresse peut choisir la scène (de 0 à 11), le pas de départ et la graine : `colonie.html?scene=3&pas=100&graine=1`
// ouvre la fin de la scène du mur, `colonie.html?scene=9&pas=100` celle de la pièce, prête à écraser, et
// `colonie.html?scene=10&pas=100&graine=244` les deux pièces de la scène 10 avec une graine où la 9850 tient de justesse.
const adresse = new URLSearchParams(window.location.search);
const sceneDemandee = Number(adresse.get("scene"));
if (
  adresse.get("scene") !== null &&
  Number.isInteger(sceneDemandee) &&
  sceneDemandee >= 0 &&
  sceneDemandee < DESCRIPTIONS.length
) {
  choixScene.value = String(sceneDemandee);
}
const pasDemande = Math.max(0, Math.floor(Number(adresse.get("pas")) || 0));
const graineDemandee = lireGraine(adresse.get("graine") ?? "");
if (graineDemandee !== null) {
  vue.graine = graineDemandee;
  champGraine.value = String(graineDemandee);
}

async function charger() {
  if (!rendu) {
    etat.textContent = "Ce navigateur n'a pas pu ouvrir WebGL : la colonie ne peut pas se dessiner ici.";
    return;
  }
  rendu.setClearColor(0x040607, 1);
  try {
    const reponse = await fetch("mycelium.wasm");
    if (!reponse.ok) throw new Error(`le module répond ${reponse.status}`);
    const { module, instance } = await WebAssembly.instantiate(await reponse.arrayBuffer(), {});
    vue.compile = module;
    vue.module = instance.exports;
    // La seconde instance, celle de la pièce ordinaire de la scène 10 : le même module compilé, avec sa propre
    // mémoire et sa propre colonie. Elle naît ici, sans rien calculer, et ne sert que dans la scène 10.
    ordinaire.m = (await WebAssembly.instantiate(module, {})).exports;
    lireNuage();
    demarrer(pasDemande);
    requestAnimationFrame(image);
  } catch (erreur) {
    etat.textContent = `Le moteur n'a pas pu se charger : ${erreur.message}.`;
  }
}

charger();
