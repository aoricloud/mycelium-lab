//! Le classement de la recherche de la pièce pour la raideur, piloté par des nombres seulement, pour la page de la
//! colonie : l'étape 33 (marche 5 de la 3D).
//!
//! Ce module suit [`crate::vitrine_colonie3d`] : compilé en natif et dans le même module WebAssembly
//! (`docs/mycelium.wasm`), chaque fonction `mycelium_recherche_*` est exportée sous son nom et ne prend et ne rend que
//! des nombres (`u32` et `f64`). Il ne calcule rien de neuf : il lit des mesures et les passe à [`bilan`], [`classer`]
//! et [`superiorite`] de [`crate::recherche`] (l'étape 32), tels qu'ils sont.
//!
//! # L'extrait
//!
//! La recherche entière (`references/recherche-piece.txt`, 256 Ko) n'est pas embarquée : seul son extrait pour le
//! critère « raideur », `references/recherche-raideur.txt`, l'est, par `include_str!`. Ses lignes sont celles du
//! fichier de la recherche, au caractère près et dans son ordre (un test le refait depuis le fichier) : la variante 0
//! et les cinq variantes de la ligne `selection raideur`, leurs mesures sur les graines de la recherche (1 à 6, avant la
//! ligne `selection`) et sur les graines neuves (101 à 140, après elle), et la ligne `selection raideur` elle-même.
//! [`lire_extrait`] le lit une fois : chaque variante par [`lire`], chaque mesure par [`lire_mesure`].
//!
//! # Les lignes du classement
//!
//! Une ligne par variante de l'extrait. Chacune a deux bilans pour [`Critere::Raideur`] (la raideur `K`, un refus
//! comptant 0) : sur les graines de la recherche et sur les graines neuves, par [`bilan`]. Les lignes sont rangées par
//! [`classer`] des bilans sur les graines de la recherche : la meilleure médiane d'abord, comme la ligne `selection`
//! les range ; la variante 0, de médiane plus basse, vient en dernier. La supériorité d'une ligne sur une autre est
//! [`superiorite`] de leurs raideurs sur les graines neuves : la part des paires de graines où la première l'emporte.
//!
//! # Les lectures de la page
//!
//! [`mycelium_recherche_lignes`] donne le nombre de lignes ; [`mycelium_recherche_variante`] le numéro de la variante
//! d'une ligne ; [`mycelium_recherche_piece`] ce qu'elle change de la pièce (le moule, la nourriture) ;
//! [`mycelium_recherche_bilan`] ses deux bilans ; [`mycelium_recherche_superiorite`] la supériorité d'une ligne sur une
//! autre ; [`mycelium_recherche_ligne_de_la_scene`] la ligne dont la variante est une scène de la page (la 9, la pièce
//! ordinaire ; la 10, la pièce choisie). Elles ne dépendent pas de la colonie en cours : elles valent toujours les mêmes
//! nombres. Hors de portée, celles qui rendent un `f64` rendent `NaN`, celles qui rendent un `u32` rendent `u32::MAX`.
//!
//! # Aucune panique
//!
//! Chaque indice passe par `get` ; l'extrait embarqué se lit (un test le vérifie) ; s'il ne se lisait pas, le
//! classement serait vide et chaque lecture rendrait 0 lignes ou une valeur hors de portée.

use std::sync::OnceLock;

use crate::recherche::{Bilan, Critere, Mesure, Moule, Variante, bilan, classer, lire, lire_mesure, superiorite};
use crate::vitrine_colonie3d::texte_de_la_scene;

/// L'extrait de la recherche pour la raideur (voir « L'extrait » dans la doc du module).
const EXTRAIT: &str = include_str!("../references/recherche-raideur.txt");

/// La partie des graines de la recherche (1 à 6), pour [`mycelium_recherche_bilan`].
pub const PARTIE_RECHERCHE: u32 = 0;
/// La partie des graines neuves (101 à 140), pour [`mycelium_recherche_bilan`].
pub const PARTIE_NEUVES: u32 = 1;

/// Une ligne du classement : une variante, ses mesures et ses deux bilans.
#[derive(Clone, Debug, PartialEq)]
pub struct LigneDuClassement {
    /// Le numéro de la variante dans la recherche.
    pub numero: usize,
    /// La variante, relue par [`lire`].
    pub variante: Variante,
    /// Ses mesures sur les graines de la recherche, dans l'ordre de l'extrait.
    pub recherche: Vec<Mesure>,
    /// Ses mesures sur les graines neuves, dans l'ordre de l'extrait.
    pub neuves: Vec<Mesure>,
    /// [`bilan`] de ses mesures sur les graines de la recherche, pour [`Critere::Raideur`].
    pub bilan_recherche: Bilan,
    /// [`bilan`] de ses mesures sur les graines neuves, pour [`Critere::Raideur`].
    pub bilan_neuves: Bilan,
}

/// Le classement : les lignes, rangées comme le dit la doc du module, et la ligne `selection raideur` de l'extrait.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Classement {
    /// Les lignes, la meilleure d'abord.
    pub lignes: Vec<LigneDuClassement>,
    /// Les numéros de la ligne `selection raideur`, dans son ordre.
    pub selection: Vec<usize>,
}

/// Pourquoi l'extrait ne se lit pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurExtrait {
    /// La ligne de ce numéro (à partir de 1) ne se lit pas : un mot inconnu, une variante illisible ou en double, une
    /// mesure illisible ou d'une variante sans ligne `variante` avant elle, une ligne `selection` d'un autre critère,
    /// en double, ou dont un numéro n'est pas un entier.
    Ligne(usize),
    /// Toutes les lignes se lisent, mais il manque la ligne `selection`, ou une variante n'a pas de mesure dans l'une
    /// des deux parties.
    Incomplet,
}

/// Lit le texte de l'extrait. Une ligne vide, ou qui commence par `#`, est sautée ; les autres sont :
///
/// - `variante <numéro> <lignes de la variante>`, relue par [`lire`] ;
/// - `mesure …`, relue par [`lire_mesure`] : avant la ligne `selection`, une mesure de la recherche ; après elle, une
///   mesure neuve ;
/// - `selection raideur <numéros>`, une seule fois.
///
/// Puis les deux bilans de chaque variante (par [`bilan`], pour [`Critere::Raideur`]) et le rang de chacune (par
/// [`classer`] des bilans de la recherche, dans l'ordre des lignes `variante`).
///
/// # Errors
///
/// [`ErreurExtrait::Ligne`] pour la première ligne qui ne se lit pas, puis [`ErreurExtrait::Incomplet`].
pub fn lire_extrait(texte: &str) -> Result<Classement, ErreurExtrait> {
    let mut variantes: Vec<(usize, Variante)> = Vec::new();
    let mut recherche: Vec<Vec<Mesure>> = Vec::new();
    let mut neuves: Vec<Vec<Mesure>> = Vec::new();
    let mut selection: Option<Vec<usize>> = None;
    for (numero_de_ligne, brute) in texte.lines().enumerate() {
        let faute = ErreurExtrait::Ligne(numero_de_ligne + 1);
        let ligne = brute.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let mut morceaux = ligne.splitn(3, ' ');
        match (morceaux.next(), morceaux.next(), morceaux.next()) {
            (Some("variante"), Some(numero), Some(reste)) => {
                let numero: usize = numero.parse().map_err(|_| faute)?;
                let variante = lire(reste).map_err(|_| faute)?;
                if variantes.iter().any(|(n, _)| *n == numero) {
                    return Err(faute);
                }
                variantes.push((numero, variante));
                recherche.push(Vec::new());
                neuves.push(Vec::new());
            }
            (Some("mesure"), Some(_), Some(_)) => {
                let (numero, mesure) = lire_mesure(ligne).ok_or(faute)?;
                let rang = variantes.iter().position(|(n, _)| *n == numero).ok_or(faute)?;
                let partie = if selection.is_none() { &mut recherche } else { &mut neuves };
                partie[rang].push(mesure);
            }
            (Some("selection"), Some(critere), Some(reste)) => {
                if critere != Critere::Raideur.nom() || selection.is_some() {
                    return Err(faute);
                }
                let numeros: Option<Vec<usize>> = reste.split_whitespace().map(|mot| mot.parse().ok()).collect();
                selection = Some(numeros.ok_or(faute)?);
            }
            _ => return Err(faute),
        }
    }
    let selection = selection.ok_or(ErreurExtrait::Incomplet)?;
    let mut lignes = Vec::with_capacity(variantes.len());
    for ((numero, variante), (recherche, neuves)) in variantes.into_iter().zip(recherche.into_iter().zip(neuves)) {
        let bilan_recherche = bilan(numero, &recherche, Critere::Raideur).ok_or(ErreurExtrait::Incomplet)?;
        let bilan_neuves = bilan(numero, &neuves, Critere::Raideur).ok_or(ErreurExtrait::Incomplet)?;
        lignes.push(LigneDuClassement { numero, variante, recherche, neuves, bilan_recherche, bilan_neuves });
    }
    let bilans: Vec<Bilan> = lignes.iter().map(|ligne| ligne.bilan_recherche).collect();
    let mut rangees: Vec<Option<LigneDuClassement>> = lignes.into_iter().map(Some).collect();
    let lignes = classer(&bilans, Critere::Raideur).into_iter().filter_map(|rang| rangees[rang].take()).collect();
    Ok(Classement { lignes, selection })
}

/// Les raideurs d'une liste de mesures, dans son ordre : [`Critere::valeur`] de [`Critere::Raideur`].
fn raideurs(mesures: &[Mesure]) -> Vec<f64> {
    mesures.iter().map(|mesure| Critere::Raideur.valeur(mesure)).collect()
}

/// La supériorité de la ligne `a` sur la ligne `b` : [`superiorite`] de leurs raideurs sur les graines neuves, au
/// sens de [`Critere::Raideur`].
pub fn superiorite_des_lignes(a: &LigneDuClassement, b: &LigneDuClassement) -> f64 {
    superiorite(&raideurs(&a.neuves), &raideurs(&b.neuves), Critere::Raideur.sens())
}

/// Le classement embarqué, lu une fois ; vide s'il ne se lisait pas (un test vérifie qu'il se lit).
pub fn classement() -> &'static Classement {
    static CLASSEMENT: OnceLock<Classement> = OnceLock::new();
    CLASSEMENT.get_or_init(|| lire_extrait(EXTRAIT).unwrap_or_default())
}

/// Un nombre de `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse.
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Le nombre de lignes du classement : les variantes de l'extrait (6).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_lignes() -> u32 {
    en_u32(classement().lignes.len())
}

/// Le numéro, dans la recherche, de la variante de la ligne `i` ; `u32::MAX` hors de portée.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_variante(i: u32) -> u32 {
    classement().lignes.get(i as usize).map_or(u32::MAX, |ligne| en_u32(ligne.numero))
}

/// Ce que la variante de la ligne `i` change de la pièce : `k` vaut 0 pour la forme du moule (0 plein, 1 colonne, 2
/// coquille, 3 tube), 1 à 4 pour `x0`, `y0`, `x1` et `y1` (les colonnes et les lignes du moule, bornes comprises), 5
/// pour l'épaisseur de la paroi d'une coquille ou d'un tube, 6 pour la quantité de substrat de chaque case (1 dans la
/// pièce), 7 pour le nombre de gouttes. `NaN` hors de portée, et pour un champ que le moule n'a pas (le pavé d'un moule
/// plein, la paroi d'un plein ou d'une colonne).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_piece(i: u32, k: u32) -> f64 {
    let Some(ligne) = classement().lignes.get(i as usize) else {
        return f64::NAN;
    };
    let v = &ligne.variante;
    let (forme, pave, epaisseur) = match v.moule {
        Moule::Plein => (0, None, None),
        Moule::Colonne { x0, y0, x1, y1 } => (1, Some([x0, y0, x1, y1]), None),
        Moule::Coquille { x0, y0, x1, y1, epaisseur } => (2, Some([x0, y0, x1, y1]), Some(epaisseur)),
        Moule::Tube { x0, y0, x1, y1, epaisseur } => (3, Some([x0, y0, x1, y1]), Some(epaisseur)),
    };
    match k {
        0 => f64::from(forme),
        1..=4 => pave.map_or(f64::NAN, |pave| f64::from(pave[k as usize - 1])),
        5 => epaisseur.map_or(f64::NAN, f64::from),
        6 => v.substrat,
        7 => v.gouttes.len() as f64,
        _ => f64::NAN,
    }
}

/// Un champ d'un bilan de la ligne `i` : `partie` vaut [`PARTIE_RECHERCHE`] (les graines de la recherche) ou
/// [`PARTIE_NEUVES`] (les graines neuves) ; `k` vaut 0 pour le nombre de graines, 1 pour la médiane de `K` (µN par
/// case), 2 et 3 pour les quartiles `q1` et `q3`, 4 et 5 pour le plus petit et le plus grand `K`, 6 pour le nombre de
/// graines où la colonie relie ses deux plaques, 7 pour le nombre de refus, 8 et 9 pour la première et la dernière
/// graine de la partie, dans l'ordre de l'extrait. `NaN` hors de portée.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_bilan(i: u32, partie: u32, k: u32) -> f64 {
    let Some(ligne) = classement().lignes.get(i as usize) else {
        return f64::NAN;
    };
    let (b, mesures) = match partie {
        PARTIE_RECHERCHE => (&ligne.bilan_recherche, &ligne.recherche),
        PARTIE_NEUVES => (&ligne.bilan_neuves, &ligne.neuves),
        _ => return f64::NAN,
    };
    match k {
        0 => b.graines as f64,
        1 => b.mediane,
        2 => b.q1,
        3 => b.q3,
        4 => b.min,
        5 => b.max,
        6 => b.relient as f64,
        7 => b.refus as f64,
        8 => mesures.first().map_or(f64::NAN, |m| m.graine as f64),
        9 => mesures.last().map_or(f64::NAN, |m| m.graine as f64),
        _ => f64::NAN,
    }
}

/// La supériorité de la ligne `i` sur la ligne `j`, sur les graines neuves ([`superiorite_des_lignes`]) : de 0 à 1,
/// la part des paires de graines (une de chaque) où la variante de `i` est plus raide, une égalité comptant pour
/// moitié. `NaN` hors de portée.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_superiorite(i: u32, j: u32) -> f64 {
    let lignes = &classement().lignes;
    match (lignes.get(i as usize), lignes.get(j as usize)) {
        (Some(a), Some(b)) => superiorite_des_lignes(a, b),
        _ => f64::NAN,
    }
}

/// La ligne du classement dont la variante est la scène `numero` de la page : la variante que [`lire`] relit dans son
/// texte embarqué ([`texte_de_la_scene`]), égale à celle de la ligne. Pour la scène 9 (la pièce), la ligne de la
/// variante 0 ; pour la scène 10, celle de la variante 77. `u32::MAX` pour une scène qui n'est pas une variante de la
/// pièce, ou qui n'est pas dans le classement.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_recherche_ligne_de_la_scene(numero: u32) -> u32 {
    let Some(variante) = texte_de_la_scene(numero).and_then(|texte| lire(texte).ok()) else {
        return u32::MAX;
    };
    classement().lignes.iter().position(|ligne| ligne.variante == variante).map_or(u32::MAX, en_u32)
}
