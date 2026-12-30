// Le fil de l'essai de la pièce écrasée (étape 31 de Mycelium Lab, la quatrième marche de la 3D).
//
// La page de la colonie (`colonie.js`) le lance par `new Worker` quand on appuie sur « Écraser », et lui envoie le
// module WebAssembly déjà compilé, avec la scène, la graine, le pas et l'empreinte de la colonie qu'elle montre. Le fil
// instancie le module (une mémoire à lui), rejoue la même colonie, vérifie qu'elle a la même empreinte, l'écrase
// (`mycelium_colonie_ecraser`) et renvoie les nombres du moteur tels quels, dans des tableaux. Il ne calcule rien
// lui-même : il ne fait que lire. La page l'arrête dès qu'il a répondu, et sa mémoire est rendue.
//
// L'objet déposé (étape 39) : la scène 11 n'existe que si un objet est posé. La page envoie donc d'abord ses cases, dans un
// message à part (`objet` : ses `dimensions` et ses `rangees`, une rangée de 32 cases par nombre), que le fil repose avant de
// choisir la scène.
//
// Ce qu'il renvoie : `{ issue, duree, memoire, raideur, newtons, densite, tenus, pousses, ponts, termes, effortMax,
// delta, noeuds, deplacements, bouts, efforts }`, où `noeuds` et `deplacements` ont trois nombres par nœud (x, y, z, en
// cases ; u, v, w, en cases), `bouts` deux indices de nœud par poutre et `efforts` l'effort normal de chaque poutre
// (positif quand elle est tirée). `duree` (en secondes) et `memoire` (la taille de la mémoire du module après l'essai,
// en Mo) sont mesurées ici, pas par le moteur. En cas d'erreur : `{ erreur }`, le texte de l'erreur.

/** Les huit mots de l'empreinte de la colonie en cours, en 64 chiffres hexadécimaux. */
function lireEmpreinte(m) {
  let texte = "";
  for (let i = 0; i < 8; i++) {
    texte += (m.mycelium_colonie_empreinte_mot(i) >>> 0).toString(16).padStart(8, "0");
  }
  return texte;
}

/** Les cases de l'objet déposé, si la page les a envoyées. */
let objet = null;

self.onmessage = async (evenement) => {
  if (evenement.data.objet) {
    objet = evenement.data.objet;
    return;
  }
  const { module, scene, graine, pas, empreinte } = evenement.data;
  // L'objet de cette demande est celui d'avant elle : un message venu pendant que le module naît n'y change rien.
  const pose = objet;
  try {
    const m = (await WebAssembly.instantiate(module, {})).exports;
    if (pose) {
      const [largeur, hauteur, profondeur] = pose.dimensions;
      m.mycelium_objet_poser(largeur, hauteur, profondeur);
      pose.rangees.forEach((mot, i) => m.mycelium_objet_poser_rangee(i % hauteur, Math.floor(i / hauteur), mot));
      if (m.mycelium_objet_a_ecraser(1) >>> 0 !== 1) throw new Error("le moteur refuse l'objet");
    }
    if (m.mycelium_colonie_choisir(scene) >>> 0 !== 1) {
      throw new Error(`le moteur refuse la scène ${scene}`);
    }
    m.mycelium_colonie_demarrer(graine);
    m.mycelium_colonie_avancer(pas);
    if (lireEmpreinte(m) !== empreinte) {
      throw new Error("la colonie rejouée n'a pas l'empreinte de celle de la page");
    }

    const debut = performance.now();
    const issue = m.mycelium_colonie_ecraser() >>> 0;
    const duree = (performance.now() - debut) / 1000;

    const n = m.mycelium_colonie_piece_noeuds() >>> 0;
    const noeuds = new Float64Array(3 * n);
    const deplacements = new Float64Array(3 * n);
    for (let i = 0; i < n; i++) {
      for (let k = 0; k < 3; k++) {
        noeuds[3 * i + k] = m.mycelium_colonie_piece_noeud(i, k);
        deplacements[3 * i + k] = m.mycelium_colonie_piece_deplacement(i, k);
      }
    }
    const p = m.mycelium_colonie_piece_poutres() >>> 0;
    const bouts = new Uint32Array(2 * p);
    const efforts = new Float64Array(p);
    for (let i = 0; i < p; i++) {
      bouts[2 * i] = m.mycelium_colonie_piece_bout(i, 0) >>> 0;
      bouts[2 * i + 1] = m.mycelium_colonie_piece_bout(i, 1) >>> 0;
      efforts[i] = m.mycelium_colonie_piece_effort(i);
    }

    self.postMessage(
      {
        issue,
        duree,
        memoire: m.memory.buffer.byteLength / (1024 * 1024),
        raideur: m.mycelium_colonie_raideur(),
        newtons: m.mycelium_colonie_raideur_newtons_par_metre(),
        densite: m.mycelium_colonie_densite(),
        tenus: m.mycelium_colonie_piece_tenus() >>> 0,
        pousses: m.mycelium_colonie_piece_pousses() >>> 0,
        ponts: m.mycelium_colonie_piece_ponts() >>> 0,
        termes: m.mycelium_colonie_piece_termes() >>> 0,
        effortMax: m.mycelium_colonie_piece_effort_max(),
        delta: m.mycelium_colonie_piece_delta(),
        noeuds,
        deplacements,
        bouts,
        efforts,
      },
      [noeuds.buffer, deplacements.buffer, bouts.buffer, efforts.buffer],
    );
  } catch (erreur) {
    self.postMessage({ erreur: erreur instanceof Error ? erreur.message : String(erreur) });
  }
};
