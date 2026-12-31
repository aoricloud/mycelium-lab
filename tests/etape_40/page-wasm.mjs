// Joue « Télécharger » dans la scène de l'objet déposé (`docs/colonie.js`) sans navigateur (étape 40), et écrit ce que la page
// affiche et l'empreinte de chaque fichier qu'elle donne : le script de la page, le vrai module, les vrais textes des deux fils,
// un faux document, un faux rendu WebGL et de faux fils, comme `tests/etape_39/page-wasm.mjs`, dont il reprend le faux navigateur.
//
// Usage : node page-wasm.mjs <dossier docs> <objet.stl> <trop-long.stl>
//
// Il écrit des lignes `clé=valeur`, où toute espace insécable devient une espace. Le parcours :
//
//    1. la page ouverte à la scène 11 : le bloc, éteint tant que rien n'a poussé ;
//    2. un fichier pendant que la colonie pousse, puis à la fin ;
//    3. « Écraser » : le bouton s'éteint pendant le calcul, puis donne le réseau écrasé ;
//    4. « Écraser » de nouveau : la plaque remonte et redescend, aucun fil n'est lancé, les nombres restent ;
//    5. « Recommencer » : le bouton redonne la colonie, et la phrase du fichier d'avant s'efface ;
//    6. un objet déposé, posé loin de zéro et au nom étrange ; puis un fichier trop long à découper ;
//    7. une autre scène : le bloc se cache.
//
// Si le script de la page lève une erreur, ou si une attente n'aboutit pas, il écrit un message sur la sortie d'erreur et sort
// avec le code 1. Aucune dépendance : les modules intégrés de Node seulement.

import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

function echouer(message) {
  console.error(`page-wasm : ${message}`);
  process.exit(1);
}

const [, , dossier, objet, tropLong] = process.argv;
if (!tropLong) echouer("usage : node page-wasm.mjs <dossier docs> <objet.stl> <trop-long.stl>");
const docs = resolve(dossier);
if ((1234.5).toLocaleString("fr-FR").replace(/[\u00a0\u202f]/g, " ") !== "1 234,5") {
  echouer("ce Node n'écrit pas les nombres en français (ICU incomplet)");
}

// Une copie de la page, avec un three.js qui ne remplace que WebGLRenderer.
const travail = mkdtempSync(join(tmpdir(), "mycelium-page-40-"));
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

// Un lien que la page fabrique et sur lequel elle appuie : le fichier qu'il donne, et son nom.
const donnes = [];
const adresses = new Map();
URL.createObjectURL = (fichier) => {
  const adresse = `blob:${adresses.size}`;
  adresses.set(adresse, fichier);
  return adresse;
};
URL.revokeObjectURL = (adresse) => adresses.set(adresse, null);
globalThis.document = {
  getElementById: element,
  createElement: (nom) => {
    const e = new Element("");
    if (nom === "a") e.click = () => donnes.push({ nom: e.download, adresse: e.href, fichier: adresses.get(e.href) });
    return e;
  },
};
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
globalThis.Worker = class {
  constructor(nom) {
    if (nom !== "decoupe.js" && nom !== "ecrasement.js") echouer(`un fil inattendu : ${nom}`);
    fils += 1;
    this.arrete = false;
    const moi = this;
    this.faux = {
      onmessage: null,
      postMessage: (donnees) => {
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

const bouton = (id) => (element(id).hidden ? "caché" : element(id).disabled ? "éteint" : "allumé");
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

const fini = () => jouee();
// Ce que le bloc montre, et combien de fils ont été lancés depuis le début.
function montrer(cle) {
  pomper();
  ecrire(cle, `[${bouton("telecharger")}] ${texte("telecharger")} | ${texte("etat-fichier")} | bloc ${element("bloc-fichier").hidden ? "caché" : "montré"}, fils ${fils}`);
}
// Appuie sur « Télécharger » et écrit le nom, le type, la taille et l'empreinte du fichier donné.
async function telecharger(cle) {
  const avant = donnes.length;
  appuyer("telecharger");
  if (donnes.length !== avant + 1) echouer(`${donnes.length - avant} fichiers donnés au lieu d'un`);
  const { nom, adresse, fichier } = donnes.at(-1);
  const octets = Buffer.from(await fichier.arrayBuffer());
  ecrire(`${cle}_fichier`, `${nom} ${fichier.type} ${octets.length} ${createHash("sha256").update(octets).digest("hex")}`);
  montrer(cle);
  // La mémoire du fichier est rendue une minute plus tard.
  const [jeton, sonner] = [...gardes].at(-1);
  sonner();
  gardes.delete(jeton);
  if (jeton.ms !== 60000 || adresses.get(adresse) !== null) echouer("la mémoire du fichier n'est pas rendue");
}
element("vitesse").value = "20";
element("vitesse").declencher("input");

// 1. Rien n'a poussé.
appuyer("recommencer");
ecrire("depart", `[${bouton("telecharger")}] ${texte("telecharger")} | bloc ${element("bloc-fichier").hidden ? "caché" : "montré"}`);

// 2. En route, puis à la fin.
await jusqua(() => texte("pas").startsWith("40 "), "le pas 40");
appuyer("lecture");
await telecharger("en_route");
appuyer("lecture");
montrer("reprise");
await fini();
await telecharger("colonie");

// 3. « Écraser ».
appuyer("ecraser-objet");
montrer("pousse");
await fini();
montrer("calcul");
await calculee();
montrer("ecrase");
await telecharger("ecrase");

// 4. Un second appui : la plaque du haut, posée plus bas d'une case par l'essai, remonte puis redescend.
const plaque = () => {
  let bas = 0;
  globalThis.dernierDessin.scene.traverse(({ position: p }) => {
    if (p.x === 0 && p.z === 0 && p.y < 0 && p.y >= -1) bas = Math.min(bas, p.y);
  });
  return bas;
};
pomper(200);
const [etat, raideur, posee] = [texte("etat-objet-ecrase"), texte("raideur-objet"), plaque()];
appuyer("ecraser-objet");
pomper();
const remontee = plaque();
pomper(200);
ecrire("second_appui", `plaque ${posee.toFixed(2)}, ${remontee > posee ? "remontée" : "RESTÉE"}, ${plaque().toFixed(2)} ; ${texte("etat-objet-ecrase") === etat && texte("raideur-objet") === raideur ? "les mêmes nombres" : "D'AUTRES NOMBRES"} ; fils ${fils}`);

// 5. Repartir oublie le fichier d'avant.
appuyer("recommencer");
montrer("recommence");
await jusqua(() => bouton("telecharger") === "allumé", "un premier pas");
montrer("recommence_1");

// 6. Un objet déposé, posé loin de zéro ; un fichier trop long, qui laisse cet objet.
choisir(lireFichier(objet, "Mon <b>objet</b>.v2.STL"));
await lu();
await fini();
await telecharger("depose");
choisir(lireFichier(tropLong, "trop-long.stl"));
await lu();
ecrire("trop_long", texte("etat-objet"));
await telecharger("apres_refus");

// 7. Une autre scène.
changer("scene", "5");
montrer("ailleurs");
process.exit(0);
