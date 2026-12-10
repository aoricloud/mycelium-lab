//! Le réseau de poutres d'une colonie en volume, et l'essai entre deux plaques qui en donne la raideur (étape 30, M4).
//!
//! C'est le réseau de l'étape 15, une coordonnée de plus : on tire d'une colonie simulée ([`Colonie3d`]) un **réseau de
//! poutres en volume** ([`crate::poutres3d`] : étirement, flexion et torsion, six degrés de liberté par nœud), on
//! l'**écrase entre deux plaques** et on lit sa **raideur** `K`. **Aucune raideur de colonie n'est publiée** : ce module
//! calcule la raideur du réseau que le banc a simulé, avec des raideurs d'hyphe données par l'appelant, pas celle d'un
//! matériau. Le nombre dépend du choix des plaques (une couche de cases chacune, par défaut), de la règle de contact et
//! de la fonte.
//!
//! # De la colonie au réseau
//!
//! Une colonie est un **arbre** de [`Segment3d`]s : chaque segment est une poutre, et deux extrémités égales **bit à
//! bit** (`-0.0` compté comme `0.0`) sont un même nœud. Une **anastomose** ne crée aucun segment : l'apex s'arrête près
//! d'une autre hyphe. [`contacts`] retrouve, pour chaque pointe anastomosée, le segment visé ; [`extraire`] le
//! **coupe** au point le plus proche de la pointe (un nœud de plus) et ajoute un **pont**, une poutre de mêmes raideurs
//! de ce point à la pointe. Cette règle de contact est un choix du banc (celle de l'étape 15) : aucune source ne la
//! donne. Toutes les poutres ont les mêmes `EA`, `EI` et `GJ` ([`Hyphe3d`]).
//!
//! # Les plaques
//!
//! L'essai se fait dans la boîte de la colonie, entre son plancher (`z = 0`) et son plafond (`z = profondeur`). Un nœud
//! `(x, y, z)` est dans la couche de cases `⌊z⌋` (la règle du plancher du dépôt). La **plaque du bas** est faite des
//! `epaisseur` premières couches (`0 ≤ ⌊z⌋ < epaisseur`), la **plaque du haut** des `epaisseur` dernières
//! (`profondeur − epaisseur ≤ ⌊z⌋ < profondeur`) : [`Plaques::plaque`]. Un nœud hors de `0 ≤ ⌊z⌋ < profondeur` n'est
//! dans aucune plaque. **L'appartenance se lit sur la position d'origine du nœud, avant la fonte**, et un nœud qui en
//! absorbe un autre hérite de sa plaque : un nœud de plaque n'est jamais perdu (voir [`extraire`]).
//!
//! # La fonte des poutres trop courtes
//!
//! Le noyau dépose des segments jusqu'à 1e-5 case quand le substrat s'épuise, et une pointe peut s'arrêter à 1e-4 case
//! d'une hyphe : une poutre si courte est des milliards de fois plus raide en flexion que ses voisines, et le solveur
//! prendrait le réseau pour un mécanisme. Une poutre plus courte que [`COURT`] est donc **fondue** : ses deux nœuds n'en
//! font plus qu'un. Pour un pont, c'est la pointe qui rejoint son point d'arrivée (l'hyphe visée reste droite) ; ailleurs,
//! le nœud le plus récent rejoint le plus ancien. On recommence tant qu'une poutre est trop courte : dans le réseau rendu,
//! aucune ne l'est. C'est la fonte de l'étape 15, mot pour mot.
//!
//! # L'élagage des branches pendantes
//!
//! Une branche pendante (une suite de poutres dont le bout n'est relié à rien) ne porte aucune charge : elle suit son
//! point d'attache sans se déformer, et la retirer ne change ni la raideur, ni les réactions, ni l'énergie (petits
//! déplacements, aucune charge sur la branche). Elle rend en revanche le calcul mal conditionné : le prototype de l'étape
//! 29 a mesuré qu'une colonie entière tombe sous le seuil du mécanisme dès 100 pas, et qu'élaguée elle garde une marge de
//! mille au moins. [`elaguer`] retire donc, tant qu'il en reste, tout nœud **hors des plaques** qui n'a qu'une poutre (ou
//! aucune). Un nœud de plaque n'est jamais retiré.
//!
//! # L'essai entre deux plaques
//!
//! [`pousser`] **encastre** les nœuds de la plaque du bas (leurs six degrés de liberté à zéro) et **déplace** ceux de la
//! plaque du haut de `delta` **vers le bas** (`w = −delta`, les cinq autres degrés de liberté à zéro) : deux plaques
//! rigides qui écrasent la pièce. La force d'écrasement `F` est la somme, sur les nœuds de la plaque du haut, des forces
//! que la plaque exerce vers le bas (l'opposé de leurs réactions selon `z`), et `K = F / delta`, positive. L'énergie de
//! déformation est `½ K delta²` ; chaque poutre a ses efforts et son énergie ([`crate::poutres3d::Efforts3d`]). **Une
//! colonie qui ne relie pas les deux plaques a une raideur nulle** (elle n'en touche qu'une, ou ses morceaux ne
//! tiennent chacun qu'à une plaque) : aucun calcul, pas d'erreur.
//!
//! # Les unités
//!
//! Les longueurs sont celles de la simulation (des cases), `ea` est une force, `ei` et `gj` une force fois une case au
//! carré : `K` sort en force par case. Avec `EA` en µN et une case de 7 µm ([`CASE_EN_MICROMETRES`], un choix de M2),
//! `K` µN par case valent `K / 7` N/m ([`en_newtons_par_metre`]).
//!
//! # Le déterminisme
//!
//! `+ - * /`, `sqrt`, `floor`, `clamp`, des boucles dans un ordre fixe, une `BTreeMap` et des `Vec`, aucune `HashMap` :
//! le même résultat, bit à bit, sur toutes les machines. L'ordre de chaque opération qui change un arrondi est dit dans la
//! doc de la fonction qui la fait.

#![allow(unused_imports, unused_variables, unused_mut, dead_code)]

use std::collections::BTreeMap;

use crate::anastomose3d::Index3d;
use crate::colonie3d::{Colonie3d, Segment3d};
use crate::contact3d::{Traversee3d, traverser_3d};
use crate::nuage3d::Raison3d;
use crate::poutres3d::{self, ErreurPoutres3d, Noeud3d, Poutre3d, SolutionPoutres3d, longueur_et_direction};
use crate::raideur::Appui;

/// Une poutre plus courte que cette longueur (en cases) est fondue : ses deux nœuds n'en font plus qu'un.
pub const COURT: f64 = 0.01;

/// La longueur d'une case, en micromètres (le choix de M2) : `K` en µN par case vaut `K / 7` N/m.
pub const CASE_EN_MICROMETRES: f64 = 7.0;

/// Les raideurs d'une hyphe du banc : `EA` = 22,9 µN, `EI` = 18,3/49 µN·case² (étape 15) et `GJ = EI / (1 + ν)` avec
/// `ν = 0,3` (un tube mince : `J = 2I`, `G = E / (2 (1 + ν))`). `ν` est un **choix** du pilote, comme le tube mince.
pub const HYPHE: Hyphe3d = Hyphe3d { ea: 22.9, ei: 18.3 / 49.0, gj: 18.3 / 49.0 / 1.3 };

/// Une raideur en µN par case, en newtons par mètre : `k / CASE_EN_MICROMETRES` (1 µN/µm = 1 N/m).
pub fn en_newtons_par_metre(k: f64) -> f64 {
    todo!()
}

/// Les raideurs de toutes les poutres d'une colonie : `ea` en force, `ei` et `gj` en force fois une case au carré.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hyphe3d {
    /// La raideur axiale.
    pub ea: f64,
    /// La raideur en flexion (la même dans les deux plans : une hyphe est un tube rond).
    pub ei: f64,
    /// La raideur en torsion.
    pub gj: f64,
}

/// Une anastomose : la pointe, au bout `(x1, y1, z1)` du segment `pointe`, est reliée au segment `cible` d'une autre
/// hyphe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    /// L'indice du segment dont le bout `(x1, y1, z1)` est la pointe.
    pub pointe: usize,
    /// L'indice du segment visé.
    pub cible: usize,
}

/// D'où vient une poutre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origine {
    /// Le segment de cet indice, entier ou un de ses morceaux s'il a été coupé.
    Segment(usize),
    /// Le pont du contact de ce rang dans la liste donnée à [`extraire`].
    Pont(usize),
}

/// La plaque d'un nœud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plaque {
    /// Le nœud est libre.
    Aucune,
    /// La plaque du bas, qui tient le nœud (six degrés de liberté à zéro).
    Bas,
    /// La plaque du haut, qui déplace le nœud de `delta` vers le bas.
    Haut,
}

/// Les deux plaques d'une boîte de `profondeur` couches de cases : chacune fait `epaisseur` couches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plaques {
    /// Le nombre de couches de cases de la boîte, selon `z`.
    pub profondeur: u32,
    /// Le nombre de couches de chaque plaque (1 : la couche du plancher et celle du plafond).
    pub epaisseur: u32,
}

impl Plaques {
    /// La plaque d'un nœud de cote `z` : avec `k = z.floor()`, `Bas` si `0 ≤ k < epaisseur`, `Haut` si
    /// `profondeur − epaisseur ≤ k < profondeur`, `Aucune` sinon (`NaN` compris). Les deux comparaisons se font en `f64`
    /// sur des entiers exacts. Suppose les plaques valides ([`Plaques::verifier`]) : elles ne se chevauchent pas.
    pub fn plaque(&self, z: f64) -> Plaque {
        todo!()
    }

    /// Vérifie les plaques : au moins une couche chacune, et pas plus de la moitié de la boîte chacune (`2 · epaisseur
    /// ≤ profondeur`, compté en `u64`), pour qu'elles ne se chevauchent pas.
    ///
    /// # Errors
    ///
    /// [`ErreurReseau3d::DonneeInvalide`] sinon.
    pub fn verifier(&self) -> Result<(), ErreurReseau3d> {
        todo!()
    }
}

/// Le réseau d'une colonie : ses nœuds, ses poutres (`a` et `b` indexent `noeuds`), l'origine de chaque poutre et la
/// plaque de chaque nœud.
#[derive(Clone, Debug, PartialEq)]
pub struct Reseau3d {
    /// Les nœuds, rangés comme dit à [`extraire`].
    pub noeuds: Vec<Noeud3d>,
    /// Les poutres, toutes de mêmes `EA`, `EI` et `GJ`.
    pub poutres: Vec<Poutre3d>,
    /// L'origine de chaque poutre, dans le même ordre.
    pub origines: Vec<Origine>,
    /// La plaque de chaque nœud, dans le même ordre que `noeuds`.
    pub plaques: Vec<Plaque>,
}

impl Reseau3d {
    /// Le nombre de ponts : les poutres d'origine [`Origine::Pont`].
    pub fn ponts(&self) -> usize {
        todo!()
    }
}

/// Ce que rend [`pousser`]. Une colonie qui ne relie pas les deux plaques (elle n'en touche qu'une, ou aucun chemin de
/// poutres ne va de l'une à l'autre) a `raideur = 0.0`, `energie = 0.0` et `solution = None` ; `tenus` et `pousses`
/// restent les vrais comptes de ses nœuds.
#[derive(Clone, Debug, PartialEq)]
pub struct Poussee3d {
    /// `K = F / delta`, en force par case ; zéro si la colonie ne relie pas les deux plaques.
    pub raideur: f64,
    /// L'énergie de déformation `½ uᵀ K u` du réseau, égale à `½ K delta²` à l'arrondi près.
    pub energie: f64,
    /// Le nombre de nœuds de la plaque du bas.
    pub tenus: usize,
    /// Le nombre de nœuds de la plaque du haut.
    pub pousses: usize,
    /// Les déplacements, les réactions, les efforts et l'énergie de chaque poutre, la taille du calcul et le plus petit
    /// mode (voir [`crate::poutres3d`]).
    pub solution: Option<SolutionPoutres3d>,
}

/// Ce qui empêche le calcul : jamais un nombre à la place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurReseau3d {
    /// Une donnée impossible : le texte dit laquelle.
    DonneeInvalide(&'static str),
    /// La factorisation aurait plus de [`crate::creux::TERMES_MAX`] termes : `termes_de_l` est leur nombre.
    TropGrand {
        /// Le nombre de termes de `L`, diagonale comprise.
        termes_de_l: usize,
    },
    /// Le réseau est un mécanisme, ou trop mal conditionné pour qu'on l'en distingue (voir [`crate::creux`]).
    Mecanisme,
}

impl From<ErreurPoutres3d> for ErreurReseau3d {
    fn from(erreur: ErreurPoutres3d) -> Self {
        todo!()
    }
}

/// La raison d'écarter une colonie du nuage ([`crate::nuage3d`]) : `TropGrand` donne `TropGrande`, `Mecanisme` donne
/// `Mecanisme`, `DonneeInvalide(texte)` donne `Refus(texte)`.
impl From<ErreurReseau3d> for Raison3d {
    fn from(erreur: ErreurReseau3d) -> Self {
        todo!()
    }
}

/// Les anastomoses d'une colonie en volume, dans l'ordre des segments de pointe.
///
/// Le noyau ne dit pas quel segment une pointe a rejoint : on **rejoue** sa recherche (l'étape 10 de
/// [`Colonie3d::avancer`]), la même, juste après chaque segment. Contrat, sans réglage d'anastomose (`anastomose` vaut
/// `None` dans le scénario) : aucun contact. Sinon, avec `reglage` ce réglage, un [`Index3d::nouveau`] du cube du
/// scénario (`largeur`, `hauteur`, `profondeur`), et pour chaque segment `s` de [`Colonie3d::segments`], dans l'ordre,
/// de rang `pointe` :
///
/// 1. `s` est ajouté à l'index ([`Index3d::ajouter`]) ;
/// 2. la recherche se fait au point `(s.x1, s.y1, s.z1)`, pour l'apex `s.apex`, au temps `s.temps`, avec `reglage` :
///    s'il n'y a aucun obstacle dans le scénario, [`Index3d::chercher`] ; sinon [`Index3d::chercher_si`], qui écarte un
///    candidat dont le point le plus proche `q`, chaque coordonnée bornée au cube fermé (`qx.clamp(0.0, largeur)`, de
///    même en `y` et `z`, les dimensions en `f64`), est séparé du point par une case bloquée : [`traverser_3d`] du point
///    à `q`, sur le substrat de la colonie, ne rend pas [`Traversee3d::Libre`] ;
/// 3. si elle rend un numéro `cible`, le contact `Contact { pointe, cible }` est ajouté à la liste.
///
/// Ce sont les appels du noyau sur les mêmes données (l'index contient les mêmes segments, dans le même ordre, au moment
/// de chaque recherche ; les cases bloquées ne changent pas) : la liste a autant de contacts que
/// [`Colonie3d::nb_anastomoses`]. Le noyau arrête l'apex dont la recherche trouve un segment : un segment dont la
/// recherche rejouée trouve quelque chose est donc le dernier de son apex.
pub fn contacts(colonie: &Colonie3d) -> Vec<Contact> {
    todo!()
}

/// Le réseau de poutres des `segments`, avec la fonte de [`COURT`] : [`extraire_avec`]`(…, COURT)`.
///
/// # Errors
///
/// Celles de [`extraire_avec`].
pub fn extraire(
    segments: &[Segment3d],
    contacts: &[Contact],
    hyphe: Hyphe3d,
    plaques: Plaques,
) -> Result<Reseau3d, ErreurReseau3d> {
    todo!()
}

/// Le réseau de poutres des `segments` : une poutre par segment, coupée aux points de contact de `contacts`, un pont par
/// contact, `EA`, `EI` et `GJ` de `hyphe` partout, la plaque de chaque nœud ; puis les poutres plus courtes que `court`
/// sont fondues (`court = 0` : aucune fonte).
///
/// Contrat, dans cet ordre :
///
/// 1. **Les nœuds des segments.** Pour chaque segment, dans l'ordre : son début, puis sa fin, chacun par la règle « un
///    nœud par position égale bit à bit » (`-0.0` compté comme `0.0`). Les nœuds sont numérotés dans l'ordre où ils
///    apparaissent : le début du premier segment est le nœud 0. Un nœud garde les coordonnées du premier bout qui
///    l'a créé, telles quelles (un `-0.0` reste `-0.0`).
/// 2. **Les contacts**, dans l'ordre de la liste, de rang `numero`. Avec `(x0, y0, z0)` et `(x1, y1, z1)` les bouts du
///    segment visé, `dx = x1 - x0` (de même `dy`, `dz`), `carre = (dx * dx + dy * dy) + dz * dz` et `(px, py, pz)` la fin
///    du segment de pointe : `t = ((((px - x0) * dx + (py - y0) * dy) + (pz - z0) * dz) / carre).clamp(0.0, 1.0)`
///    (les opérations de [`crate::anastomose3d::point_le_plus_proche_3d`]). Si `t == 0`, le point d'arrivée est le nœud
///    du début du segment visé ; si `t == 1`, celui de sa fin ; sinon, c'est le nœud (existant ou nouveau, par la même
///    règle) de position `(x0 + t * dx, y0 + t * dy, z0 + t * dz)`, un **point de coupe** du segment visé, à la position
///    `t`. Le pont va du point d'arrivée (`a`) à la pointe (`b`), d'origine `Pont(numero)`.
/// 3. **Les poutres** : pour chaque segment, dans l'ordre, ses morceaux de son début à sa fin, ses points de coupe
///    rangés par `t` croissant (`total_cmp`, un tri stable : deux coupes de même `t` gardent l'ordre des contacts),
///    chaque morceau de `a` (côté début) vers `b`, d'origine `Segment(indice)` ; puis les ponts, dans l'ordre des
///    contacts.
/// 4. **Les plaques** : chaque nœud reçoit `plaques.plaque(z)` ([`Plaques::plaque`]), sur sa position.
/// 5. **La fonte.** Tant qu'un passage fond au moins une poutre : un passage parcourt les poutres dans l'ordre ; pour
///    chacune, `a` et `b` sont remplacés par les nœuds dans lesquels ils ont fondu (un nœud fondu suit la chaîne de ses
///    fontes jusqu'à un nœud qui n'a pas fondu) ; s'ils diffèrent et que
///    `(((xb - xa) * (xb - xa) + (yb - ya) * (yb - ya)) + (zb - za) * (zb - za)).sqrt() < court` (les positions de ces
///    deux nœuds, qui ne bougent jamais), l'un fond dans l'autre : pour un pont, `b` (la pointe) fond dans `a` ;
///    ailleurs, le nœud de plus grand numéro fond dans celui de plus petit numéro. Le nœud qui reste garde sa position et
///    **hérite de la plaque** de celui qui fond s'il n'en a pas ; s'ils sont dans deux plaques différentes, c'est un refus.
///    Une fonte compte aussitôt pour les poutres suivantes du même passage.
/// 6. **La renumérotation** : les nœuds qui n'ont pas fondu, dans leur ordre, renumérotés à partir de 0, chacun avec sa
///    plaque ; les poutres dans leur ordre, chaque bout remplacé par le nœud dans lequel il a fondu ; une poutre dont les
///    deux bouts n'en font plus qu'un disparaît (avec son origine).
///
/// Une pointe qui se projette au-delà d'un bout du segment visé est reliée à ce bout, sans coupe. Un contact dont la
/// pointe est sur le segment visé (le point de coupe est la pointe), ou à moins de `court`, ne laisse pas de pont.
///
/// # Errors
///
/// [`ErreurReseau3d::DonneeInvalide`], avant tout calcul et dans cet ordre : `ea`, `ei` ou `gj` qui n'est pas un nombre
/// normal strictement positif ; `court` négatif ou non fini ; des plaques invalides ([`Plaques::verifier`]) ; puis, dans
/// l'ordre des segments, une coordonnée non finie ou de plus de 1e50 en valeur absolue, ou un `carre` (calculé comme au
/// 2) qui n'est pas un nombre normal (un segment nul, ou si court que son carré s'efface) ; puis, dans l'ordre des
/// contacts, un indice qui sort de la liste ou une pointe qui est la cible. Pendant la fonte : un nœud qui hériterait des
/// deux plaques.
pub fn extraire_avec(
    segments: &[Segment3d],
    contacts: &[Contact],
    hyphe: Hyphe3d,
    plaques: Plaques,
    court: f64,
) -> Result<Reseau3d, ErreurReseau3d> {
    todo!()
}

/// Le réseau sans ses branches pendantes : tant qu'un nœud **hors des plaques** (`Plaque::Aucune`) a une poutre ou
/// aucune, il est retiré avec elle (voir le module).
///
/// Contrat : les nœuds retirés sont exactement ceux qui n'appartiennent pas au plus grand ensemble de nœuds qui
/// contient tous les nœuds de plaque et dont chaque nœud libre a au moins deux poutres vers cet ensemble (une poutre
/// comptée à chacun de ses deux bouts ; deux poutres entre les mêmes nœuds comptent pour deux) : le résultat ne
/// dépend pas de l'ordre des retraits. Les nœuds qui restent
/// gardent leur ordre, avec leur plaque, renumérotés à partir de 0 ; les poutres qui restent (celles dont aucun bout n'est
/// retiré) gardent leur ordre, leurs raideurs et leur origine. Aucun calcul sur les `f64` : les positions sont recopiées.
///
/// # Errors
///
/// [`ErreurReseau3d::DonneeInvalide`] : `plaques` ou `origines` qui n'ont pas la longueur de `noeuds` ou de `poutres` ;
/// une poutre dont un indice sort de la liste, ou dont les deux bouts sont le même nœud.
pub fn elaguer(graphe: &Reseau3d) -> Result<Reseau3d, ErreurReseau3d> {
    todo!()
}

/// L'essai entre deux plaques : les nœuds de la plaque du bas sont encastrés, ceux de la plaque du haut déplacés de
/// `delta` vers le bas (voir le module). `delta` peut être négatif (une traction) : la raideur est la même.
///
/// Contrat, dans cet ordre :
///
/// 1. les nœuds tenus sont ceux de plaque `Bas`, les nœuds poussés ceux de plaque `Haut`, chacun dans l'ordre des
///    nœuds ; si l'une des deux listes est vide, la colonie ne traverse pas : `raideur = 0`, `energie = 0`,
///    `solution = None`, sans calcul ;
/// 2. chaque poutre a une longueur ([`longueur_et_direction`]) dont le cube `(L * L) * L` est un nombre normal ;
/// 3. si aucun chemin de poutres ne relie un nœud tenu à un nœud poussé, la colonie ne traverse pas non plus : comme
///    au 1, sans calcul (le solveur rendrait une force de l'ordre de l'arrondi, pas zéro) ;
/// 4. les appuis, dans cet ordre : pour chaque nœud tenu, ses axes 0 à 5 à `0.0` ; puis pour chaque nœud poussé, ses
///    axes 0 à 5, l'axe 2 (`z`) à `-delta`, les autres à `0.0` ; aucune charge ;
/// 5. la solution de [`crate::poutres3d::resoudre`] (le degré minimal, le plafond de [`crate::creux`]) ;
/// 6. la force `F` : partant de `0.0`, pour chaque nœud poussé dans l'ordre, `F = F - reactions[6 · nœud + 2]` ;
///    `raideur = F / delta`, `energie = solution.energie`.
///
/// # Errors
///
/// - [`ErreurReseau3d::DonneeInvalide`] : `delta` qui n'est pas un nombre normal ; `plaques` qui n'a pas la longueur de
///   `noeuds` ; et, si les deux plaques ont des nœuds : une poutre dont un indice sort de la liste ou dont le cube de
///   la longueur n'est pas un nombre normal (avant le 3) ; si la colonie traverse : une donnée refusée par
///   [`crate::poutres3d::resoudre`] ; un résultat qui n'est pas fini (un déplacement, une réaction, et pour chaque
///   poutre `extremites`, `flexion_a`, `flexion_b`, `normal`, `torsion` et `energie`), ou la force `F`, `raideur` ou
///   `energie` qui n'est pas un nombre normal ;
/// - [`ErreurReseau3d::TropGrand`] : la factorisation dépasserait le plafond du solveur creux ;
/// - [`ErreurReseau3d::Mecanisme`] : le réseau est un mécanisme (un morceau qui ne touche aucune plaque, par exemple),
///   ou trop mal conditionné pour qu'on l'en distingue.
pub fn pousser(graphe: &Reseau3d, delta: f64) -> Result<Poussee3d, ErreurReseau3d> {
    todo!()
}

/// Ce que rend [`ecraser`] : la taille du réseau entier, le réseau élagué et l'essai.
#[derive(Clone, Debug, PartialEq)]
pub struct Ecrasement {
    /// Le nombre de contacts rejoués ([`contacts`]) : celui des anastomoses du noyau.
    pub contacts: usize,
    /// Le nombre de nœuds du réseau entier, après la fonte, avant l'élagage.
    pub noeuds_entiers: usize,
    /// Le nombre de poutres du réseau entier, après la fonte, avant l'élagage.
    pub poutres_entieres: usize,
    /// Le réseau élagué : celui qui est écrasé.
    pub graphe: Reseau3d,
    /// L'essai entre les deux plaques.
    pub poussee: Poussee3d,
}

/// La chaîne entière pour une colonie : [`contacts`], [`extraire`] (les plaques de `epaisseur` couches dans la profondeur
/// du scénario, la fonte de [`COURT`]), [`elaguer`], puis [`pousser`] de `delta`.
///
/// # Errors
///
/// Celles de [`extraire`], [`elaguer`] et [`pousser`], dans cet ordre.
pub fn ecraser(colonie: &Colonie3d, hyphe: Hyphe3d, epaisseur: u32, delta: f64) -> Result<Ecrasement, ErreurReseau3d> {
    todo!()
}
