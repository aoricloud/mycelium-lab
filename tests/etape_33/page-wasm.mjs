// Joue la page de la colonie (`docs/colonie.js`) sans navigateur, pour la scène 10 (étape 33), et écrit ce qu'elle
// affiche : le script de la page lui-même, le vrai module, le vrai texte du fil (`docs/ecrasement.js`), un faux
// document, un faux rendu WebGL et de faux fils.
//
// Usage : node page-wasm.mjs <dossier docs>
//
// - Le faux document : chaque élément retient son texte, sa classe, son état (caché, éteint) et ses enfants ; les
//   éléments que `colonie.html` marque `hidden` ou `disabled` naissent ainsi (le script les lit dans le HTML).
// - Le faux rendu : `colonie.js` est copié dans un dossier temporaire, à côté d'un `three.module.min.js` qui réexporte
//   le vrai three.js du dépôt, sauf `WebGLRenderer`, remplacé par une classe vide. Rien n'est dessiné.
// - Les faux fils : `new Worker("ecrasement.js")` exécute le texte du fil avec un faux `self`, à un tour d'horloge de la
//   demande ; un fil arrêté (`terminate`) ne répond plus. Le calcul est celui du module, dans une instance à lui.
// - Le temps : chaque image avance l'horloge de la page de 16 ms.
//
// Il écrit sur la sortie standard des lignes `clé=valeur` ; toute espace insécable y devient une espace, et les durées
// et les mémoires mesurées par la page y deviennent « … ». Le parcours :
//
//   1. la page chargée à `?scene=10&pas=100` (graine 1) : le classement, la phrase du choix, l'état, le bouton ;
//   2. « Écraser les deux », deux fois de suite : un seul fil part ; l'état pendant le premier calcul ; puis les deux
//      colonnes de la comparaison et l'état de la fin ;
//   3. « Lecture » (la scène repart du pas 0) : la comparaison s'efface ; la scène jouée jusqu'au pas 36, puis 37 (le
//      bouton s'allume ; un clic au pas 36 ne lance aucun fil) ; « Écraser les deux » au pas 37 : la pièce ordinaire
//      ne relie pas ses plaques ;
//   4. « Écraser les deux » de nouveau, et la graine 150 choisie pendant le second calcul : rien du calcul arrêté ne
//      s'affiche ; la graine 150 jouée jusqu'à la fin : la pièce choisie ne touche pas ses plaques ;
//   5. la graine 1 jouée du pas 0 à la fin : les deux empreintes de référence ;
//   6. la scène 9 : les blocs de la scène 10 sont cachés.
//
// Si le script de la page lève une erreur, ou si une attente n'aboutit pas, il écrit un message sur la sortie d'erreur
// et sort avec le code 1. Aucune dépendance : les modules intégrés de Node seulement.

import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

function echouer(message) {
  console.error(`page-wasm : ${message}`);
  process.exit(1);
}

if (!process.argv[2]) echouer("usage : node page-wasm.mjs <dossier docs>");
const docs = resolve(process.argv[2]);
if ((1234.5).toLocaleString("fr-FR").replace(/[\u00a0\u202f]/g, " ") !== "1 234,5") {
  echouer("ce Node n'écrit pas les nombres en français (ICU incomplet)");
}

// Une copie de la page, avec un three.js qui ne remplace que WebGLRenderer.
const travail = mkdtempSync(join(tmpdir(), "mycelium-page-33-"));
process.on("exit", () => rmSync(travail, { recursive: true, force: true }));
mkdirSync(join(travail, "bibliotheques", "three"), { recursive: true });
copyFileSync(join(docs, "colonie.js"), join(travail, "colonie.js"));
const vraiThree = pathToFileURL(join(docs, "bibliotheques", "three", "three.module.min.js")).href;
writeFileSync(
  join(travail, "bibliotheques", "three", "three.module.min.js"),
  `export * from "${vraiThree}";\n` +
    "export class WebGLRenderer { setPixelRatio() {} setSize() {} render() {} setClearColor() {} }\n",
);

// Un faux contexte 2D : toute méthode existe et ne fait rien.
function contexte2d() {
  return new Proxy(
    {},
    {
      get: (cible, cle) => (cle in cible ? cible[cle] : () => ({ addColorStop() {} })),
      set(cible, cle, valeur) {
        cible[cle] = valeur;
        return true;
      },
    },
  );
}

class Element {
  constructor(id, balise = "") {
    this.id = id;
    this.balise = balise;
    this.textContent = "";
    this.hidden = false;
    this.className = "";
    this.disabled = false;
    this.value = "";
    this.title = "";
    this.clientWidth = 480;
    this.ecouteurs = {};
    this.attributs = {};
    this.enfants = [];
    this.classList = { add() {}, remove() {} };
    this.width = 0;
    this.height = 0;
  }
  addEventListener(type, f) {
    (this.ecouteurs[type] ??= []).push(f);
  }
  setAttribute(k, v) {
    this.attributs[k] = v;
  }
  removeAttribute(k) {
    delete this.attributs[k];
  }
  appendChild(e) {
    this.enfants.push(e);
    return e;
  }
  replaceChildren(...e) {
    this.enfants = e;
  }
  setPointerCapture() {}
  getContext(type) {
    return type === "2d" ? contexte2d() : null;
  }
  declencher(type) {
    for (const f of this.ecouteurs[type] ?? []) f({});
  }
  // Les rangées d'un tableau : les cellules séparées par « | », et la classe de la rangée entre crochets.
  rangees() {
    const sortie = [];
    const parcourir = (e) => {
      if (e.balise === "tr") {
        sortie.push(e.enfants.map((c) => c.textContent).join(" | ") + (e.className ? ` [${e.className}]` : ""));
      } else {
        for (const enfant of e.enfants) parcourir(enfant);
      }
    };
    parcourir(this);
    return sortie;
  }
}

// Les éléments naissent comme `colonie.html` les écrit : cachés, éteints, avec leur valeur.
const html = readFileSync(join(docs, "colonie.html"), "utf8");
const elements = new Map();
function element(id) {
  if (!elements.has(id)) {
    const e = new Element(id);
    const balise = html.match(new RegExp(`<[^>]*\\sid="${id}"[^>]*>`));
    if (balise) {
      e.hidden = /\shidden(\s|>)/.test(balise[0]);
      e.disabled = /\sdisabled(\s|>)/.test(balise[0]);
      const valeur = balise[0].match(/\svalue="([^"]*)"/);
      if (valeur) e.value = valeur[1];
    }
    if (id === "scene") e.value = "0";
    elements.set(id, e);
  }
  return elements.get(id);
}

globalThis.document = { getElementById: element, createElement: (balise) => new Element("", balise) };
globalThis.window = {
  matchMedia: () => ({ matches: false }),
  location: { search: "?scene=10&pas=100" },
  devicePixelRatio: 1,
  addEventListener() {},
};
let images = [];
globalThis.requestAnimationFrame = (f) => images.push(f);
let demandes = 0;
globalThis.fetch = async (nom) => {
  demandes += 1;
  const octets = readFileSync(join(docs, nom));
  return {
    ok: true,
    status: 200,
    arrayBuffer: async () => octets.buffer.slice(octets.byteOffset, octets.byteOffset + octets.length),
  };
};

// Les faux fils : le texte du fil, exécuté avec un faux `self`.
let fils = 0;
let arretes = 0;
const scenesDesFils = [];
globalThis.Worker = class {
  constructor(nom) {
    fils += 1;
    this.arrete = false;
    this.onmessage = null;
    this.onerror = null;
    const moi = this;
    this.faux = {
      onmessage: null,
      postMessage(donnees) {
        setTimeout(() => {
          if (!moi.arrete) moi.onmessage?.({ data: donnees });
        }, 0);
      },
    };
    const source = readFileSync(join(docs, nom), "utf8");
    new Function("self", "WebAssembly", "performance", "fetch", "importScripts", "XMLHttpRequest", source)(
      this.faux,
      WebAssembly,
      performance,
      undefined,
      undefined,
      undefined,
    );
  }
  postMessage(donnees) {
    scenesDesFils.push(donnees.scene);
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
async function jusqua(condition, quoi) {
  for (let i = 0; i < 20000; i++) {
    if (condition()) return;
    pomper();
    if (i % 8 === 0) await attendre(1);
  }
  echouer(`l'attente n'aboutit pas : ${quoi}`);
}
const texte = (id) =>
  element(id)
    .textContent.replace(/[\u00a0\u202f]/g, " ")
    .replace(/en [0-9, ]+ s, avec [0-9 ]+ Mo de mémoire/g, "en … s, avec … Mo de mémoire");
const lignes = [];
const ecrire = (cle, valeur) => lignes.push(`${cle}=${valeur}`);
const CELLULES = ["raideur", "si", "appuis", "poutres", "ponts", "effort"];
function comparaison(cle) {
  for (const cote of ["choisie", "ordinaire"]) {
    ecrire(`${cle}_${cote}`, CELLULES.map((nom) => texte(`${nom}-${cote}`)).join(" | "));
  }
}
function etats(cle) {
  ecrire(
    `${cle}_etat`,
    `${texte("etat-choisie")} [${element("etat-choisie").className}] bouton ${element("ecraser-deux").disabled ? "éteint" : "allumé"}`,
  );
}
const cliquer = (id) => element(id).declencher("click");
function changer(id, valeur) {
  element(id).value = valeur;
  element(id).declencher("change");
}
const enCalcul = () => texte("etat-choisie").startsWith("Calcul en cours");
const auPas = (n) => texte("pas").startsWith(`${n} /`);

process.on("unhandledRejection", (erreur) => echouer(`une erreur de la page : ${erreur?.stack ?? erreur}`));
try {
  await import(pathToFileURL(join(travail, "colonie.js")).href);
} catch (erreur) {
  echouer(`colonie.js ne se charge pas : ${erreur?.stack ?? erreur}`);
}
for (let i = 0; i < 2000 && texte("pas") === ""; i++) await attendre(5);
if (texte("pas") === "") echouer(`la page ne démarre pas : ${texte("etat")}`);
pomper(3);

// 1. La page chargée à la fin de la scène 10, graine 1.
ecrire("charge_pas", texte("pas"));
ecrire("charge_description", texte("description"));
ecrire("charge_legende", texte("legende-cote"));
ecrire("charge_nom", texte("nom-choisie"));
element("classement")
  .rangees()
  .forEach((rangee, i) => ecrire(`classement_${i}`, rangee.replace(/[\u00a0\u202f]/g, " ")));
ecrire("choix", texte("choix-classement"));
ecrire("charge_verdict", texte("verdict"));
ecrire("charge_verdict_ordinaire", texte("verdict-ordinaire"));
ecrire(
  "charge_caches",
  ["bloc-piece", "bloc-choisie", "bloc-classement", "legende-cote"].map((id) => `${id} ${element(id).hidden}`).join(", "),
);
etats("charge");
comparaison("charge");

// 2. « Écraser les deux », deux fois de suite.
cliquer("ecraser-deux");
cliquer("ecraser-deux");
ecrire("ecrase_fils", fils);
etats("ecrase_1_sur_2");
await jusqua(() => !enCalcul() || texte("etat-choisie").includes("(2 sur 2)"), "le premier essai");
etats("ecrase_2_sur_2");
ecrire("ecrase_2_sur_2_choisie", CELLULES.map((nom) => texte(`${nom}-choisie`)).join(" | "));
await jusqua(() => !enCalcul(), "le second essai");
pomper(120);
etats("ecrase_fin");
comparaison("ecrase_fin");
ecrire("ecrase_scenes_des_fils", scenesDesFils.join(","));
ecrire("ecrase_efforts_caches", element("legende-efforts").hidden);

// 3. « Lecture » : la scène repart ; le bouton s'allume au pas 37.
cliquer("lecture");
pomper(2);
ecrire("lecture_pas", texte("pas"));
etats("lecture");
comparaison("lecture");
ecrire("lecture_verdict_ordinaire", texte("verdict-ordinaire"));
element("vitesse").value = "20";
element("vitesse").declencher("input");
await jusqua(() => auPas(36), "le pas 36");
etats("pas_36");
// Le bouton est éteint : un clic qui passerait quand même ne lance aucun fil.
cliquer("ecraser-deux");
ecrire("pas_36_fils", fils);
await jusqua(() => auPas(37), "le pas 37");
etats("pas_37");
cliquer("ecraser-deux");
await jusqua(() => !enCalcul(), "les deux essais du pas 37");
ecrire("pas_37_pas", texte("pas"));
etats("pas_37_fin");
comparaison("pas_37_fin");

// 4. La graine 150 choisie pendant le second calcul.
cliquer("ecraser-deux");
await jusqua(() => texte("etat-choisie").includes("(2 sur 2)"), "le second essai du pas 37");
const avant = arretes;
changer("graine", "150");
pomper(2);
ecrire("graine_150_fils_arretes", arretes - avant);
ecrire("graine_150_pas", texte("pas"));
etats("graine_150_depart");
comparaison("graine_150_depart");
await attendre(300);
pomper(2);
etats("graine_150_plus_tard");
comparaison("graine_150_plus_tard");
await jusqua(() => texte("etat").startsWith("Fin de la scène"), "la fin de la graine 150");
etats("graine_150_fin");
ecrire("graine_150_verdict_ordinaire", texte("verdict-ordinaire"));

// 5. La graine 1 jouée du pas 0 à la fin.
changer("graine", "1");
await jusqua(() => texte("etat").startsWith("Fin de la scène"), "la fin de la graine 1");
ecrire("graine_1_pas", texte("pas"));
ecrire("graine_1_verdict", texte("verdict"));
ecrire("graine_1_verdict_ordinaire", texte("verdict-ordinaire"));
etats("graine_1_fin");

// 6. La scène 9.
changer("scene", "9");
pomper(2);
ecrire(
  "scene_9_caches",
  ["bloc-piece", "bloc-choisie", "bloc-classement", "legende-cote"].map((id) => `${id} ${element(id).hidden}`).join(", "),
);
ecrire("fils", fils);
ecrire("demandes", demandes);
process.stdout.write(lignes.join("\n") + "\n");
process.exit(0);
