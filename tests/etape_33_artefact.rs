//! Tests d'acceptation de l'étape 33 : le classement de la recherche et la pièce choisie, dans `docs/mycelium.wasm`.
//!
//! Comme aux étapes 4, 8, 11, 16, 18, 21, 25, 28 et 31, la CI n'a pas la cible WebAssembly : le module est construit à
//! la main puis commité, et la preuve qu'il est bon est qu'il tourne, sous Node, et donne la même chose que le code
//! natif.
//!
//! 1. `le_module_exporte_le_classement_avec_ses_signatures` : le module n'importe rien, toute fonction exportée
//!    commence par `mycelium`, les exportations qui ne sont pas des fonctions sont `[("memory", 2)]`, et les six
//!    fonctions de la recherche sont exportées avec leur signature (`i32` = `0x7F`, `f64` = `0x7C`) ;
//! 2. `node_donne_les_memes_lignes_que_le_calcul_natif` : la suite de l'étape 33, lue par
//!    `tests/etape_33/recherche-wasm.mjs` sous Node, est chaîne pour chaîne celle que calcule le code natif **sans
//!    passer par `vitrine_recherche` ni `vitrine_colonie3d`** : le classement relu dans le fichier entier
//!    `references/recherche-piece.txt`, les supériorités, les scènes, les bords, le choix, et pour les graines 1 et 101
//!    la pièce choisie (`scenarios/colonie-piece-77.txt`) jouée pas à pas jusqu'au pas 100 puis écrasée ;
//! 3. `le_fil_ecrase_les_deux_pieces_comme_le_calcul_natif` : le fil de l'essai (`tests/etape_33/fil-wasm.mjs`, posé par
//!    Lydite) exécute le texte de `docs/ecrasement.js` et rend, pour les graines 1 et 102, la pièce choisie (scène 10)
//!    puis la pièce ordinaire (scène 9), les nombres du calcul natif.
//!
//! Les scènes et le fichier de la recherche sont lus **sur le disque**, jamais par `include_str!`. Les `f64` ne
//! s'emploient, parmi les fonctions de `f64`, que par `max`, `abs`, `to_bits` et les comparaisons (`f64::NAN`
//! compris).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use mycelium_lab::ecrasement::{Ecrasement, ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser, en_newtons_par_metre};
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::recherche::{
    Bilan, Critere, Mesure, Moule, Variante, bilan, classer, colonie, lire, lire_mesure, superiorite,
};

// ---------------------------------------------------------------------------------------------------------------
// Un petit lecteur du format binaire WebAssembly : les sections de types, d'importations, de fonctions et
// d'exportations (le même que celui de `etape_31_artefact.rs`).
// ---------------------------------------------------------------------------------------------------------------

/// Le type de valeur WebAssembly `f64`.
const F64: u8 = 0x7C;
/// Le type de valeur WebAssembly `i32`.
const I32: u8 = 0x7F;

/// Les six fonctions de la recherche que le module doit exporter, avec leurs paramètres et leurs résultats.
const FONCTIONS: [(&str, &[u8], &[u8]); 6] = [
    ("mycelium_recherche_lignes", &[], &[I32]),
    ("mycelium_recherche_variante", &[I32], &[I32]),
    ("mycelium_recherche_piece", &[I32, I32], &[F64]),
    ("mycelium_recherche_bilan", &[I32, I32, I32], &[F64]),
    ("mycelium_recherche_superiorite", &[I32, I32], &[F64]),
    ("mycelium_recherche_ligne_de_la_scene", &[I32], &[I32]),
];

/// Les onze scènes de la page, dans l'ordre de leurs numéros (0 à 10).
const SCENES: [&str; 11] = [
    "colonie-cube.txt",
    "colonie-goutte.txt",
    "colonie-chimio.txt",
    "colonie-mur.txt",
    "colonie-anastomose.txt",
    "colonie-boule.txt",
    "colonie-tore.txt",
    "colonie-coquille.txt",
    "colonie-labyrinthe.txt",
    "colonie-piece.txt",
    "colonie-piece-77.txt",
];

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Le texte d'un fichier du dépôt, lu sur le disque ; panique avec le chemin.
fn lire_fichier(chemin: &str) -> String {
    let complet = racine().join(chemin);
    std::fs::read_to_string(&complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", complet.display()))
}

fn chemin_module() -> PathBuf {
    racine().join("docs").join("mycelium.wasm")
}

/// Le chemin d'un script de `tests/etape_33/` : `recherche-wasm.mjs` ou `fil-wasm.mjs`.
fn chemin_script(nom: &str) -> PathBuf {
    racine().join("tests").join("etape_33").join(nom)
}

fn lire_module() -> Vec<u8> {
    std::fs::read(chemin_module()).unwrap_or_else(|erreur| panic!("docs/mycelium.wasm se lit : {erreur}"))
}

/// Un lecteur d'octets avec une position.
struct Lecteur<'a> {
    octets: &'a [u8],
    position: usize,
}

impl<'a> Lecteur<'a> {
    fn new(octets: &'a [u8]) -> Lecteur<'a> {
        Lecteur { octets, position: 0 }
    }

    fn fini(&self) -> bool {
        self.position >= self.octets.len()
    }

    fn octet(&mut self) -> u8 {
        let octet = *self.octets.get(self.position).expect("fin inattendue du module");
        self.position += 1;
        octet
    }

    /// Un entier non signé de 32 bits en LEB128 : 7 bits par octet, le bit de poids fort dit qu'il y en a un autre.
    fn entier(&mut self) -> u32 {
        let mut valeur: u64 = 0;
        for rang in 0..5 {
            let octet = self.octet();
            valeur |= u64::from(octet & 0x7F) << (7 * rang);
            if octet & 0x80 == 0 {
                return u32::try_from(valeur).expect("entier LEB128 trop grand pour 32 bits");
            }
        }
        panic!("entier LEB128 de plus de 5 octets");
    }

    fn tranche(&mut self, longueur: usize) -> &'a [u8] {
        let fin = self.position.checked_add(longueur).filter(|fin| *fin <= self.octets.len());
        let fin = fin.expect("section plus longue que le module");
        let tranche = &self.octets[self.position..fin];
        self.position = fin;
        tranche
    }

    fn nom(&mut self) -> String {
        let longueur = self.entier() as usize;
        String::from_utf8(self.tranche(longueur).to_vec()).expect("nom en UTF-8")
    }
}

/// Une exportation : son nom, son genre (0 fonction, 1 table, 2 mémoire, 3 globale) et son indice.
struct Exportation {
    nom: String,
    genre: u8,
    indice: u32,
}

/// Ce que le test lit d'un module.
struct Module {
    /// Le nombre d'importations (0 si la section est absente).
    importations: u32,
    /// La section des types : pour chacun, les types des paramètres et ceux des résultats.
    types: Vec<(Vec<u8>, Vec<u8>)>,
    /// La section des fonctions : l'indice de type de chaque fonction définie dans le module.
    fonctions: Vec<u32>,
    exportations: Vec<Exportation>,
}

/// Analyse un module : l'en-tête (`\0asm` puis la version 1), puis les sections repérées par leur numéro.
fn analyser(octets: &[u8]) -> Module {
    assert!(octets.len() >= 8, "module trop court : {} octets", octets.len());
    assert_eq!(&octets[0..4], b"\0asm", "le module ne commence pas par \\0asm");
    assert_eq!(octets[4..8], [1, 0, 0, 0], "le module n'est pas en version 1");

    let mut module = Module { importations: 0, types: Vec::new(), fonctions: Vec::new(), exportations: Vec::new() };
    let mut lecteur = Lecteur::new(&octets[8..]);
    while !lecteur.fini() {
        let numero = lecteur.octet();
        let taille = lecteur.entier() as usize;
        let mut section = Lecteur::new(lecteur.tranche(taille));
        match numero {
            1 => {
                for _ in 0..section.entier() {
                    assert_eq!(section.octet(), 0x60, "un type de fonction commence par 0x60");
                    let parametres = (0..section.entier()).map(|_| section.octet()).collect();
                    let resultats = (0..section.entier()).map(|_| section.octet()).collect();
                    module.types.push((parametres, resultats));
                }
            }
            2 => module.importations = section.entier(),
            3 => {
                for _ in 0..section.entier() {
                    module.fonctions.push(section.entier());
                }
            }
            7 => {
                for _ in 0..section.entier() {
                    let nom = section.nom();
                    let genre = section.octet();
                    let indice = section.entier();
                    module.exportations.push(Exportation { nom, genre, indice });
                }
            }
            _ => {}
        }
    }
    module
}

/// Vérifie la forme des exportations : chaque fonction attendue est exportée, toute fonction exportée porte un nom qui
/// commence par `mycelium`, un nom n'est exporté qu'une fois, et les exportations qui ne sont pas des fonctions sont
/// exactement `[("memory", 2)]`.
fn verifier_les_exportations(module: &Module, attendues: &BTreeSet<&str>) {
    let fonctions: BTreeSet<&str> =
        module.exportations.iter().filter(|e| e.genre == 0).map(|e| e.nom.as_str()).collect();
    for nom in &fonctions {
        assert!(nom.starts_with("mycelium"), "fonction exportée inattendue : « {nom} » ne commence pas par mycelium");
    }
    for nom in attendues {
        assert!(fonctions.contains(nom), "la fonction {nom} n'est pas exportée");
    }

    let noms: Vec<&str> = module.exportations.iter().map(|e| e.nom.as_str()).collect();
    let uniques: BTreeSet<&str> = noms.iter().copied().collect();
    assert_eq!(uniques.len(), noms.len(), "un nom est exporté deux fois");

    let autres: Vec<(&str, u8)> =
        module.exportations.iter().filter(|e| e.genre != 0).map(|e| (e.nom.as_str(), e.genre)).collect();
    assert_eq!(autres, vec![("memory", 2)], "les exportations qui ne sont pas des fonctions");
    assert_eq!(module.exportations.len(), fonctions.len() + autres.len());
}

/// 1. Le module n'importe rien ; toute fonction exportée commence par `mycelium` ; les exportations qui ne sont pas des
///    fonctions sont `[("memory", 2)]` ; et les six fonctions de la recherche sont exportées avec leur signature
///    (`i32` = `0x7F`, `f64` = `0x7C`).
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn le_module_exporte_le_classement_avec_ses_signatures() {
    let module = analyser(&lire_module());
    assert_eq!(module.importations, 0, "le module a {} importation(s)", module.importations);
    let attendues: BTreeSet<&str> = FONCTIONS.iter().map(|(nom, _, _)| *nom).collect();
    verifier_les_exportations(&module, &attendues);

    for (nom, parametres, resultats) in FONCTIONS {
        let exportation = module
            .exportations
            .iter()
            .find(|e| e.genre == 0 && e.nom == nom)
            .unwrap_or_else(|| panic!("la fonction {nom} n'est pas exportée"));
        let indice_de_type = *module
            .fonctions
            .get(exportation.indice as usize)
            .unwrap_or_else(|| panic!("{nom} : indice de fonction {} hors de la section", exportation.indice));
        let (obtenus, rendus) = module
            .types
            .get(indice_de_type as usize)
            .unwrap_or_else(|| panic!("{nom} : type {indice_de_type} absent de la section des types"));
        assert_eq!(obtenus.as_slice(), parametres, "{nom} : types des paramètres");
        assert_eq!(rendus.as_slice(), resultats, "{nom} : types des résultats");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Node.
// ---------------------------------------------------------------------------------------------------------------

/// Vrai si Node est là. Sinon : le test échoue si la variable d'environnement `CI` est définie (les machines de la
/// CI ont Node, et un test qui ne vérifie rien n'y est pas acceptable) ; autrement une note sur la sortie d'erreur
/// et le test passe (un poste sans Node ne bloque pas le développement).
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

/// Lance un script de `tests/etape_33/` avec ses arguments et rend sa sortie standard, en exigeant qu'il réussisse.
fn sortie_du_script(nom: &str, arguments: &[&Path]) -> String {
    let script = chemin_script(nom);
    let mut commande = Command::new("node");
    commande.arg(&script);
    for argument in arguments {
        commande.arg(argument);
    }
    let sortie: Output = commande.output().unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
    assert!(
        sortie.status.success(),
        "{nom} : {:?}, sortie d'erreur : {}",
        sortie.status,
        String::from_utf8_lossy(&sortie.stderr)
    );
    String::from_utf8(sortie.stdout).expect("la sortie du script est en UTF-8")
}

/// Compare deux suites, ligne à ligne puis en entier ; chaque message nomme la ligne jugée.
fn comparer_les_suites(sortie: &str, native: &str, cas: &str) {
    let lignes_sortie: Vec<&str> = sortie.lines().collect();
    let lignes_natives: Vec<&str> = native.lines().collect();
    assert_eq!(
        lignes_sortie.len(),
        lignes_natives.len(),
        "{cas} : {} ligne(s) sous Node, {} en natif",
        lignes_sortie.len(),
        lignes_natives.len()
    );
    for (rang, (obtenue, attendue)) in lignes_sortie.iter().zip(&lignes_natives).enumerate() {
        let cle = attendue.split('=').next().unwrap_or("");
        assert_eq!(obtenue, attendue, "{cas} : ligne {} (« {cle} ») sous Node, contre le natif", rang + 1);
    }
    assert_eq!(sortie, native, "{cas} : la suite entière, sous Node contre le natif");
}

// ---------------------------------------------------------------------------------------------------------------
// Le calcul natif, sans passer par `vitrine_recherche` ni `vitrine_colonie3d`.
// ---------------------------------------------------------------------------------------------------------------

/// Les seize chiffres hexadécimaux minuscules du motif de bits d'un `f64`.
fn bits(valeur: f64) -> String {
    format!("{:016x}", valeur.to_bits())
}

/// Un `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse (la règle du pont).
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Le code d'issue d'un essai : 1 s'il a une solution, 2 s'il n'en a pas, 3, 4 ou 5 selon l'erreur.
fn code_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) if essai.poussee.solution.is_some() => 1,
        Ok(_) => 2,
        Err(ErreurReseau3d::Mecanisme) => 3,
        Err(ErreurReseau3d::TropGrand { .. }) => 4,
        Err(ErreurReseau3d::DonneeInvalide(_)) => 5,
    }
}

/// La raideur de l'essai gardé, ou `NaN` s'il est refusé.
fn raideur_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> f64 {
    match resultat {
        Ok(essai) => essai.poussee.raideur,
        Err(_) => f64::NAN,
    }
}

/// Les nœuds du réseau élagué, ou 0 si l'essai est refusé.
fn noeuds_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.noeuds.len()),
        Err(_) => 0,
    }
}

/// Les poutres du réseau élagué, ou 0 si l'essai est refusé.
fn poutres_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.poutres.len()),
        Err(_) => 0,
    }
}

/// Les nœuds tenus par la plaque du bas, ou 0 si l'essai est refusé.
fn tenus_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.poussee.tenus),
        Err(_) => 0,
    }
}

/// Les nœuds poussés par la plaque du haut, ou 0 si l'essai est refusé.
fn pousses_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.poussee.pousses),
        Err(_) => 0,
    }
}

/// Les ponts du réseau élagué, ou 0 si l'essai est refusé.
fn ponts_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.ponts()),
        Err(_) => 0,
    }
}

/// La taille du calcul de l'essai : les termes de `L` s'il a une solution, ceux qu'il aurait fallu s'il est trop grand,
/// 0 sinon.
fn termes_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(0, |solution| en_u32(solution.statistiques.termes_de_l)),
        Err(ErreurReseau3d::TropGrand { termes_de_l }) => en_u32(*termes_de_l),
        Err(_) => 0,
    }
}

/// Le plus grand `|N|` des poutres, ou `NaN` sans solution.
fn effort_max_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> f64 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(f64::NAN, |solution| {
            solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
        }),
        Err(_) => f64::NAN,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le classement relu dans `references/recherche-piece.txt`.
// ---------------------------------------------------------------------------------------------------------------

/// Une ligne du classement de la recherche, avec ses variantes et ses mesures relues dans le fichier entier.
struct LigneNatif {
    numero: usize,
    variante: Variante,
    recherche: Vec<Mesure>,
    neuves: Vec<Mesure>,
    bilan_recherche: Bilan,
    bilan_neuves: Bilan,
}

/// Le contenu du fichier entier : les variantes, les mesures de la recherche (avant la première ligne
/// `selection `), les mesures neuves (après), et les numéros de la ligne `selection raideur`.
struct FichierDeLaRecherche {
    variantes: Vec<(usize, Variante)>,
    recherche: Vec<(usize, Mesure)>,
    neuves: Vec<(usize, Mesure)>,
    selection: Vec<usize>,
}

/// Relit `references/recherche-piece.txt` sur le disque en ses quatre parties.
fn lire_le_fichier_de_la_recherche() -> FichierDeLaRecherche {
    let texte = lire_fichier("references/recherche-piece.txt");
    let mut variantes: Vec<(usize, Variante)> = Vec::new();
    let mut recherche: Vec<(usize, Mesure)> = Vec::new();
    let mut neuves: Vec<(usize, Mesure)> = Vec::new();
    let mut selection: Option<Vec<usize>> = None;
    for brute in texte.lines() {
        let ligne = brute.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        if let Some(reste) = ligne.strip_prefix("variante ") {
            let (numero, suite) = reste
                .split_once(' ')
                .unwrap_or_else(|| panic!("references/recherche-piece.txt : variante sans suite : « {ligne} »"));
            let numero: usize = numero
                .parse()
                .unwrap_or_else(|_| panic!("references/recherche-piece.txt : numéro illisible : « {ligne} »"));
            let variante = lire(suite).unwrap_or_else(|erreur| panic!("variante {numero} : {erreur:?}"));
            variantes.push((numero, variante));
        } else if ligne.starts_with("mesure ") {
            let (numero, mesure) = lire_mesure(ligne)
                .unwrap_or_else(|| panic!("references/recherche-piece.txt : mesure illisible : « {ligne} »"));
            if selection.is_some() {
                neuves.push((numero, mesure));
            } else {
                recherche.push((numero, mesure));
            }
        } else if let Some(reste) = ligne.strip_prefix("selection ")
            && selection.is_none()
        {
            let (critere, numeros) = reste
                .split_once(' ')
                .unwrap_or_else(|| panic!("references/recherche-piece.txt : sélection sans numéros : « {ligne} »"));
            assert_eq!(critere, "raideur", "references/recherche-piece.txt : première sélection « {ligne} »");
            let lus: Vec<usize> = numeros
                .split_whitespace()
                .map(|mot| {
                    mot.parse().unwrap_or_else(|_| {
                        panic!("references/recherche-piece.txt : numéro de sélection illisible : « {ligne} »")
                    })
                })
                .collect();
            selection = Some(lus);
        }
    }
    assert!(!variantes.is_empty(), "references/recherche-piece.txt n'a aucune ligne variante");
    assert!(!recherche.is_empty(), "references/recherche-piece.txt n'a aucune mesure de la recherche");
    assert!(!neuves.is_empty(), "references/recherche-piece.txt n'a aucune mesure neuve");
    let selection =
        selection.unwrap_or_else(|| panic!("references/recherche-piece.txt n'a aucune ligne « selection »"));
    FichierDeLaRecherche { variantes, recherche, neuves, selection }
}

/// Les mesures de la variante `numero` parmi `toutes`, dans l'ordre du fichier.
fn mesures_de(toutes: &[(usize, Mesure)], numero: usize) -> Vec<Mesure> {
    toutes.iter().filter(|(n, _)| *n == numero).map(|(_, mesure)| mesure.clone()).collect()
}

/// Le classement natif : les variantes `0` puis celles de la sélection, rangées par `classer` de leurs bilans de la
/// recherche.
fn classement_natif() -> Vec<LigneNatif> {
    let FichierDeLaRecherche { variantes, recherche: mesures_recherche, neuves: mesures_neuves, selection } =
        lire_le_fichier_de_la_recherche();
    let mut numeros = Vec::new();
    numeros.push(0usize);
    numeros.extend(selection);
    let mut lignes = Vec::new();
    for numero in numeros {
        let variante = variantes
            .iter()
            .find(|(n, _)| *n == numero)
            .map(|(_, variante)| variante.clone())
            .unwrap_or_else(|| panic!("variante {numero} : aucune ligne variante dans le fichier"));
        let recherche = mesures_de(&mesures_recherche, numero);
        let neuves = mesures_de(&mesures_neuves, numero);
        let bilan_recherche = bilan(numero, &recherche, Critere::Raideur)
            .unwrap_or_else(|| panic!("variante {numero} : aucune mesure de la recherche"));
        let bilan_neuves = bilan(numero, &neuves, Critere::Raideur)
            .unwrap_or_else(|| panic!("variante {numero} : aucune mesure neuve"));
        lignes.push(LigneNatif { numero, variante, recherche, neuves, bilan_recherche, bilan_neuves });
    }
    let bilans: Vec<Bilan> = lignes.iter().map(|ligne| ligne.bilan_recherche).collect();
    let rangs = classer(&bilans, Critere::Raideur);
    let mut rangees: Vec<Option<LigneNatif>> = lignes.into_iter().map(Some).collect();
    let rangees = rangs.into_iter().filter_map(|rang| rangees[rang].take()).collect::<Vec<LigneNatif>>();
    assert_eq!(rangees.len(), 6, "le classement natif n'a pas six lignes");
    rangees
}

/// Un champ de la pièce de la variante (`k` de 0 à 7), comme `mycelium_recherche_piece` le rend.
fn champ_de_la_piece(v: &Variante, k: u32) -> f64 {
    let (forme, pave, epaisseur) = match v.moule {
        Moule::Plein => (0, None, None),
        Moule::Colonne { x0, y0, x1, y1 } => (1, Some([x0, y0, x1, y1]), None),
        Moule::Coquille { x0, y0, x1, y1, epaisseur } => (2, Some([x0, y0, x1, y1]), Some(epaisseur)),
        Moule::Tube { x0, y0, x1, y1, epaisseur } => (3, Some([x0, y0, x1, y1]), Some(epaisseur)),
    };
    match k {
        0 => forme as f64,
        1..=4 => pave.map_or(f64::NAN, |pave| pave[k as usize - 1] as f64),
        5 => epaisseur.map_or(f64::NAN, |epaisseur| epaisseur as f64),
        6 => v.substrat,
        7 => v.gouttes.len() as f64,
        _ => f64::NAN,
    }
}

/// Un champ d'un bilan (`k` de 0 à 9), comme `mycelium_recherche_bilan` le rend.
fn champ_du_bilan(bilan: &Bilan, mesures: &[Mesure], k: u32) -> f64 {
    match k {
        0 => bilan.graines as f64,
        1 => bilan.mediane,
        2 => bilan.q1,
        3 => bilan.q3,
        4 => bilan.min,
        5 => bilan.max,
        6 => bilan.relient as f64,
        7 => bilan.refus as f64,
        8 => mesures.first().map_or(f64::NAN, |mesure| mesure.graine as f64),
        9 => mesures.last().map_or(f64::NAN, |mesure| mesure.graine as f64),
        _ => f64::NAN,
    }
}

/// Les raideurs des mesures neuves d'une ligne, par `Critere::Raideur::valeur`.
fn raideurs_neuves(ligne: &LigneNatif) -> Vec<f64> {
    ligne.neuves.iter().map(|mesure| Critere::Raideur.valeur(mesure)).collect()
}

/// La ligne du classement dont la variante est celle de la scène `numero`, ou `u32::MAX`.
fn ligne_de_la_scene(classement: &[LigneNatif], numero: u32) -> u32 {
    let Some(fichier) = SCENES.get(numero as usize) else {
        return u32::MAX;
    };
    let texte = lire_fichier(&format!("scenarios/{fichier}"));
    let Ok(variante) = lire(&texte) else {
        return u32::MAX;
    };
    classement.iter().position(|ligne| ligne.variante == variante).map_or(u32::MAX, en_u32)
}

/// La suite de l'étape 33 lue par `recherche-wasm.mjs`, calculée en natif sans `vitrine_recherche` ni
/// `vitrine_colonie3d`.
fn suite_native() -> String {
    let mut lignes: Vec<String> = Vec::new();
    let classement = classement_natif();
    let n = classement.len();

    lignes.push(format!("lignes={n}"));
    for (i, ligne) in classement.iter().enumerate() {
        let mut champs = vec![ligne.numero.to_string()];
        for k in 0..8 {
            champs.push(bits(champ_de_la_piece(&ligne.variante, k)));
        }
        for k in 0..10 {
            champs.push(bits(champ_du_bilan(&ligne.bilan_recherche, &ligne.recherche, k)));
        }
        for k in 0..10 {
            champs.push(bits(champ_du_bilan(&ligne.bilan_neuves, &ligne.neuves, k)));
        }
        lignes.push(format!("ligne_{i}={}", champs.join(",")));
    }

    let mut superiorites = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let a = &classement[i];
            let b = &classement[j];
            let valeur = superiorite(&raideurs_neuves(a), &raideurs_neuves(b), Critere::Raideur.sens());
            superiorites.push(bits(valeur));
        }
    }
    lignes.push(format!("superiorites={}", superiorites.join(",")));

    let mut scenes = Vec::new();
    for numero in 0..=12u32 {
        scenes.push(ligne_de_la_scene(&classement, numero).to_string());
    }
    scenes.push(u32::MAX.to_string());
    lignes.push(format!("scenes={}", scenes.join(",")));

    let mut bords = vec![u32::MAX.to_string(), u32::MAX.to_string()];
    for _ in 0..7 {
        bords.push(bits(f64::NAN));
    }
    lignes.push(format!("bords={}", bords.join(",")));

    lignes.push("choix=1,0,0".to_string());

    let texte = lire_fichier("scenarios/colonie-piece-77.txt");
    let variante = lire(&texte).unwrap_or_else(|erreur| panic!("scenarios/colonie-piece-77.txt : {erreur:?}"));
    for graine in [1u64, 101] {
        let mut c = colonie(&variante, graine).unwrap_or_else(|erreur| panic!("graine {graine} : {erreur:?}"));
        let plaques = Plaques { profondeur: c.scenario().profondeur, epaisseur: 1 };
        let mut contact = 0u32;
        let mut bas = false;
        let mut haut = false;
        for pas in 1..=100u32 {
            c.avancer();
            if contact == 0 {
                for segment in c.segments() {
                    for z in [segment.z0, segment.z1] {
                        match plaques.plaque(z) {
                            Plaque::Bas => bas = true,
                            Plaque::Haut => haut = true,
                            Plaque::Aucune => {}
                        }
                    }
                }
                if bas && haut {
                    contact = pas;
                }
            }
        }
        lignes.push(format!("contact_{graine}={contact}"));
        let densite = Cavite3d::de(&c).densite(c.segments()).unwrap_or(f64::NAN);
        lignes.push(format!("etat_{graine}={},{},{},{}", c.temps(), c.segments().len(), bits(densite), c.empreinte()));
        let resultat = ecraser(&c, HYPHE, 1, 1.0);
        let code = code_du_resultat(&resultat);
        let valeurs = [
            code.to_string(),
            code.to_string(),
            bits(raideur_du_resultat(&resultat)),
            noeuds_du_resultat(&resultat).to_string(),
            poutres_du_resultat(&resultat).to_string(),
            tenus_du_resultat(&resultat).to_string(),
            pousses_du_resultat(&resultat).to_string(),
            ponts_du_resultat(&resultat).to_string(),
            termes_du_resultat(&resultat).to_string(),
            bits(effort_max_du_resultat(&resultat)),
        ];
        lignes.push(format!("essai_{graine}={}", valeurs.join(",")));
    }

    lignes.join("\n") + "\n"
}

/// 2. Le module, chargé par Node (`tests/etape_33/recherche-wasm.mjs`), écrit la suite de l'étape 33, égale, chaîne
///    pour chaîne, à celle que calcule le code natif sans passer par `vitrine_recherche` ni `vitrine_colonie3d`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn node_donne_les_memes_lignes_que_le_calcul_natif() {
    let native = suite_native();

    // Figé avant Node : le premier contact de la graine 1, et la ligne des scènes.
    assert!(native.contains("\ncontact_1=37\n"), "contact_1 : la suite native ne contient pas « \\ncontact_1=37\\n »");
    let mut attendus = vec!["4294967295".to_string(); 13];
    attendus[9] = "5".to_string();
    attendus[10] = "4".to_string();
    attendus.push("4294967295".to_string());
    let ligne_scenes = format!("\nscenes={}\n", attendus.join(","));
    assert!(native.contains(&ligne_scenes), "scenes : la suite native ne contient pas « {} »", ligne_scenes.trim());

    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let sortie = sortie_du_script("recherche-wasm.mjs", &[&module]);
    comparer_les_suites(&sortie, &native, "recherche-wasm.mjs");
}

// ---------------------------------------------------------------------------------------------------------------
// Le fil de l'essai sur les deux pièces.
// ---------------------------------------------------------------------------------------------------------------

/// Le fichier du scénario d'une scène : la 10, la pièce choisie ; la 9, la pièce ordinaire.
fn fichier_de_la_scene(scene: u32) -> &'static str {
    match scene {
        10 => "scenarios/colonie-piece-77.txt",
        9 => "scenarios/colonie-piece.txt",
        _ => panic!("scène {scene} : aucune pièce pour le fil"),
    }
}

/// La suite du fil, calculée en natif sans passer par le pont.
fn suite_du_fil_native() -> String {
    let mut lignes: Vec<String> = Vec::new();
    for graine in [1u64, 102] {
        for scene in [10u32, 9] {
            let texte = lire_fichier(fichier_de_la_scene(scene));
            let variante =
                lire(&texte).unwrap_or_else(|erreur| panic!("scène {scene} : le fichier ne se lit pas : {erreur:?}"));
            let mut c = colonie(&variante, graine)
                .unwrap_or_else(|erreur| panic!("scène {scene}, graine {graine} : {erreur:?}"));
            c.avancer_n(100);
            let resultat = ecraser(&c, HYPHE, 1, 1.0);
            let essai = match &resultat {
                Ok(essai) => essai,
                Err(erreur) => panic!("scène {scene}, graine {graine} : ecraser rend {erreur:?}"),
            };
            let solution = essai.poussee.solution.as_ref();
            let issue = if solution.is_some() { 1u32 } else { 2 };
            let raideur = essai.poussee.raideur;
            let densite = Cavite3d::de(&c).densite(c.segments()).unwrap_or(f64::NAN);
            let termes = solution.map_or(0, |solution| en_u32(solution.statistiques.termes_de_l));
            let effort_max = solution.map_or(f64::NAN, |solution| {
                solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
            });
            let valeurs = [
                issue.to_string(),
                bits(raideur),
                bits(en_newtons_par_metre(raideur)),
                bits(densite),
                en_u32(essai.poussee.tenus).to_string(),
                en_u32(essai.poussee.pousses).to_string(),
                en_u32(essai.graphe.ponts()).to_string(),
                termes.to_string(),
                bits(effort_max),
                bits(1.0),
                en_u32(essai.graphe.noeuds.len()).to_string(),
                en_u32(essai.graphe.poutres.len()).to_string(),
            ];
            lignes.push(format!("fil_{scene}_{graine}={}", valeurs.join(",")));
        }
    }
    lignes.push("messages=4".to_string());
    lignes.join("\n") + "\n"
}

/// 3. Le fil de l'essai (`tests/etape_33/fil-wasm.mjs`, posé par Lydite), exécuté par Node sur le module et sur
///    `docs/ecrasement.js`, écrit pour les graines 1 et 102, la pièce choisie (scène 10) puis la pièce ordinaire
///    (scène 9), les nombres du calcul natif, puis les quatre messages.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn le_fil_ecrase_les_deux_pieces_comme_le_calcul_natif() {
    let native = suite_du_fil_native();

    // Figé avant Node : les raideurs des quatre cas, au bit près.
    let attendu = format!("fil_10_1=1,{},", bits(35.60454195932718));
    assert!(native.contains(&attendu), "fil_10_1 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_9_1=1,{},", bits(8.288874017047489));
    assert!(native.contains(&attendu), "fil_9_1 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_10_102=1,{},", bits(64.3394691121272));
    assert!(native.contains(&attendu), "fil_10_102 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_9_102=2,{},", bits(0.0));
    assert!(native.contains(&attendu), "fil_9_102 : la suite native ne contient pas « {attendu} »");

    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let fil = racine().join("docs").join("ecrasement.js");
    let sortie = sortie_du_script("fil-wasm.mjs", &[&module, &fil]);
    comparer_les_suites(&sortie, &native, "fil-wasm.mjs");
}
