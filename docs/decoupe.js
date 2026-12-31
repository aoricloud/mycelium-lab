// Le fil de la découpe d'un objet déposé (étape 38 de Mycelium Lab, la sixième marche de la 3D).
//
// La page de la colonie (`colonie.js`) le lance par `new Worker` quand on lui donne un fichier STL, et lui envoie le module
// WebAssembly déjà compilé et le fichier. Le fil instancie le module (une mémoire à lui), lit les octets du fichier dans le
// navigateur, les donne au moteur quatre par quatre (`mycelium_objet_mot`), le fait découper (`mycelium_objet_decouper`) et
// renvoie ses nombres. Rien n'est envoyé ailleurs : ce fil n'ouvre aucune adresse. Un fichier qui demanderait trop de temps
// ou de mémoire n'arrête que lui : la page le coupe après son délai de garde.
//
// Ce qu'il renvoie : `{ code, detail }` pour un refus, et pour un objet découpé (code 1) `{ code, dimensions, rangees,
// cases, triangles, coteDeCase, origine, aretesOuvertes, morceaux }`, où `rangees` a un mot de 32 bits par rangée de cases
// (y rapide, puis z), et `origine` le coin de la première case dans le repère du fichier. En cas d'erreur : `{ erreur }`, le texte de l'erreur.

self.onmessage = async (evenement) => {
  const { module, fichier } = evenement.data;
  try {
    const m = (await WebAssembly.instantiate(module, {})).exports;
    const octets = new Uint8Array(await fichier.arrayBuffer());
    const taille = octets.length;
    if (m.mycelium_objet_recevoir(taille) >>> 0 !== 1) {
      // La page a déjà refusé un fichier trop gros : ici, c'est la mémoire.
      throw new Error("la mémoire manque");
    }
    // Le premier octet va dans les bits de poids faible ; passé la fin, `undefined` compte zéro, et le moteur l'ignore.
    for (let i = 0; i < taille; i += 4) {
      m.mycelium_objet_mot(octets[i] | (octets[i + 1] << 8) | (octets[i + 2] << 16) | (octets[i + 3] << 24));
    }
    const code = m.mycelium_objet_decouper() >>> 0;
    if (code !== 1) {
      self.postMessage({ code, detail: m.mycelium_objet_detail() >>> 0 });
      return;
    }
    const dimensions = [0, 1, 2].map((k) => m.mycelium_objet_dimension(k) >>> 0);
    const [, hauteur, profondeur] = dimensions;
    const rangees = new Uint32Array(hauteur * profondeur);
    for (let z = 0; z < profondeur; z++) {
      for (let y = 0; y < hauteur; y++) rangees[z * hauteur + y] = m.mycelium_objet_rangee(y, z) >>> 0;
    }
    self.postMessage({
      code,
      dimensions,
      rangees,
      cases: m.mycelium_objet_cases() >>> 0,
      triangles: m.mycelium_objet_triangles() >>> 0,
      coteDeCase: m.mycelium_objet_cote_de_case(),
      origine: [0, 1, 2].map((k) => m.mycelium_objet_origine(k)),
      aretesOuvertes: m.mycelium_objet_aretes_ouvertes() >>> 0,
      morceaux: m.mycelium_objet_morceaux() >>> 0,
    });
  } catch (erreur) {
    self.postMessage({ erreur: erreur instanceof Error ? erreur.message : String(erreur) });
  }
};
