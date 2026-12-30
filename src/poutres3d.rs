//! Poutres en volume : le calcul de raideur d'un réseau de poutres à nœuds rigides en trois dimensions (étape 29, M4).
//!
//! Comme [`crate::poutres`], en volume : des [`Noeud3d`]s `(x, y, z)`, des [`Poutre3d`]s qui travaillent en étirement
//! (`EA`), en flexion (`EI`, **la même dans les deux plans** : une hyphe est un tube rond) et en torsion (`GJ`), et
//! dont les extrémités sont rigidement attachées aux nœuds. C'est le modèle d'**Euler-Bernoulli** (la section reste
//! plane et perpendiculaire à la fibre moyenne ; ni cisaillement de la poutre, ni gauchissement de la section). Le
//! système est résolu par le solveur creux de [`crate::creux`], renuméroté par le degré minimal.
//!
//! # Les conventions
//!
//! - Six degrés de liberté par nœud, `[u, v, w, θx, θy, θz]` : le degré de liberté de l'axe `axe` du nœud `i` est
//!   `6 i + axe` ; les axes 0 à 2 sont les translations selon `x`, `y`, `z`, les axes 3 à 5 les **rotations** autour
//!   de `x`, `y`, `z`, qui suivent la **règle de la main droite** (`θz` positif tourne de `x` vers `y`, le sens
//!   anti-horaire de [`crate::poutres`]). Les [`Appui`]s et les [`Charge`]s de [`crate::raideur`] s'y appliquent (une
//!   charge d'axe 3, 4 ou 5 est un **moment**) ; le même vocabulaire, les mêmes refus.
//! - `EA` est en force, `EI` et `GJ` en force × longueur², les longueurs en longueur : les unités de l'appelant.
//! - Les efforts d'une poutre ([`Efforts3d`]) sont ce que les nœuds exercent sur elle, **dans le repère du réseau** :
//!   `[F_a, M_a, F_b, M_b]` (douze nombres) ; on en tire l'effort normal `N = e·F_b` (**positif en traction**), le
//!   moment de torsion `T = e·M_b = −e·M_a` et les moments de flexion `m_a = −(M_a − (e·M_a) e)`,
//!   `m_b = M_b − (e·M_b) e` (le moment intérieur, que la partie côté `b` exerce sur la partie côté `a`, varie en ligne
//!   droite de `m_a` à `m_b`). Une console encastrée en `a`, de longueur `L`, chargée de `P` selon un vecteur unitaire
//!   `p` perpendiculaire à `e`, a `F_a = −P p`, `M_a = −P L (e × p)`, `F_b = P p`, `M_b = 0`, donc `m_a = P L (e × p)`
//!   et `m_b = 0`.
//!
//! # La matrice de la poutre
//!
//! Une poutre de longueur `L`, de direction `e` (le vecteur unitaire de `a` vers `b`), avec `E = e eᵀ`, `P = I − e eᵀ`
//! (le projecteur sur le plan de la section) et `S = [e]×` (`S v = e × v`). Pour une section ronde (`EIy = EIz`), la
//! matrice ne dépend pas de l'orientation des axes de la section, et s'écrit **dans le repère du réseau** sans aucun
//! repère de section ni fonction trigonométrique. Avec `a = EA/L`, `b = EI/L³`, `t = GJ/L`, par blocs 3 × 3, pour
//! `[u_a, θ_a, u_b, θ_b]` :
//!
//! ```text
//!         u_a                θ_a                u_b                θ_b
//! u_a [  a E + 12b P       −6bL S            −a E − 12b P       −6bL S           ]
//! θ_a [  6bL S             t E + 4bL² P      −6bL S             −t E + 2bL² P    ]
//! u_b [ −a E − 12b P        6bL S             a E + 12b P        6bL S           ]
//! θ_b [  6bL S             −t E + 2bL² P     −6bL S              t E + 4bL² P    ]
//! ```
//!
//! C'est `Tᵀ k T`, où `k` est la matrice 12 × 12 classique de l'élément de portique spatial dans son repère (`x'` selon
//! `e`) et `T` la rotation vers ce repère, pour n'importe quel repère de section : `E`, `P` et `S` ne dépendent que de
//! `e`. Le lien est vérifié par les tests de l'étape 29 contre `Tᵀ k T` (des repères construits sans trigonométrie) et
//! contre la matrice de [`crate::poutres`] (une poutre du plan `xy`, sur `(u, v, θz)`).
//!
//! Les nombres s'écrivent comme dans [`crate::poutres::matrice_locale`], à la lettre : `a = ea / L`,
//! `b = ei / (L * L * L)`, `t = gj / L`, puis `12.0 * b`, `6.0 * b * L`, `4.0 * b * L * L` et `2.0 * b * L * L` ;
//! `E[i][j] = e[i] * e[j]` ; `P[i][j] = 1.0 − e[i] * e[j]` sur la diagonale, `−(e[i] * e[j])` ailleurs ;
//! `S = [[0, −e_z, e_y], [e_z, 0, −e_x], [−e_y, e_x, 0]]`. Chaque terme d'un bloc est **un coefficient fois un terme
//! de `E`, plus un coefficient fois un terme de `P`** (`a * E[i][j] + 12b * P[i][j]`, `t * E[i][j] + 4bL² * P[i][j]`,
//! `−(t * E[i][j]) + 2bL² * P[i][j]`), ou un coefficient fois un terme de `S`, sans autre regroupement
//! (`(a − 12b) E + 12b I` n'a pas les mêmes arrondis). Ainsi une poutre le long d'un axe a **exactement** les termes
//! de la 2D (`e` n'a que des zéros et un `±1` : chaque produit est exact). La matrice est exactement symétrique : on
//! calcule le triangle supérieur et on le recopie.
//!
//! Pour une rigidité constante et des charges aux nœuds, la solution **aux nœuds est exacte** (les fonctions d'Hermite
//! et la torsion linéaire représentent la solution exacte) : un seul élément suffit pour une poutre droite, mais il
//! faut un nœud à chaque charge.
//!
//! # L'énergie d'une poutre
//!
//! `N² L/(2 EA) + T² L/(2 GJ) + L (|m_a|² + m_a·m_b + |m_b|²)/(6 EI)` : l'effort normal et la torsion sont constants,
//! le moment de flexion varie en ligne droite de `m_a` à `m_b`. Égale à `½ u_eᵀ K_e u_e` (vérifié par les tests de
//! l'étape 29) ; leur somme est l'énergie `½ uᵀ K u` du réseau.
//!
//! # Le déterminisme
//!
//! Comme [`crate::poutres`] : `+ - * /` et `sqrt` seulement, des boucles dans un ordre fixe, aucune `HashMap`.

use crate::creux::{ErreurCreuse, MatriceCreuse, Renumerotation, Statistiques, TERMES_MAX, resoudre_avec_imposes};
use crate::raideur::{Appui, Charge, ErreurRaideur, ranger_appuis_et_charges};

/// Un nœud : ses trois coordonnées.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Noeud3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Une poutre entre les nœuds `a` et `b` (des indices de la liste des nœuds) : raideur axiale `ea` (force), raideur en
/// flexion `ei` (force × longueur², la même dans les deux plans), raideur en torsion `gj` (force × longueur²).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poutre3d {
    pub a: usize,
    pub b: usize,
    pub ea: f64,
    pub ei: f64,
    pub gj: f64,
}

/// Ce qui empêche le calcul : jamais un nombre à la place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurPoutres3d {
    /// La structure a un mécanisme (un mouvement sans énergie : trop peu d'appuis, un nœud sans poutre dont un degré de
    /// liberté n'est pas imposé, une chaîne tenue par deux rotules qui tourne autour de l'axe qui les joint…), ou elle
    /// est si mal conditionnée que le calcul ne la distingue pas d'un mécanisme (voir [`crate::systeme`]).
    Mecanisme,
    /// Une donnée impossible : le texte dit laquelle.
    DonneeInvalide(&'static str),
    /// La factorisation aurait plus de termes que le plafond donné ([`TERMES_MAX`](crate::creux::TERMES_MAX) pour
    /// [`resoudre`]) : `termes_de_l` est leur nombre.
    TropGrand {
        /// Le nombre de termes de `L`, diagonale comprise.
        termes_de_l: usize,
    },
}

impl From<ErreurRaideur> for ErreurPoutres3d {
    fn from(erreur: ErreurRaideur) -> Self {
        match erreur {
            ErreurRaideur::Mecanisme => ErreurPoutres3d::Mecanisme,
            ErreurRaideur::DonneeInvalide(texte) => ErreurPoutres3d::DonneeInvalide(texte),
        }
    }
}

impl From<ErreurCreuse> for ErreurPoutres3d {
    fn from(erreur: ErreurCreuse) -> Self {
        match erreur {
            ErreurCreuse::Mecanisme => ErreurPoutres3d::Mecanisme,
            ErreurCreuse::TropGrand { termes_de_l } => ErreurPoutres3d::TropGrand { termes_de_l },
        }
    }
}

/// Les efforts d'extrémité d'une poutre (voir le module).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Efforts3d {
    /// `[F_a, M_a, F_b, M_b]` : les forces et les moments que les nœuds `a` et `b` exercent sur la poutre, dans le
    /// repère du réseau (`K_e u_e`).
    pub extremites: [f64; 12],
    /// L'effort normal `N = e·F_b`, positif en traction.
    pub normal: f64,
    /// Le moment de torsion `T = e·M_b`.
    pub torsion: f64,
    /// Le moment de flexion au bout `a`, `m_a = −(M_a − (e·M_a) e)`, perpendiculaire à `e`.
    pub flexion_a: [f64; 3],
    /// Le moment de flexion au bout `b`, `m_b = M_b − (e·M_b) e`, perpendiculaire à `e`.
    pub flexion_b: [f64; 3],
    /// L'énergie de déformation de la poutre, en forme fermée (voir le module).
    pub energie: f64,
}

/// La solution d'un réseau de poutres en volume.
#[derive(Clone, Debug, PartialEq)]
pub struct SolutionPoutres3d {
    /// Les déplacements `[u₀, v₀, w₀, θx₀, θy₀, θz₀, u₁, …]`.
    pub deplacements: Vec<f64>,
    /// Les réactions, rangées comme les déplacements : la force (ou le moment) de l'appui à chaque degré de liberté
    /// imposé, zéro ailleurs. Avec les charges, elles sont en équilibre (les forces, et les moments).
    pub reactions: Vec<f64>,
    /// Les efforts de chaque poutre, dans l'ordre des poutres.
    pub efforts: Vec<Efforts3d>,
    /// L'énergie de déformation `½ uᵀ K u`.
    pub energie: f64,
    /// La taille du calcul et le plus petit mode (voir [`crate::creux`]).
    pub statistiques: Statistiques,
}

/// Une matrice 12 × 12, ligne par ligne.
pub type Matrice12 = [[f64; 12]; 12];

/// La longueur d'une poutre et sa direction, du nœud `a` vers le nœud `b`, écrites ainsi (comme
/// [`crate::raideur::longueur_et_direction`] dans le plan) : `dx = x_b − x_a` (de même `dy` et `dz`),
/// `L = (dx * dx + dy * dy + dz * dz).sqrt()`, `e = [dx / L, dy / L, dz / L]`.
///
/// # Errors
///
/// [`ErreurPoutres3d::DonneeInvalide`] pour un indice hors limites ou une longueur nulle ou non finie.
pub fn longueur_et_direction(noeuds: &[Noeud3d], a: usize, b: usize) -> Result<(f64, [f64; 3]), ErreurPoutres3d> {
    let (Some(na), Some(nb)) = (noeuds.get(a), noeuds.get(b)) else {
        return Err(ErreurPoutres3d::DonneeInvalide("poutre : indice de nœud hors limites"));
    };
    let (dx, dy, dz) = (nb.x - na.x, nb.y - na.y, nb.z - na.z);
    let longueur = (dx * dx + dy * dy + dz * dz).sqrt();
    if !(longueur.is_finite() && longueur > 0.0) {
        return Err(ErreurPoutres3d::DonneeInvalide("poutre : longueur nulle ou non finie"));
    }
    Ok((longueur, [dx / longueur, dy / longueur, dz / longueur]))
}

/// La matrice 12 × 12 d'une poutre de direction `e` (unitaire) et de longueur `longueur`, dans le repère du réseau,
/// pour `[u_a, v_a, w_a, θx_a, θy_a, θz_a, u_b, …, θz_b]` (voir le module). Exactement symétrique.
pub fn matrice_de_la_poutre(e: [f64; 3], longueur: f64, ea: f64, ei: f64, gj: f64) -> Matrice12 {
    let (l, a, b, t) = (longueur, ea / longueur, ei / (longueur * longueur * longueur), gj / longueur);
    let (b12, b6l, b4l2, b2l2) = (12.0 * b, 6.0 * b * l, 4.0 * b * l * l, 2.0 * b * l * l);
    // `E = e eᵀ`, `P = I − e eᵀ` et `S = [e]×`, terme à terme.
    let mut de_e = [[0.0; 3]; 3];
    let mut de_p = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            de_e[i][j] = e[i] * e[j];
            de_p[i][j] = if i == j { 1.0 - e[i] * e[j] } else { -(e[i] * e[j]) };
        }
    }
    let de_s = [[0.0, -e[2], e[1]], [e[2], 0.0, -e[0]], [-e[1], e[0], 0.0]];
    // Le triangle supérieur se calcule, bloc 3 × 3 par bloc ; le triangle inférieur en est la copie.
    std::array::from_fn(|ligne| {
        std::array::from_fn(|colonne| {
            let (l, c) = if ligne <= colonne { (ligne, colonne) } else { (colonne, ligne) };
            let (i, j) = (l % 3, c % 3);
            match (l / 3, c / 3) {
                (0, 0) | (2, 2) => a * de_e[i][j] + b12 * de_p[i][j],
                (0, 2) => -(a * de_e[i][j]) - b12 * de_p[i][j],
                (0, 1) | (0, 3) | (1, 2) => -(b6l * de_s[i][j]),
                (1, 1) | (3, 3) => t * de_e[i][j] + b4l2 * de_p[i][j],
                (1, 3) => -(t * de_e[i][j]) + b2l2 * de_p[i][j],
                _ => b6l * de_s[i][j], // le bloc (2, 3)
            }
        })
    })
}

/// La matrice de raideur du réseau avant tout appui : `6n × 6n` (`n` nœuds), creuse, exactement symétrique, les six
/// inconnues du nœud `i` rattachées au nœud `i` (pour la renumérotation). `K = Σ K_e` sur les poutres, dans l'ordre de
/// la liste : les 144 termes de chaque poutre sont ajoutés, **nuls compris**, poutre après poutre,
/// `(ddl[i], ddl[j], K_e[i][j])` pour `i` puis `j` croissants, avec `ddl = [6a, …, 6a + 5, 6b, …, 6b + 5]`. Le motif de
/// la matrice ne dépend donc pas de la direction des poutres : dans son triangle inférieur, 21 termes par nœud qui porte
/// une poutre et 36 par poutre. Les termes s'ajoutent à leur place ([`MatriceCreuse::depuis_blocs`]) : leur liste, plus
/// lourde que la matrice, n'est jamais gardée, pour la mémoire de la page.
///
/// # Errors
///
/// [`ErreurPoutres3d::DonneeInvalide`] : une coordonnée non finie (de n'importe quel nœud, même sans poutre : contrôlée
/// d'abord) ; puis, poutre après poutre : `ea`, `ei` ou `gj` qui n'est pas fini et strictement positif, un indice qui
/// sort de la liste, une longueur nulle.
pub fn matrice_de_raideur(noeuds: &[Noeud3d], poutres: &[Poutre3d]) -> Result<MatriceCreuse, ErreurPoutres3d> {
    if noeuds.iter().any(|n| !(n.x.is_finite() && n.y.is_finite() && n.z.is_finite())) {
        return Err(ErreurPoutres3d::DonneeInvalide("nœud : coordonnée non finie"));
    }
    // Le motif : un nœud qui porte une poutre a son propre bloc et celui de chaque nœud qu'une poutre lui joint.
    let mut voisins: Vec<Vec<usize>> = vec![Vec::new(); noeuds.len()];
    for p in poutres {
        controler_la_poutre(noeuds, p)?;
        voisins[p.a].extend([p.a, p.b]);
        voisins[p.b].extend([p.a, p.b]);
    }
    for liste in &mut voisins {
        liste.sort_unstable();
        liste.dedup();
    }
    let mut refus = Ok(());
    let matrice = MatriceCreuse::depuis_blocs(6, &voisins, |ajouter| {
        for p in poutres {
            match poutre_calculee(noeuds, p) {
                Ok((_, _, k, ddl)) => {
                    for i in 0..12 {
                        for j in 0..12 {
                            ajouter(ddl[i] / 6, ddl[j] / 6, ddl[i] % 6, ddl[j] % 6, k[i][j]);
                        }
                    }
                }
                Err(erreur) => refus = Err(erreur),
            }
        }
    });
    refus.map(|()| matrice)
}

/// La longueur et la direction d'une poutre, après contrôle de ses raideurs : de quoi la refuser, sans calculer sa matrice.
fn controler_la_poutre(noeuds: &[Noeud3d], p: &Poutre3d) -> Result<(f64, [f64; 3]), ErreurPoutres3d> {
    if !(p.ea.is_finite() && p.ea > 0.0 && p.ei.is_finite() && p.ei > 0.0 && p.gj.is_finite() && p.gj > 0.0) {
        return Err(ErreurPoutres3d::DonneeInvalide(
            "poutre : ea, ei et gj doivent être finis et strictement positifs",
        ));
    }
    longueur_et_direction(noeuds, p.a, p.b)
}

/// La poutre prête à servir, après contrôle ([`controler_la_poutre`]) : sa longueur, sa direction, sa matrice 12 × 12 et ses
/// douze degrés de liberté `[6a, …, 6a + 5, 6b, …, 6b + 5]`.
fn poutre_calculee(
    noeuds: &[Noeud3d],
    p: &Poutre3d,
) -> Result<(f64, [f64; 3], Matrice12, [usize; 12]), ErreurPoutres3d> {
    let (longueur, e) = controler_la_poutre(noeuds, p)?;
    let mut ddl = [0; 12];
    for axe in 0..6 {
        (ddl[axe], ddl[6 + axe]) = (6 * p.a + axe, 6 * p.b + axe);
    }
    Ok((longueur, e, matrice_de_la_poutre(e, longueur, p.ea, p.ei, p.gj), ddl))
}

/// Le produit scalaire de deux vecteurs de l'espace.
fn scalaire(u: [f64; 3], v: [f64; 3]) -> f64 {
    u[0] * v[0] + u[1] * v[1] + u[2] * v[2]
}

/// Les efforts d'une poutre : `K_e u_e` (chaque ligne sommée à partir de `0.0`, dans l'ordre des colonnes), puis l'effort
/// normal, la torsion, les moments de flexion et l'énergie en forme fermée.
fn efforts_de_la_poutre(
    longueur: f64,
    e: [f64; 3],
    k: &Matrice12,
    ddl: &[usize; 12],
    p: &Poutre3d,
    deplacements: &[f64],
) -> Efforts3d {
    let mut extremites = [0.0; 12];
    for i in 0..12 {
        for j in 0..12 {
            extremites[i] += k[i][j] * deplacements[ddl[j]];
        }
    }
    let (f_b, m_a, m_b) = (
        [extremites[6], extremites[7], extremites[8]],
        [extremites[3], extremites[4], extremites[5]],
        [extremites[9], extremites[10], extremites[11]],
    );
    let normal = scalaire(e, f_b);
    let torsion = scalaire(e, m_b);
    let (t_a, t_b) = (scalaire(e, m_a), scalaire(e, m_b));
    let mut flexion_a = [0.0; 3];
    let mut flexion_b = [0.0; 3];
    for axe in 0..3 {
        flexion_a[axe] = -(m_a[axe] - t_a * e[axe]);
        flexion_b[axe] = m_b[axe] - t_b * e[axe];
    }
    let (aa, ab, bb) = (scalaire(flexion_a, flexion_a), scalaire(flexion_a, flexion_b), scalaire(flexion_b, flexion_b));
    let energie = normal * normal * longueur / (2.0 * p.ea)
        + torsion * torsion * longueur / (2.0 * p.gj)
        + longueur * (aa + ab + bb) / (6.0 * p.ei);
    Efforts3d { extremites, normal, torsion, flexion_a, flexion_b, energie }
}

/// Calcule le réseau, renuméroté par le degré minimal, sous le plafond
/// [`TERMES_MAX`](crate::creux::TERMES_MAX) : c'est
/// `resoudre_avec(noeuds, poutres, appuis, charges, Renumerotation::DegreMinimal, TERMES_MAX)`.
///
/// # Errors
///
/// Celles de [`resoudre_avec`].
pub fn resoudre(
    noeuds: &[Noeud3d],
    poutres: &[Poutre3d],
    appuis: &[Appui],
    charges: &[Charge],
) -> Result<SolutionPoutres3d, ErreurPoutres3d> {
    resoudre_avec(noeuds, poutres, appuis, charges, Renumerotation::DegreMinimal, TERMES_MAX)
}

/// Calcule le réseau : assemble ([`matrice_de_raideur`]) ; range les appuis et les charges par
/// [`crate::raideur::ranger_appuis_et_charges`]`(noeuds.len(), 6, appuis, charges)` (deux charges au même degré de
/// liberté s'ajoutent, les degrés de liberté imposés gardent l'ordre des appuis) ; résout par
/// [`crate::creux::resoudre_avec_imposes`] dans l'ordre `renumerotation`, sous le plafond `termes_max` (le nombre de
/// termes de `L` permis : [`TERMES_MAX`](crate::creux::TERMES_MAX) pour un calcul sur un PC ; une page donnera le
/// sien, plus petit) ; puis tire de la solution les efforts de chaque poutre : `extremites = K_e u_e`, chaque ligne
/// sommée à partir de `0.0` dans l'ordre des colonnes, avec la matrice `K_e` de l'assemblage.
///
/// # Errors
///
/// Les données sont contrôlées avant tout calcul, puis viennent les refus de [`crate::creux`], dans son ordre :
///
/// - [`ErreurPoutres3d::DonneeInvalide`] : celles de [`matrice_de_raideur`] ; un appui ou une charge hors limites
///   (l'axe va de 0 à 5) ou de valeur non finie ; un appui répété sur le même degré de liberté ;
/// - [`ErreurPoutres3d::Mecanisme`] : la matrice libre est singulière (au seuil de [`crate::systeme::SEUIL_SINGULIER`])
///   ;
/// - [`ErreurPoutres3d::TropGrand`] : la factorisation dépasserait `termes_max` termes.
pub fn resoudre_avec(
    noeuds: &[Noeud3d],
    poutres: &[Poutre3d],
    appuis: &[Appui],
    charges: &[Charge],
    renumerotation: Renumerotation,
    termes_max: usize,
) -> Result<SolutionPoutres3d, ErreurPoutres3d> {
    let k = matrice_de_raideur(noeuds, poutres)?;
    let (forces, imposes) = ranger_appuis_et_charges(noeuds.len(), 6, appuis, charges)?;
    let (resolution, statistiques) = resoudre_avec_imposes(&k, &forces, &imposes, renumerotation, termes_max)?;
    let mut efforts = Vec::with_capacity(poutres.len());
    for p in poutres {
        let (longueur, e, matrice, ddl) = poutre_calculee(noeuds, p)?;
        efforts.push(efforts_de_la_poutre(longueur, e, &matrice, &ddl, p, &resolution.deplacements));
    }
    Ok(SolutionPoutres3d {
        deplacements: resolution.deplacements,
        reactions: resolution.reactions,
        efforts,
        energie: resolution.energie,
        statistiques,
    })
}
