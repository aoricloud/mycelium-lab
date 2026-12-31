//! Le fichier STL des filaments montrés, piloté par des nombres seulement, pour la page de la colonie (étape 40, marche 6 de
//! la 3D).
//!
//! Ce module suit [`crate::vitrine_objet3d`] : chaque fonction `mycelium_fichier_*` est exportée sous son nom, et ne prend et ne
//! rend que des nombres. Il ne lit pas la colonie : la page lui donne les traits qu'elle dessine, et le fichier contient donc
//! ce qu'elle montre.
//!
//! 1. [`mycelium_fichier_commencer`] dit où poser les cases dans le repère du fichier ;
//! 2. [`mycelium_fichier_trait`] donne les traits, un par un ;
//! 3. [`mycelium_fichier_finir`] les enchaîne ([`crate::fichier3d`]) et rend le nombre de triangles ;
//! 4. [`mycelium_fichier_suite`] prépare le morceau suivant du fichier et rend son nombre de mots de 32 bits, 0 après le
//!    dernier ; [`mycelium_fichier_mot`] les lit, le premier octet dans les bits de poids faible.
//!
//! Le fichier n'est jamais tout entier dans la mémoire du module : l'en-tête, puis les tubes d'une chaîne à la fois. Aucune
//! fonction ne panique.

use std::sync::{Mutex, MutexGuard};

use crate::fichier3d::{Place, Point3d, RAYON, Trait3d, enchainer, entete, fiches, tubes};

/// Ce que la page retient entre deux appels.
struct VitrineFichier3d {
    place: Place,
    traits: Vec<Trait3d>,
    chaines: Vec<Vec<Point3d>>,
    triangles: u32,
    /// Le rang du prochain morceau : 0 pour l'en-tête, `i + 1` pour la chaîne `i`.
    rang: usize,
    /// Les octets du morceau préparé : un nombre entier de mots.
    morceau: Vec<u8>,
}

/// Un état où rien n'est donné.
const VIDE: VitrineFichier3d = VitrineFichier3d {
    place: Place { cote: 1.0, origine: [0.0; 3] },
    traits: Vec::new(),
    chaines: Vec::new(),
    triangles: 0,
    rang: 0,
    morceau: Vec::new(),
};

/// L'état global de la vitrine du fichier.
static VITRINE_FICHIER3D: Mutex<VitrineFichier3d> = Mutex::new(VIDE);

/// Prend le verrou de l'état global ; un appel qui a paniqué en le tenant ne bloque pas les suivants.
fn verrou() -> MutexGuard<'static, VitrineFichier3d> {
    VITRINE_FICHIER3D.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

/// Commence un fichier, et oublie celui d'avant : une case y a le côté `cote`, et la case `(0, 0, 0)` son coin en `(x, y, z)`.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_fichier_commencer(cote: f64, x: f64, y: f64, z: f64) {
    *verrou() = VitrineFichier3d { place: Place { cote, origine: [x, y, z] }, ..VIDE };
}

/// Donne un trait, de `(x0, y0, z0)` à `(x1, y1, z1)`, en cases.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_fichier_trait(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    verrou().traits.push([[x0, y0, z0], [x1, y1, z1]]);
}

/// Enchaîne les traits donnés, et rend le nombre de triangles du fichier.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_fichier_finir() -> u32 {
    let mut vitrine = verrou();
    let traits = std::mem::take(&mut vitrine.traits);
    vitrine.chaines = enchainer(&traits, RAYON);
    let place = vitrine.place;
    let triangles: usize = vitrine.chaines.iter().map(|chaine| tubes(chaine, RAYON, place).len()).sum();
    vitrine.triangles = u32::try_from(triangles).unwrap_or(u32::MAX);
    vitrine.rang = 0;
    vitrine.triangles
}

/// Prépare le morceau suivant du fichier, et rend son nombre de mots ; 0 après le dernier : tout est alors oublié.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_fichier_suite() -> u32 {
    let mut vitrine = verrou();
    let morceau = match vitrine.rang.checked_sub(1) {
        None => entete(vitrine.triangles).to_vec(),
        Some(i) => match vitrine.chaines.get(i) {
            Some(chaine) => fiches(&tubes(chaine, RAYON, vitrine.place)),
            None => {
                *vitrine = VIDE;
                return 0;
            }
        },
    };
    vitrine.rang += 1;
    vitrine.morceau = morceau;
    (vitrine.morceau.len() / 4) as u32
}

/// Le mot `i` du morceau préparé ; 0 s'il n'existe pas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_fichier_mot(i: u32) -> u32 {
    let vitrine = verrou();
    vitrine.morceau.as_chunks::<4>().0.get(i as usize).map_or(0, |&mot| u32::from_le_bytes(mot))
}
