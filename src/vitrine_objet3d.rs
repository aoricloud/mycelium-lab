//! L'objet déposé, piloté par des nombres seulement, pour la page de la colonie (étape 38, marche 6 de la 3D).
//!
//! Ce module suit [`crate::vitrine_colonie3d`] : compilé en natif et en WebAssembly, chaque fonction `mycelium_objet_*` est
//! exportée sous son nom, et ne prend et ne rend que des nombres. Il tient un objet, l'**objet posé** : la scène 11 de
//! [`crate::vitrine_colonie3d::mycelium_colonie_choisir`] est la colonie qui y pousse.
//!
//! # Deux instances
//!
//! La page lit le fichier d'un visiteur dans un fil à part (`docs/decoupe.js`), avec une instance du module à lui : un
//! fichier qui demanderait trop de temps ou de mémoire n'arrête que ce fil.
//!
//! 1. Dans le fil : [`mycelium_objet_recevoir`] annonce la taille, [`mycelium_objet_mot`] donne les octets quatre par
//!    quatre, et [`mycelium_objet_decouper`] lit le STL et le découpe ([`crate::objet3d`]). L'objet découpé est posé, et ses
//!    lectures disent ses cases et ce que la découpe a vu.
//! 2. Dans la page : [`mycelium_objet_poser`] puis [`mycelium_objet_poser_rangee`] reposent ces mêmes cases, sans relire le
//!    fichier : 1 024 rangées de 32 cases au plus.
//!
//! [`mycelium_objet_exemple`] pose un champignon, embarqué dans le module : la scène a quelque chose à montrer avant tout
//! dépôt.
//!
//! # Les deux colonies
//!
//! Deux colonies peuvent pousser dans l'objet posé, et [`mycelium_objet_a_ecraser`] choisit : celle qui le remplit
//! ([`REGLAGES`], l'étape 37), ou celle qu'on écrase ([`REGLAGES_A_ECRASER`], l'étape 39), qui se soude. Un objet qu'on pose
//! revient à la première.
//!
//! # Les codes de la découpe
//!
//! | code | ce que [`mycelium_objet_decouper`] a vu                                      | [`mycelium_objet_detail`]   |
//! |------|------------------------------------------------------------------------------|-----------------------------|
//! | 0    | rien à découper : aucun fichier annoncé, ou des octets manquent               | 0                           |
//! | 1    | l'objet est découpé et posé                                                  | 0                           |
//! | 2    | [`ErreurObjet::TropGros`]                                                    | 0                           |
//! | 3    | [`ErreurObjet::PasUnStl`]                                                    | 0                           |
//! | 4    | [`ErreurObjet::TexteInvalide`]                                               | le numéro de la ligne       |
//! | 5    | [`ErreurObjet::NombreInvalide`]                                              | le rang du triangle         |
//! | 6    | [`ErreurObjet::SansTriangle`]                                                | 0                           |
//! | 7    | [`ErreurObjet::TropMince`]                                                   | 0                           |
//! | 8    | [`ErreurObjet::TropOuvert`]                                                  | le nombre de points douteux |
//! | 9    | la découpe serait trop longue ([`trop_long`])                                | 0                           |
//!
//! Un refus laisse l'objet d'avant en place. Aucune fonction ne panique.

use std::sync::{Mutex, MutexGuard};

use crate::objet3d::{
    COTE, COUCHES_A_ECRASER, Cases, ErreurObjet, OCTETS_MAX, Objet, REGLAGES, REGLAGES_A_ECRASER, decouper, lire_stl,
    trop_long,
};

/// L'exemple : `scenarios/objets/champignon.stl` déjà découpé, pour que la page n'ait pas à le faire. Le format est celui de
/// [`lire_l_exemple`] ; un test refait la découpe et compare.
const EXEMPLE: &str = include_str!("../references/objet-champignon.txt");

/// Ce que la page retient entre deux appels.
struct VitrineObjet3d {
    /// Le nombre d'octets annoncés.
    annonces: usize,
    /// Les octets déjà donnés.
    octets: Vec<u8>,
    /// L'objet posé.
    cases: Option<Cases>,
    /// Ce que la découpe a vu de l'objet posé, s'il vient d'une découpe dans cette instance.
    vu: Option<Vu>,
    /// Le nombre qui précise le dernier code de la découpe.
    detail: u32,
    /// Vrai si la colonie de l'objet posé est celle qu'on écrase.
    a_ecraser: bool,
}

/// Ce que la découpe a vu : les champs d'[`Objet`], sans ses cases.
#[derive(Clone, Copy)]
struct Vu {
    triangles: u32,
    cote_de_case: f64,
    origine: [f64; 3],
    aretes_ouvertes: u32,
    morceaux: u32,
}

/// L'état global de la vitrine de l'objet.
static VITRINE_OBJET3D: Mutex<VitrineObjet3d> =
    Mutex::new(VitrineObjet3d { annonces: 0, octets: Vec::new(), cases: None, vu: None, detail: 0, a_ecraser: false });

/// Prend le verrou de l'état global ; un appel qui a paniqué en le tenant ne bloque pas les suivants.
fn verrou() -> MutexGuard<'static, VitrineObjet3d> {
    VITRINE_OBJET3D.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

/// Un nombre de `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse.
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Le scénario de la colonie qui pousse dans l'objet posé ([`Cases::scenario`], avec [`REGLAGES`], ou [`REGLAGES_A_ECRASER`]
/// après [`mycelium_objet_a_ecraser`]) ; `None` si aucun objet n'est posé, ou s'il n'a aucune case.
pub fn scenario_de_l_objet_pose() -> Option<String> {
    let vitrine = verrou();
    vitrine.cases.as_ref()?.scenario(if vitrine.a_ecraser { REGLAGES_A_ECRASER } else { REGLAGES })
}

/// Choisit la colonie des prochains démarrages dans l'objet posé : celle qu'on écrase si `oui` n'est pas nul, celle qui le
/// remplit sinon. Rend 1, ou 0 sans rien changer si `oui` n'est pas nul et qu'aucun objet n'est posé, ou que l'objet a moins
/// de [`COUCHES_A_ECRASER`] couches en hauteur : il n'y aurait rien entre les deux plaques.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_a_ecraser(oui: u32) -> u32 {
    let mut vitrine = verrou();
    let assez_haut = vitrine.cases.as_ref().is_some_and(|cases| cases.profondeur >= COUCHES_A_ECRASER);
    if oui != 0 && !assez_haut {
        return 0;
    }
    vitrine.a_ecraser = oui != 0;
    1
}

/// Annonce un fichier de `octets` octets, et oublie ce qui avait été donné du précédent. Rend 1 si la page peut les donner,
/// 0 si le fichier est trop gros ([`OCTETS_MAX`]) ou si la mémoire manque. L'objet posé ne change pas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_recevoir(octets: u32) -> u32 {
    let mut vitrine = verrou();
    let octets = octets as usize;
    vitrine.annonces = 0;
    vitrine.octets = Vec::new();
    if octets > OCTETS_MAX || vitrine.octets.try_reserve_exact(octets).is_err() {
        return 0;
    }
    vitrine.annonces = octets;
    1
}

/// Donne les quatre octets suivants du fichier annoncé, le premier dans les bits de poids faible. Ceux qui dépassent la
/// taille annoncée sont ignorés.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_mot(mot: u32) {
    let mut vitrine = verrou();
    let manquent = vitrine.annonces - vitrine.octets.len();
    vitrine.octets.extend(mot.to_le_bytes().iter().take(manquent));
}

/// La taille du plus gros fichier lu, en octets : [`OCTETS_MAX`].
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_octets_max() -> u32 {
    en_u32(OCTETS_MAX)
}

/// Lit le fichier donné, le découpe et pose l'objet ; rend un code (voir « Les codes de la découpe » dans la doc du module).
/// Les octets sont oubliés dans tous les cas, sauf s'il en manque.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_decouper() -> u32 {
    let mut vitrine = verrou();
    vitrine.detail = 0;
    if vitrine.octets.len() < vitrine.annonces {
        return 0;
    }
    let annonces = std::mem::take(&mut vitrine.annonces);
    let octets = std::mem::take(&mut vitrine.octets);
    if annonces == 0 {
        return 0;
    }
    let lus = lire_stl(&octets);
    // Les octets ne servent plus : leur mémoire est rendue avant la découpe.
    drop(octets);
    if lus.as_ref().is_ok_and(|triangles| trop_long(triangles, COTE)) {
        return 9;
    }
    vitrine.retenir(lus.and_then(|triangles| decouper(&triangles, COTE)))
}

/// Pose le champignon de l'exemple, tel que la découpe de son fichier le rend. Rend 1 (0, sans rien changer, si le texte
/// embarqué ne se lisait pas : un test vérifie qu'il se lit).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_exemple() -> u32 {
    let Some((cases, vu)) = lire_l_exemple(EXEMPLE) else { return 0 };
    let mut vitrine = verrou();
    (vitrine.cases, vitrine.vu, vitrine.detail, vitrine.a_ecraser) = (Some(cases), Some(vu), 0, false);
    1
}

/// Lit un objet découpé d'avance, écrit par `examples/decouper_objet.rs` : les lignes vides ou qui commencent par `#` sont
/// sautées ; puis `objet <largeur> <hauteur> <profondeur> <triangles> <côté d'une case> <arêtes ouvertes> <morceaux>` ; puis une
/// ligne par rangée de cases, `y` rapide, en hexadécimal, le bit `x` pour la case `x`. `None` si un mot manque ou ne se lit pas.
fn lire_l_exemple(texte: &str) -> Option<(Cases, Vu)> {
    let mut lignes = texte.lines().filter(|ligne| !ligne.is_empty() && !ligne.starts_with('#'));
    let mots: Vec<&str> = lignes.next()?.split(' ').collect();
    let ["objet", l, h, p, triangles, cote_de_case, aretes_ouvertes, morceaux] = mots.as_slice() else { return None };
    let [largeur, hauteur, profondeur]: [usize; 3] = [l.parse().ok()?, h.parse().ok()?, p.parse().ok()?];
    let mut libres = Vec::new();
    for ligne in lignes {
        let mot = u32::from_str_radix(ligne, 16).ok()?;
        libres.extend((0..largeur).map(|x| mot.checked_shr(x as u32).unwrap_or(0) & 1 == 1));
    }
    let vu = Vu {
        triangles: triangles.parse().ok()?,
        cote_de_case: cote_de_case.parse().ok()?,
        // Le fichier du champignon n'est pas donné au visiteur : sa place n'y importe pas.
        origine: [0.0; 3],
        aretes_ouvertes: aretes_ouvertes.parse().ok()?,
        morceaux: morceaux.parse().ok()?,
    };
    (libres.len() == largeur * hauteur * profondeur).then_some((Cases { largeur, hauteur, profondeur, libres }, vu))
}

impl VitrineObjet3d {
    /// Pose l'objet découpé, ou garde celui d'avant et retient ce qui précise le refus ; rend le code.
    fn retenir(&mut self, resultat: Result<Objet, ErreurObjet>) -> u32 {
        let (code, detail) = match resultat {
            Ok(objet) => {
                self.vu = Some(Vu {
                    triangles: en_u32(objet.triangles),
                    cote_de_case: objet.cote_de_case,
                    origine: objet.origine,
                    aretes_ouvertes: en_u32(objet.aretes_ouvertes),
                    morceaux: en_u32(objet.morceaux),
                });
                self.cases = Some(objet.cases);
                self.a_ecraser = false;
                (1, 0)
            }
            Err(ErreurObjet::TropGros) => (2, 0),
            Err(ErreurObjet::PasUnStl) => (3, 0),
            Err(ErreurObjet::TexteInvalide(ligne)) => (4, ligne),
            Err(ErreurObjet::NombreInvalide(rang)) => (5, rang),
            Err(ErreurObjet::SansTriangle) => (6, 0),
            Err(ErreurObjet::TropMince) => (7, 0),
            Err(ErreurObjet::TropOuvert(points)) => (8, points),
        };
        self.detail = en_u32(detail);
        code
    }
}

/// Ce qui précise le dernier code de la découpe : une ligne, un triangle ou un nombre de points ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_detail() -> u32 {
    verrou().detail
}

/// Pose un objet vide, dans une boîte de `largeur × hauteur × profondeur` cases, que [`mycelium_objet_poser_rangee`]
/// remplit. Rend 1, ou 0 sans rien changer si un côté n'est pas de 1 à [`COTE`].
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_poser(largeur: u32, hauteur: u32, profondeur: u32) -> u32 {
    let [largeur, hauteur, profondeur] = [largeur, hauteur, profondeur].map(|n| n as usize);
    if [largeur, hauteur, profondeur].iter().any(|n| !(1..=COTE).contains(n)) {
        return 0;
    }
    let mut vitrine = verrou();
    vitrine.cases = Some(Cases { largeur, hauteur, profondeur, libres: vec![false; largeur * hauteur * profondeur] });
    vitrine.vu = None;
    vitrine.a_ecraser = false;
    1
}

/// Pose la rangée `(y, z)` de l'objet posé : la case `x` est dans l'objet si le bit `x` de `mot` vaut 1. Sans effet hors de
/// la boîte.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_poser_rangee(y: u32, z: u32, mot: u32) {
    if let Some(cases) = verrou().cases.as_mut()
        && let Some(debut) = debut_de_la_rangee(cases, y, z)
    {
        for x in 0..cases.largeur {
            cases.libres[debut + x] = mot >> x & 1 == 1;
        }
    }
}

/// La rangée `(y, z)` de l'objet posé, un bit par case, celui de poids `x` pour la case `x` ; 0 hors de la boîte, et sans
/// objet.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_rangee(y: u32, z: u32) -> u32 {
    let verrou = verrou();
    let Some((cases, debut)) = verrou.cases.as_ref().and_then(|cases| Some((cases, debut_de_la_rangee(cases, y, z)?)))
    else {
        return 0;
    };
    (0..cases.largeur).fold(0, |mot, x| mot | u32::from(cases.libres[debut + x]) << x)
}

/// L'indice de la première case de la rangée `(y, z)`, ou `None` hors de la boîte.
fn debut_de_la_rangee(cases: &Cases, y: u32, z: u32) -> Option<usize> {
    let (y, z) = (y as usize, z as usize);
    (y < cases.hauteur && z < cases.profondeur).then(|| (z * cases.hauteur + y) * cases.largeur)
}

/// Un côté de la boîte de l'objet posé, en cases : `k` vaut 0, 1 ou 2 pour la largeur, la hauteur ou la profondeur ; 0 pour
/// un autre `k`, et sans objet.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_dimension(k: u32) -> u32 {
    let verrou = verrou();
    let Some(cases) = verrou.cases.as_ref() else { return 0 };
    en_u32([cases.largeur, cases.hauteur, cases.profondeur].get(k as usize).copied().unwrap_or(0))
}

/// Le nombre de cases de l'objet posé ; 0 sans objet.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_cases() -> u32 {
    verrou().cases.as_ref().map_or(0, |cases| en_u32(cases.nombre()))
}

/// Le nombre de triangles du fichier découpé ici ; 0 si l'objet posé ne vient pas d'une découpe.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_triangles() -> u32 {
    verrou().vu.map_or(0, |vu| vu.triangles)
}

/// Le côté d'une case, dans l'unité du fichier découpé ici ([`Objet::cote_de_case`]) ; `NaN` si l'objet posé ne vient pas
/// d'une découpe.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_cote_de_case() -> f64 {
    verrou().vu.map_or(f64::NAN, |vu| vu.cote_de_case)
}

/// Une coordonnée du coin de la première case dans le repère du fichier découpé ici ([`Objet::origine`]) : `k` vaut 0, 1 ou 2
/// pour `x`, `y` ou `z` ; `NaN` pour un autre `k`, ou si l'objet posé ne vient pas d'une découpe. Pour l'exemple : 0, et non le coin de
/// son fichier.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_origine(k: u32) -> f64 {
    verrou().vu.and_then(|vu| vu.origine.get(k as usize).copied()).unwrap_or(f64::NAN)
}

/// Le nombre d'arêtes ouvertes du fichier découpé ici ([`Objet::aretes_ouvertes`]) ; 0 si la surface est fermée, ou si
/// l'objet posé ne vient pas d'une découpe.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_aretes_ouvertes() -> u32 {
    verrou().vu.map_or(0, |vu| vu.aretes_ouvertes)
}

/// Le nombre de morceaux du fichier découpé ici, dont seul le plus grand est posé ([`Objet::morceaux`]) ; 0 si l'objet posé
/// ne vient pas d'une découpe.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_objet_morceaux() -> u32 {
    verrou().vu.map_or(0, |vu| vu.morceaux)
}
