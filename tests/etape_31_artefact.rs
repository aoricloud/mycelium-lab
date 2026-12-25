//! Tests d'acceptation de l'étape 31 : la pièce écrasée et le nuage de la pièce, dans `docs/mycelium.wasm`.
//!
//! Comme aux étapes 4, 8, 11, 16, 18, 21, 25 et 28, la CI n'a pas la cible WebAssembly : le module est construit à la
//! main puis commité, et la preuve qu'il est bon est qu'il tourne, sous Node, et donne la même chose que le code natif.
//!
//! 1. la forme du module : il n'importe rien, toute exportation de fonction commence par `mycelium` (seule `memory` n'est
//!    pas une fonction), et les 27 fonctions nouvelles sont exportées avec leur signature (`i32` = `0x7F`, `f64` =
//!    `0x7C`) ;
//! 2. la suite de l'étape 31, lue par `tests/etape_31/piece-wasm.mjs` sous Node, est chaîne pour chaîne celle que calcule
//!    le code natif **sans passer par `vitrine_colonie3d.rs`** : la colonie par `Colonie3d::nouvelle` et `avancer_n`, la
//!    densité par `Cavite3d::densite`, les plaques par `Plaques::plaque`, l'essai par `ecraser`, et le nuage par une
//!    lecture du fichier `references/nuage-piece.txt` faite ici ;
//! 3. le fil de l'essai (`tests/etape_31/fil-wasm.mjs`, posé par Lydite) exécute le texte de `docs/ecrasement.js` et
//!    rend, au pas 10 et au pas 100, les nombres du calcul natif, avec les quatre tampons transférés et les deux erreurs.
//!
//! Ils n'emploient, parmi les fonctions de `f64`, que `+ - * /`, `abs`, `max`, `min`, `to_bits` et `to_le_bytes`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{Ecrasement, ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser, en_newtons_par_metre};
use mycelium_lab::empreinte;
use mycelium_lab::nuage::{Droite, ajuster};
use mycelium_lab::nuage3d::Cavite3d;

// ---------------------------------------------------------------------------------------------------------------
// Un petit lecteur du format binaire WebAssembly : les sections de types, d'importations, de fonctions et
// d'exportations (le même que celui de `etape_28_artefact.rs`).
// ---------------------------------------------------------------------------------------------------------------

/// Le type de valeur WebAssembly `f64`.
const F64: u8 = 0x7C;
/// Le type de valeur WebAssembly `i32`.
const I32: u8 = 0x7F;

/// Les 27 fonctions nouvelles que le module doit exporter, avec leurs paramètres et leurs résultats.
const FONCTIONS: [(&str, &[u8], &[u8]); 27] = [
    ("mycelium_colonie_densite", &[], &[F64]),
    ("mycelium_colonie_raideur", &[], &[F64]),
    ("mycelium_colonie_raideur_newtons_par_metre", &[], &[F64]),
    ("mycelium_colonie_piece_delta", &[], &[F64]),
    ("mycelium_colonie_piece_effort_max", &[], &[F64]),
    ("mycelium_nuage_facteur_des_ponts", &[], &[F64]),
    ("mycelium_colonie_plaques_touchees", &[], &[I32]),
    ("mycelium_colonie_ecraser", &[], &[I32]),
    ("mycelium_colonie_issue", &[], &[I32]),
    ("mycelium_colonie_piece_epaisseur", &[], &[I32]),
    ("mycelium_colonie_piece_noeuds", &[], &[I32]),
    ("mycelium_colonie_piece_poutres", &[], &[I32]),
    ("mycelium_colonie_piece_tenus", &[], &[I32]),
    ("mycelium_colonie_piece_pousses", &[], &[I32]),
    ("mycelium_colonie_piece_ponts", &[], &[I32]),
    ("mycelium_colonie_piece_termes", &[], &[I32]),
    ("mycelium_nuage_colonies", &[], &[I32]),
    ("mycelium_nuage_points", &[], &[I32]),
    ("mycelium_nuage_ecartees", &[], &[I32]),
    ("mycelium_colonie_piece_noeud", &[I32, I32], &[F64]),
    ("mycelium_colonie_piece_deplacement", &[I32, I32], &[F64]),
    ("mycelium_nuage_point", &[I32, I32], &[F64]),
    ("mycelium_nuage_ecartee", &[I32, I32], &[F64]),
    ("mycelium_colonie_piece_plaque", &[I32], &[I32]),
    ("mycelium_colonie_piece_bout", &[I32, I32], &[I32]),
    ("mycelium_colonie_piece_effort", &[I32], &[F64]),
    ("mycelium_nuage_droite", &[I32], &[F64]),
];

/// La graine de la pièce.
const GRAINE: u64 = 1;

fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn chemin_module() -> PathBuf {
    racine().join("docs").join("mycelium.wasm")
}

/// Le chemin d'un script de `tests/etape_31/` : `piece-wasm.mjs` ou `fil-wasm.mjs`.
fn chemin_script(nom: &str) -> PathBuf {
    racine().join("tests").join("etape_31").join(nom)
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

/// Vérifie la forme des exportations : chaque fonction attendue est exportée, toute autre fonction exportée porte un
/// nom qui commence par `mycelium`, un nom n'est exporté qu'une fois, et hors des fonctions seule `memory` est
/// exportée.
fn verifier_les_exportations(module: &Module, attendues: &BTreeSet<&str>) {
    let fonctions: BTreeSet<&str> =
        module.exportations.iter().filter(|e| e.genre == 0).map(|e| e.nom.as_str()).collect();
    for nom in attendues {
        assert!(fonctions.contains(nom), "la fonction {nom} n'est pas exportée");
    }
    for nom in fonctions.difference(attendues) {
        assert!(nom.starts_with("mycelium"), "fonction exportée inattendue : « {nom} » ne commence pas par mycelium");
    }

    let noms: Vec<&str> = module.exportations.iter().map(|e| e.nom.as_str()).collect();
    let uniques: BTreeSet<&str> = noms.iter().copied().collect();
    assert_eq!(uniques.len(), noms.len(), "un nom est exporté deux fois");

    let autres: Vec<(&str, u8)> =
        module.exportations.iter().filter(|e| e.genre != 0).map(|e| (e.nom.as_str(), e.genre)).collect();
    for (nom, genre) in &autres {
        assert!((*nom, *genre) == ("memory", 2), "exportation inattendue : « {nom} » (genre {genre})");
    }
    assert_eq!(module.exportations.len(), fonctions.len() + autres.len());
}

/// 1. Le module n'importe rien ; les 27 fonctions nouvelles sont exportées avec leur signature ; toute autre fonction
///    exportée porte un nom qui commence par `mycelium`, un nom n'est exporté qu'une fois, et la mémoire `memory` est la
///    seule exportation qui ne soit pas une fonction.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_module_exporte_la_piece_et_le_nuage_avec_leurs_signatures() {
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

/// Lance un script de `tests/etape_31/` avec ses arguments et rend sa sortie standard, en exigeant qu'il réussisse.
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

// ---------------------------------------------------------------------------------------------------------------
// Le calcul natif, sans passer par `vitrine_colonie3d.rs`.
// ---------------------------------------------------------------------------------------------------------------

/// Le chemin de la scène de la pièce, lu sur le disque (jamais par `include_str!`).
fn chemin_scene() -> PathBuf {
    racine().join("scenarios").join("colonie-piece.txt")
}

/// La scène de la pièce, lue sur le disque.
fn scenario_de_la_piece() -> mycelium_lab::colonie3d::ScenarioColonie3d {
    let chemin = chemin_scene();
    let texte =
        std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()));
    lire_scenario_colonie3d(&texte).unwrap_or_else(|erreur| panic!("{} : scénario refusé {erreur:?}", chemin.display()))
}

/// La colonie de la scène de la pièce, à la graine donnée, au temps 0.
fn colonie_de_la_piece(graine: u64) -> Colonie3d {
    Colonie3d::nouvelle(&scenario_de_la_piece(), graine).expect("la colonie de la pièce se construit")
}

/// La colonie de la scène de la pièce, jouée `pas` pas.
fn colonie_de_la_piece_apres(graine: u64, pas: u32) -> Colonie3d {
    let mut colonie = colonie_de_la_piece(graine);
    colonie.avancer_n(pas);
    colonie
}

/// Un `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse (la règle du pont).
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Les seize chiffres hexadécimaux minuscules du motif de bits d'un `f64`.
fn bits(valeur: f64) -> String {
    format!("{:016x}", valeur.to_bits())
}

/// La densité d'une colonie, par [`Cavite3d::densite`].
fn densite_d_une_colonie(colonie: &Colonie3d) -> f64 {
    Cavite3d::de(colonie).densite(colonie.segments()).unwrap_or(f64::NAN)
}

/// Les plaques touchées par les bouts des filaments, comme l'essai les lit : 1 pour le bas, 2 pour le haut, 3 pour les
/// deux, 0 pour aucune.
fn plaques_touchees_d_une_colonie(colonie: &Colonie3d) -> u32 {
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: 1 };
    if plaques.verifier().is_err() {
        return 0;
    }
    let mut touchees = 0;
    for segment in colonie.segments() {
        for z in [segment.z0, segment.z1] {
            touchees |= match plaques.plaque(z) {
                Plaque::Bas => 1,
                Plaque::Haut => 2,
                Plaque::Aucune => 0,
            };
        }
        if touchees == 3 {
            break;
        }
    }
    touchees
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

/// L'essai gardé, s'il a abouti (issue 1 ou 2).
fn essai_abouti(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> Option<&Ecrasement> {
    piece.as_ref().and_then(|resultat| resultat.as_ref().ok())
}

/// Le code d'issue de l'essai gardé, ou 0 s'il n'y en a pas.
fn code_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    piece.as_ref().map_or(0, code_du_resultat)
}

/// La raideur de l'essai gardé, ou `NaN`.
fn raideur_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> f64 {
    essai_abouti(piece).map_or(f64::NAN, |essai| essai.poussee.raideur)
}

/// La raideur en newtons par mètre de l'essai gardé, ou `NaN`.
fn newtons_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> f64 {
    essai_abouti(piece).map_or(f64::NAN, |essai| en_newtons_par_metre(essai.poussee.raideur))
}

/// Le nombre de nœuds du réseau élagué, ou 0.
fn noeuds_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    essai_abouti(piece).map_or(0, |essai| en_u32(essai.graphe.noeuds.len()))
}

/// Le nombre de poutres du réseau élagué, ou 0.
fn poutres_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    essai_abouti(piece).map_or(0, |essai| en_u32(essai.graphe.poutres.len()))
}

/// Le nombre de nœuds tenus, ou 0.
fn tenus_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    essai_abouti(piece).map_or(0, |essai| en_u32(essai.poussee.tenus))
}

/// Le nombre de nœuds poussés, ou 0.
fn pousses_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    essai_abouti(piece).map_or(0, |essai| en_u32(essai.poussee.pousses))
}

/// Le nombre de ponts du réseau élagué, ou 0.
fn ponts_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    essai_abouti(piece).map_or(0, |essai| en_u32(essai.graphe.ponts()))
}

/// La taille du calcul de l'essai gardé, ou 0.
fn termes_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    piece.as_ref().map_or(0, |resultat| match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(0, |solution| en_u32(solution.statistiques.termes_de_l)),
        Err(ErreurReseau3d::TropGrand { termes_de_l }) => en_u32(*termes_de_l),
        Err(_) => 0,
    })
}

/// Une coordonnée du nœud `i`, ou `NaN`.
fn noeud_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, i: u32, k: u32) -> f64 {
    let Some(noeud) = essai_abouti(piece).and_then(|essai| essai.graphe.noeuds.get(i as usize)) else {
        return f64::NAN;
    };
    match k {
        0 => noeud.x,
        1 => noeud.y,
        2 => noeud.z,
        _ => f64::NAN,
    }
}

/// La plaque du nœud `i`, ou `u32::MAX`.
fn plaque_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, i: u32) -> u32 {
    match essai_abouti(piece).and_then(|essai| essai.graphe.plaques.get(i as usize)) {
        Some(Plaque::Aucune) => 0,
        Some(Plaque::Bas) => 1,
        Some(Plaque::Haut) => 2,
        None => u32::MAX,
    }
}

/// Un déplacement du nœud `i`, ou `NaN`.
fn deplacement_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, i: u32, k: u32) -> f64 {
    let Some(essai) = essai_abouti(piece) else {
        return f64::NAN;
    };
    let Some(solution) = essai.poussee.solution.as_ref() else {
        return f64::NAN;
    };
    if (i as usize) >= essai.graphe.noeuds.len() || k >= 6 {
        return f64::NAN;
    }
    solution.deplacements.get(6 * i as usize + k as usize).copied().unwrap_or(f64::NAN)
}

/// Un bout de la poutre `i`, ou `u32::MAX`.
fn bout_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, i: u32, k: u32) -> u32 {
    let Some(poutre) = essai_abouti(piece).and_then(|essai| essai.graphe.poutres.get(i as usize)) else {
        return u32::MAX;
    };
    match k {
        0 => en_u32(poutre.a),
        1 => en_u32(poutre.b),
        _ => u32::MAX,
    }
}

/// L'effort normal de la poutre `i`, ou `NaN`.
fn effort_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, i: u32) -> f64 {
    essai_abouti(piece)
        .and_then(|essai| essai.poussee.solution.as_ref())
        .and_then(|solution| solution.efforts.get(i as usize))
        .map_or(f64::NAN, |efforts| efforts.normal)
}

/// Le plus grand `|N|` des poutres, ou `NaN`.
fn effort_max_de(piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> f64 {
    essai_abouti(piece).and_then(|essai| essai.poussee.solution.as_ref()).map_or(f64::NAN, |solution| {
        solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
    })
}

/// Fait l'essai sur la colonie (si elle existe), le garde, et rend son code d'issue.
fn ecraser_et_garder(colonie: Option<&Colonie3d>, piece: &mut Option<Result<Ecrasement, ErreurReseau3d>>) -> u32 {
    *piece = None;
    let Some(colonie) = colonie else {
        return 0;
    };
    let resultat = ecraser(colonie, HYPHE, 1, 1.0);
    let code = code_du_resultat(&resultat);
    *piece = Some(resultat);
    code
}

/// Avance la colonie de `n` pas ; un pas oublie l'essai gardé.
fn avancer(colonie: &mut Option<Colonie3d>, piece: &mut Option<Result<Ecrasement, ErreurReseau3d>>, n: u32) {
    let Some(colonie) = colonie.as_mut() else {
        return;
    };
    if n > 0 {
        *piece = None;
    }
    colonie.avancer_n(n);
}

/// Le choix d'une scène : 1 pour 0 à 10 (le choix est retenu), 0 sinon.
fn choisir(choix: &mut usize, numero: u32) -> u32 {
    if (numero as usize) < 11 {
        *choix = numero as usize;
        1
    } else {
        0
    }
}

/// Les seize lectures de la pièce gardée, dans l'ordre de la suite.
fn lectures_natives(colonie: &Option<Colonie3d>, piece: &Option<Result<Ecrasement, ErreurReseau3d>>) -> Vec<String> {
    vec![
        code_de(piece).to_string(),
        bits(raideur_de(piece)),
        bits(newtons_de(piece)),
        noeuds_de(piece).to_string(),
        poutres_de(piece).to_string(),
        plaque_de(piece, 0).to_string(),
        bout_de(piece, 0, 0).to_string(),
        bits(deplacement_de(piece, 0, 0)),
        bits(effort_de(piece, 0)),
        bits(effort_max_de(piece)),
        tenus_de(piece).to_string(),
        pousses_de(piece).to_string(),
        ponts_de(piece).to_string(),
        termes_de(piece).to_string(),
        bits(colonie.as_ref().map_or(f64::NAN, densite_d_une_colonie)),
        colonie.as_ref().map_or(0, plaques_touchees_d_une_colonie).to_string(),
    ]
}

/// La ligne d'état d'une colonie : temps, durée, dimensions, segments, plaques touchées, densité et empreinte.
fn ligne_etat(colonie: &Colonie3d) -> String {
    let scenario = colonie.scenario();
    let temps = colonie.temps();
    let valeurs = [
        temps.to_string(),
        colonie.duree().to_string(),
        scenario.largeur.to_string(),
        scenario.hauteur.to_string(),
        scenario.profondeur.to_string(),
        colonie.segments().len().to_string(),
        plaques_touchees_d_une_colonie(colonie).to_string(),
        bits(densite_d_une_colonie(colonie)),
        colonie.empreinte(),
    ];
    format!("etat_{temps}={}", valeurs.join(","))
}

/// Le SHA-256 des nœuds de l'essai : `x, y, z`, la plaque, puis les six déplacements.
fn sha_des_noeuds(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, n: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..n {
        for k in 0..3 {
            octets.extend_from_slice(&noeud_de(piece, i, k).to_le_bytes());
        }
        octets.extend_from_slice(&plaque_de(piece, i).to_le_bytes());
        for k in 0..6 {
            octets.extend_from_slice(&deplacement_de(piece, i, k).to_le_bytes());
        }
    }
    empreinte::sha256_hex(&octets)
}

/// Le SHA-256 des poutres de l'essai : les deux bouts, puis l'effort normal.
fn sha_des_poutres(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, p: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..p {
        octets.extend_from_slice(&bout_de(piece, i, 0).to_le_bytes());
        octets.extend_from_slice(&bout_de(piece, i, 1).to_le_bytes());
        octets.extend_from_slice(&effort_de(piece, i).to_le_bytes());
    }
    empreinte::sha256_hex(&octets)
}

/// La ligne de l'essai : il est fait ici, puis toutes ses lectures sont prises.
fn ligne_essai(piece: &mut Option<Result<Ecrasement, ErreurReseau3d>>, colonie: &Colonie3d) -> String {
    let code = ecraser_et_garder(Some(colonie), piece);
    let noeuds = noeuds_de(piece);
    let poutres = poutres_de(piece);
    let valeurs = [
        code.to_string(),
        code_de(piece).to_string(),
        bits(raideur_de(piece)),
        bits(newtons_de(piece)),
        noeuds.to_string(),
        poutres.to_string(),
        tenus_de(piece).to_string(),
        pousses_de(piece).to_string(),
        ponts_de(piece).to_string(),
        termes_de(piece).to_string(),
        bits(effort_max_de(piece)),
        "1".to_string(),
        bits(1.0),
        sha_des_noeuds(piece, noeuds),
        sha_des_poutres(piece, poutres),
    ];
    format!("essai_{}={}", colonie.temps(), valeurs.join(","))
}

/// La ligne des huit lectures au bord de l'essai gardé.
fn ligne_bords(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, temps: u32) -> String {
    let noeuds = noeuds_de(piece);
    let poutres = poutres_de(piece);
    let valeurs = [
        bits(noeud_de(piece, noeuds, 0)),
        bits(noeud_de(piece, 0, 3)),
        plaque_de(piece, noeuds).to_string(),
        bits(deplacement_de(piece, noeuds, 0)),
        bits(deplacement_de(piece, 0, 6)),
        bout_de(piece, poutres, 0).to_string(),
        bout_de(piece, 0, 2).to_string(),
        bits(effort_de(piece, poutres)),
    ];
    format!("bords_{temps}={}", valeurs.join(","))
}

// ---------------------------------------------------------------------------------------------------------------
// Le nuage de la pièce, lu sur le disque et recalculé ici (droite et médiane écrites à part).
// ---------------------------------------------------------------------------------------------------------------

/// Un point du nuage, ses six champs tels que le module les rend.
struct PointNatif {
    graine: f64,
    pas: f64,
    densite: f64,
    raideur: f64,
    noeuds: f64,
    sans_ponts: f64,
}

/// Une colonie écartée, ses trois champs tels que le module les rend.
struct EcarteeNatif {
    graine: f64,
    pas: f64,
    issue: f64,
}

/// Le nuage de la pièce, ses points, ses écartées, sa droite et son facteur des ponts.
struct NuageNatif {
    points: Vec<PointNatif>,
    ecartees: Vec<EcarteeNatif>,
    droite: Option<Droite>,
    facteur_des_ponts: f64,
}

/// Le chemin du nuage de la pièce.
fn chemin_nuage() -> PathBuf {
    racine().join("references").join("nuage-piece.txt")
}

/// Lit `references/nuage-piece.txt` sur le disque, ajuste la droite des points et calcule la médiane des rapports.
fn lire_nuage_natif() -> NuageNatif {
    let chemin = chemin_nuage();
    let texte =
        std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} se lit : {erreur}", chemin.display()));
    let mut points: Vec<PointNatif> = Vec::new();
    let mut ecartees: Vec<EcarteeNatif> = Vec::new();
    for (rang, brute) in texte.lines().enumerate() {
        let numero = rang + 1;
        let ligne = brute.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let champs: Vec<&str> = ligne.split_whitespace().collect();
        let (mot, reste) = champs.split_first().unwrap_or_else(|| panic!("{numero} : ligne vide après trim"));
        match (*mot, reste) {
            ("point", [graine, pas, densite, raideur, noeuds, sans_ponts]) => {
                let graine: u64 = graine.parse().unwrap_or_else(|_| panic!("{numero} : graine illisible"));
                let pas: u32 = pas.parse().unwrap_or_else(|_| panic!("{numero} : pas illisible"));
                let densite: f64 = densite.parse().unwrap_or_else(|_| panic!("{numero} : densité illisible"));
                let raideur: f64 = raideur.parse().unwrap_or_else(|_| panic!("{numero} : raideur illisible"));
                let noeuds: usize = noeuds.parse().unwrap_or_else(|_| panic!("{numero} : nœuds illisibles"));
                let sans_ponts = if *sans_ponts == "-" {
                    f64::NAN
                } else {
                    sans_ponts.parse().unwrap_or_else(|_| panic!("{numero} : raideur sans les ponts illisible"))
                };
                // La même exigence que le pont : une densité et une raideur finies, strictement positives.
                assert!(densite.is_finite() && densite > 0.0, "{numero} : densité {densite} non finie ou non positive");
                assert!(raideur.is_finite() && raideur > 0.0, "{numero} : raideur {raideur} non finie ou non positive");
                points.push(PointNatif {
                    graine: graine as f64,
                    pas: f64::from(pas),
                    densite,
                    raideur,
                    noeuds: noeuds as f64,
                    sans_ponts,
                });
            }
            ("ecartee", [graine, pas, issue]) => {
                let graine: u64 = graine.parse().unwrap_or_else(|_| panic!("{numero} : graine illisible"));
                let pas: u32 = pas.parse().unwrap_or_else(|_| panic!("{numero} : pas illisible"));
                let issue: u32 = issue.parse().unwrap_or_else(|_| panic!("{numero} : issue illisible"));
                // La même exigence que le pont : une issue écartée vaut 2, 3, 4 ou 5.
                assert!((2..=5).contains(&issue), "{numero} : issue écartée {issue} hors de 2 à 5");
                ecartees.push(EcarteeNatif { graine: graine as f64, pas: f64::from(pas), issue: f64::from(issue) });
            }
            _ => panic!("{numero} : ligne « {ligne} » inconnue"),
        }
    }
    // Un fichier vidé ne passerait pas sans rien vérifier : ses quarante colonies doivent être là. Depuis l'étape 36, aucune
    // n'est écartée.
    assert!(!points.is_empty(), "le nuage n'a aucun point");
    assert_eq!(points.len() + ecartees.len(), 40, "le nuage n'a pas ses quarante colonies");

    let paires: Vec<(f64, f64)> = points.iter().map(|point| (point.densite, point.raideur)).collect();
    let droite = ajuster(&paires).ok();
    let mut rapports: Vec<f64> = points
        .iter()
        .filter(|point| point.sans_ponts.is_finite() && point.sans_ponts > 0.0)
        .map(|point| point.raideur / point.sans_ponts)
        .collect();
    rapports.sort_by(f64::total_cmp);
    let n = rapports.len();
    let facteur_des_ponts = match n {
        0 => f64::NAN,
        _ if n % 2 == 1 => rapports[n / 2],
        _ => (rapports[n / 2 - 1] + rapports[n / 2]) / 2.0,
    };
    NuageNatif { points, ecartees, droite, facteur_des_ponts }
}

/// Un champ du point `i`, ou `NaN`.
fn point_du_nuage(nuage: &NuageNatif, i: u32, k: u32) -> f64 {
    let Some(point) = nuage.points.get(i as usize) else {
        return f64::NAN;
    };
    match k {
        0 => point.graine,
        1 => point.pas,
        2 => point.densite,
        3 => point.raideur,
        4 => point.noeuds,
        5 => point.sans_ponts,
        _ => f64::NAN,
    }
}

/// Un champ de l'écartée `i`, ou `NaN`.
fn ecartee_du_nuage(nuage: &NuageNatif, i: u32, k: u32) -> f64 {
    let Some(ecartee) = nuage.ecartees.get(i as usize) else {
        return f64::NAN;
    };
    match k {
        0 => ecartee.graine,
        1 => ecartee.pas,
        2 => ecartee.issue,
        _ => f64::NAN,
    }
}

/// Un champ de la droite, ou `NaN`.
fn valeur_de_la_droite(droite: Option<&Droite>, k: u32) -> f64 {
    let Some(droite) = droite else {
        return f64::NAN;
    };
    match k {
        0 => droite.pente,
        1 => droite.ordonnee,
        2 => droite.r2,
        3 => droite.points as f64,
        _ => f64::NAN,
    }
}

/// Le SHA-256 des six champs de chaque point, dans l'ordre du fichier.
fn sha_des_points(nuage: &NuageNatif) -> String {
    let mut octets = Vec::new();
    for point in &nuage.points {
        for valeur in [point.graine, point.pas, point.densite, point.raideur, point.noeuds, point.sans_ponts] {
            octets.extend_from_slice(&valeur.to_le_bytes());
        }
    }
    empreinte::sha256_hex(&octets)
}

/// Le SHA-256 des trois champs de chaque écartée, dans l'ordre du fichier.
fn sha_des_ecartees(nuage: &NuageNatif) -> String {
    let mut octets = Vec::new();
    for ecartee in &nuage.ecartees {
        for valeur in [ecartee.graine, ecartee.pas, ecartee.issue] {
            octets.extend_from_slice(&valeur.to_le_bytes());
        }
    }
    empreinte::sha256_hex(&octets)
}

/// La suite de l'étape 31, calculée en natif sans passer par le pont.
fn suite_native() -> String {
    let mut lignes: Vec<String> = Vec::new();
    let mut colonie: Option<Colonie3d> = None;
    let mut piece: Option<Result<Ecrasement, ErreurReseau3d>> = None;
    let mut choix: usize = 0;

    // 1. Avant tout démarrage, puis l'essai (qui ne fait rien et rend 0).
    let releves = lectures_natives(&colonie, &piece);
    let ecrase = ecraser_et_garder(colonie.as_ref(), &mut piece);
    lignes.push(format!("avant={},{}", releves.join(","), ecrase));

    // 2. Les deux numéros refusés rendent 0 sans rien changer, puis 9 est accepté.
    let avant_choix = lectures_natives(&colonie, &piece);
    let mut rendus = Vec::new();
    for numero in [11u32, u32::MAX] {
        let rendu = choisir(&mut choix, numero);
        assert_eq!(rendu, 0, "le choix {numero} est accepté");
        assert_eq!(lectures_natives(&colonie, &piece), avant_choix, "choisir({numero}) a changé l'état");
        rendus.push(rendu);
    }
    rendus.push(choisir(&mut choix, 9));
    assert_eq!(choix, 9, "la scène 9 est choisie");
    lignes.push(format!("choix={}", rendus.iter().map(|rendu| rendu.to_string()).collect::<Vec<_>>().join(",")));

    // 3. La scène 9, graine 1, par morceaux : 10, 55, 1 puis 34 pas.
    colonie = Some(colonie_de_la_piece(GRAINE));
    piece = None;
    let demarree = colonie.as_ref().expect("colonie démarrée");
    lignes.push(ligne_etat(demarree));
    avancer(&mut colonie, &mut piece, 10);
    lignes.push(ligne_etat(colonie.as_ref().expect("colonie")));
    lignes.push(ligne_essai(&mut piece, colonie.as_ref().expect("colonie")));
    lignes.push(ligne_bords(&piece, 10));
    avancer(&mut colonie, &mut piece, 55);
    lignes.push(ligne_etat(colonie.as_ref().expect("colonie")));
    avancer(&mut colonie, &mut piece, 1);
    lignes.push(ligne_etat(colonie.as_ref().expect("colonie")));
    avancer(&mut colonie, &mut piece, 34);
    lignes.push(ligne_etat(colonie.as_ref().expect("colonie")));
    lignes.push(ligne_essai(&mut piece, colonie.as_ref().expect("colonie")));
    lignes.push(ligne_bords(&piece, 100));

    // 4. `avancer(0)` ne touche pas à l'essai gardé ; `avancer(1)` l'oublie.
    avancer(&mut colonie, &mut piece, 0);
    let issue_apres_zero = code_de(&piece);
    avancer(&mut colonie, &mut piece, 1);
    let issue_apres_un = code_de(&piece);
    lignes.push(format!("garde={},{},{}", issue_apres_zero, issue_apres_un, bits(raideur_de(&piece))));

    // 5. Au pas 101 : l'essai aboutit, `choisir(9)` ne le touche pas, `demarrer(1)` l'oublie.
    let ecrase = ecraser_et_garder(colonie.as_ref(), &mut piece);
    let rendu = choisir(&mut choix, 9);
    assert_eq!(rendu, 1, "la scène 9 est acceptée");
    let issue = code_de(&piece);
    colonie = Some(colonie_de_la_piece(GRAINE));
    assert_eq!(colonie.as_ref().expect("colonie redémarrée").temps(), 0, "demarrer(1) remet la colonie au temps 0");
    piece = None;
    lignes.push(format!(
        "oubli={},{},{},{},{}",
        ecrase,
        issue,
        code_de(&piece),
        noeuds_de(&piece),
        bits(raideur_de(&piece))
    ));

    // 6. Le nuage de la pièce, lu sur le disque, et ses lectures.
    let nuage = lire_nuage_natif();
    let droite = nuage.droite.as_ref();
    let valeurs = [
        (nuage.points.len() + nuage.ecartees.len()).to_string(),
        nuage.points.len().to_string(),
        nuage.ecartees.len().to_string(),
        bits(valeur_de_la_droite(droite, 0)),
        bits(valeur_de_la_droite(droite, 1)),
        bits(valeur_de_la_droite(droite, 2)),
        bits(valeur_de_la_droite(droite, 3)),
        bits(nuage.facteur_des_ponts),
    ];
    lignes.push(format!("nuage={}", valeurs.join(",")));
    lignes.push(format!("nuage_points={}", sha_des_points(&nuage)));
    lignes.push(format!("nuage_ecartees={}", sha_des_ecartees(&nuage)));
    let bords = [
        bits(point_du_nuage(&nuage, nuage.points.len() as u32, 0)),
        bits(point_du_nuage(&nuage, 0, 6)),
        bits(ecartee_du_nuage(&nuage, nuage.ecartees.len() as u32, 0)),
        bits(ecartee_du_nuage(&nuage, 0, 3)),
        bits(valeur_de_la_droite(droite, 4)),
    ];
    lignes.push(format!("nuage_bords={}", bords.join(",")));

    lignes.join("\n") + "\n"
}

/// 2. Le module, chargé par Node (`tests/etape_31/piece-wasm.mjs`), écrit la suite de l'étape 31, égale, chaîne pour
///    chaîne, à celle que calcule le code natif sans passer par `vitrine_colonie3d.rs`. Si le code change sans que le
///    module soit reconstruit, ce test échoue.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn node_donne_les_memes_lignes_que_le_calcul_natif() {
    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let sortie = sortie_du_script("piece-wasm.mjs", &[&module]);
    assert_eq!(sortie, suite_native(), "le module et le calcul natif de la pièce et de son nuage");
}

// ---------------------------------------------------------------------------------------------------------------
// Le fil de l'essai.
// ---------------------------------------------------------------------------------------------------------------

/// Le SHA-256 des coordonnées des nœuds, trois `f64` par nœud.
fn sha_des_coordonnees(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, n: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..n {
        for k in 0..3 {
            octets.extend_from_slice(&noeud_de(piece, i, k).to_le_bytes());
        }
    }
    empreinte::sha256_hex(&octets)
}

/// Le SHA-256 des déplacements, trois `f64` par nœud.
fn sha_des_deplacements(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, n: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..n {
        for k in 0..3 {
            octets.extend_from_slice(&deplacement_de(piece, i, k).to_le_bytes());
        }
    }
    empreinte::sha256_hex(&octets)
}

/// Le SHA-256 des bouts, deux `u32` par poutre.
fn sha_des_bouts(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, p: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..p {
        octets.extend_from_slice(&bout_de(piece, i, 0).to_le_bytes());
        octets.extend_from_slice(&bout_de(piece, i, 1).to_le_bytes());
    }
    empreinte::sha256_hex(&octets)
}

/// Le SHA-256 des efforts normaux, un `f64` par poutre.
fn sha_des_efforts(piece: &Option<Result<Ecrasement, ErreurReseau3d>>, p: u32) -> String {
    let mut octets = Vec::new();
    for i in 0..p {
        octets.extend_from_slice(&effort_de(piece, i).to_le_bytes());
    }
    empreinte::sha256_hex(&octets)
}

/// Les lignes que `fil-wasm.mjs` doit écrire, calculées en natif : les deux pas, les transferts, les deux erreurs et
/// le nombre de messages.
fn lignes_du_fil_natives() -> String {
    let mut lignes: Vec<String> = Vec::new();
    for pas in [10u32, 100] {
        let colonie = colonie_de_la_piece_apres(GRAINE, pas);
        let piece: Option<Result<Ecrasement, ErreurReseau3d>> = Some(ecraser(&colonie, HYPHE, 1, 1.0));
        let noeuds = noeuds_de(&piece);
        let poutres = poutres_de(&piece);
        let valeurs = [
            code_de(&piece).to_string(),
            bits(raideur_de(&piece)),
            bits(newtons_de(&piece)),
            bits(densite_d_une_colonie(&colonie)),
            tenus_de(&piece).to_string(),
            pousses_de(&piece).to_string(),
            ponts_de(&piece).to_string(),
            termes_de(&piece).to_string(),
            bits(effort_max_de(&piece)),
            bits(1.0),
            noeuds.to_string(),
            poutres.to_string(),
            sha_des_coordonnees(&piece, noeuds),
            sha_des_deplacements(&piece, noeuds),
            sha_des_bouts(&piece, poutres),
            sha_des_efforts(&piece, poutres),
            "1".to_string(),
        ];
        lignes.push(format!("fil_{pas}={}", valeurs.join(",")));
        lignes.push(format!("transferts_{pas}=4"));

        if pas == 10 {
            assert_eq!(code_de(&piece), 2, "au pas 10 : la colonie ne traverse pas");
            assert_eq!(raideur_de(&piece), 0.0, "au pas 10 : la raideur est nulle");
            assert_eq!(newtons_de(&piece), 0.0, "au pas 10 : les newtons sont nuls");
            assert_eq!(tenus_de(&piece), 13, "au pas 10 : treize nœuds tenus");
            assert_eq!(pousses_de(&piece), 0, "au pas 10 : aucun nœud poussé");
            assert_eq!(noeuds, 13, "au pas 10 : treize nœuds");
            assert_eq!(poutres, 12, "au pas 10 : douze poutres");
            assert_eq!(effort_max_de(&piece).to_bits(), f64::NAN.to_bits(), "au pas 10 : pas d'effort maximal");
            for i in 0..noeuds {
                for k in 0..3 {
                    assert_eq!(
                        deplacement_de(&piece, i, k).to_bits(),
                        f64::NAN.to_bits(),
                        "au pas 10 : aucun déplacement sans solution"
                    );
                }
            }
            for i in 0..poutres {
                assert_eq!(
                    effort_de(&piece, i).to_bits(),
                    f64::NAN.to_bits(),
                    "au pas 10 : aucun effort sans solution"
                );
            }
        }
    }
    assert_eq!(1.0f64.to_bits(), 0x3ff0_0000_0000_0000, "la descente de la plaque vaut 1.0, au bit");
    lignes.push("fil_faux=la colonie rejouée n'a pas l'empreinte de celle de la page".to_string());
    lignes.push("fil_refus=le moteur refuse la scène 11".to_string());
    lignes.push("messages=4".to_string());
    lignes.join("\n") + "\n"
}

/// 3. Le fil de l'essai (`tests/etape_31/fil-wasm.mjs`, posé par Lydite), exécuté par Node sur le module et sur
///    `docs/ecrasement.js`, écrit les nombres du calcul natif pour la scène 9, graine 1, aux pas 10 et 100 : les deux
///    lignes du fil, les quatre tampons transférés, les deux textes d'erreur et les quatre messages.
#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_fil_rend_les_nombres_du_calcul_natif() {
    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let fil = racine().join("docs").join("ecrasement.js");
    let sortie = sortie_du_script("fil-wasm.mjs", &[&module, &fil]);
    assert_eq!(sortie, lignes_du_fil_natives(), "le fil de l'essai et le calcul natif");
}
