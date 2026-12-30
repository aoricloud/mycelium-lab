// Joue « Écraser » dans la scène de l'objet déposé (`docs/colonie.js`) sans navigateur (étape 39), et écrit ce que la page
// affiche : le script de la page, le vrai module, les vrais textes des deux fils, un faux document, un faux rendu WebGL et de
// faux fils, comme `tests/etape_38/page-wasm.mjs`, dont il reprend le faux navigateur.
//
// Usage : node page-wasm.mjs <dossier docs> <plat.stl>
//
// Il écrit des lignes `clé=valeur`, où toute espace insécable devient une espace, et où la durée et la mémoire mesurées
// deviennent « … ». Le parcours :
//
//    1. la page ouverte à la scène 11 : le bloc, avant tout essai ;
//    2. « Écraser » : l'autre colonie pousse, les plaques paraissent, elle est écrasée à la fin ;
//    3. « Recommencer », puis « Écraser » dès qu'elle touche les deux plaques ; puis la lecture reprise, qui oublie l'essai ;
//    4. la graine 25, dont la colonie s'arrête avant les plaques ;
//    5. un essai quitté pour une autre scène, un fil qui ne répond pas, un fil qui s'arrête sur une erreur ;
//    6. « Revenir à la colonie qui remplit l'objet » ;
//    7. un objet déposé pendant que l'autre colonie pousse, trop plat pour être écrasé ;
//    8. un fichier refusé dont la lecture finit après la croissance, puis un autre une fois la croissance finie ;
//    9. « Revenir au champignon » pendant que l'autre colonie pousse ;
//   10. les réponses que le champignon ne donne jamais : nulle, mécanisme, trop grande, hors bornes, et l'erreur du fil ;
//   11. la scène 10 écrasée après l'objet : elle garde ses couleurs et son moule.
//
// Si le script de la page lève une erreur, ou si une attente n'aboutit pas, il écrit un message sur la sortie d'erreur et sort
// avec le code 1. Aucune dépendance : les modules intégrés de Node seulement.

import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

function echouer(message) {
  console.error(`page-wasm : ${message}`);
  process.exit(1);
}

const [, , dossier, plat] = process.argv;
if (!plat) echouer("usage : node page-wasm.mjs <dossier docs> <plat.stl>");
const docs = resolve(dossier);
if ((1234.5).toLocaleString("fr-FR").replace(/[\u00a0\u202f]/g, " ") !== "1 234,5") {
  echouer("ce Node n'écrit pas les nombres en français (ICU incomplet)");
}

// Une copie de la page, avec un three.js qui ne remplace que WebGLRenderer.
const travail = mkdtempSync(join(tmpdir(), "mycelium-page-39-"));
process.on("exit", () => rmSync(travail, { recursive: true, force: true }));
mkdirSync(join(travail, "bibliotheques", "three"), { recursive: true });
copyFileSync(join(docs, "colonie.js"), join(travail, "colonie.js"));
const vraiThree = pathToFileURL(join(docs, "bibliotheques", "three", "three.module.min.js")).href;
writeFileSync(
  join(travail, "bibliotheques", "three", "three.module.min.js"),
  `export * from "${vraiThree}";\n` +
    "export class WebGLRenderer {\n" +
    "  setPixelRatio() {}\n  setSize() {}\n  setClearColor() {}\n" +
    "  render(scene, camera) { globalThis.dernierDessin = { scene, camera }; }\n}\n",
);

// Un faux contexte 2D : toute méthode existe et ne fait rien.
const contexte2d = () =>
  new Proxy(
    {},
    {
      get: (cible, cle) => (cle in cible ? cible[cle] : () => ({ addColorStop() {} })),
      set(cible, cle, valeur) {
        cible[cle] = valeur;
        return true;
      },
    },
  );

// Les éléments que la page a ramenés à l'écran.
const remontees = [];

class Element {
  constructor(id) {
    this.id = id;
    this.textContent = "";
    this.hidden = false;
    this.className = "";
    this.disabled = false;
    this.value = "";
    this.title = "";
    this.clientWidth = 480;
    this.ecouteurs = {};
    this.classes = new Set();
    this.classList = { add: (nom) => this.classes.add(nom), remove: (nom) => this.classes.delete(nom) };
    this.files = [];
  }
  addEventListener(type, f) {
    (this.ecouteurs[type] ??= []).push(f);
  }
  setAttribute() {}
  removeAttribute(nom) {
    if (nom === "title") this.title = "";
  }
  setPointerCapture() {}
  scrollIntoView(options) {
    remontees.push(`${this.id} ${options.block}`);
  }
  getContext(type) {
    return type === "2d" ? contexte2d() : null;
  }
  declencher(type) {
    for (const f of this.ecouteurs[type] ?? []) f({});
  }
}

// Les éléments naissent comme `colonie.html` les écrit : cachés, éteints, avec leur valeur ; un `id` que la page n'a pas est
// une faute.
const html = readFileSync(join(docs, "colonie.html"), "utf8");
const elements = new Map();
function element(id) {
  if (!elements.has(id)) {
    const balise = html.match(new RegExp(`<[^>]*\\sid="${id}"[^>]*>`));
    if (!balise) echouer(`colonie.html n'a pas d'élément « ${id} »`);
    const e = new Element(id);
    e.hidden = /\shidden(\s|>)/.test(balise[0]);
    e.disabled = /\sdisabled(\s|>)/.test(balise[0]);
    e.value = id === "scene" ? "0" : (balise[0].match(/\svalue="([^"]*)"/)?.[1] ?? "");
    elements.set(id, e);
  }
  return elements.get(id);
}

globalThis.document = { getElementById: element, createElement: () => new Element("") };
const deLaFenetre = {};
globalThis.window = {
  matchMedia: () => ({ matches: false }),
  location: { search: "?scene=11" },
  devicePixelRatio: 1,
  addEventListener: (type, ecouteur) => (deLaFenetre[type] ??= []).push(ecouteur),
};
let images = [];
globalThis.requestAnimationFrame = (f) => images.push(f);
globalThis.fetch = async (nom) => {
  const octets = readFileSync(join(docs, nom));
  return {
    ok: true,
    status: 200,
    arrayBuffer: async () => octets.buffer.slice(octets.byteOffset, octets.byteOffset + octets.length),
  };
};

// Les faux fils : le texte du fil, exécuté avec un faux `self`, à un tour d'horloge de la demande.
let fils = 0;
let arretes = 0;
// Le prochain fil : « » pour le vrai, « muet » s'il ne répond jamais, « faute » s'il s'arrête sur une erreur ;
// ou la réponse qu'il rend sans rien calculer.
let humeur = "";
// Ce que le dernier fil a renvoyé : le dessin se refait à partir de là.
let recu = null;
globalThis.Worker = class {
  constructor(nom) {
    if (nom !== "decoupe.js" && nom !== "ecrasement.js") echouer(`un fil inattendu : ${nom}`);
    fils += 1;
    this.humeur = humeur;
    this.arrete = false;
    const moi = this;
    this.faux = {
      onmessage: null,
      postMessage: (donnees) => {
        recu = donnees;
        setTimeout(() => moi.arrete || moi.onmessage?.({ data: donnees }), 0);
      },
    };
    const source = readFileSync(join(docs, nom), "utf8");
    new Function("self", "WebAssembly", "performance", "fetch", "importScripts", "XMLHttpRequest", source)(
      this.faux,
      WebAssembly,
      performance,
    );
  }
  postMessage(donnees) {
    setTimeout(() => {
      if (this.arrete || this.humeur === "muet") return;
      if (typeof this.humeur === "object") {
        this.onmessage?.({ data: this.humeur });
        return;
      }
      if (this.humeur === "faute") {
        this.onerror?.({ message: "une panne", preventDefault() {} });
        return;
      }
      Promise.resolve(this.faux.onmessage({ data: donnees })).catch((erreur) => {
        if (!this.arrete) this.onerror?.({ message: String(erreur), preventDefault() {} });
      });
    }, 0);
  }
  terminate() {
    if (!this.arrete) arretes += 1;
    this.arrete = true;
  }
};

// Les délais de garde de la page (une seconde ou plus) ne courent pas : ils se déclenchent à la main.
const gardes = new Map();
const [vraiDelai, vraiArret] = [globalThis.setTimeout, globalThis.clearTimeout];
globalThis.setTimeout = (f, ms, ...reste) => {
  if (ms < 1000) return vraiDelai(f, ms, ...reste);
  const jeton = { ms };
  gardes.set(jeton, f);
  return jeton;
};
globalThis.clearTimeout = (jeton) => gardes.delete(jeton) || vraiArret(jeton);

let horloge = 0;
function pomper(n = 1) {
  for (let i = 0; i < n; i++) {
    const dues = images;
    images = [];
    horloge += 16;
    for (const f of dues) f(horloge);
  }
}
const attendre = (ms) => new Promise((resoudre) => setTimeout(resoudre, ms));
const texte = (id) => element(id).textContent.replace(/[\u00a0\u202f]/g, " ");
const ecrire = (cle, valeur) => process.stdout.write(`${cle}=${valeur}\n`);

process.on("unhandledRejection", (erreur) => echouer(`une erreur de la page : ${erreur?.stack ?? erreur}`));
try {
  await import(pathToFileURL(join(travail, "colonie.js")).href);
} catch (erreur) {
  echouer(`colonie.js ne se charge pas : ${erreur?.stack ?? erreur}`);
}
for (let i = 0; i < 2000 && texte("pas") === ""; i++) await attendre(5);
if (texte("pas") === "") echouer(`la page ne démarre pas : ${texte("etat")}`);
pomper(3);

const CHAMPS = ["raideur", "raideur-si", "hauteur", "appuis", "poutres", "ponts", "effort"];
const sansMesure = (t) => t.replace(/Calcul fait en [0-9,]+ s/, "Calcul fait en … s").replace(/[0-9]+ Mo de mémoire/, "… Mo de mémoire");
const bloc = (cle) => ecrire(`${cle}_bloc`, CHAMPS.map((nom) => texte(`${nom}-objet`)).join(" | "));
// Les objets montrés dans le dernier dessin : les plaques, la colonie ou le réseau écrasé, et l'opacité du moule.
function dessin() {
  let [plaques, colonie, reseau, voile] = [0, 0, "", ""];
  const visiter = (objet, vu) => {
    vu = vu && objet.visible;
    const couleurs = objet.geometry?.getAttribute?.("color");
    if (vu && objet.isMesh && objet.geometry.type === "BoxGeometry") plaques += 1;
    if (vu && objet.isMesh && couleurs) voile = `moule ${objet.material.opacity}`;
    if (vu && objet.isLineSegments && couleurs?.itemSize === 3) colonie += 1;
    if (vu && objet.isLineSegments && couleurs?.itemSize === 4) {
      const n = couleurs.count;
      const opacites = Array.from({ length: n }, (_, i) => couleurs.getW(i));
      const [petite, grande] = [Math.min(...opacites), Math.max(...opacites)];
      const pleines = opacites.filter((o) => o === 1).length;
      reseau = `réseau de ${n / 2} poutres, opacité ${petite.toFixed(2)} à ${grande.toFixed(2)}, ${pleines / 2} pleines`;
    }
    for (const enfant of objet.children) visiter(enfant, vu);
  };
  visiter(globalThis.dernierDessin.scene, true);
  return `${plaques} plaques, ${reseau || (colonie ? "la colonie" : "rien")}, ${voile}`;
}
// Refait le trait de chaque poutre depuis ce que le fil a renvoyé : ses bouts déplacés, sa teinte (du gris au bleu si elle est
// comprimée, au rouge si elle est tirée, sur trois ordres de grandeur) et son opacité.
function verifierLesPoutres() {
  let trait = null;
  globalThis.dernierDessin.scene.traverse((o) => {
    if (o.isLineSegments && o.visible && o.geometry.getAttribute("color")?.itemSize === 4) trait = o.geometry;
  });
  const { noeuds, deplacements, bouts, efforts } = recu;
  const forces = Array.from(efforts, Math.abs);
  const rangees = [...forces].sort((a, b) => a - b);
  const [fort, plusGrand] = [rangees[Math.floor(0.99 * (rangees.length - 1))], rangees.at(-1)];
  const [l, h, p] = texte("boite-objet").split(" × ").map(Number);
  const lineaire = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  const [places, couleurs] = [trait.getAttribute("position"), trait.getAttribute("color")];
  let [comprimees, tirees] = [0, 0];
  efforts.forEach((n, i) => {
    const part = Math.min(1, Math.max(0, 1 + Math.log10(forces[i] / plusGrand) / 3));
    const cible = n < 0 ? [77, 150, 255] : [255, 92, 72];
    if (n < 0) comprimees += 1;
    else tirees += 1;
    const teinte = [122, 134, 140].map((gris, k) => lineaire((gris + (cible[k] - gris) * part) / 255));
    teinte.push(Math.max(0.03, Math.min(1, forces[i] / fort)));
    for (const bout of [0, 1]) {
      const [x, y, z] = [0, 1, 2].map((k) => noeuds[3 * bouts[2 * i + bout] + k] + deplacements[3 * bouts[2 * i + bout] + k]);
      const attendu = [x - l / 2, z - p / 2, h / 2 - y, ...teinte];
      const vu = [...[0, 1, 2].map((k) => places.getComponent(2 * i + bout, k)), ...[0, 1, 2, 3].map((k) => couleurs.getComponent(2 * i + bout, k))];
      if (!vu.every((v, k) => Math.abs(v - attendu[k]) < 1e-5)) echouer(`la poutre ${i} : ${vu} au lieu de ${attendu}`);
    }
  });
  return `${comprimees} comprimées en bleu, ${tirees} tirées en rouge, chacune à sa place et de l'opacité de son effort`;
}
const bouton = (id) => (element(id).hidden ? "caché" : element(id).disabled ? "éteint" : "allumé");
function phrase(cle) {
  pomper();
  ecrire(`${cle}_etat`, `${sansMesure(texte("etat-objet-ecrase"))} [${element("etat-objet-ecrase").className}]`);
  ecrire(`${cle}_vue`, `écraser ${bouton("ecraser-objet")}, revenir ${bouton("remplir-objet")} ; ${dessin()}`);
}
const lireFichier = (chemin, name) => {
  const octets = readFileSync(chemin);
  return { name, size: octets.length, arrayBuffer: async () => octets.buffer.slice(octets.byteOffset, octets.byteOffset + octets.length) };
};
async function jusqua(condition, quoi) {
  for (let i = 0; i < 20000; i++) {
    if (condition()) return;
    pomper();
    if (i % 8 === 0) await attendre(1);
  }
  echouer(`l'attente n'aboutit pas : ${quoi}`);
}
const lu = () => jusqua(() => element("etat-objet").className !== "etat calcul", "la lecture du fichier");
const jouee = () => jusqua(() => texte("etat").startsWith("Fin de la scène"), "la fin de la scène");
const calculee = () => jusqua(() => element("etat-objet-ecrase").className !== "etat calcul", "le calcul de l'essai");
const appuyer = (id) => element(id).disabled || element(id).hidden ? echouer(`le bouton ${id} est éteint`) : element(id).declencher("click");
function choisir(fichier) {
  const champ = element("fichier");
  champ.files = [fichier];
  champ.value = "C:\\fakepath\\fichier.stl";
  champ.declencher("change");
  if (champ.value !== "") echouer("le champ garde le fichier : le même ne pourrait pas se choisir de nouveau");
}
function changer(id, valeur) {
  element(id).value = valeur;
  element(id).declencher("change");
}
element("vitesse").value = "20";
element("vitesse").declencher("input");

// 1. Avant tout essai.
ecrire("depart", `bloc ${element("bloc-objet-ecrase").hidden ? "caché" : "montré"}, fils ${fils}`);
phrase("depart");
bloc("depart");

// 2. « Écraser ».
appuyer("ecraser-objet");
ecrire("pousse_remonte", remontees.join(", "));
phrase("pousse");
await jouee();
phrase("calcul");
await calculee();
pomper(200);
phrase("ecrasee");
bloc("ecrasee");
ecrire("ecrasee_titre", element("raideur-objet").title);
ecrire("ecrasee_poutres", verifierLesPoutres());
ecrire("ecrasee_fin", `pas ${texte("pas")} ; filaments ${texte("filaments")} ; soudures ${texte("soudures")} ; ${texte("part")} ; ${texte("verdict")}`);
ecrire("ecrasee_fils", `${fils} lancé, ${arretes} arrêté, ${gardes.size} garde`);

// 3. Dès que la colonie touche les deux plaques.
appuyer("recommencer");
phrase("recommence");
bloc("recommence");
ecrire("recommence_titre", element("raideur-objet").title);
await jusqua(() => bouton("ecraser-objet") === "allumé", "la colonie touche les deux plaques");
phrase("touche");
appuyer("ecraser-objet");
await calculee();
pomper(200);
phrase("tot");
bloc("tot");
appuyer("lecture");
phrase("reprise");
bloc("reprise");

// 4. La graine 25.
changer("graine", "25");
await jouee();
phrase("morte");
ecrire("morte_objet", texte("etat-objet"));
changer("graine", "1");

// 5. Les fils qui ne finissent pas.
await jouee();
let avant = arretes;
changer("scene", "3");
await attendre(50);
ecrire("quittee", `fils arrêtés ${arretes - avant}, bloc ${element("bloc-objet-ecrase").hidden ? "caché" : "montré"}, gardes ${gardes.size}`);
changer("scene", "11");
phrase("de_retour");
for (const h of ["muet", "faute"]) {
  humeur = h;
  if (bouton("remplir-objet") === "caché") appuyer("ecraser-objet");
  else appuyer("recommencer");
  await jouee();
  if (h === "muet") {
    if (gardes.size < 1) echouer("aucun délai de garde ne court");
    const [jeton, sonner] = [...gardes].at(-1);
    ecrire("muet_garde", `${jeton.ms / 1000} secondes`);
    sonner();
  }
  await calculee();
  phrase(h);
}
humeur = "";

// 6. Revenir à la colonie qui remplit.
appuyer("remplir-objet");
phrase("remplit");
await jouee();
ecrire("remplit_fin", `filaments ${texte("filaments")} ; soudures ${texte("soudures")} ; ${texte("verdict")}`);

// 7. Un objet trop plat, déposé pendant que l'autre colonie pousse.
appuyer("ecraser-objet");
pomper(20);
choisir(lireFichier(plat, "plat.stl"));
phrase("depot");
await lu();
phrase("plat");
bloc("plat");
appuyer("ecraser-objet");
phrase("trop_plat");
await jouee();
phrase("trop_plat_fin");
element("exemple").declencher("click");
phrase("exemple");

// 8. Un fichier qui se lit encore quand la croissance finit : le bouton est éteint pendant la lecture, et un refus le rallume.
const mauvais = { name: "mauvais.stl", size: 90, arrayBuffer: async () => new ArrayBuffer(90) };
humeur = "muet";
choisir(mauvais);
humeur = "";
await jouee();
phrase("lecture_longue");
for (const [jeton, sonner] of [...gardes]) if (jeton.ms === 20000) sonner();
phrase("lecture_refusee");
choisir(mauvais);
phrase("lecture_a_la_fin");
await lu();
phrase("refus_a_la_fin");

// 9. « Revenir au champignon » pendant que l'autre colonie pousse : c'est celle qui le remplit qui repart.
appuyer("ecraser-objet");
pomper(20);
element("exemple").declencher("click");
phrase("exemple_en_route");

// 10. Les réponses que le champignon ne donne jamais : la page les dit, et n'invente aucun nombre.
const rien = { tenus: 3, pousses: 2, ponts: 1, termes: 20000001, raideur: 0, bouts: new Uint32Array(8), noeuds: new Float64Array(15), efforts: new Float64Array(4) };
for (const [cle, reponse] of [["refus_2", { ...rien, issue: 2 }], ["refus_3", { ...rien, issue: 3 }], ["refus_4", { ...rien, issue: 4 }], ["refus_5", { ...rien, issue: 5 }], ["refus_du_fil", { erreur: "le moteur refuse l'objet" }]]) {
  humeur = reponse;
  appuyer("ecraser-objet");
  if (cle === "refus_2") await jouee();
  await calculee();
  phrase(cle);
  bloc(cle);
  appuyer("recommencer");
  await jusqua(() => bouton("ecraser-objet") === "allumé", "la colonie touche les deux plaques");
}
humeur = "";

// 11. Les deux pièces de la scène 10, juste après un objet écrasé : ni l'opacité des poutres, ni le moule pâli ne la suivent.
await jouee();
await calculee();
changer("scene", "10");
await jouee();
appuyer("ecraser-deux");
await jusqua(() => element("etat-choisie").className !== "etat calcul", "les deux essais");
pomper(200);
ecrire("piece_choisie", dessin());
process.exit(0);
