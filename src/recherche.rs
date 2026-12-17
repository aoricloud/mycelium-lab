//! La recherche de variantes de la pièce écrasée (étape 32, marche 5) : décrire une variante de la scène
//! `colonie-piece`, la pousser, la mesurer, et classer les variantes selon un critère.
//!
//! **Une recherche, pas une optimisation prouvée** : la machine tire des centaines de variantes (la spore, la nourriture,
//! le moule), joue chacune sur quelques graines, et les range par la médiane d'un critère. Le banc ne prédit pas la
//! résistance d'un vrai matériau ; « la meilleure » est la meilleure **de ce tirage, sur ces graines, pour ce critère**.
//! Ce module ne change rien au noyau de la colonie : il écrit un scénario en texte, le fait développer par
//! [`developper_3d`] et lire par [`lire_scenario_colonie3d`], comme un fichier de `scenarios/`.
//!
//! # La variante
//!
//! Une [`Variante`] dit ce que la recherche change, et rien d'autre ; tout le reste est la scène `colonie-piece` : le
//! cube de [`COTE`] cases, la diffusion [`DIFFUSION`], `croissance 0.4 6 35 20`, `couplage 0.1 0.5`,
//! `thigmotropisme 35`, `anastomose 0.5 10` et `duree 100` ([`LIGNES_FIXES`]), et l'essai de la page : des plaques de
//! [`EPAISSEUR`] couche, la plaque du haut descendue de [`DELTA`], les raideurs [`HYPHE`]. Les réglages :
//!
//! - **la spore** `(x, y, z)`, une case de la cavité ;
//! - **la nourriture** : la quantité `substrat` déposée dans chaque case, et 0, 1 ou 2 gouttes ([`Goutte`], une ligne
//!   `nourriture x y z q` chacune), dans la cavité. Une variante peut porter le chimiotropisme de
//!   la maison (`chimiotropisme 10`, [`FORCE_DE_LA_MAISON`]) s'il y a une goutte, mais [`tirer`] ne l'allume
//!   jamais : la recherche garde le champignon de la pièce, et ne change que la spore, la nourriture et le moule ;
//! - **le moule** ([`Moule`]) : `Plein` (pas de moule), `Colonne` (un pavé vertical), `Coquille` (une brique creuse
//!   fermée) ou `Tube` (la même brique, ouverte en haut et en bas). Il va toujours de `z = 0` à `z = 15` : il touche
//!   les deux plaques.
//!
//! [`Variante::ordinaire`] est la scène `colonie-piece` elle-même.
//!
//! # Le texte
//!
//! [`texte`] écrit le scénario, une directive par ligne, dans cet ordre : `cube`, `substrat`, la ligne `moule` (s'il y
//! en a une), la ligne `obstacle` du trou d'un tube, les `nourriture` dans l'ordre des gouttes, `spore`, `croissance`,
//! `couplage`, `chimiotropisme` (s'il est allumé), `thigmotropisme`, `anastomose`, `duree`. Chaque nombre est écrit par
//! `{}` : le texte le plus court qui redonne le même `f64`, au bit près. [`ligne`] ne garde que les lignes qui changent
//! d'une variante à l'autre, jointes par ` ; ` ; [`lire`] relit l'une comme l'autre (et le fichier
//! `scenarios/colonie-piece.txt`, commentaires compris).
//!
//! # Le tirage
//!
//! [`tirer`] tire une variante dans les bornes ([`BORNES`]), d'entiers seulement, dans un ordre fixe (voir sa doc) :
//! la même suite de l'[`Alea`] donne les mêmes variantes, sur toutes les machines.
//!
//! # La mesure
//!
//! [`mesurer`] joue la colonie d'une variante, pour une graine, pas à pas jusqu'à sa durée, et rend une [`Mesure`] :
//! le pas du premier contact des deux plaques, le pas où la part remplie atteint 1/2, puis, à la fin, la part remplie,
//! les segments, la longueur totale `L`, la densité, l'issue de l'essai (les codes de la page), `K`, les nœuds élagués
//! et `K / L`.
//!
//! # Les critères, le bilan, le classement
//!
//! Un [`Critere`] donne une valeur par mesure et un [`Sens`]. Le [`Bilan`] d'une variante sur ses graines en donne la
//! médiane, les quartiles ([`quartiles`] : une définition écrite, la même partout), le plus petit et le plus grand.
//! [`classer`] range des bilans par médiane ; [`superiorite`] dit combien de fois, sur toutes les paires (une graine de
//! chaque), une variante bat l'autre.
//!
//! # Le déterminisme
//!
//! `+ - * /`, `sqrt` (par [`crate::colonie3d::Segment3d::longueur`]), `abs`, `floor`, `min`, `max`, `as`, des boucles
//! dans un ordre fixe, des `Vec` et des tris d'ordre total : le même résultat, bit à bit, sur toutes les machines.

use crate::alea::Alea;
use crate::colonie3d::{Colonie3d, ErreurColonie3d, ScenarioColonie3d};
use crate::moule3d::ErreurMoule3d;
use crate::{
    colonie3d::lire_scenario_colonie3d,
    ecrasement::{HYPHE, Plaque, Plaques, ecraser},
    moule3d::{developper_3d, part_remplie},
    nuage3d::Cavite3d,
    vitrine_colonie3d::{DELTA, EPAISSEUR, ISSUE_TRAVERSE, code_d_issue},
};

/// Le côté du cube de la pièce, en cases : `cube 16 16 16`.
pub const COTE: u32 = 16;

/// Le coefficient de diffusion du substrat de la pièce (la ligne `substrat <s> 0.15`).
pub const DIFFUSION: f64 = 0.15;

/// La force du chimiotropisme de la maison, en degrés : celle de `colonie-chimio` (la ligne `chimiotropisme 10`).
pub const FORCE_DE_LA_MAISON: f64 = 10.0;

/// Le plus grand nombre de gouttes d'une variante.
pub const GOUTTES_MAX: usize = 2;

/// Les lignes de la scène `colonie-piece` qu'aucune variante ne change, telles que [`texte`] les écrit ; `cube` est la
/// première, les cinq autres suivent `spore` (et `couplage` est suivie de `chimiotropisme`, s'il est allumé).
pub const LIGNES_FIXES: [&str; 6] = [
    "cube 16 16 16",
    "croissance 0.4 6 35 20",
    "couplage 0.1 0.5",
    "thigmotropisme 35",
    "anastomose 0.5 10",
    "duree 100",
];

/// Les bornes du tirage ([`tirer`]), toutes comprises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bornes {
    /// La quantité uniforme du substrat, en centièmes : de `substrat_centiemes.0 / 100` à `substrat_centiemes.1 / 100`.
    pub substrat_centiemes: (u32, u32),
    /// La quantité d'une goutte, en multiples de [`Bornes::pas_de_goutte`].
    pub goutte_pas: (u32, u32),
    /// Le pas de la quantité d'une goutte.
    pub pas_de_goutte: f64,
    /// Le côté de la section d'une colonne, en cases (selon `x` et selon `y`, tirés à part).
    pub cote_colonne: (u32, u32),
    /// L'épaisseur de la paroi d'une coquille ou d'un tube, en cases.
    pub epaisseur: (u32, u32),
}

/// Les bornes du tirage : le substrat de 0,5 à 2,0 par centièmes ; une goutte de 100 à 1 000 par pas de 50 ; une
/// colonne de section 3 × 3 à 16 × 16 ; une coquille ou un tube de paroi 2 à 5, de côtés `2 · epaisseur + 1` à 16.
pub const BORNES: Bornes = Bornes {
    substrat_centiemes: (50, 200),
    goutte_pas: (2, 20),
    pas_de_goutte: 50.0,
    cote_colonne: (3, 16),
    epaisseur: (2, 5),
};

/// Le moule d'une variante : la cavité, de `z = 0` à `z = 15` (il touche toujours les deux plaques). Les bornes `x0..=x1`
/// et `y0..=y1` sont comprises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moule {
    /// Pas de moule : la cavité est tout le cube (aucune ligne `moule`).
    Plein,
    /// Un pavé vertical `x0..=x1 × y0..=y1 × 0..=15` : la ligne `moule pave x0 y0 0 x1 y1 15`.
    Colonne {
        /// Première colonne.
        x0: u32,
        /// Première ligne.
        y0: u32,
        /// Dernière colonne.
        x1: u32,
        /// Dernière ligne.
        y1: u32,
    },
    /// Une brique creuse fermée : les cases du pavé `x0..=x1 × y0..=y1 × 0..=15` à moins de `epaisseur` cases d'une de
    /// ses six faces (le fond et le couvercle compris) : la ligne `moule coquille x0 y0 0 x1 y1 15 epaisseur`.
    Coquille {
        /// Première colonne.
        x0: u32,
        /// Première ligne.
        y0: u32,
        /// Dernière colonne.
        x1: u32,
        /// Dernière ligne.
        y1: u32,
        /// L'épaisseur de la paroi, en cases.
        epaisseur: u32,
    },
    /// Un tube : le pavé `x0..=x1 × y0..=y1 × 0..=15` moins son trou `x0 + e..=x1 − e × y0 + e..=y1 − e × 0..=15`
    /// (`e` = `epaisseur`), ouvert sur les deux plaques : la ligne `moule pave x0 y0 0 x1 y1 15` puis la ligne
    /// `obstacle x0+e y0+e 0 x1-e y1-e 15`. Une forme proposée par le prototype : c'est la coquille sans fond ni
    /// couvercle.
    Tube {
        /// Première colonne.
        x0: u32,
        /// Première ligne.
        y0: u32,
        /// Dernière colonne.
        x1: u32,
        /// Dernière ligne.
        y1: u32,
        /// L'épaisseur de la paroi, en cases.
        epaisseur: u32,
    },
}

impl Moule {
    /// Vrai si la case `(x, y, z)` du cube est dans la cavité. Hors du cube : faux. Ne panique pour aucun moule, même
    /// invalide (les bornes du trou d'un tube, `x0 + e ≤ x ≤ x1 − e`, se comparent en `u64` : `x0 + e ≤ x` et
    /// `x + e ≤ x1`).
    pub fn libre(&self, x: u32, y: u32, z: u32) -> bool {
        if x >= COTE || y >= COTE || z >= COTE {
            return false;
        }
        match *self {
            Moule::Plein => true,
            Moule::Colonne { x0, y0, x1, y1 } => x0 <= x && x <= x1 && y0 <= y && y <= y1,
            Moule::Coquille { x0, y0, x1, y1, epaisseur } => {
                if !(x0 <= x && x <= x1 && y0 <= y && y <= y1) {
                    return false;
                }
                x - x0 < epaisseur
                    || x1 - x < epaisseur
                    || y - y0 < epaisseur
                    || y1 - y < epaisseur
                    || z < epaisseur
                    || (COTE - 1) - z < epaisseur
            }
            Moule::Tube { x0, y0, x1, y1, epaisseur } => {
                if !(x0 <= x && x <= x1 && y0 <= y && y <= y1) {
                    return false;
                }
                let e = u64::from(epaisseur);
                let dans_le_trou = u64::from(x0) + e <= u64::from(x)
                    && u64::from(x) + e <= u64::from(x1)
                    && u64::from(y0) + e <= u64::from(y)
                    && u64::from(y) + e <= u64::from(y1);
                !dans_le_trou
            }
        }
    }

    /// Les cases de la cavité, dans l'ordre `z`, puis `y`, puis `x` croissants.
    pub fn cases(&self) -> Vec<(u32, u32, u32)> {
        let mut cases = Vec::new();
        for z in 0..COTE {
            for y in 0..COTE {
                for x in 0..COTE {
                    if self.libre(x, y, z) {
                        cases.push((x, y, z));
                    }
                }
            }
        }
        cases
    }

    /// Le nom de la forme : `plein`, `colonne`, `coquille` ou `tube`.
    pub fn nom(&self) -> &'static str {
        match self {
            Moule::Plein => "plein",
            Moule::Colonne { .. } => "colonne",
            Moule::Coquille { .. } => "coquille",
            Moule::Tube { .. } => "tube",
        }
    }
}

/// Une goutte de nourriture : la ligne `nourriture x y z quantite`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goutte {
    /// Colonne de la goutte.
    pub x: u32,
    /// Ligne de la goutte.
    pub y: u32,
    /// Profondeur de la goutte.
    pub z: u32,
    /// La quantité déposée dans la case, en plus du substrat uniforme.
    pub quantite: f64,
}

/// Ce que la recherche change de la scène `colonie-piece` (le moule, la spore, la nourriture), plus le chimiotropisme de
/// la maison, que [`tirer`] n'allume jamais mais qu'une variante écrite à la main peut porter.
#[derive(Clone, Debug, PartialEq)]
pub struct Variante {
    /// Le moule.
    pub moule: Moule,
    /// La case de la spore, dans la cavité.
    pub spore: (u32, u32, u32),
    /// La quantité de substrat déposée dans chaque case (la ligne `substrat <s> 0.15`).
    pub substrat: f64,
    /// Les gouttes, dans l'ordre des lignes `nourriture` (au plus [`GOUTTES_MAX`]).
    pub gouttes: Vec<Goutte>,
    /// Le chimiotropisme de la maison (`chimiotropisme 10`) ; seulement s'il y a au moins une goutte.
    pub chimiotropisme: bool,
}

impl Variante {
    /// La variante 0 : la scène `colonie-piece` exactement (pas de moule, la spore en `(8, 8, 0)`, le substrat 1, ni
    /// goutte ni chimiotropisme).
    pub fn ordinaire() -> Variante {
        Variante { moule: Moule::Plein, spore: (8, 8, 0), substrat: 1.0, gouttes: Vec::new(), chimiotropisme: false }
    }

    /// Vérifie que la variante décrit une scène constructible : le moule dans le cube (une colonne d'au moins une case
    /// de côté ; une coquille ou un tube de paroi au moins 1 et de côtés au moins `2 · epaisseur + 1`), la spore et
    /// chaque goutte dans la cavité, le substrat et chaque quantité finis et positifs ou nuls, au plus
    /// [`GOUTTES_MAX`] gouttes, et le chimiotropisme seulement avec une goutte. Les côtés se comparent en `u64`
    /// (`x1 − x0 ≥ 2 · epaisseur`, après `x0 ≤ x1`) : aucune variante ne fait paniquer la vérification.
    ///
    /// # Errors
    ///
    /// [`ErreurVariante::Invalide`] avec le nom de la **première** faute, dans cet ordre : `moule`, `spore` (la case de
    /// la spore hors de la cavité), `substrat`, `goutte` (plus de [`GOUTTES_MAX`] gouttes, une quantité qui n'est pas
    /// finie et positive ou nulle, ou une case hors de la cavité), `chimiotropisme` (allumé sans goutte).
    pub fn verifier(&self) -> Result<(), ErreurVariante> {
        let moule_valide = match self.moule {
            Moule::Plein => true,
            Moule::Colonne { x0, y0, x1, y1 } => x0 <= x1 && y0 <= y1 && x1 < COTE && y1 < COTE,
            Moule::Coquille { x0, y0, x1, y1, epaisseur } | Moule::Tube { x0, y0, x1, y1, epaisseur } => {
                x0 <= x1
                    && y0 <= y1
                    && x1 < COTE
                    && y1 < COTE
                    && epaisseur >= 1
                    && u64::from(x1 - x0) >= 2 * u64::from(epaisseur)
                    && u64::from(y1 - y0) >= 2 * u64::from(epaisseur)
            }
        };
        if !moule_valide {
            return Err(ErreurVariante::Invalide("moule"));
        }
        if !self.moule.libre(self.spore.0, self.spore.1, self.spore.2) {
            return Err(ErreurVariante::Invalide("spore"));
        }
        if !est_un_nombre_non_negatif(self.substrat) {
            return Err(ErreurVariante::Invalide("substrat"));
        }
        if self.gouttes.len() > GOUTTES_MAX
            || self.gouttes.iter().any(|g| !est_un_nombre_non_negatif(g.quantite) || !self.moule.libre(g.x, g.y, g.z))
        {
            return Err(ErreurVariante::Invalide("goutte"));
        }
        if self.chimiotropisme && self.gouttes.is_empty() {
            return Err(ErreurVariante::Invalide("chimiotropisme"));
        }
        Ok(())
    }

    /// Vrai si la variante est dans les bornes du tirage ([`BORNES`]) : celles d'une variante que [`tirer`] peut
    /// rendre. La variante 0 l'est. Exactement : [`Variante::verifier`] l'accepte, le chimiotropisme est éteint, le
    /// substrat vaut `k as f64 / 100.0` pour un entier `k` de 50 à 200, chaque quantité vaut `50.0 * k as f64` pour un
    /// entier `k` de 2 à 20, une colonne a ses deux côtés (`x1 − x0 + 1` et `y1 − y0 + 1`) de 3 à 16, une coquille ou
    /// un tube a son épaisseur de 2 à 5 (ses côtés suivent de [`Variante::verifier`]). Le plein n'a pas d'autre borne.
    pub fn dans_les_bornes(&self) -> bool {
        if self.verifier().is_err() || self.chimiotropisme {
            return false;
        }
        if !parmi_les_bits(self.substrat, BORNES.substrat_centiemes.0, BORNES.substrat_centiemes.1, |k| {
            k as f64 / 100.0
        }) {
            return false;
        }
        for goutte in &self.gouttes {
            if !parmi_les_bits(goutte.quantite, BORNES.goutte_pas.0, BORNES.goutte_pas.1, |k| {
                BORNES.pas_de_goutte * k as f64
            }) {
                return false;
            }
        }
        match self.moule {
            Moule::Plein => true,
            Moule::Colonne { x0, y0, x1, y1 } => {
                let largeur = x1 - x0 + 1;
                let hauteur = y1 - y0 + 1;
                (BORNES.cote_colonne.0..=BORNES.cote_colonne.1).contains(&largeur)
                    && (BORNES.cote_colonne.0..=BORNES.cote_colonne.1).contains(&hauteur)
            }
            Moule::Coquille { epaisseur, .. } | Moule::Tube { epaisseur, .. } => {
                (BORNES.epaisseur.0..=BORNES.epaisseur.1).contains(&epaisseur)
            }
        }
    }
}

/// Pourquoi une variante est refusée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErreurVariante {
    /// Un morceau du texte (une ligne, ou un morceau entre deux ` ; `) illisible ou étranger à la recherche ; porte son
    /// numéro, à partir de 1, en comptant tous les morceaux, vides compris (une ligne de commentaire en est un).
    Morceau(usize),
    /// Une directive répétée ; porte son nom : `substrat`, `spore`, `moule` (deux lignes `moule`, de même forme ou
    /// non), `obstacle` ou `chimiotropisme`.
    EnDouble(&'static str),
    /// Une directive obligatoire absente (`substrat` ou `spore`) ; porte son nom.
    Manquante(&'static str),
    /// Une variante qui ne décrit pas une scène constructible ; porte le nom de ce qui ne va pas (voir
    /// [`Variante::verifier`]).
    Invalide(&'static str),
    /// Le moule du texte est refusé par [`developper_3d`].
    Moule(ErreurMoule3d),
    /// Le scénario est refusé par [`lire_scenario_colonie3d`] ou par [`Colonie3d::nouvelle`].
    Colonie(ErreurColonie3d),
}

// ---------------------------------------------------------------------------------------------------------------------
// Le texte
// ---------------------------------------------------------------------------------------------------------------------

/// Le scénario de la variante, une directive par ligne, chaque ligne finie par `\n`, dans l'ordre dit dans la doc du
/// module ; les nombres écrits par `{}`. Il porte une ligne `moule` pour une colonne, une coquille ou un tube : il se
/// lit après [`developper_3d`] (voir [`scenario`]). Ne panique pour aucune variante, même invalide : les quatre nombres
/// de la ligne `obstacle` d'un tube (`x0 + e`, `y0 + e`, `x1 − e`, `y1 − e`) se calculent en `i64`.
pub fn texte(v: &Variante) -> String {
    let mut rendu = String::new();
    rendu.push_str(LIGNES_FIXES[0]);
    rendu.push('\n');
    rendu.push_str(&format!("substrat {} {}\n", v.substrat, DIFFUSION));
    match v.moule {
        Moule::Plein => {}
        Moule::Colonne { x0, y0, x1, y1 } => {
            rendu.push_str(&format!("moule pave {x0} {y0} 0 {x1} {y1} 15\n"));
        }
        Moule::Coquille { x0, y0, x1, y1, epaisseur } => {
            rendu.push_str(&format!("moule coquille {x0} {y0} 0 {x1} {y1} 15 {epaisseur}\n"));
        }
        Moule::Tube { x0, y0, x1, y1, epaisseur } => {
            rendu.push_str(&format!("moule pave {x0} {y0} 0 {x1} {y1} 15\n"));
            let (x0, y0, x1, y1, e) =
                (i64::from(x0), i64::from(y0), i64::from(x1), i64::from(y1), i64::from(epaisseur));
            rendu.push_str(&format!("obstacle {} {} 0 {} {} 15\n", x0 + e, y0 + e, x1 - e, y1 - e));
        }
    }
    for goutte in &v.gouttes {
        rendu.push_str(&format!("nourriture {} {} {} {}\n", goutte.x, goutte.y, goutte.z, goutte.quantite));
    }
    rendu.push_str(&format!("spore {} {} {}\n", v.spore.0, v.spore.1, v.spore.2));
    rendu.push_str(LIGNES_FIXES[1]);
    rendu.push('\n');
    rendu.push_str(LIGNES_FIXES[2]);
    rendu.push('\n');
    if v.chimiotropisme {
        rendu.push_str(&format!("chimiotropisme {}\n", FORCE_DE_LA_MAISON));
    }
    for fixe in &LIGNES_FIXES[3..] {
        rendu.push_str(fixe);
        rendu.push('\n');
    }
    rendu
}

/// Les lignes de [`texte`] qui changent d'une variante à l'autre (celles qui ne sont pas dans [`LIGNES_FIXES`]), dans
/// le même ordre, jointes par ` ; `, sans fin de ligne. La variante 0 : `substrat 1 0.15 ; spore 8 8 0`.
pub fn ligne(v: &Variante) -> String {
    texte(v).lines().filter(|ligne| !LIGNES_FIXES.contains(ligne)).collect::<Vec<&str>>().join(" ; ")
}

/// Relit une variante : le texte de [`texte`], celui de [`ligne`], ou le fichier `scenarios/colonie-piece.txt`.
///
/// Le texte est coupé en lignes ([`str::lines`]), puis chaque ligne qui ne commence pas par `#` (blancs de tête ôtés)
/// en morceaux aux `;` ; une ligne de commentaire est un seul morceau, même si elle porte un `;`. Chaque morceau est
/// débarrassé de ses blancs ; un morceau vide ou qui commence par `#` est ignoré. Les mots d'un morceau sont ceux de
/// [`str::split_whitespace`]. Un morceau dont les mots sont ceux d'une ligne de [`LIGNES_FIXES`] est accepté, autant
/// de fois qu'il paraît (et peut manquer). Les autres :
///
/// - `substrat <s> <d>` : obligatoire et unique, `s` fini et positif ou nul, `d` égal à [`DIFFUSION`] ;
/// - `spore <x> <y> <z>` : obligatoire et unique ;
/// - `moule pave <x0> <y0> 0 <x1> <y1> 15` (une colonne, ou un tube s'il y a son trou) ou
///   `moule coquille <x0> <y0> 0 <x1> <y1> 15 <e>` : au plus une ligne `moule` ;
/// - `obstacle <a> <b> 0 <c> <d> 15` : au plus une, avec une ligne `moule pave`, et seulement si c'est le trou d'un tube
///   (`a − x0 = b − y0 = x1 − c = y1 − d = e ≥ 1`) ;
/// - `nourriture <x> <y> <z> <q>` : se répète, `q` fini et positif ou nul ; les gouttes gardent l'ordre des lignes ;
/// - `chimiotropisme <f>` : au plus une fois, `f` égal à [`FORCE_DE_LA_MAISON`].
///
/// Un entier (une coordonnée, une épaisseur, et le `0` et le `15` des lignes `moule` et `obstacle`, comparés en
/// nombres) s'écrit en chiffres décimaux seulement, sans signe ni point, et tient dans un `u32` ; un nombre (`s`, `d`,
/// `q`, `f`) se lit par `str::parse::<f64>`. L'ordre des morceaux ne compte pas, sauf celui des `nourriture`. Puis
/// la variante est vérifiée ([`Variante::verifier`]). Pour toute variante `v` valide, `lire(&texte(&v))` et
/// `lire(&ligne(&v))` rendent `v`, au bit près.
///
/// # Errors
///
/// Les morceaux se lisent dans l'ordre, et la première faute rend son erreur : [`ErreurVariante::Morceau`] pour un
/// morceau illisible ou étranger (une ligne fixe différente comprise, un mot de trop ou de moins, un nombre hors de sa
/// règle), puis, pour un morceau lisible, [`ErreurVariante::EnDouble`]. Une fois tous les morceaux lus :
/// [`ErreurVariante::Manquante`] (`substrat`, puis `spore`), puis [`ErreurVariante::Invalide`]`("moule")` pour une
/// ligne `obstacle` qui n'est pas le trou d'un tube (sans ligne `moule pave`, avec une coquille, ou des écarts qui ne
/// sont pas une même épaisseur `e ≥ 1`), puis les erreurs de [`Variante::verifier`].
pub fn lire(source: &str) -> Result<Variante, ErreurVariante> {
    let mut substrat: Option<f64> = None;
    let mut spore: Option<(u32, u32, u32)> = None;
    let mut moule: Option<MouleLu> = None;
    let mut obstacle: Option<(u32, u32, u32, u32)> = None;
    let mut gouttes: Vec<Goutte> = Vec::new();
    let mut chimiotropisme = false;
    let mut numero = 0usize;
    for ligne_brute in source.lines() {
        let morceaux: Vec<&str> = if ligne_brute.trim_start().starts_with('#') {
            vec![ligne_brute]
        } else {
            ligne_brute.split(';').collect()
        };
        for brut in morceaux {
            numero += 1;
            let morceau = brut.trim();
            if morceau.is_empty() || morceau.starts_with('#') {
                continue;
            }
            let mots: Vec<&str> = morceau.split_whitespace().collect();
            if est_fixe(&mots) {
                continue;
            }
            match mots.as_slice() {
                ["substrat", s, d] => {
                    let s: f64 = s.parse().ok().ok_or(ErreurVariante::Morceau(numero))?;
                    if !est_un_nombre_non_negatif(s) {
                        return Err(ErreurVariante::Morceau(numero));
                    }
                    let d: f64 = d.parse().ok().ok_or(ErreurVariante::Morceau(numero))?;
                    if d != DIFFUSION {
                        return Err(ErreurVariante::Morceau(numero));
                    }
                    if substrat.is_some() {
                        return Err(ErreurVariante::EnDouble("substrat"));
                    }
                    substrat = Some(s);
                }
                ["spore", x, y, z] => {
                    let x = entier_u32(x).ok_or(ErreurVariante::Morceau(numero))?;
                    let y = entier_u32(y).ok_or(ErreurVariante::Morceau(numero))?;
                    let z = entier_u32(z).ok_or(ErreurVariante::Morceau(numero))?;
                    if spore.is_some() {
                        return Err(ErreurVariante::EnDouble("spore"));
                    }
                    spore = Some((x, y, z));
                }
                ["moule", reste @ ..] => {
                    let lu = lire_moule(reste).ok_or(ErreurVariante::Morceau(numero))?;
                    if moule.is_some() {
                        return Err(ErreurVariante::EnDouble("moule"));
                    }
                    moule = Some(lu);
                }
                ["obstacle", a, b, z0, c, d, z1] => {
                    let a = entier_u32(a).ok_or(ErreurVariante::Morceau(numero))?;
                    let b = entier_u32(b).ok_or(ErreurVariante::Morceau(numero))?;
                    let z0 = entier_u32(z0).ok_or(ErreurVariante::Morceau(numero))?;
                    let c = entier_u32(c).ok_or(ErreurVariante::Morceau(numero))?;
                    let d = entier_u32(d).ok_or(ErreurVariante::Morceau(numero))?;
                    let z1 = entier_u32(z1).ok_or(ErreurVariante::Morceau(numero))?;
                    if z0 != 0 || z1 != 15 {
                        return Err(ErreurVariante::Morceau(numero));
                    }
                    if obstacle.is_some() {
                        return Err(ErreurVariante::EnDouble("obstacle"));
                    }
                    obstacle = Some((a, b, c, d));
                }
                ["nourriture", x, y, z, q] => {
                    let x = entier_u32(x).ok_or(ErreurVariante::Morceau(numero))?;
                    let y = entier_u32(y).ok_or(ErreurVariante::Morceau(numero))?;
                    let z = entier_u32(z).ok_or(ErreurVariante::Morceau(numero))?;
                    let quantite: f64 = q.parse().ok().ok_or(ErreurVariante::Morceau(numero))?;
                    if !est_un_nombre_non_negatif(quantite) {
                        return Err(ErreurVariante::Morceau(numero));
                    }
                    gouttes.push(Goutte { x, y, z, quantite });
                }
                ["chimiotropisme", f] => {
                    let f: f64 = f.parse().ok().ok_or(ErreurVariante::Morceau(numero))?;
                    if f != FORCE_DE_LA_MAISON {
                        return Err(ErreurVariante::Morceau(numero));
                    }
                    if chimiotropisme {
                        return Err(ErreurVariante::EnDouble("chimiotropisme"));
                    }
                    chimiotropisme = true;
                }
                _ => return Err(ErreurVariante::Morceau(numero)),
            }
        }
    }
    let substrat = substrat.ok_or(ErreurVariante::Manquante("substrat"))?;
    let spore = spore.ok_or(ErreurVariante::Manquante("spore"))?;
    let moule = match (moule, obstacle) {
        (None, None) => Moule::Plein,
        (Some(MouleLu::Pave { x0, y0, x1, y1 }), None) => Moule::Colonne { x0, y0, x1, y1 },
        (Some(MouleLu::Coquille { x0, y0, x1, y1, epaisseur }), None) => Moule::Coquille { x0, y0, x1, y1, epaisseur },
        (Some(MouleLu::Pave { x0, y0, x1, y1 }), Some((a, b, c, d))) => {
            let e = i64::from(a) - i64::from(x0);
            if e < 1
                || i64::from(b) - i64::from(y0) != e
                || i64::from(x1) - i64::from(c) != e
                || i64::from(y1) - i64::from(d) != e
            {
                return Err(ErreurVariante::Invalide("moule"));
            }
            let epaisseur = u32::try_from(e).map_err(|_| ErreurVariante::Invalide("moule"))?;
            Moule::Tube { x0, y0, x1, y1, epaisseur }
        }
        (None, Some(_)) | (Some(MouleLu::Coquille { .. }), Some(_)) => {
            return Err(ErreurVariante::Invalide("moule"));
        }
    };
    let variante = Variante { moule, spore, substrat, gouttes, chimiotropisme };
    variante.verifier()?;
    Ok(variante)
}

/// Le scénario de la variante : [`texte`], développé par [`developper_3d`], lu par [`lire_scenario_colonie3d`].
///
/// # Errors
///
/// Celles de [`Variante::verifier`], puis [`ErreurVariante::Moule`] et [`ErreurVariante::Colonie`].
pub fn scenario(v: &Variante) -> Result<ScenarioColonie3d, ErreurVariante> {
    v.verifier()?;
    let developpe = developper_3d(&texte(v)).map_err(ErreurVariante::Moule)?;
    lire_scenario_colonie3d(&developpe).map_err(ErreurVariante::Colonie)
}

/// La colonie de la variante pour cette graine, au temps 0 : [`Colonie3d::nouvelle`] du [`scenario`].
///
/// # Errors
///
/// Celles de [`scenario`], puis [`ErreurVariante::Colonie`].
pub fn colonie(v: &Variante, graine: u64) -> Result<Colonie3d, ErreurVariante> {
    let scenario = scenario(v)?;
    Colonie3d::nouvelle(&scenario, graine).map_err(ErreurVariante::Colonie)
}

// ---------------------------------------------------------------------------------------------------------------------
// Le tirage
// ---------------------------------------------------------------------------------------------------------------------

/// Une variante au hasard, dans les bornes de [`BORNES`]. Chaque tirage d'un entier de `a` à `b` (compris) est
/// `a + alea.suivant() % (b − a + 1)`, en `u64` ; un seul [`Alea::suivant`] par tirage, dans cet ordre :
///
/// 1. la forme, de 0 à 3 : `Plein`, `Colonne`, `Coquille`, `Tube` ;
/// 2. pour une colonne : le côté `w` selon `x` puis `h` selon `y` (de 3 à 16, [`Bornes::cote_colonne`]), puis `x0`
///    (de 0 à `16 − w`) et `y0` (de 0 à `16 − h`) ; pour une coquille ou un tube : l'épaisseur `e` (de 2 à 5,
///    [`Bornes::epaisseur`]), puis `w` et `h` (de `2e + 1` à 16), puis `x0` et `y0`. Dans les deux cas,
///    `x1 = x0 + w − 1` et `y1 = y0 + h − 1` ;
/// 3. la spore : la `k`-ième case de [`Moule::cases`] (l'ordre `z`, `y`, `x`), `k` de 0 au nombre de cases moins 1 ;
/// 4. le substrat, en centièmes (de 50 à 200) : `k as f64 / 100.0` ;
/// 5. le nombre de gouttes (de 0 à 2), puis pour chacune sa case (comme la spore) et sa quantité (`50.0 * k as f64`,
///    `k` de 2 à 20).
///
/// Le chimiotropisme n'est jamais tiré : il reste éteint, comme dans la pièce. Un tirage appelle donc
/// [`Alea::suivant`] `1 + f + 3 + 2 g` fois, où `f` vaut 0 (plein), 4 (colonne) ou 5 (coquille, tube) et `g` est le
/// nombre de gouttes.
pub fn tirer(alea: &mut Alea) -> Variante {
    let cote = u64::from(COTE);
    let forme = tirage(alea, 0, 3);
    let moule = match forme {
        0 => Moule::Plein,
        1 => {
            let w = tirage(alea, u64::from(BORNES.cote_colonne.0), u64::from(BORNES.cote_colonne.1));
            let h = tirage(alea, u64::from(BORNES.cote_colonne.0), u64::from(BORNES.cote_colonne.1));
            let x0 = tirage(alea, 0, cote - w) as u32;
            let y0 = tirage(alea, 0, cote - h) as u32;
            Moule::Colonne { x0, y0, x1: x0 + w as u32 - 1, y1: y0 + h as u32 - 1 }
        }
        _ => {
            let e = tirage(alea, u64::from(BORNES.epaisseur.0), u64::from(BORNES.epaisseur.1));
            let w = tirage(alea, 2 * e + 1, cote);
            let h = tirage(alea, 2 * e + 1, cote);
            let x0 = tirage(alea, 0, cote - w) as u32;
            let y0 = tirage(alea, 0, cote - h) as u32;
            let x1 = x0 + w as u32 - 1;
            let y1 = y0 + h as u32 - 1;
            let epaisseur = e as u32;
            if forme == 2 {
                Moule::Coquille { x0, y0, x1, y1, epaisseur }
            } else {
                Moule::Tube { x0, y0, x1, y1, epaisseur }
            }
        }
    };
    let cases = moule.cases();
    let k = tirage(alea, 0, cases.len() as u64 - 1);
    let spore = cases[k as usize];
    let centiemes = tirage(alea, u64::from(BORNES.substrat_centiemes.0), u64::from(BORNES.substrat_centiemes.1));
    let substrat = centiemes as f64 / 100.0;
    let nombre = tirage(alea, 0, GOUTTES_MAX as u64);
    let mut gouttes = Vec::new();
    for _ in 0..nombre {
        let k = tirage(alea, 0, cases.len() as u64 - 1);
        let (x, y, z) = cases[k as usize];
        let pas = tirage(alea, u64::from(BORNES.goutte_pas.0), u64::from(BORNES.goutte_pas.1));
        let quantite = BORNES.pas_de_goutte * pas as f64;
        gouttes.push(Goutte { x, y, z, quantite });
    }
    Variante { moule, spore, substrat, gouttes, chimiotropisme: false }
}

// ---------------------------------------------------------------------------------------------------------------------
// La mesure
// ---------------------------------------------------------------------------------------------------------------------

/// Ce qu'on mesure d'une variante pour une graine : la colonie jouée pas à pas jusqu'à sa durée, puis écrasée.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesure {
    /// La graine de la colonie.
    pub graine: u64,
    /// Le premier pas (de 0 à la durée, les deux compris) où les bouts des filaments touchent les deux plaques (la règle
    /// de `mycelium_colonie_plaques_touchees` : un bout, `z0` ou `z1` d'un segment, dont [`Plaques::plaque`] dit
    /// [`Plaque::Bas`], et un bout dont il dit [`Plaque::Haut`], avec `Plaques { profondeur, epaisseur: EPAISSEUR }`,
    /// `profondeur` celle du scénario, 16) ; `None` s'ils ne les touchent jamais.
    pub premier_contact: Option<u32>,
    /// Le premier pas (de 0 à la durée, les deux compris) où [`part_remplie`] vaut au moins 1/2 (`>= 0.5` : une part
    /// d'exactement 1/2 compte) ; `None` s'il n'y en a pas.
    pub mi_remplissage: Option<u32>,
    /// [`part_remplie`] à la fin.
    pub part_remplie: f64,
    /// Le nombre de segments à la fin.
    pub segments: usize,
    /// La longueur totale `L` à la fin : partant de `0.0`, la somme des [`crate::colonie3d::Segment3d::longueur`], dans
    /// l'ordre des segments.
    pub longueur: f64,
    /// La densité à la fin ([`Cavite3d::densite`]) ; `None` si elle n'existe pas.
    pub densite: Option<f64>,
    /// Le code d'issue de l'essai, celui de la page ([`code_d_issue`]) : 1 relie les plaques, 2 ne les relie pas, 3
    /// mécanisme, 4 trop grande, 5 autre refus.
    pub issue: u32,
    /// `K`, en µN par case : strictement positive (issue 1), nulle (issue 2) ; `None` pour un refus (issues 3 à 5).
    pub raideur: Option<f64>,
    /// Le nombre de nœuds du réseau élagué (issues 1 et 2) ; 0 pour un refus.
    pub noeuds: usize,
    /// `K / L` : `0.0` si `K` est nulle, `K / L` sinon ; `None` pour un refus.
    pub raideur_par_longueur: Option<f64>,
}

/// Mesure la variante pour cette graine. La colonie ([`colonie`]) est regardée à son temps 0, puis après chaque
/// [`Colonie3d::avancer`], jusqu'à sa durée : le premier pas où les deux plaques sont touchées (les segments ne font
/// que s'ajouter : on ne lit que les nouveaux, et le résultat est celui d'une lecture de tous) et le premier pas où
/// [`part_remplie`] `>= 0.5`. À la fin : [`part_remplie`], les segments, `L`, la densité ([`Cavite3d::de`] puis
/// [`Cavite3d::densite`]), et l'essai [`ecraser`]`(&colonie, `[`HYPHE`]`, `[`EPAISSEUR`]`, `[`DELTA`]`)`.
///
/// # Errors
///
/// Celles de [`colonie`] : une variante qui ne décrit pas une scène constructible.
pub fn mesurer(v: &Variante, graine: u64) -> Result<Mesure, ErreurVariante> {
    let mut colonie = colonie(v, graine)?;
    let duree = colonie.duree();
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: EPAISSEUR };
    let mut premier_contact = None;
    let mut mi_remplissage = None;
    let mut bas = false;
    let mut haut = false;
    let mut lus = 0usize;
    for t in 0..=duree {
        if premier_contact.is_none() {
            for segment in &colonie.segments()[lus..] {
                for z in [segment.z0, segment.z1] {
                    match plaques.plaque(z) {
                        Plaque::Bas => bas = true,
                        Plaque::Haut => haut = true,
                        Plaque::Aucune => {}
                    }
                }
            }
            lus = colonie.segments().len();
            if bas && haut {
                premier_contact = Some(t);
            }
        }
        if mi_remplissage.is_none() && part_remplie(&colonie) >= 0.5 {
            mi_remplissage = Some(t);
        }
        if t < duree {
            colonie.avancer();
        }
    }
    let part = part_remplie(&colonie);
    let segments = colonie.segments().len();
    let mut longueur = 0.0;
    for segment in colonie.segments() {
        longueur += segment.longueur();
    }
    let densite = Cavite3d::de(&colonie).densite(colonie.segments());
    let resultat = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA);
    let issue = code_d_issue(&resultat);
    let (raideur, noeuds, raideur_par_longueur) = match resultat {
        Ok(essai) => {
            let k = essai.poussee.raideur;
            let rapport = if k == 0.0 { 0.0 } else { k / longueur };
            (Some(k), essai.graphe.noeuds.len(), Some(rapport))
        }
        Err(_) => (None, 0, None),
    };
    Ok(Mesure {
        graine,
        premier_contact,
        mi_remplissage,
        part_remplie: part,
        segments,
        longueur,
        densite,
        issue,
        raideur,
        noeuds,
        raideur_par_longueur,
    })
}

/// La ligne d'une mesure de la variante `variante`, sans fin de ligne, treize mots séparés par une espace, chaque nombre
/// écrit par `{}` (pour un `f64`, le texte le plus court qui redonne le même nombre, sans exposant :
/// `0.000030329857109409228`, et `0` pour zéro) et une valeur absente par `-` :
///
/// `mesure <variante> <graine> <issue> <premier contact> <mi-remplissage> <part remplie> <segments> <L> <densité> <K>
/// <nœuds> <K/L>`
pub fn ligne_de_mesure(variante: usize, m: &Mesure) -> String {
    format!(
        "mesure {} {} {} {} {} {} {} {} {} {} {} {}",
        variante,
        m.graine,
        m.issue,
        texte_de_l_option(m.premier_contact),
        texte_de_l_option(m.mi_remplissage),
        m.part_remplie,
        m.segments,
        m.longueur,
        texte_de_l_option(m.densite),
        texte_de_l_option(m.raideur),
        m.noeuds,
        texte_de_l_option(m.raideur_par_longueur),
    )
}

/// Relit une ligne de [`ligne_de_mesure`] : `(variante, mesure)`, au bit près ; `None` si elle est mal écrite. Les mots
/// sont ceux de [`str::split_whitespace`] : il en faut treize, le premier `mesure`, chacun des autres lu par
/// `str::parse` de son type (`-` pour une valeur absente, là où elle peut manquer), sans autre vérification.
pub fn lire_mesure(source: &str) -> Option<(usize, Mesure)> {
    let mots: Vec<&str> = source.split_whitespace().collect();
    if mots.len() != 13 || mots[0] != "mesure" {
        return None;
    }
    let variante: usize = mots[1].parse().ok()?;
    let graine: u64 = mots[2].parse().ok()?;
    let issue: u32 = mots[3].parse().ok()?;
    let premier_contact = lire_option::<u32>(mots[4])?;
    let mi_remplissage = lire_option::<u32>(mots[5])?;
    let part_remplie: f64 = mots[6].parse().ok()?;
    let segments: usize = mots[7].parse().ok()?;
    let longueur: f64 = mots[8].parse().ok()?;
    let densite = lire_option::<f64>(mots[9])?;
    let raideur = lire_option::<f64>(mots[10])?;
    let noeuds: usize = mots[11].parse().ok()?;
    let raideur_par_longueur = lire_option::<f64>(mots[12])?;
    Some((
        variante,
        Mesure {
            graine,
            premier_contact,
            mi_remplissage,
            part_remplie,
            segments,
            longueur,
            densite,
            issue,
            raideur,
            noeuds,
            raideur_par_longueur,
        },
    ))
}

// ---------------------------------------------------------------------------------------------------------------------
// Les critères, le bilan, le classement
// ---------------------------------------------------------------------------------------------------------------------

/// Le sens d'un critère.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sens {
    /// Plus grand, meilleur.
    PlusGrand,
    /// Plus petit, meilleur.
    PlusPetit,
}

impl Sens {
    /// Vrai si `a` bat `b` strictement : `a > b` (plus grand meilleur) ou `a < b` (plus petit meilleur). Deux
    /// `f64::INFINITY` sont égaux.
    pub fn bat(self, a: f64, b: f64) -> bool {
        match self {
            Sens::PlusGrand => a > b,
            Sens::PlusPetit => a < b,
        }
    }
}

/// Un critère de classement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Critere {
    /// La raideur `K` (plus grande, meilleure).
    Raideur,
    /// La raideur pour son poids, `K / L` (plus grande, meilleure).
    RaideurParPoids,
    /// Le temps de remplissage : le pas où la part remplie atteint 1/2 (plus petit, meilleur).
    Remplissage,
}

impl Critere {
    /// Les trois critères, dans cet ordre.
    pub const TOUS: [Critere; 3] = [Critere::Raideur, Critere::RaideurParPoids, Critere::Remplissage];

    /// Le nom du critère : `raideur`, `raideur-par-poids` ou `remplissage`.
    pub fn nom(self) -> &'static str {
        match self {
            Critere::Raideur => "raideur",
            Critere::RaideurParPoids => "raideur-par-poids",
            Critere::Remplissage => "remplissage",
        }
    }

    /// Le sens du critère : plus grand meilleur pour la raideur et la raideur pour son poids, plus petit meilleur pour le
    /// remplissage.
    pub fn sens(self) -> Sens {
        match self {
            Critere::Raideur | Critere::RaideurParPoids => Sens::PlusGrand,
            Critere::Remplissage => Sens::PlusPetit,
        }
    }

    /// La valeur d'une mesure : `K` ; `K / L` ; le pas de mi-remplissage en `f64`, `f64::INFINITY` s'il n'est pas
    /// atteint. **Un refus** (issues 3 à 5, sans `K`) **vaut 0** pour la raideur et la raideur pour son poids : la pire
    /// valeur, celle d'une colonie qui ne relie pas les plaques. Le remplissage ne dépend pas de l'essai. Seuls les
    /// champs comptent, jamais l'issue : `m.raideur`, `m.raideur_par_longueur` (`0.0` s'il manque) et
    /// `m.mi_remplissage`.
    pub fn valeur(self, m: &Mesure) -> f64 {
        match self {
            Critere::Raideur => m.raideur.unwrap_or(0.0),
            Critere::RaideurParPoids => m.raideur_par_longueur.unwrap_or(0.0),
            Critere::Remplissage => match m.mi_remplissage {
                Some(pas) => f64::from(pas),
                None => f64::INFINITY,
            },
        }
    }
}

/// La médiane : les valeurs triées par ordre croissant ([`f64::total_cmp`] : `-0.0` avant `0.0`, l'infini en
/// dernier), celle du milieu pour un nombre impair, `(a + b) / 2.0` pour les deux du milieu `a ≤ b` d'un nombre pair
/// (écrit ainsi, pas `a + (b − a) / 2.0`) ; `None` sans valeur.
pub fn mediane(valeurs: &[f64]) -> Option<f64> {
    if valeurs.is_empty() {
        return None;
    }
    let mut triees = valeurs.to_vec();
    triees.sort_by(f64::total_cmp);
    let n = triees.len();
    if n % 2 == 1 { Some(triees[n / 2]) } else { Some((triees[n / 2 - 1] + triees[n / 2]) / 2.0) }
}

/// Les quartiles `[q1, médiane, q3]`, par les **charnières de Tukey** : les `n` valeurs triées par ordre croissant,
/// `q1` est la [`mediane`] des `⌈n/2⌉` plus petites, `q3` celle des `⌈n/2⌉` plus grandes (pour un `n` impair, la
/// médiane est dans les deux moitiés). Pour 6 valeurs `x0 ≤ … ≤ x5` : `[x1, (x2 + x3) / 2, x4]` ; pour 40 :
/// `[(x9 + x10) / 2, (x19 + x20) / 2, (x29 + x30) / 2]` ; pour 1 : la valeur trois fois. `None` sans valeur.
pub fn quartiles(valeurs: &[f64]) -> Option<[f64; 3]> {
    if valeurs.is_empty() {
        return None;
    }
    let mut triees = valeurs.to_vec();
    triees.sort_by(f64::total_cmp);
    let n = triees.len();
    let moitie = n.div_ceil(2);
    let q1 = mediane(&triees[..moitie])?;
    let median = mediane(&triees)?;
    let q3 = mediane(&triees[n - moitie..])?;
    Some([q1, median, q3])
}

/// L'écart interquartile `q3 − q1` ; `0.0` si `q3 == q1` (deux `f64::INFINITY` compris) ; `None` sans valeur.
pub fn ecart_interquartile(valeurs: &[f64]) -> Option<f64> {
    let [q1, _, q3] = quartiles(valeurs)?;
    if q3 == q1 { Some(0.0) } else { Some(q3 - q1) }
}

/// Le bilan d'une variante sur ses graines, pour un critère.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bilan {
    /// Le numéro de la variante.
    pub variante: usize,
    /// Le nombre de graines (de mesures).
    pub graines: usize,
    /// La médiane des valeurs ([`mediane`]).
    pub mediane: f64,
    /// Le premier quartile ([`quartiles`]).
    pub q1: f64,
    /// Le troisième quartile ([`quartiles`]).
    pub q3: f64,
    /// La plus petite valeur : la première des valeurs triées par [`f64::total_cmp`].
    pub min: f64,
    /// La plus grande valeur : la dernière des valeurs triées par [`f64::total_cmp`].
    pub max: f64,
    /// Le nombre de graines dont la colonie relie les plaques (issue 1).
    pub relient: usize,
    /// Le nombre de graines dont l'essai est refusé (issue 3, 4 ou 5, c'est-à-dire au moins 3).
    pub refus: usize,
}

/// Le bilan de la variante `variante` sur ces mesures (une par graine), pour ce critère : les valeurs
/// ([`Critere::valeur`]), leurs quartiles, leur plus petite et leur plus grande ; `None` sans mesure. Le bilan ne
/// regarde pas les graines : `graines` est le nombre de mesures.
pub fn bilan(variante: usize, mesures: &[Mesure], critere: Critere) -> Option<Bilan> {
    if mesures.is_empty() {
        return None;
    }
    let valeurs: Vec<f64> = mesures.iter().map(|m| critere.valeur(m)).collect();
    let [q1, mediane, q3] = quartiles(&valeurs)?;
    let mut triees = valeurs.clone();
    triees.sort_by(f64::total_cmp);
    let min = triees[0];
    let max = triees[triees.len() - 1];
    let relient = mesures.iter().filter(|m| m.issue == ISSUE_TRAVERSE).count();
    let refus = mesures.iter().filter(|m| m.issue >= 3).count();
    Some(Bilan { variante, graines: mesures.len(), mediane, q1, q3, min, max, relient, refus })
}

/// Les rangs (dans `bilans`) des bilans, du meilleur au moins bon selon le sens du critère : par médiane, à égalité
/// (deux `f64::INFINITY` compris) le plus petit numéro de variante, puis le plus petit rang. Les médianes se comparent
/// par [`f64::total_cmp`].
pub fn classer(bilans: &[Bilan], critere: Critere) -> Vec<usize> {
    let mut rangs: Vec<usize> = (0..bilans.len()).collect();
    rangs.sort_by(|&i, &j| {
        let a = &bilans[i];
        let b = &bilans[j];
        let par_mediane = match critere.sens() {
            Sens::PlusGrand => b.mediane.total_cmp(&a.mediane),
            Sens::PlusPetit => a.mediane.total_cmp(&b.mediane),
        };
        par_mediane.then_with(|| a.variante.cmp(&b.variante)).then_with(|| i.cmp(&j))
    });
    rangs
}

/// La part des paires `(x de a, y de b)` où `x` bat `y` ([`Sens::bat`]), une égalité comptant pour moitié : la
/// statistique U de Mann-Whitney divisée par `n_a · n_b`. Le compte se fait en entiers (deux demi-points par victoire,
/// un par égalité), puis `demis as f64 / (2 · n_a · n_b) as f64`. `f64::NAN` si `a` ou `b` est vide.
pub fn superiorite(a: &[f64], b: &[f64], sens: Sens) -> f64 {
    if a.is_empty() || b.is_empty() {
        return f64::NAN;
    }
    let mut demis: u64 = 0;
    for &x in a {
        for &y in b {
            if sens.bat(x, y) {
                demis += 2;
            } else if !sens.bat(y, x) {
                demis += 1;
            }
        }
    }
    demis as f64 / (2 * a.len() * b.len()) as f64
}

/// Vrai si `valeur` est un nombre fini et positif ou nul.
fn est_un_nombre_non_negatif(valeur: f64) -> bool {
    valeur.is_finite() && valeur >= 0.0
}

/// Vrai si `valeur` a les mêmes bits que `calcul(k)` pour un entier `k` de `de` à `a` compris.
fn parmi_les_bits(valeur: f64, de: u32, a: u32, calcul: impl Fn(u32) -> f64) -> bool {
    (de..=a).any(|k| valeur.to_bits() == calcul(k).to_bits())
}

/// Lit un entier décimal non signé : des chiffres seulement, qui tient dans un `u32`.
fn entier_u32(mot: &str) -> Option<u32> {
    if mot.is_empty() || !mot.bytes().all(|octet| octet.is_ascii_digit()) {
        return None;
    }
    mot.parse().ok()
}

/// Vrai si les mots sont ceux d'une ligne de [`LIGNES_FIXES`].
fn est_fixe(mots: &[&str]) -> bool {
    LIGNES_FIXES.iter().any(|fixe| fixe.split_whitespace().eq(mots.iter().copied()))
}

/// Le moule tel qu'écrit dans un morceau, avant de savoir si un obstacle en fait un tube.
enum MouleLu {
    /// Une ligne `moule pave`.
    Pave { x0: u32, y0: u32, x1: u32, y1: u32 },
    /// Une ligne `moule coquille`.
    Coquille { x0: u32, y0: u32, x1: u32, y1: u32, epaisseur: u32 },
}

/// Le moule d'un morceau `moule …` après le mot `moule`, ou `None` si la forme est inconnue, le nombre de mots faux ou
/// un entier illisible.
fn lire_moule(mots: &[&str]) -> Option<MouleLu> {
    match mots {
        ["pave", x0, y0, z0, x1, y1, z1] => {
            let x0 = entier_u32(x0)?;
            let y0 = entier_u32(y0)?;
            let z0 = entier_u32(z0)?;
            let x1 = entier_u32(x1)?;
            let y1 = entier_u32(y1)?;
            let z1 = entier_u32(z1)?;
            if z0 != 0 || z1 != 15 {
                return None;
            }
            Some(MouleLu::Pave { x0, y0, x1, y1 })
        }
        ["coquille", x0, y0, z0, x1, y1, z1, epaisseur] => {
            let x0 = entier_u32(x0)?;
            let y0 = entier_u32(y0)?;
            let z0 = entier_u32(z0)?;
            let x1 = entier_u32(x1)?;
            let y1 = entier_u32(y1)?;
            let z1 = entier_u32(z1)?;
            let epaisseur = entier_u32(epaisseur)?;
            if z0 != 0 || z1 != 15 {
                return None;
            }
            Some(MouleLu::Coquille { x0, y0, x1, y1, epaisseur })
        }
        _ => None,
    }
}

/// Tire un entier de `a` à `b` compris : `a + alea.suivant() % (b − a + 1)`, en `u64`.
fn tirage(alea: &mut Alea, a: u64, b: u64) -> u64 {
    a + alea.suivant() % (b - a + 1)
}

/// Le texte d'une valeur facultative, par `{}`, ou `-` quand elle manque.
fn texte_de_l_option<T: std::fmt::Display>(valeur: Option<T>) -> String {
    match valeur {
        Some(x) => x.to_string(),
        None => "-".to_string(),
    }
}

/// Lit une valeur facultative : `-` pour absente, sinon par `str::parse` de son type.
fn lire_option<T: std::str::FromStr>(mot: &str) -> Option<Option<T>> {
    if mot == "-" {
        Some(None)
    } else {
        match mot.parse::<T>() {
            Ok(valeur) => Some(Some(valeur)),
            Err(_) => None,
        }
    }
}
