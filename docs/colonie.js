// La page de la colonie dans le cube (étapes 21 et 25 de Mycelium Lab, la deuxième marche de la 3D).
//
// Elle charge le module WebAssembly `mycelium.wasm`, celui des autres pages, et n'emploie que ses exportations
// `mycelium_colonie_*` : le moteur calcule, la page ne fait que dessiner. Le dessin passe par three.js, copié dans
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
// centré sur l'origine, et la verticale de three.js est le z du moteur : X = x − L/2, Y = z − P/2, Z = H/2 − y.
// C'est une rotation (d'un quart de tour autour de x), pas un miroir : la colonie n'est pas inversée.
//
// La pièce écrasée (étape 31, la quatrième marche) : la scène 9 a deux plaques, au plancher et au plafond. Le bouton
// « Écraser » fait l'essai dans un fil à part (`ecrasement.js`, un Worker qui reçoit le module déjà compilé) : la page
// continue de tourner, la mémoire du calcul est rendue quand le fil s'arrête, et un calcul qui manquerait de mémoire
// n'arrête que lui. Le fil rejoue la même colonie (même scène, même graine, même pas), vérifie son empreinte, l'écrase
// et renvoie les nombres du moteur ; la page dessine la pièce élaguée, ses poutres teintées selon leur effort, et
// descend la plaque du haut de la descente de l'essai, chaque nœud de son déplacement calculé. Le nuage raideur contre
// densité est lu dans le module (`mycelium_nuage_*`) : calculé d'avance par le même code, vérifié par les tests.

import * as THREE from "./bibliotheques/three/three.module.min.js";

// Une description par scène, dans l'ordre des numéros du module (0 à 8).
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
    "d'un côté, une goutte de l'autre, qui ne diffuse que par la fenêtre. Une pointe qui touche le mur sous moins de " +
    "35 degrés le longe ; plus de face, elle s'arrête et jusqu'à deux pointes repartent le long du mur. Le passage " +
    "dépend beaucoup de la graine : avec la 1, 7 % des filaments finissent de l'autre côté ; avec la 3, aucun.",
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
    "filaments se soudent. Une plaque couvre le plancher, une autre le plafond ; avec la graine 1, la colonie " +
    "touche le plafond au pas 66. Écrasez-la dès lors, ou à la fin : le bloc « La pièce écrasée » donne sa raideur.",
];

// Les scènes dont les obstacles viennent d'un moule (une ligne `moule` du scénario) : leur moule se dessine par sa
// surface, d'un seul tenant, au lieu d'un pavé par obstacle.
const MOULES = [false, false, false, false, false, true, true, true, true, false];

// La scène de la pièce écrasée : la seule qui a des plaques et le bouton « Écraser ».
const SCENE_PIECE = 9;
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
  "2cdee7029ee7d132ebbac4dad5a495f93110e1f5f663625c6846e5d48fbbca80",
  "eea0dcebb30da120d56dbb18fa2fda4d3cd412d3d9a17c6f8cf67bfa04f72f09",
  "f9e4d0d2375ff8799794cb48d98fc8b5d42dfab78afced65d9e5392ed063a7ad",
  "b70ef3b46813057f3e9fc647cef2397c1d2b709878f85327ec38b78090b3e55b",
  "36e4488ae709728b7cec8b0abd2a774cea667481f1da82008e976334ac683b9a",
  "38a3112219c69761060f93f0de2c721efcbf472f36dc671040b16c094cb06883",
  "488512247d3a218a13e4b459b7176e7d04196ffeb09ae08d91c05cd0257a553b",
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

const vue = {
  module: null,
  // Le module compilé, que le fil de l'essai instancie à son tour.
  compile: null,
  // Le fil de l'essai en cours (un Worker), ou null.
  calcul: null,
  // La pièce écrasée montrée (les nombres renvoyés par le fil), ou null ; `descente` va de 0 à 1 à l'écran.
  piece: null,
  descente: 0,
  // Le nuage lu dans le module, une fois, et le point de la colonie écrasée ici (ou null).
  nuage: null,
  pointVif: null,
  // Le numéro de la scène en cours.
  numero: 0,
  dimensions: [32, 32, 32],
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
  // Les segments déjà écrits dans les tampons, et le premier segment du dernier pas joué.
  ecrits: 0,
  debutDernierPas: 0,
  // Les arrivées vraies des segments du dernier pas, pour les allonger sans relire le module.
  arrivees: new Float32Array(0),
  // La part déjà montrée des segments du dernier pas (elle ne fait que croître), et la dernière part écrite.
  croissance: 1,
  allonge: -1,
  // Les soudures déjà écrites, et celles d'avant le dernier pas (les seules montrées tant qu'il s'allonge).
  souduresEcrites: 0,
  souduresAvantDernierPas: 0,
  empreinteLue: false,
  // La taille du dessin en pixels CSS et le rapport de pixels, pour ne redimensionner qu'au besoin.
  taille: 0,
  ratio: 0,
};

// La scène three.js : le fond, la caméra, les arêtes du cube, le mur, la colonie, ses soudures, la goutte.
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
const aretes = new THREE.LineSegments(
  new THREE.BufferGeometry(),
  new THREE.LineBasicMaterial({ color: 0xcde2cb, transparent: true, opacity: 0.3 }),
);
scene.add(aretes);
// Les obstacles : un pavé translucide par ligne `obstacle` du scénario, et ses arêtes plus nettes.
const mur = new THREE.Group();
const matiereMur = new THREE.MeshBasicMaterial({
  color: 0x6f8796,
  transparent: true,
  opacity: 0.2,
  depthWrite: false,
  side: THREE.DoubleSide,
});
const matiereAretesMur = new THREE.LineBasicMaterial({ color: 0xa9bfcc, transparent: true, opacity: 0.6 });
scene.add(mur);
// Le moule : la surface entre ses cases libres et ses cases bloquées, d'un seul objet. Chaque face a une teinte selon
// son orientation (sans lumière, c'est ce qui donne le relief).
const moule = new THREE.Mesh(
  new THREE.BufferGeometry(),
  new THREE.MeshBasicMaterial({
    vertexColors: true,
    transparent: true,
    opacity: 0.16,
    depthWrite: false,
    side: THREE.DoubleSide,
  }),
);
moule.visible = false;
scene.add(moule);
const colonie = new THREE.LineSegments(
  new THREE.BufferGeometry(),
  new THREE.LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.92, depthWrite: false }),
);
colonie.frustumCulled = false;
scene.add(colonie);
const soudures = new THREE.Points(
  new THREE.BufferGeometry(),
  new THREE.PointsMaterial({
    map: texteRonde(),
    color: 0xff3dd6,
    size: 2.4,
    sizeAttenuation: true,
    transparent: true,
    // Dessinées par-dessus les filaments, sans mélange additif : sur une colonie dense et claire, une soudure doit
    // rester magenta.
    depthTest: false,
    depthWrite: false,
  }),
);
soudures.frustumCulled = false;
soudures.renderOrder = 2;
scene.add(soudures);
const goutte = new THREE.Sprite(
  new THREE.SpriteMaterial({
    map: texteRonde(),
    color: 0xf2a65a,
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
  }),
);
goutte.scale.set(4.5, 4.5, 1);
goutte.visible = false;
scene.add(goutte);
// Les deux plaques de la pièce : un pavé translucide chacune, de la largeur du cube et de l'épaisseur de l'essai.
const plaques = new THREE.Group();
const matierePlaque = new THREE.MeshBasicMaterial({
  color: 0xe8d6aa,
  transparent: true,
  opacity: 0.13,
  depthWrite: false,
  side: THREE.DoubleSide,
});
const matiereAretesPlaque = new THREE.LineBasicMaterial({ color: 0xe8d6aa, transparent: true, opacity: 0.55 });
const plaqueDuBas = new THREE.Group();
const plaqueDuHaut = new THREE.Group();
plaques.add(plaqueDuBas, plaqueDuHaut);
plaques.visible = false;
scene.add(plaques);
// La pièce écrasée : une ligne par poutre du réseau élagué, teintée selon son effort.
const piece = new THREE.LineSegments(
  new THREE.BufferGeometry(),
  new THREE.LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.95, depthWrite: false }),
);
piece.frustumCulled = false;
piece.visible = false;
scene.add(piece);
const etiquettes = ["x", "y", "z"].map((nom) => {
  const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map: texteLettre(nom), transparent: true }));
  sprite.scale.set(2.4, 2.4, 1);
  scene.add(sprite);
  return sprite;
});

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

// Le passage des cases du moteur à l'espace de three.js (voir l'en-tête du fichier).
function versScene(x, y, z, sortie, j) {
  const [l, h, p] = vue.dimensions;
  sortie[j] = x - l / 2;
  sortie[j + 1] = z - p / 2;
  sortie[j + 2] = h / 2 - y;
}

function poserAretes() {
  const [l, h, p] = vue.dimensions;
  aretes.geometry.dispose();
  aretes.geometry = new THREE.EdgesGeometry(new THREE.BoxGeometry(l, p, h));
  const point = new Float32Array(3);
  const reperes = [
    [l + 2.5, 0, 0],
    [0, h + 2.5, 0],
    [0, 0, p + 2.5],
  ];
  reperes.forEach(([x, y, z], k) => {
    versScene(x, y, z, point, 0);
    etiquettes[k].position.set(point[0], point[1], point[2]);
  });
}

// Le moule d'une scène qui en a un : les cases bloquées sont relues dans les pavés d'obstacle du module ; pour chaque
// case libre et chacune de ses six voisines dans le cube qui est bloquée, un carré sur leur face commune.
function poserMoule(numero) {
  const m = vue.module;
  moule.geometry.dispose();
  moule.geometry = new THREE.BufferGeometry();
  moule.visible = MOULES[numero];
  legendeMoule.hidden = !moule.visible;
  if (!moule.visible) return;
  const [l, h, p] = vue.dimensions;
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
  const estBloquee = (x, y, z) =>
    x >= 0 && y >= 0 && z >= 0 && x < l && y < h && z < p && bloquee[(z * h + y) * l + x] === 1;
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
            versScene(x + coins[k][0], y + coins[k][1], z + coins[k][2], coin, 0);
            positions.push(coin[0], coin[1], coin[2]);
            couleurs.push(0.62 * t, 0.78 * t, 0.86 * t);
          }
        }
      }
    }
  }
  moule.geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
  moule.geometry.setAttribute("color", new THREE.Float32BufferAttribute(couleurs, 3));
}

// Les obstacles du scénario : chaque pavé va de la case (x0, y0, z0) à la case (x1, y1, z1), bornes comprises, donc
// de x0 à x1 + 1 en cases, et de même en y et z. Une scène qui a un moule le dessine par `poserMoule`.
function poserMur(numero) {
  const m = vue.module;
  for (const objet of mur.children) objet.geometry.dispose();
  mur.clear();
  const n = MOULES[numero] ? 0 : m.mycelium_colonie_nb_obstacles();
  const centre = new Float32Array(3);
  for (let i = 0; i < n; i++) {
    const [x0, y0, z0, x1, y1, z1] = [0, 1, 2, 3, 4, 5].map((k) => m.mycelium_colonie_obstacle(i, k));
    const [dx, dy, dz] = [x1 + 1 - x0, y1 + 1 - y0, z1 + 1 - z0];
    versScene(x0 + dx / 2, y0 + dy / 2, z0 + dz / 2, centre, 0);
    // Dans three.js, la largeur suit x, la hauteur le z du moteur et la profondeur son y.
    const boite = new THREE.BoxGeometry(dx, dz, dy);
    const plein = new THREE.Mesh(boite, matiereMur);
    const bords = new THREE.LineSegments(new THREE.EdgesGeometry(boite), matiereAretesMur);
    plein.position.set(centre[0], centre[1], centre[2]);
    bords.position.copy(plein.position);
    mur.add(plein, bords);
  }
  legendeMur.hidden = n === 0;
}

// Les deux plaques de la scène de la pièce : celle du bas couvre les couches de 0 à l'épaisseur de l'essai, celle du
// haut les dernières, sur toute la largeur et la hauteur du cube. Les autres scènes n'en ont pas.
function poserPlaques(numero) {
  const m = vue.module;
  for (const groupe of [plaqueDuBas, plaqueDuHaut]) {
    for (const objet of groupe.children) objet.geometry.dispose();
    groupe.clear();
    groupe.position.set(0, 0, 0);
  }
  plaques.visible = numero === SCENE_PIECE;
  legendePlaques.hidden = !plaques.visible;
  if (!plaques.visible) return;
  const [l, h, p] = vue.dimensions;
  const e = m.mycelium_colonie_piece_epaisseur();
  const centre = new Float32Array(3);
  [
    [0, e, plaqueDuBas],
    [p - e, p, plaqueDuHaut],
  ].forEach(([z0, z1, groupe]) => {
    const boite = new THREE.BoxGeometry(l, z1 - z0, h);
    const plein = new THREE.Mesh(boite, matierePlaque);
    const bords = new THREE.LineSegments(new THREE.EdgesGeometry(boite), matiereAretesPlaque);
    versScene(l / 2, h / 2, (z0 + z1) / 2, centre, 0);
    plein.position.set(centre[0], centre[1], centre[2]);
    bords.position.copy(plein.position);
    groupe.add(plein, bords);
  });
}

// Oublie la pièce montrée (et arrête un essai en cours) : la colonie se montre de nouveau, la plaque du haut remonte.
function oublierPiece() {
  if (vue.calcul) {
    vue.calcul.terminate();
    vue.calcul = null;
  }
  vue.piece = null;
  vue.descente = 0;
  piece.visible = false;
  colonie.visible = true;
  soudures.visible = true;
  plaqueDuHaut.position.set(0, 0, 0);
  legendeEfforts.hidden = true;
  legendeTemps.hidden = false;
  for (const sortie of [sortieRaideur, sortieAppuis, sortiePoutres, sortiePonts, sortieEffortMax]) {
    sortie.textContent = "—";
    sortie.removeAttribute("title");
  }
  sortieRaideurSi.textContent = "";
  etatPiece.className = "etat";
  dessinerNuage(null);
}

// Le bouton « Écraser » : la croissance s'arrête, et la colonie montrée part dans un fil à part, qui l'écrase.
function ecraser() {
  const m = vue.module;
  if (!m || !vue.compile || vue.calcul || m.mycelium_colonie_plaques_touchees() !== 3) return;
  vue.enLecture = false;
  vue.avance = 0;
  const temps = m.mycelium_colonie_temps();
  const fil = new Worker("ecrasement.js");
  let garde = 0;
  vue.calcul = fil;
  etatPiece.className = "etat calcul";
  etatPiece.textContent =
    `Calcul en cours : la colonie du pas ${temps} est écrasée dans un fil à part.`;
  mettreAJourMesures();
  fil.onmessage = (evenement) => {
    if (vue.calcul !== fil) return;
    clearTimeout(garde);
    fil.terminate();
    vue.calcul = null;
    afficherPiece(evenement.data, temps);
    mettreAJourMesures();
  };
  fil.onerror = (evenement) => {
    if (vue.calcul !== fil) return;
    clearTimeout(garde);
    evenement.preventDefault();
    fil.terminate();
    vue.calcul = null;
    etatPiece.className = "etat refus";
    etatPiece.textContent =
      `Le calcul s'est arrêté (${evenement.message || "une erreur du fil"}) : la mémoire a peut-être manqué. ` +
      "La page reste utilisable.";
    mettreAJourMesures();
  };
  // Un fil qui meurt sans rien dire (tué par le système) ne laisse pas « Calcul en cours » à l'écran : passé le délai
  // de garde, la page l'arrête et le dit. Un fil qui a déjà répondu, ou qu'on a arrêté, n'est plus `vue.calcul`.
  garde = setTimeout(() => {
    if (vue.calcul !== fil) return;
    fil.terminate();
    vue.calcul = null;
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Le calcul n'a pas répondu en ${GARDE} secondes : il est arrêté. La page reste utilisable.`;
    mettreAJourMesures();
  }, GARDE * 1000);
  fil.postMessage({ module: vue.compile, scene: SCENE_PIECE, graine: vue.graine, pas: temps, empreinte: empreinte() });
}

// Montre ce que le fil a renvoyé : les nombres du moteur, la pièce élaguée et le point dans le nuage.
function afficherPiece(d, temps) {
  if (d.erreur) {
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Le calcul n'a pas abouti : ${d.erreur}.`;
    return;
  }
  if (d.issue === 1 || d.issue === 2) {
    // La pièce se dessine quand elle relie les plaques ; sinon la colonie reste montrée, avec ses comptes.
    if (d.issue === 1) {
      vue.piece = d;
      vue.descente = 0;
      construirePiece(d);
    }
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
    const raisons = {
      3: "le calcul refuse cette pièce : son réseau est un mécanisme (une partie bouge sans résister)",
      4: `cette pièce est trop grande pour le calcul (${entier(d.termes)} termes à factoriser, plus que son plafond)`,
      5: "le calcul refuse cette pièce (une donnée hors de ses bornes)",
    };
    etatPiece.className = "etat refus";
    etatPiece.textContent = `Au pas ${temps}, ${raisons[d.issue] ?? `une issue inconnue (${d.issue})`}.`;
  }
  dessinerNuage(d.issue === 1 ? { densite: d.densite, raideur: d.raideur } : null);
}

// La pièce : une ligne par poutre, de la teinte de son effort ; la colonie et ses soudures se cachent.
function construirePiece(d) {
  piece.geometry.dispose();
  const p = d.bouts.length / 2;
  const geometrie = new THREE.BufferGeometry();
  const positions = new THREE.BufferAttribute(new Float32Array(Math.max(1, p) * 6), 3);
  positions.setUsage(THREE.DynamicDrawUsage);
  const couleurs = new Float32Array(Math.max(1, p) * 6);
  for (let i = 0; i < p; i++) {
    const rgb = couleurEffort(d.efforts[i], d.effortMax);
    couleurs.set(rgb, i * 6);
    couleurs.set(rgb, i * 6 + 3);
  }
  geometrie.setAttribute("position", positions);
  geometrie.setAttribute("color", new THREE.BufferAttribute(couleurs, 3));
  geometrie.setDrawRange(0, p * 2);
  piece.geometry = geometrie;
  piece.visible = true;
  colonie.visible = false;
  soudures.visible = false;
  legendeTemps.hidden = true;
  legendeEfforts.hidden = false;
  deformerPiece(0);
}

// Pose chaque nœud à sa place plus la part `f` (de 0 à 1) de son déplacement calculé, et la plaque du haut plus bas de
// la même part de la descente : à `f` = 1, la pièce est dessinée telle que le moteur l'a calculée, à sa vraie taille.
function deformerPiece(f) {
  const d = vue.piece;
  const attribut = piece.geometry.getAttribute("position");
  const sortie = attribut.array;
  const p = d.bouts.length / 2;
  for (let i = 0; i < p; i++) {
    for (let bout = 0; bout < 2; bout++) {
      const n = 3 * d.bouts[2 * i + bout];
      versScene(
        d.noeuds[n] + f * d.deplacements[n],
        d.noeuds[n + 1] + f * d.deplacements[n + 1],
        d.noeuds[n + 2] + f * d.deplacements[n + 2],
        sortie,
        6 * i + 3 * bout,
      );
    }
  }
  attribut.needsUpdate = true;
  plaqueDuHaut.position.set(0, -f * d.delta, 0);
}

// Le bloc de la pièce : visible dans sa scène seulement ; le bouton s'allume quand la colonie touche les deux plaques.
function mettreAJourPiece() {
  const m = vue.module;
  blocPiece.hidden = vue.numero !== SCENE_PIECE;
  if (blocPiece.hidden) return;
  const touche = m.mycelium_colonie_plaques_touchees() === 3;
  boutonEcraser.disabled = !touche || vue.calcul !== null;
  if (vue.calcul || vue.piece || etatPiece.className === "etat refus") return;
  etatPiece.textContent = touche
    ? `Au pas ${m.mycelium_colonie_temps()}, la colonie touche les deux plaques : vous pouvez l'écraser.`
    : "La colonie ne touche pas encore le plafond : le bouton s'allume quand elle y arrive.";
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
    `${points[0].pas}. ${points.length} relient les deux plaques ; ${nonReliees} ne les relient pas` +
    `${refusees > 0 ? `, ${refusees} sont refusées par le calcul` : ""} et n'ont pas de point. La droite : la raideur ` +
    `monte comme la densité à la puissance ${enFrancais(vue.nuage.pente)} (R² = ${enFrancais(vue.nuage.r2, 2)}). ` +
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

// Réserve les tampons de la colonie pour `capacite` segments, et ceux des soudures pour `places` soudures, vides.
function reserver(capacite, places) {
  colonie.geometry.dispose();
  const geometrie = new THREE.BufferGeometry();
  const positions = new THREE.BufferAttribute(new Float32Array(Math.max(1, capacite) * 6), 3);
  const couleurs = new THREE.BufferAttribute(new Float32Array(Math.max(1, capacite) * 6), 3);
  positions.setUsage(THREE.DynamicDrawUsage);
  couleurs.setUsage(THREE.DynamicDrawUsage);
  geometrie.setAttribute("position", positions);
  geometrie.setAttribute("color", couleurs);
  geometrie.setDrawRange(0, 0);
  colonie.geometry = geometrie;
  vue.ecrits = 0;
  vue.debutDernierPas = 0;
  vue.arrivees = new Float32Array(0);

  soudures.geometry.dispose();
  const lieux = new THREE.BufferGeometry();
  const points = new THREE.BufferAttribute(new Float32Array(Math.max(1, places) * 3), 3);
  points.setUsage(THREE.DynamicDrawUsage);
  lieux.setAttribute("position", points);
  lieux.setDrawRange(0, 0);
  soudures.geometry = lieux;
  vue.souduresEcrites = 0;
  vue.souduresAvantDernierPas = 0;
  legendeSoudure.hidden = places === 0;
}

// Écrit dans les tampons les segments nés depuis le dernier appel ; ils forment le dernier pas joué.
function ecrireNouveaux() {
  const m = vue.module;
  const n = m.mycelium_colonie_nb_segments();
  const positions = colonie.geometry.getAttribute("position");
  const couleurs = colonie.geometry.getAttribute("color");
  const capacite = positions.count / 2;
  const fin = Math.min(n, capacite);
  const debut = vue.ecrits;
  if (fin <= debut) return;
  const duree = Math.max(1, m.mycelium_colonie_duree() - 1);
  const p = positions.array;
  const c = couleurs.array;
  vue.arrivees = new Float32Array((fin - debut) * 3);
  const s = (i, k) => m.mycelium_colonie_segment(i, k);
  for (let i = debut; i < fin; i++) {
    const j = i * 6;
    versScene(s(i, 0), s(i, 1), s(i, 2), p, j);
    versScene(s(i, 3), s(i, 4), s(i, 5), p, j + 3);
    vue.arrivees.set(p.subarray(j + 3, j + 6), (i - debut) * 3);
    const rgb = couleur((m.mycelium_colonie_segment_temps(i) - 1) / duree);
    c.set(rgb, j);
    c.set(rgb, j + 3);
  }
  vue.croissance = 0;
  vue.allonge = -1;
  positions.addUpdateRange(debut * 6, (fin - debut) * 6);
  couleurs.addUpdateRange(debut * 6, (fin - debut) * 6);
  positions.needsUpdate = true;
  couleurs.needsUpdate = true;
  vue.debutDernierPas = debut;
  vue.ecrits = fin;
  colonie.geometry.setDrawRange(0, fin * 2);
}

// Écrit les soudures nées depuis le dernier appel ; elles sont celles du dernier pas joué.
function ecrireSoudures() {
  const m = vue.module;
  const points = soudures.geometry.getAttribute("position");
  const fin = Math.min(m.mycelium_colonie_anastomoses(), points.count);
  const debut = vue.souduresEcrites;
  vue.souduresAvantDernierPas = debut;
  if (fin <= debut) return;
  for (let i = debut; i < fin; i++) {
    versScene(
      m.mycelium_colonie_soudure(i, 0),
      m.mycelium_colonie_soudure(i, 1),
      m.mycelium_colonie_soudure(i, 2),
      points.array,
      i * 3,
    );
  }
  points.addUpdateRange(debut * 3, (fin - debut) * 3);
  points.needsUpdate = true;
  vue.souduresEcrites = fin;
}

// Allonge les segments du dernier pas à la part `f` (de 0 à 1) de leur longueur vraie ; ses soudures paraissent
// quand il est entier.
function allongerDernierPas(f) {
  soudures.geometry.setDrawRange(0, f >= 1 ? vue.souduresEcrites : vue.souduresAvantDernierPas);
  const positions = colonie.geometry.getAttribute("position");
  const p = positions.array;
  const debut = vue.debutDernierPas;
  const fin = vue.ecrits;
  if (fin <= debut || f === vue.allonge) return;
  vue.allonge = f;
  for (let i = debut; i < fin; i++) {
    const j = i * 6;
    const a = (i - debut) * 3;
    for (let k = 0; k < 3; k++) p[j + 3 + k] = p[j + k] + (vue.arrivees[a + k] - p[j + k]) * f;
  }
  positions.addUpdateRange(debut * 6, (fin - debut) * 6);
  positions.needsUpdate = true;
}

function demarrer(pasDeDepart = 0) {
  const m = vue.module;
  const numero = Number(choixScene.value);
  m.mycelium_colonie_choisir(numero);
  // Une première partie, jouée sans rien dessiner, donne le nombre final de segments et de soudures : les tampons se
  // réservent à cette taille, une fois. La colonie repart ensuite du pas 0 avec la même graine, donc à l'identique.
  m.mycelium_colonie_demarrer(vue.graine);
  m.mycelium_colonie_avancer(m.mycelium_colonie_duree());
  const capacite = m.mycelium_colonie_nb_segments();
  const places = m.mycelium_colonie_anastomoses();
  m.mycelium_colonie_demarrer(vue.graine);
  vue.numero = numero;
  vue.dimensions = [0, 1, 2].map((k) => m.mycelium_colonie_dimension(k));
  vue.echelle = Math.max(...vue.dimensions) / 32;
  poserAretes();
  poserMur(numero);
  poserMoule(numero);
  poserPlaques(numero);
  oublierPiece();
  reserver(capacite, places);
  poserGoutte();
  description.textContent = DESCRIPTIONS[numero];
  vue.empreinteLue = false;
  vue.avance = 0;
  if (pasDeDepart > 0) {
    m.mycelium_colonie_avancer(Math.min(pasDeDepart, m.mycelium_colonie_duree()));
    ecrireNouveaux();
    ecrireSoudures();
    // Les pas sautés par l'adresse se montrent entiers.
    vue.croissance = 1;
  }
  vue.enLecture = m.mycelium_colonie_temps() < m.mycelium_colonie_duree();
  mettreAJourMesures();
  // Le nuage se dessine quand son bloc est visible (un canvas caché n'a pas de largeur).
  dessinerNuage(null);
}

// La goutte : une tache douce au centre de la case de la première nourriture du scénario, s'il y en a une.
function poserGoutte() {
  const m = vue.module;
  const point = new Float32Array(3);
  goutte.visible = m.mycelium_colonie_nb_depots() > 0;
  legendeGoutte.hidden = !goutte.visible;
  if (!goutte.visible) return;
  const [x, y, z] = [0, 1, 2].map((k) => m.mycelium_colonie_depot(0, k) + 0.5);
  versScene(x, y, z, point, 0);
  goutte.position.set(point[0], point[1], point[2]);
}

function empreinte() {
  let texte = "";
  for (let i = 0; i < 8; i++) {
    texte += (vue.module.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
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
    if (vue.graine !== GRAINE_DE_REFERENCE) {
      verdict.textContent = "Pas de référence pour cette graine : celle des tests est la graine 1.";
      verdict.className = "";
    } else if (e === REFERENCES[Number(choixScene.value)]) {
      verdict.textContent = "C'est l'empreinte de référence : la colonie du moteur natif, au bit près.";
      verdict.className = "juste";
    } else {
      verdict.textContent = "Ce n'est pas l'empreinte de référence.";
      verdict.className = "faux";
    }
  } else if (!fini) {
    sortieEmpreinte.textContent = "—";
    verdict.textContent = "Elle s'affiche à la fin de la scène.";
    verdict.className = "";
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
}

// Une image : jouer les pas dus à la cadence, allonger le dernier, tourner, dessiner.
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
      allongerDernierPas(1);
      m.mycelium_colonie_avancer(1);
      ecrireNouveaux();
      ecrireSoudures();
      mettreAJourMesures();
    }
    if (!vue.enLecture) mettreAJourMesures();
  }
  // Le dernier pas ne fait que s'allonger : une pause, ou la fin, le montre entier, et il le reste.
  vue.croissance = vue.enLecture ? Math.max(vue.croissance, vue.avance) : 1;
  allongerDernierPas(vue.croissance);
  // La plaque du haut descend, et la pièce se déforme avec elle, jusqu'au déplacement calculé.
  if (vue.piece && vue.piece.issue === 1 && vue.descente < 1) {
    const sansMouvement = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    vue.descente = sansMouvement ? 1 : Math.min(1, vue.descente + dt / DESCENTE);
    const t = vue.descente;
    deformerPiece(t * t * (3 - 2 * t));
  }
  if (vue.tourneSeul && vue.pointeurs.size === 0) vue.lacet += 0.0025;
  dessiner();
  requestAnimationFrame(image);
}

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
  const ct = Math.cos(vue.tangage);
  const d = vue.distance * vue.echelle;
  camera.position.set(d * ct * Math.sin(vue.lacet), d * Math.sin(vue.tangage), d * ct * Math.cos(vue.lacet));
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
  vue.enLecture = !vue.enLecture;
  vue.avance = 0;
  mettreAJourMesures();
});
boutonRecommencer.addEventListener("click", () => vue.module && demarrer());
boutonEcraser.addEventListener("click", ecraser);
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

// L'adresse peut choisir la scène (de 0 à 9), le pas de départ et la graine : `colonie.html?scene=3&pas=100&graine=1`
// ouvre la fin de la scène du mur, `colonie.html?scene=9&pas=100` celle de la pièce, prête à écraser.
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
    lireNuage();
    demarrer(pasDemande);
    requestAnimationFrame(image);
  } catch (erreur) {
    etat.textContent = `Le moteur n'a pas pu se charger : ${erreur.message}.`;
  }
}

charger();
