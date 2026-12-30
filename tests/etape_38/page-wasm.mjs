// Joue la scène de l'objet déposé (`docs/colonie.js`) sans navigateur (étape 38), et écrit ce que la page affiche : le script de
// la page lui-même, le vrai module, le vrai texte du fil (`docs/decoupe.js`), un faux document, un faux rendu WebGL et de faux
// fils, comme `tests/etape_36/page-wasm.mjs`.
//
// Usage : node page-wasm.mjs <dossier docs> <bon.stl> <barreau.stl> <graine> <mauvais.stl>
//
// `graine` est une graine où la colonie du barreau meurt près de sa spore. Il écrit sur la sortie standard des lignes
// `clé=valeur` ; toute espace insécable y devient une espace. Le parcours :
//
//    1. la page ouverte à la scène 3, puis la scène 11 choisie : le champignon, son bloc, et la fin de la scène ;
//    2. le bon fichier choisi dans le champ, sous un nom qui ressemble à du HTML : le bloc, la fin, le verdict ;
//    3. la graine changée : l'objet reste ;
//    4. un mauvais fichier : la phrase du refus, et l'objet d'avant ;
//    5. un fichier d'un octet de trop, dont rien n'est lu ; un fichier que le navigateur ne peut pas lire ; un fil qui ne
//       répond pas, arrêté à son délai de garde ;
//    6. deux fichiers coup sur coup : le premier fil est arrêté, le second objet est montré ;
//    7. un fichier lâché sur la page depuis la scène 3 ; un glisser qui n'est pas un fichier est laissé au navigateur ;
//    8. le barreau, avec la graine où sa colonie meurt ;
//    9. le retour au champignon, puis à la scène 5.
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

const [, , dossier, bon, barreau, graineMorte, mauvais] = process.argv;
if (!mauvais) echouer("usage : node page-wasm.mjs <dossier docs> <bon.stl> <barreau.stl> <graine> <mauvais.stl>");
const docs = resolve(dossier);
if ((1234.5).toLocaleString("fr-FR").replace(/[\u00a0\u202f]/g, " ") !== "1 234,5") {
  echouer("ce Node n'écrit pas les nombres en français (ICU incomplet)");
}

// Une copie de la page, avec un three.js qui ne remplace que WebGLRenderer.
const travail = mkdtempSync(join(tmpdir(), "mycelium-page-38-"));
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
  removeAttribute() {}
  setPointerCapture() {}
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
  location: { search: "?scene=3" },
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
globalThis.Worker = class {
  constructor(nom) {
    if (nom !== "decoupe.js") echouer(`un fil inattendu : ${nom}`);
    fils += 1;
    this.arrete = false;
    const moi = this;
    this.faux = {
      onmessage: null,
      postMessage: (donnees) => setTimeout(() => moi.arrete || moi.onmessage?.({ data: donnees }), 0),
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
      if (this.arrete) return;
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

const CHAMPS = ["nom", "boite", "cases", "cote", "triangles", "surface", "morceaux"];
const bloc = (cle) => ecrire(`${cle}_bloc`, CHAMPS.map((nom) => texte(`${nom}-objet`)).join(" | "));
const phrase = (cle) => ecrire(`${cle}_etat`, `${texte("etat-objet")} [${element("etat-objet").className}]`);
const fin = (cle) => ecrire(`${cle}_fin`, `pas ${texte("pas")} ; filaments ${texte("filaments")} ; ${texte("part")} ; ${texte("verdict")}`);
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

// 1. Le champignon.
ecrire("scene_3", `bloc ${element("bloc-objet").hidden ? "caché" : "montré"}`);
changer("scene", "11");
ecrire("exemple", `bloc ${element("bloc-objet").hidden ? "caché" : "montré"}, fils ${fils}`);
bloc("exemple");
phrase("exemple_debut");
await jouee();
phrase("exemple");
fin("exemple");

// 2. Un bon fichier.
choisir(lireFichier(bon, "<img src=x onerror=alert(1)>.stl"));
phrase("bon_pendant");
await lu();
bloc("bon");
await jouee();
phrase("bon");
fin("bon");

// 3. Une autre graine.
changer("graine", "8");
await jouee();
fin("graine_8");
changer("graine", "1");

// 4. Un mauvais fichier.
choisir(lireFichier(mauvais, "mauvais.stl"));
await lu();
phrase("mauvais");
bloc("mauvais");
await jouee();
fin("mauvais");

// 5. Ceux dont rien ne se lit.
let avant = fils;
choisir({ name: "gros.stl", size: 32 * 1024 * 1024 + 1, arrayBuffer: () => echouer("un fichier trop gros est lu") });
phrase("gros");
ecrire("gros_fils", fils - avant);
choisir({ name: "parti.stl", size: 100, arrayBuffer: () => Promise.reject(new Error("fichier introuvable")) });
await lu();
phrase("illisible");
avant = arretes;
choisir({ name: "lent.stl", size: 100, arrayBuffer: () => new Promise(() => {}) });
pomper(10);
await attendre(20);
phrase("lent_pendant");
if (gardes.size !== 1) echouer(`${gardes.size} délais de garde courent, pas un`);
const [[jeton, sonner]] = gardes;
sonner();
phrase("lent");
ecrire("lent_garde", `${jeton.ms / 1000} secondes, fils arrêtés ${arretes - avant}`);
bloc("lent");

// 6. Deux fichiers coup sur coup.
avant = arretes;
choisir(lireFichier(barreau, "premier.stl"));
choisir(lireFichier(bon, "second.stl"));
ecrire("deux_arretes", arretes - avant);
await lu();
await attendre(50);
bloc("deux");

// 7. Un fichier lâché sur la page.
changer("scene", "3");
const lacher = (type, dataTransfer) => {
  let retenu = false;
  for (const f of deLaFenetre[type] ?? []) f({ dataTransfer, preventDefault: () => (retenu = true) });
  return `${type} ${retenu ? "retenu" : "laissé"}, zone ${element("depot").classes.has("survole") ? "allumée" : "éteinte"}`;
};
const texteGlisse = { types: ["text/plain"], files: [] };
const fichierGlisse = { types: ["Files"], files: [lireFichier(barreau, "barreau.stl")] };
ecrire("glisse_texte", [lacher("dragover", texteGlisse), lacher("drop", texteGlisse)].join(" ; "));
ecrire("glisse_fichier", ["dragenter", "dragleave", "dragover", "drop"].map((type) => lacher(type, fichierGlisse)).join(" ; "));
ecrire("glisse_scene", element("scene").value);
await lu();
bloc("glisse");

// 8. La colonie qui meurt.
changer("graine", graineMorte);
await jouee();
phrase("morte");
fin("morte");

// 9. Le retour.
changer("graine", "1");
element("exemple").declencher("click");
bloc("retour");
await jouee();
fin("retour");
changer("scene", "5");
ecrire("scene_5", `bloc ${element("bloc-objet").hidden ? "caché" : "montré"}`);
ecrire("gardes", gardes.size);
process.exit(0);
