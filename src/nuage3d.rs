//! La raideur d'une colonie en volume selon sa densité (étape 30, M4) : le nuage de l'étape 17, en volume.
//!
//! **C'est un modèle à nous, pas une reproduction** : pour beaucoup de colonies simulées (des graines, des durées), on lit
//! deux nombres, la **densité** des hyphes dans la cavité et la **raideur** de la pièce écrasée entre deux plaques (l'essai
//! de l'étape 30), on trace le logarithme de l'une contre le logarithme de l'autre et on ajuste une droite : sa **pente**
//! dit comment la raideur monte avec la densité. Les puissances publiées (1 quand les parois s'étirent, 2 pour les mousses
//! 3D ouvertes) sont des **repères**, jamais des cibles. Aucune pente de colonie n'est publiée.
//!
//! Ce module ne calcule aucune raideur : il la reçoit comme un nombre ([`Nuage3d::ranger`]). La droite est celle de
//! l'étape 17 ([`crate::nuage::ajuster`], réemployée telle quelle), et un point est un [`crate::nuage::Point`].
//!
//! # La densité
//!
//! `ρ` = la longueur d'hyphe dans la cavité, divisée par le nombre de cases libres de la cavité (en cases⁻² : une longueur
//! par volume). Une colonie simulée ne touche jamais une case bloquée (la règle de [`crate::contact3d::traverser_3d`]) :
//! toute la longueur de ses segments est dans la cavité, et [`Cavite3d::densite`] est la somme des longueurs des segments
//! divisée par le nombre de cases libres. Le diamètre d'une hyphe ne change pas la pente (il multiplierait toutes les
//! densités par un même nombre).
//!
//! # Un point, un nuage
//!
//! Un point est `(graine, pas, ρ, K, nœuds)` : une colonie qui traverse, avec `ρ > 0` et `K > 0`. Une colonie **écartée**
//! n'est jamais perdue en silence : elle est rangée avec sa [`Raison3d`] dans le [`Nuage3d`], qui les compte
//! ([`Nuage3d::comptes`]).
//!
//! # Le déterminisme
//!
//! Des `Vec`, des boucles dans un ordre fixe, `+ - * /` et `sqrt` : le même résultat, bit à bit, sur toutes les machines.

use crate::colonie3d::{Colonie3d, Segment3d};
use crate::nuage::{Droite, ErreurAjustement, Point, ajuster};

/// La cavité : la boîte et, case par case, celles qu'aucun obstacle ne bloque.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cavite3d {
    /// La largeur de la boîte, en cases (`x`).
    pub largeur: usize,
    /// La hauteur de la boîte, en cases (`y`).
    pub hauteur: usize,
    /// La profondeur de la boîte, en cases (`z`).
    pub profondeur: usize,
    /// `largeur × hauteur × profondeur` booléens, la case `(x, y, z)` au rang `(z · hauteur + y) · largeur + x` : vrai
    /// pour une case libre.
    pub libres: Vec<bool>,
}

impl Cavite3d {
    /// La cavité d'une colonie : les cases que son substrat ne bloque pas.
    pub fn de(colonie: &Colonie3d) -> Cavite3d {
        let substrat = colonie.substrat();
        let (largeur, hauteur, profondeur) = (substrat.largeur(), substrat.hauteur(), substrat.profondeur());
        let mut libres = Vec::with_capacity(largeur * hauteur * profondeur);
        for z in 0..profondeur {
            for y in 0..hauteur {
                for x in 0..largeur {
                    libres.push(!substrat.est_bloquee(x, y, z));
                }
            }
        }
        Cavite3d { largeur, hauteur, profondeur, libres }
    }

    /// Le nombre de cases libres.
    pub fn cases_libres(&self) -> usize {
        self.libres.iter().filter(|&&libre| libre).count()
    }

    /// La densité `ρ` de ces segments : partant de `0.0`, la somme, dans l'ordre des segments, de leurs longueurs
    /// ([`Segment3d::longueur`]), divisée par le nombre de cases libres (en `f64`) ; zéro sans segment.
    ///
    /// `None`, jamais un nombre faux ni une panique, si la densité n'existe pas : une liste `libres` qui n'a pas
    /// `largeur × hauteur × profondeur` cases, aucune case libre, ou un segment dont une extrémité sort de la boîte
    /// fermée (une coordonnée hors de `[0, largeur]`, `[0, hauteur]` ou `[0, profondeur]`, ou qui n'est pas un nombre)
    /// ou tombe dans une case bloquée (la règle du plancher ; une extrémité posée sur la face haute de la boîte n'a pas
    /// de case, et n'est pas refusée pour cela).
    pub fn densite(&self, segments: &[Segment3d]) -> Option<f64> {
        let libres = self.cases_libres();
        let bien_formee = self
            .largeur
            .checked_mul(self.hauteur)
            .and_then(|surface| surface.checked_mul(self.profondeur))
            .is_some_and(|n| n == self.libres.len());
        if !bien_formee || libres == 0 {
            return None;
        }
        let dimensions = [self.largeur, self.hauteur, self.profondeur];
        // Une extrémité est valable si elle est dans la boîte fermée et dans une case libre ; la face haute n'a pas de
        // case et n'est pas refusée.
        let extremite_valable = |point: [f64; 3]| {
            let mut cases = [0usize; 3];
            for axe in 0..3 {
                if !(0.0..=dimensions[axe] as f64).contains(&point[axe]) {
                    return false;
                }
                cases[axe] = point[axe].floor() as usize;
            }
            if (0..3).any(|axe| cases[axe] >= dimensions[axe]) {
                return true;
            }
            self.libres[(cases[2] * self.hauteur + cases[1]) * self.largeur + cases[0]]
        };
        let mut somme = 0.0;
        for s in segments {
            if !(extremite_valable([s.x0, s.y0, s.z0]) && extremite_valable([s.x1, s.y1, s.z1])) {
                return None;
            }
            somme += s.longueur();
        }
        Some(somme / libres as f64)
    }
}

/// Pourquoi une colonie n'est pas un point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Raison3d {
    /// Elle ne touche pas les deux plaques : `K = 0`, pas de logarithme.
    NeTraversePas,
    /// Elle traverse, mais sa factorisation dépasserait le plafond du solveur creux.
    TropGrande {
        /// Le nombre de termes de `L` qu'il aurait fallu.
        termes_de_l: usize,
    },
    /// Elle traverse, mais le solveur la refuse comme un mécanisme (ou trop mal conditionnée).
    Mecanisme,
    /// Un autre refus : le texte dit lequel.
    Refus(String),
}

/// Une colonie écartée, avec sa raison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ecarte3d {
    /// La graine de la simulation.
    pub graine: u64,
    /// Le nombre de pas joués.
    pub pas: u32,
    /// Pourquoi elle est écartée.
    pub raison: Raison3d,
}

/// Les points retenus et les colonies écartées, dans l'ordre où elles ont été rangées.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nuage3d {
    /// Les colonies qui traversent.
    pub points: Vec<Point>,
    /// Les autres, chacune avec sa raison.
    pub ecartes: Vec<Ecarte3d>,
}

/// Les comptes d'un nuage : leur somme est le nombre de colonies rangées.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comptes3d {
    /// Les points.
    pub retenus: usize,
    /// Les colonies qui ne traversent pas.
    pub ne_traversent_pas: usize,
    /// Les colonies trop grandes pour le solveur.
    pub trop_grandes: usize,
    /// Les colonies refusées comme mécanismes.
    pub mecanismes: usize,
    /// Les autres refus.
    pub refus: usize,
}

impl Nuage3d {
    /// Range une colonie : un point ou une colonie écartée, jamais rien.
    ///
    /// `issue` est la raideur et le nombre de nœuds de la pièce écrasée, ou la raison de son refus. Dans cet ordre :
    ///
    /// 1. `Err(raison)` : écartée avec cette raison ;
    /// 2. `Ok((k, _))` avec `k == 0` : écartée, [`Raison3d::NeTraversePas`] ;
    /// 3. une raideur qui n'est pas un nombre fini strictement positif : écartée,
    ///    `Refus("raideur : un nombre fini strictement positif est attendu")` ;
    /// 4. une densité absente, ou qui n'est pas un nombre fini strictement positif : écartée,
    ///    `Refus("densité : absente, nulle ou non finie")` ;
    /// 5. sinon, le point `(graine, pas, densite, k, noeuds)`.
    pub fn ranger(&mut self, graine: u64, pas: u32, densite: Option<f64>, issue: Result<(f64, usize), Raison3d>) {
        let refus = |texte: &str| Raison3d::Refus(texte.to_string());
        let (raideur, noeuds) = match issue {
            Err(raison) => return self.ecartes.push(Ecarte3d { graine, pas, raison }),
            Ok(couple) => couple,
        };
        let raison = if raideur == 0.0 {
            Raison3d::NeTraversePas
        } else if !(raideur.is_finite() && raideur > 0.0) {
            refus("raideur : un nombre fini strictement positif est attendu")
        } else {
            match densite {
                Some(rho) if rho.is_finite() && rho > 0.0 => {
                    return self.points.push(Point { graine, pas, densite: rho, raideur, noeuds });
                }
                _ => refus("densité : absente, nulle ou non finie"),
            }
        };
        self.ecartes.push(Ecarte3d { graine, pas, raison });
    }

    /// Les comptes : les points, et les colonies écartées par raison.
    pub fn comptes(&self) -> Comptes3d {
        let compte = |f: fn(&Raison3d) -> bool| self.ecartes.iter().filter(|e| f(&e.raison)).count();
        Comptes3d {
            retenus: self.points.len(),
            ne_traversent_pas: compte(|r| matches!(r, Raison3d::NeTraversePas)),
            trop_grandes: compte(|r| matches!(r, Raison3d::TropGrande { .. })),
            mecanismes: compte(|r| matches!(r, Raison3d::Mecanisme)),
            refus: compte(|r| matches!(r, Raison3d::Refus(_))),
        }
    }

    /// Les paires `(ρ, K)` des points, dans leur ordre.
    pub fn paires(&self) -> Vec<(f64, f64)> {
        self.points.iter().map(|p| (p.densite, p.raideur)).collect()
    }

    /// La droite `log K = ordonnee + pente · log ρ` des points : [`crate::nuage::ajuster`] de [`Nuage3d::paires`].
    ///
    /// # Errors
    ///
    /// Celles de [`crate::nuage::ajuster`].
    pub fn droite(&self) -> Result<Droite, ErreurAjustement> {
        ajuster(&self.paires())
    }
}
