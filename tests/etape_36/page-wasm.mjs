// Ouvre la page de la colonie (`docs/colonie.js`) sans navigateur, à une adresse donnée (étape 36), et écrit ce qu'elle
// affiche : le script de la page lui-même, le vrai module, le vrai texte du fil (`docs/ecrasement.js`), un faux document, un
// faux rendu WebGL et de faux fils, comme `tests/etape_33/page-wasm.mjs`.
//
// Usage : node page-wasm.mjs <dossier docs> <la fin de l'adresse, par exemple « ?scene=10&pas=100&graine=244 »>
//
// Il écrit sur la sortie standard des lignes `clé=valeur` ; toute espace insécable y devient une espace, et les durées et les
// mémoires mesurées par la page y deviennent « … » :
//
//   pas, graine      : le pas affiché, et la graine du champ ;
//   blocs            : les trois blocs des pièces, montrés ou cachés ;
//   cubes            : les cubes de la scène three.js que la page demande de dessiner, de gauche à droite de l'écran, et le
//                      nombre de filaments de chacun ;
//   etat             : la phrase du bloc de la scène (9 ou 10), sa classe, et le bouton ;
//   nuage            : dans la scène 9, la légende du nuage, puis le facteur des ponts ;
//   puis, si le bouton est allumé, après un clic et la fin des essais :
//   essai            : la phrase et sa classe ;
//   choisie, ordinaire : les deux colonnes de la scène 10 ; ou piece : les nombres de la scène 9, et la phrase du nuage ;
//   enfin fils       : le nombre de fils lancés.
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

const [, , dossier, adresse] = process.argv;
if (!dossier || !adresse?.startsWith("?")) echouer("usage : node page-wasm.mjs <dossier docs> <?scene=…>");
const docs = resolve(dossier);
if ((1234.5).toLocaleString("fr-FR").replace(/[\u00a0\u202f]/g, " ") !== "1 234,5") {
  echouer("ce Node n'écrit pas les nombres en français (ICU incomplet)");
}

// Une copie de la page, avec un three.js qui ne remplace que WebGLRenderer.
const travail = mkdtempSync(join(tmpdir(), "mycelium-page-36-"));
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
    this.classList = { add() {}, remove() {} };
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
globalThis.window = {
  matchMedia: () => ({ matches: false }),
  location: { search: adresse },
  devicePixelRatio: 1,
  addEventListener() {},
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
globalThis.Worker = class {
  constructor(nom) {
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
const texte = (id) =>
  element(id)
    .textContent.replace(/[\u00a0\u202f]/g, " ")
    .replace(/en [0-9, ]+ s, avec [0-9 ]+ Mo de mémoire/g, "en … s, avec … Mo de mémoire")
    .replace(/en [0-9, ]+ s dans un fil à part, [0-9 ]+ Mo de mémoire/g, "en … s dans un fil à part, … Mo de mémoire");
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

const deux = element("scene").value === "10";
const [phrase, bouton] = deux ? ["etat-choisie", "ecraser-deux"] : ["etat-piece", "ecraser"];
ecrire("pas", texte("pas"));
ecrire("graine", element("graine").value);
ecrire("blocs", ["bloc-piece", "bloc-choisie", "bloc-choix"].map((id) => `${id} ${element(id).hidden ? "caché" : "montré"}`).join(", "));
// Chaque cube est un groupe ; sa colonie, le seul tracé dont le nombre de points est borné. Le vrai rendu met la caméra à jour
// avant de projeter : on le fait ici.
const { scene: dessinee, camera } = globalThis.dernierDessin;
camera.updateMatrixWorld();
const cubes = dessinee.children
  .filter((groupe) => groupe.isGroup && groupe.visible)
  .map((groupe) => {
    const colonie = groupe.children.find((o) => o.isLineSegments && o.visible && Number.isFinite(o.geometry.drawRange.count));
    return { x: groupe.position.clone().project(camera).x, filaments: colonie.geometry.drawRange.count / 2 };
  })
  .sort((a, b) => a.x - b.x);
const cote = (x) => (Math.abs(x) < 0.05 ? "au milieu" : x < 0 ? "à gauche" : "à droite");
ecrire("cubes", cubes.map((c) => `${cote(c.x)} ${c.filaments} filaments`).join(", "));
ecrire("etat", `${texte(phrase)} [${element(phrase).className || "etat"}] bouton ${element(bouton).disabled ? "éteint" : "allumé"}`);
if (!deux) ecrire("nuage", `${texte("legende-nuage")} | ${texte("facteur-ponts")}`);
if (!element(bouton).disabled) {
  element(bouton).declencher("click");
  for (let i = 0; texte(phrase).startsWith("Calcul en cours"); i++) {
    if (i > 20000) echouer("les essais ne finissent pas");
    pomper();
    await attendre(1);
  }
  pomper(120);
  ecrire("essai", `${texte(phrase)} [${element(phrase).className}]`);
  const colonne = (noms) => noms.map(texte).join(" | ");
  if (deux) {
    for (const cote of ["choisie", "ordinaire"]) {
      ecrire(cote, colonne(["raideur", "si", "appuis", "poutres", "ponts", "effort"].map((nom) => `${nom}-${cote}`)));
    }
  } else {
    ecrire("piece", colonne(["raideur", "raideur-si", "appuis", "poutres", "ponts", "effort-max", "verdict-nuage"]));
  }
}
ecrire("fils", fils);
process.exit(0);
