//! La colonie en volume pilotée par des nombres seulement, pour une page web : de la deuxième à la sixième marche
//! de la 3D.
//!
//! Ce module suit [`crate::vitrine_cube`] : il est compilé en natif (les tests appellent ses fonctions comme
//! n'importe quelle fonction Rust) et en WebAssembly (`wasm32-unknown-unknown`, module sans importation). Chaque
//! fonction `mycelium_colonie_*` est exportée sous son nom (`#[unsafe(no_mangle)] pub extern "C"`) et ne prend et ne
//! rend que des nombres : `u32` devient `i32` côté WebAssembly, `f64` reste `f64`. Il n'y a ni pointeur ni mémoire à
//! manipuler côté JavaScript.
//!
//! # Le module WebAssembly
//!
//! C'est le même `docs/mycelium.wasm` que celui des pages 2D et du cube ; il se construit comme le dit
//! [`crate::vitrine_cube`].
//!
//! # L'état global
//!
//! La colonie en cours est un `static` protégé par un [`std::sync::Mutex`] : la cible WebAssembly n'a pas de fil
//! d'exécution, et en natif le verrou sérialise les appels des tests. [`mycelium_colonie_demarrer`] la construit sur
//! la scène choisie, au temps 0, avec la graine donnée. Le verrou garde avec elle les soudures relevées depuis le
//! démarrage, et le numéro de la scène que construira le prochain démarrage.
//!
//! # Les douze scènes
//!
//! Onze scènes sont des fichiers de `scenarios/`, embarqués dans le module par `include_str!` ;
//! [`mycelium_colonie_choisir`] en désigne une par son numéro :
//!
//! | numéro | fichier                            | l'étape qui l'a apportée                          |
//! |--------|------------------------------------|---------------------------------------------------|
//! | 0      | `scenarios/colonie-cube.txt`       | 20, la colonie                                    |
//! | 1      | `scenarios/colonie-goutte.txt`     | 20, la colonie                                    |
//! | 2      | `scenarios/colonie-chimio.txt`     | 22, le chimiotropisme                             |
//! | 3      | `scenarios/colonie-mur.txt`        | 23, les obstacles et le thigmotropisme            |
//! | 4      | `scenarios/colonie-anastomose.txt` | 24, l'anastomose                                  |
//! | 5      | `scenarios/colonie-boule.txt`      | 27, les formes : une boule                        |
//! | 6      | `scenarios/colonie-tore.txt`       | 27, les formes : un anneau                        |
//! | 7      | `scenarios/colonie-coquille.txt`   | 27, les formes : une brique creuse                |
//! | 8      | `scenarios/colonie-labyrinthe.txt` | 27, les formes : un labyrinthe                    |
//! | 9      | `scenarios/colonie-piece.txt`      | 30, la pièce écrasée                              |
//! | 10     | `scenarios/colonie-piece-9850.txt` | 33 puis 36, la pièce choisie pour sa raideur      |
//! | 11     | aucun : l'objet posé               | 38, l'objet déposé                                |
//!
//! La scène 10 est la variante 9850 d'une recherche de 24 000 pièces (`references/choix-piece.txt`), son texte tel que la
//! recherche l'écrit ; la scène 9 en est la variante 0. De l'étape 33 à l'étape 35, la scène 10 était la variante 77.
//!
//! La scène 11 est la colonie qui pousse dans l'objet de [`crate::vitrine_objet3d`], un fichier STL découpé en cases. Elle
//! n'existe que si un objet est posé : avant, [`mycelium_colonie_choisir`] la refuse comme un numéro inconnu. Deux colonies
//! peuvent y pousser, celle qui remplit l'objet et celle qu'on écrase ([`crate::vitrine_objet3d::mycelium_objet_a_ecraser`]).
//!
//! Ces numéros sont fixes : la page et les tests les emploient. Avant tout choix, la scène est la 0. Choisir n'agit
//! pas sur la colonie en cours : le choix ne vaut que pour le **prochain** [`mycelium_colonie_demarrer`], et il tient
//! pour tous les démarrages suivants jusqu'à un autre choix.
//!
//! Chaque scène de 0 à 10 est développée par [`developper_3d`] (sa ligne `moule`, s'il y en a une, devient des lignes
//! `obstacle` ; un texte sans `moule` reste tel quel), lue par [`lire_scenario_colonie3d`] et construite par
//! [`Colonie3d::nouvelle`] avec la graine donnée (en `u64`) : c'est la même colonie, octet pour octet, que celle des
//! tests natifs de même scène et de même graine. La graine 1 est celle des empreintes de référence.
//!
//! # Les lectures de la page
//!
//! [`mycelium_colonie_temps`] et [`mycelium_colonie_duree`] donnent l'horloge et la durée de la colonie en cours ;
//! [`mycelium_colonie_dimension`] ses trois dimensions ; [`mycelium_colonie_nb_segments`],
//! [`mycelium_colonie_segment`] et [`mycelium_colonie_segment_temps`] ses filaments ; [`mycelium_colonie_pointes`],
//! [`mycelium_colonie_ramifications`] et [`mycelium_colonie_anastomoses`] ses comptes ;
//! [`mycelium_colonie_nourriture`], [`mycelium_colonie_nourriture_maximum`] et [`mycelium_colonie_nourriture_masse`]
//! son substrat ; [`mycelium_colonie_nb_depots`] et [`mycelium_colonie_depot`] les nourritures de son scénario ;
//! [`mycelium_colonie_nb_obstacles`] et [`mycelium_colonie_obstacle`] ses obstacles ; [`mycelium_colonie_soudure`]
//! le lieu de chaque anastomose ; [`mycelium_colonie_part_remplie`] la part de la cavité que la colonie a atteinte
//! ([`part_remplie`]) ; [`mycelium_colonie_densite`] la longueur de ses filaments par case libre
//! ([`Cavite3d::densite`]) ; [`mycelium_colonie_plaques_touchees`] les plaques que ses filaments atteignent ;
//! [`mycelium_colonie_empreinte_mot`] l'empreinte de l'état, mot par mot. Elles ne font que lire : aucune ne change la
//! colonie.
//!
//! # La pièce écrasée
//!
//! [`mycelium_colonie_ecraser`] fait l'essai de l'étape 30 sur la colonie en cours, telle qu'elle est à cet instant :
//! [`ecraser`]`(&colonie, `[`HYPHE`]`, `[`EPAISSEUR`]`, `[`DELTA`]`)` (des plaques d'une couche de cases, la plaque du haut
//! descendue d'une case), et **garde son résultat** jusqu'au prochain démarrage, au prochain pas ou au prochain essai.
//! Il rend un **code d'issue** ([`code_d_issue`]) :
//!
//! | code | issue                                                                             |
//! |------|-----------------------------------------------------------------------------------|
//! | 0    | aucun essai gardé : rien n'est démarré, ou la colonie a changé depuis l'essai     |
//! | 1    | elle relie les deux plaques : sa raideur est un nombre strictement positif        |
//! | 2    | elle ne les relie pas : sa raideur est nulle, sans calcul                         |
//! | 3    | le solveur la refuse comme un mécanisme ([`ErreurReseau3d::Mecanisme`])           |
//! | 4    | elle est trop grande pour le solveur ([`ErreurReseau3d::TropGrand`])              |
//! | 5    | un autre refus ([`ErreurReseau3d::DonneeInvalide`])                               |
//!
//! Les lectures de l'essai gardé : [`mycelium_colonie_issue`], [`mycelium_colonie_raideur`] (en µN par case) et
//! [`mycelium_colonie_raideur_newtons_par_metre`] ([`en_newtons_par_metre`]) ; le réseau élagué qui a été écrasé, par
//! [`mycelium_colonie_piece_noeuds`], [`mycelium_colonie_piece_noeud`], [`mycelium_colonie_piece_plaque`],
//! [`mycelium_colonie_piece_poutres`] et [`mycelium_colonie_piece_bout`] ; la solution, par
//! [`mycelium_colonie_piece_deplacement`], [`mycelium_colonie_piece_effort`] et [`mycelium_colonie_piece_effort_max`] ;
//! les comptes, par [`mycelium_colonie_piece_tenus`], [`mycelium_colonie_piece_pousses`],
//! [`mycelium_colonie_piece_ponts`] et [`mycelium_colonie_piece_termes`]. [`mycelium_colonie_piece_epaisseur`] et
//! [`mycelium_colonie_piece_delta`] disent les deux choix de l'essai. Rien n'est recalculé à la lecture : ce sont les
//! nombres de [`ecraser`], tels quels.
//!
//! # Le nuage de la pièce
//!
//! Le nuage raideur contre densité de la scène 9 coûte une minute de calcul : il est **calculé d'avance** par le même
//! code (`cargo run --release --example nuage_piece`), écrit dans `references/nuage-piece.txt`, embarqué ici par
//! `include_str!`, et un test recalcule chacune de ses lignes au bit près. Ses lectures : [`mycelium_nuage_colonies`],
//! [`mycelium_nuage_points`], [`mycelium_nuage_point`], [`mycelium_nuage_ecartees`], [`mycelium_nuage_ecartee`] ; la
//! droite, [`mycelium_nuage_droite`], est calculée ici par [`ajuster`] sur les points du fichier, et le facteur des
//! ponts, [`mycelium_nuage_facteur_des_ponts`], est la médiane des rapports de raideur avec et sans les ponts (voir
//! [`lire_nuage_piece`]).
//!
//! # Les soudures
//!
//! Une **soudure** est le point où une pointe s'est anastomosée : l'arrivée du segment qu'elle a laissé pendant le pas
//! de son anastomose (étapes 9 et 10 de [`Colonie3d::avancer`]). La colonie ne garde que leur nombre ; la vitrine en
//! relève le lieu en avançant pas par pas ([`Colonie3d::avancer_n`] est la même chose que `n` appels à
//! [`Colonie3d::avancer`]). Après chaque pas, chaque segment laissé pendant ce pas, dans l'ordre des segments, dont
//! l'apex est devenu inactif, donne une soudure à son arrivée `(x1, y1, z1)`. La règle est exacte : un apex laisse au
//! plus un segment par pas ; il n'en laisse aucun quand il s'arrête contre un obstacle ou contre le bord du cube (étape
//! 8) ; après son segment, seule l'anastomose (étape 10) peut le rendre inactif, et une pointe née pendant le pas n'agit
//! qu'au suivant. Il y a donc toujours autant de soudures que [`Colonie3d::nb_anastomoses`], dans l'ordre où elles sont
//! arrivées (par pas, puis par identifiant d'apex).
//!
//! # Avant tout démarrage
//!
//! Tant que [`mycelium_colonie_demarrer`] n'a pas été appelé, les fonctions qui rendent un entier rendent 0 et celles
//! qui rendent un flottant rendent `NaN` ; [`mycelium_colonie_avancer`] ne fait rien, [`mycelium_colonie_ecraser`]
//! non plus (il rend 0). Les lectures de la pièce suivent la même règle tant qu'aucun essai n'est gardé, sauf
//! [`mycelium_colonie_piece_plaque`] et [`mycelium_colonie_piece_bout`], qui rendent `u32::MAX` (0 est une plaque et un
//! nœud), et [`mycelium_colonie_piece_epaisseur`] et [`mycelium_colonie_piece_delta`], qui rendent toujours les choix
//! de l'essai. Les lectures du nuage ne dépendent pas de la colonie : elles valent toujours les mêmes nombres.
//!
//! # Hors de portée
//!
//! [`mycelium_colonie_segment`] rend `NaN` pour un segment qui n'existe pas ou un `k > 5`,
//! [`mycelium_colonie_segment_temps`] rend 0 pour un segment qui n'existe pas (un segment réel naît au pas 1 au
//! plus tôt), [`mycelium_colonie_nourriture`] rend `NaN` hors du volume, [`mycelium_colonie_dimension`] rend 0 pour
//! un `k` autre que 0, 1 ou 2, [`mycelium_colonie_depot`] rend `NaN` pour un dépôt qui n'existe pas ou un `k > 3`,
//! [`mycelium_colonie_obstacle`] rend `NaN` pour un obstacle qui n'existe pas ou un `k > 5`,
//! [`mycelium_colonie_soudure`] rend `NaN` pour une soudure qui n'existe pas ou un `k > 2`, et
//! [`mycelium_colonie_empreinte_mot`] rend 0 pour un mot d'indice 8 ou plus. [`mycelium_colonie_choisir`] rend 0,
//! sans rien changer, pour un numéro qui n'est pas de 0 à 10, ni 11 avec un objet posé. Pour la pièce : [`mycelium_colonie_piece_noeud`] rend
//! `NaN` pour un nœud qui n'existe pas ou un `k > 2`, [`mycelium_colonie_piece_deplacement`] pour un nœud qui
//! n'existe pas, un `k > 5` ou un essai sans solution (issue 2), [`mycelium_colonie_piece_effort`] pour une poutre
//! qui n'existe pas ou un essai sans solution ; [`mycelium_colonie_piece_plaque`] et [`mycelium_colonie_piece_bout`]
//! rendent `u32::MAX` pour un indice qui n'existe pas (ou un `k > 1`). Pour le nuage : [`mycelium_nuage_point`],
//! [`mycelium_nuage_ecartee`] et [`mycelium_nuage_droite`] rendent `NaN` pour un indice ou un `k` qui n'existe pas.
//!
//! # Aucune panique
//!
//! Une panique dans une fonction `extern "C"` fait avorter le processus (le binaire de test, ou le module). Aucune
//! fonction `mycelium_colonie_*` ne doit donc en provoquer : chaque coordonnée est contrôlée avant l'appel à
//! [`Substrat3d::valeur`](crate::substrat3d::Substrat3d::valeur), qui panique hors du volume, chaque indice passe par
//! `get`, et le développement et la lecture d'une scène embarquée ne rendent jamais d'erreur (ces textes sont fixes et
//! valides), ni ceux de l'objet posé (sa boîte tient en 32 cases, sa spore est une de ses cases). S'ils en rendaient une, [`mycelium_colonie_demarrer`] ne changerait rien. [`ecraser`] rend une erreur,
//! jamais une panique ; mais dans le module, une mémoire qui manque arrête le module entier (un piège WebAssembly, pas
//! une erreur) : c'est pourquoi la page fait l'essai dans une autre instance du module, dans un fil à part (un Worker).

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use crate::ecrasement::{Ecrasement, ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser, en_newtons_par_metre};
use crate::moule3d::{developper_3d, part_remplie};
use crate::nuage::{Droite, ajuster};
use crate::nuage3d::Cavite3d;
use crate::vitrine_objet3d::scenario_de_l_objet_pose;

/// Les onze scènes de la page qui ont un fichier, dans l'ordre de leurs numéros (0 à 10), embarquées dans le module.
///
/// L'ordre est celui du tableau de la doc du module : le numéro `n` désigne `SCENARIOS[n]`.
const SCENARIOS: [&str; 11] = [
    include_str!("../scenarios/colonie-cube.txt"),
    include_str!("../scenarios/colonie-goutte.txt"),
    include_str!("../scenarios/colonie-chimio.txt"),
    include_str!("../scenarios/colonie-mur.txt"),
    include_str!("../scenarios/colonie-anastomose.txt"),
    include_str!("../scenarios/colonie-boule.txt"),
    include_str!("../scenarios/colonie-tore.txt"),
    include_str!("../scenarios/colonie-coquille.txt"),
    include_str!("../scenarios/colonie-labyrinthe.txt"),
    include_str!("../scenarios/colonie-piece.txt"),
    include_str!("../scenarios/colonie-piece-9850.txt"),
];

/// Le texte embarqué de la scène `numero` (de 0 à 10), tel que le fichier de `scenarios/` l'écrit (avant
/// [`developper_3d`]) ; `None` pour un autre numéro. Il ne fait que lire : rien n'est exporté vers la page.
pub fn texte_de_la_scene(numero: u32) -> Option<&'static str> {
    SCENARIOS.get(numero as usize).copied()
}

/// Le numéro de la scène de l'objet posé, qui n'a pas de fichier dans `scenarios/` : la colonie qui pousse dans l'objet de
/// [`crate::vitrine_objet3d`].
pub const SCENE_OBJET: u32 = 11;

/// L'épaisseur de chaque plaque de l'essai, en couches de cases : la couche du plancher et celle du plafond (le choix
/// de l'étape 30).
pub const EPAISSEUR: u32 = 1;

/// La descente de la plaque du haut, en cases : une case. Le calcul est linéaire (petits déplacements) : la raideur ne
/// dépend pas de ce nombre, et les déplacements lui sont proportionnels.
pub const DELTA: f64 = 1.0;

/// Aucun essai n'est gardé : rien n'est démarré, ou la colonie a changé depuis l'essai.
pub const ISSUE_AUCUNE: u32 = 0;
/// La colonie relie les deux plaques : sa raideur est un nombre strictement positif.
pub const ISSUE_TRAVERSE: u32 = 1;
/// La colonie ne relie pas les deux plaques : sa raideur est nulle, sans calcul.
pub const ISSUE_NE_TRAVERSE_PAS: u32 = 2;
/// Le solveur refuse le réseau comme un mécanisme.
pub const ISSUE_MECANISME: u32 = 3;
/// Le réseau est trop grand pour le solveur.
pub const ISSUE_TROP_GRANDE: u32 = 4;
/// Un autre refus.
pub const ISSUE_REFUS: u32 = 5;

/// Le nuage de la pièce, calculé d'avance (voir « Le nuage de la pièce » dans la doc du module).
const NUAGE_PIECE: &str = include_str!("../references/nuage-piece.txt");

/// Ce que la page retient entre deux appels : la colonie en cours, ses soudures, la scène du prochain démarrage et le
/// dernier essai de la pièce.
struct VitrineColonie3d {
    /// La colonie en cours, ou `None` tant que [`mycelium_colonie_demarrer`] n'a pas été appelé.
    colonie: Option<Colonie3d>,
    /// Le lieu `(x, y, z)` de chaque anastomose de la colonie en cours, dans l'ordre où elles sont arrivées (voir
    /// « Les soudures » dans la doc du module) ; vide au démarrage.
    soudures: Vec<(f64, f64, f64)>,
    /// Le numéro de la scène que construira le prochain [`mycelium_colonie_demarrer`], l'indice de [`SCENARIOS`] ou
    /// [`SCENE_OBJET`] ; 0 au départ.
    choix: usize,
    /// Le résultat du dernier [`mycelium_colonie_ecraser`] sur la colonie en cours, telle qu'elle est encore ; `None`
    /// avant tout essai, et dès que la colonie change (un démarrage, un pas).
    piece: Option<Result<Ecrasement, ErreurReseau3d>>,
    /// L'empreinte de la colonie en cours, telle qu'elle est encore ; `None` tant qu'elle n'est pas lue, et dès que la
    /// colonie change.
    empreinte: Option<String>,
}

/// L'état global de la vitrine de la colonie en volume.
static VITRINE_COLONIE3D: Mutex<VitrineColonie3d> =
    Mutex::new(VitrineColonie3d { colonie: None, soudures: Vec::new(), choix: 0, piece: None, empreinte: None });

/// Prend le verrou de l'état global ; un appel qui a paniqué en le tenant ne bloque pas les suivants.
fn verrou() -> MutexGuard<'static, VitrineColonie3d> {
    VITRINE_COLONIE3D.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner())
}

/// Fixe la scène que construira le **prochain** [`mycelium_colonie_demarrer`] : de 0 à 10, ou 11 si un objet est
/// posé ; voir la doc du module.
///
/// Rend 1 si ce numéro existe. Sinon rend 0 et ne change rien : le choix d'avant reste. N'agit pas sur la
/// colonie en cours, qui n'est pas redémarrée ni ne change de scène, ni sur l'essai gardé.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_choisir(numero: u32) -> u32 {
    let existe = (numero as usize) < SCENARIOS.len() || (numero == SCENE_OBJET && scenario_de_l_objet_pose().is_some());
    if existe {
        verrou().choix = numero as usize;
        1
    } else {
        0
    }
}

/// (Re)construit la colonie de la scène choisie avec la graine `graine` (prise en `u64`) ; le temps vaut 0.
///
/// Remplace entièrement l'état précédent, soudures et essai gardé compris : rappelée après des pas, elle repart de
/// zéro. La scène est celle que [`mycelium_colonie_choisir`] a fixée en dernier (la 0 si rien n'a été choisi) ; elle
/// reste choisie pour les démarrages suivants. Son texte est développé par [`developper_3d`], puis lu ; celui de la scène
/// 11 est écrit depuis l'objet posé à cet instant. Si le texte ne se lit pas, ou si l'objet n'est plus là, rien ne change.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_demarrer(graine: u32) {
    let mut vitrine = verrou();
    let texte = match SCENARIOS.get(vitrine.choix) {
        Some(embarque) => developper_3d(embarque).ok(),
        None => scenario_de_l_objet_pose(),
    };
    let Some(texte) = texte else {
        return;
    };
    let Ok(scenario) = lire_scenario_colonie3d(&texte) else {
        return;
    };
    let Ok(colonie) = Colonie3d::nouvelle(&scenario, u64::from(graine)) else {
        return;
    };
    vitrine.colonie = Some(colonie);
    vitrine.soudures.clear();
    vitrine.piece = None;
    vitrine.empreinte = None;
}

/// Avance la colonie de `n` pas de temps, un pas à la fois, en relevant les soudures de chaque pas ; sans effet si
/// `n` vaut 0 ou si rien n'est démarré. Un pas oublie l'essai gardé : il portait sur la colonie d'avant.
///
/// La colonie obtenue est celle de [`Colonie3d::avancer_n`] avec le même `n` : relever les soudures ne fait que lire.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_avancer(n: u32) {
    let mut vitrine = verrou();
    let VitrineColonie3d { colonie, soudures, piece, empreinte, .. } = &mut *vitrine;
    let Some(colonie) = colonie.as_mut() else {
        return;
    };
    if n > 0 {
        *piece = None;
        *empreinte = None;
    }
    for _ in 0..n {
        let avant = colonie.segments().len();
        colonie.avancer();
        relever_soudures(colonie, avant, soudures);
    }
}

/// Ajoute à `soudures` celles du pas qui vient d'être joué : chaque segment laissé depuis le segment `avant` dont
/// l'apex est devenu inactif, à son arrivée, dans l'ordre des segments (voir « Les soudures » dans la doc du module).
fn relever_soudures(colonie: &Colonie3d, avant: usize, soudures: &mut Vec<(f64, f64, f64)>) {
    let apex = colonie.apex();
    for segment in colonie.segments().get(avant..).unwrap_or(&[]) {
        if apex.get(segment.apex as usize).is_some_and(|a| !a.actif) {
            soudures.push((segment.x1, segment.y1, segment.z1));
        }
    }
}

/// Le nombre de pas joués depuis le démarrage ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_temps() -> u32 {
    verrou().colonie.as_ref().map_or(0, Colonie3d::temps)
}

/// La durée de la scène de la colonie **en cours** (et non de celle choisie pour le suivant) ; 0 avant tout
/// démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_duree() -> u32 {
    verrou().colonie.as_ref().map_or(0, Colonie3d::duree)
}

/// Une dimension du cube, en cases : `k` vaut 0, 1 ou 2 pour la largeur, la hauteur ou la profondeur.
///
/// Rend 0 si `k > 2` et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_dimension(k: u32) -> u32 {
    let verrou = verrou();
    let Some(colonie) = verrou.colonie.as_ref() else {
        return 0;
    };
    let scenario = colonie.scenario();
    match k {
        0 => scenario.largeur,
        1 => scenario.hauteur,
        2 => scenario.profondeur,
        _ => 0,
    }
}

/// Le nombre de segments (de filaments) laissés par la colonie ; 0 avant tout démarrage.
///
/// Les segments ne font que s'ajouter, dans l'ordre où ils sont laissés : la page lit seulement les nouveaux.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nb_segments() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| colonie.segments().len() as u32)
}

/// Une coordonnée du segment `i` : `k` vaut 0 à 5 pour `x0`, `y0`, `z0`, `x1`, `y1` ou `z1`, en cases.
///
/// Rend `NaN` si `i >= mycelium_colonie_nb_segments()` ou si `k > 5`, et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_segment(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    let Some(segment) = verrou.colonie.as_ref().and_then(|colonie| colonie.segments().get(i as usize)) else {
        return f64::NAN;
    };
    match k {
        0 => segment.x0,
        1 => segment.y0,
        2 => segment.z0,
        3 => segment.x1,
        4 => segment.y1,
        5 => segment.z1,
        _ => f64::NAN,
    }
}

/// Le pas de naissance du segment `i` : le numéro (à partir de 1) du pas pendant lequel il a été laissé.
///
/// Rend 0 si `i >= mycelium_colonie_nb_segments()` et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_segment_temps(i: u32) -> u32 {
    let verrou = verrou();
    verrou.colonie.as_ref().and_then(|colonie| colonie.segments().get(i as usize)).map_or(0, |segment| segment.temps)
}

/// Le nombre de pointes (d'apex actifs) de la colonie ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_pointes() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| colonie.pointes() as u32)
}

/// Le nombre cumulé de ramifications, ramené à `u32::MAX` s'il le dépasse ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_ramifications() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| u32::try_from(colonie.nb_ramifications()).unwrap_or(u32::MAX))
}

/// Le nombre cumulé d'anastomoses ([`Colonie3d::nb_anastomoses`]), ramené à `u32::MAX` s'il le dépasse ; 0 avant
/// tout démarrage, et toujours 0 pour une scène sans ligne `anastomose`.
///
/// C'est aussi le nombre de soudures que lit [`mycelium_colonie_soudure`].
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_anastomoses() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| u32::try_from(colonie.nb_anastomoses()).unwrap_or(u32::MAX))
}

/// Une coordonnée de la soudure `i`, la `i`-ième anastomose depuis le démarrage (de 0) : `k` vaut 0, 1 ou 2 pour
/// `x`, `y` ou `z`, en cases. C'est l'arrivée du segment que la pointe a laissé pendant le pas de son anastomose.
///
/// Rend `NaN` si `i >= mycelium_colonie_anastomoses()` ou si `k > 2`, et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_soudure(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    if verrou.colonie.is_none() {
        return f64::NAN;
    }
    let Some(&(x, y, z)) = verrou.soudures.get(i as usize) else {
        return f64::NAN;
    };
    match k {
        0 => x,
        1 => y,
        2 => z,
        _ => f64::NAN,
    }
}

/// La quantité de substrat (de nourriture) dans la case `(x, y, z)`.
///
/// Rend `NaN` si la case est hors du volume, et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nourriture(x: u32, y: u32, z: u32) -> f64 {
    let verrou = verrou();
    let Some(colonie) = verrou.colonie.as_ref() else {
        return f64::NAN;
    };
    let substrat = colonie.substrat();
    let (x, y, z) = (x as usize, y as usize, z as usize);
    // Le contrôle porte sur chaque coordonnée : un `x` trop grand ne glisse pas sur la profondeur.
    if x >= substrat.largeur() || y >= substrat.hauteur() || z >= substrat.profondeur() {
        return f64::NAN;
    }
    substrat.valeur(x, y, z)
}

/// La plus grande quantité de substrat de toutes les cases du volume, ou `0.0` pour un volume vide.
///
/// Les cases sont parcourues `z` lent, puis `y`, puis `x` rapide, le maximum partant de `0.0` et grandissant par
/// [`f64::max`] : une valeur négative ne le fait pas descendre. Rend `NaN` avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nourriture_maximum() -> f64 {
    let verrou = verrou();
    let Some(colonie) = verrou.colonie.as_ref() else {
        return f64::NAN;
    };
    let substrat = colonie.substrat();
    let mut maximum = 0.0f64;
    for z in 0..substrat.profondeur() {
        for y in 0..substrat.hauteur() {
            for x in 0..substrat.largeur() {
                maximum = maximum.max(substrat.valeur(x, y, z));
            }
        }
    }
    maximum
}

/// La masse totale du substrat, somme des valeurs de toutes ses cases ; `NaN` avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nourriture_masse() -> f64 {
    verrou().colonie.as_ref().map_or(f64::NAN, |colonie| colonie.substrat().masse_totale())
}

/// Le nombre de lignes `nourriture` du scénario de la colonie en cours ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nb_depots() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| colonie.scenario().depots.len() as u32)
}

/// Un champ du dépôt `i`, dans l'ordre du texte du scénario : `k` vaut 0 à 3 pour `x`, `y`, `z` (la case) ou la
/// quantité déposée au départ.
///
/// Rend `NaN` si `i >= mycelium_colonie_nb_depots()` ou si `k > 3`, et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_depot(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    let Some(depot) = verrou.colonie.as_ref().and_then(|colonie| colonie.scenario().depots.get(i as usize)) else {
        return f64::NAN;
    };
    match k {
        0 => f64::from(depot.x),
        1 => f64::from(depot.y),
        2 => f64::from(depot.z),
        3 => depot.quantite,
        _ => f64::NAN,
    }
}

/// Le nombre de lignes `obstacle` du scénario de la colonie en cours ; 0 avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_nb_obstacles() -> u32 {
    verrou().colonie.as_ref().map_or(0, |colonie| colonie.scenario().obstacles.len() as u32)
}

/// Un champ de l'obstacle `i`, dans l'ordre du texte du scénario : `k` vaut 0 à 5 pour `x0`, `y0`, `z0`, `x1`, `y1`
/// ou `z1`, les cases de ses deux coins, bornes comprises (le pavé bloqué va de la case `x0` à la case `x1`, et de
/// même en `y` et `z`).
///
/// Rend `NaN` si `i >= mycelium_colonie_nb_obstacles()` ou si `k > 5`, et avant tout démarrage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_obstacle(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    let Some(obstacle) = verrou.colonie.as_ref().and_then(|colonie| colonie.scenario().obstacles.get(i as usize))
    else {
        return f64::NAN;
    };
    match k {
        0 => f64::from(obstacle.x0),
        1 => f64::from(obstacle.y0),
        2 => f64::from(obstacle.z0),
        3 => f64::from(obstacle.x1),
        4 => f64::from(obstacle.y1),
        5 => f64::from(obstacle.z1),
        _ => f64::NAN,
    }
}

/// La part de la cavité que la colonie en cours a atteinte : [`part_remplie`] (les cases non bloquées où finit au
/// moins un segment, sur les cases non bloquées), de 0 à 1 ; sans moule, la cavité est tout le cube. `NaN` avant tout
/// démarrage.
///
/// Chaque appel recompte les cases : la page la lit une fois par pas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_part_remplie() -> f64 {
    verrou().colonie.as_ref().map_or(f64::NAN, part_remplie)
}

/// La densité de la colonie en cours : la longueur de ses filaments divisée par le nombre de cases libres de sa
/// cavité, en cases⁻² ([`Cavite3d::densite`] de [`Cavite3d::de`]), l'abscisse de son point dans le nuage. `NaN`
/// avant tout démarrage, et si la densité n'existe pas (aucune case libre, un bout de filament hors de la cavité).
///
/// Chaque appel recompte : la page la lit une fois par essai.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_densite() -> f64 {
    let verrou = verrou();
    let Some(colonie) = verrou.colonie.as_ref() else {
        return f64::NAN;
    };
    Cavite3d::de(colonie).densite(colonie.segments()).unwrap_or(f64::NAN)
}

/// Les plaques de l'essai que les filaments de la colonie en cours atteignent : 1 pour celle du bas, 2 pour celle du
/// haut, 3 pour les deux, 0 pour aucune (et avant tout démarrage).
///
/// Une plaque est atteinte si un bout de filament (le début ou la fin d'un segment) est dans ses couches
/// ([`Plaques::plaque`], des plaques de [`EPAISSEUR`] couches dans la profondeur du scénario ; 0 si elles ne sont
/// pas valides). C'est la règle de l'essai, lue sur les bouts des filaments seulement : un point de coupe d'un pont
/// n'est pas compté. Pour une colonie simulée, 3 dit que l'essai aura des nœuds tenus et des nœuds poussés.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_plaques_touchees() -> u32 {
    let verrou = verrou();
    let Some(colonie) = verrou.colonie.as_ref() else {
        return 0;
    };
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: EPAISSEUR };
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

/// Le `i`-ième mot (0 à 7) de 32 bits, en gros-boutiste, du SHA-256 de l'écriture canonique de la colonie.
///
/// Les huit mots, chacun écrit sur 8 chiffres hexadécimaux minuscules et mis bout à bout dans l'ordre de 0 à 7,
/// redonnent [`Colonie3d::empreinte`] (64 caractères). Rend 0 si `i >= 8` et avant tout démarrage.
///
/// L'empreinte de l'état est calculée au premier mot lu, puis gardée jusqu'à ce que la colonie change.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_empreinte_mot(i: u32) -> u32 {
    if i >= 8 {
        return 0;
    }
    let mut vitrine = verrou();
    let VitrineColonie3d { colonie, empreinte, .. } = &mut *vitrine;
    let Some(colonie) = colonie.as_ref() else {
        return 0;
    };
    let empreinte = empreinte.get_or_insert_with(|| colonie.empreinte());
    let debut = i as usize * 8;
    empreinte.get(debut..debut + 8).and_then(|mot| u32::from_str_radix(mot, 16).ok()).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------------
// La pièce écrasée.
// ---------------------------------------------------------------------------------------------------------------------

/// Le code d'issue d'un essai (voir « La pièce écrasée » dans la doc du module) : 1 s'il a une solution, 2 s'il n'en a
/// pas (la colonie ne relie pas les plaques), 3, 4 ou 5 selon l'erreur.
pub fn code_d_issue(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) if essai.poussee.solution.is_some() => ISSUE_TRAVERSE,
        Ok(_) => ISSUE_NE_TRAVERSE_PAS,
        Err(ErreurReseau3d::Mecanisme) => ISSUE_MECANISME,
        Err(ErreurReseau3d::TropGrand { .. }) => ISSUE_TROP_GRANDE,
        Err(ErreurReseau3d::DonneeInvalide(_)) => ISSUE_REFUS,
    }
}

/// Un nombre de `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse.
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// L'essai gardé, s'il a abouti (issue 1 ou 2).
fn essai(vitrine: &VitrineColonie3d) -> Option<&Ecrasement> {
    vitrine.piece.as_ref().and_then(|resultat| resultat.as_ref().ok())
}

/// Fait l'essai de la pièce sur la colonie en cours, telle qu'elle est : [`ecraser`]`(&colonie, `[`HYPHE`]`,
/// `[`EPAISSEUR`]`, `[`DELTA`]`)`, garde son résultat (l'essai d'avant est oublié **avant** le calcul, pour rendre sa
/// mémoire) et rend son code d'issue (de 1 à 5). Avant tout démarrage, ne fait rien et rend 0.
///
/// Le calcul est celui des tests, au bit près ; il prend de l'ordre d'une seconde pour une colonie de la pièce de 100
/// pas sur un PC.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_ecraser() -> u32 {
    let mut vitrine = verrou();
    let VitrineColonie3d { colonie, piece, .. } = &mut *vitrine;
    *piece = None;
    let Some(colonie) = colonie.as_ref() else {
        return ISSUE_AUCUNE;
    };
    let resultat = ecraser(colonie, HYPHE, EPAISSEUR, DELTA);
    let code = code_d_issue(&resultat);
    *piece = Some(resultat);
    code
}

/// Le code d'issue de l'essai gardé (de 1 à 5), ou 0 s'il n'y en a pas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_issue() -> u32 {
    verrou().piece.as_ref().map_or(ISSUE_AUCUNE, code_d_issue)
}

/// La raideur `K` de l'essai gardé, en µN par case : un nombre strictement positif (issue 1), ou 0 (issue 2) ; `NaN`
/// sans essai gardé ou pour un refus (issues 3 à 5).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_raideur() -> f64 {
    essai(&verrou()).map_or(f64::NAN, |essai| essai.poussee.raideur)
}

/// La même raideur en newtons par mètre : [`en_newtons_par_metre`] de [`mycelium_colonie_raideur`] (une case de 7 µm,
/// le choix de M2) ; `NaN` dans les mêmes cas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_raideur_newtons_par_metre() -> f64 {
    essai(&verrou()).map_or(f64::NAN, |essai| en_newtons_par_metre(essai.poussee.raideur))
}

/// L'épaisseur de chaque plaque de l'essai, en couches de cases : [`EPAISSEUR`].
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_epaisseur() -> u32 {
    EPAISSEUR
}

/// La descente de la plaque du haut dans l'essai, en cases : [`DELTA`].
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_delta() -> f64 {
    DELTA
}

/// Le nombre de nœuds du réseau élagué qui a été écrasé (issues 1 et 2) ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_noeuds() -> u32 {
    essai(&verrou()).map_or(0, |essai| en_u32(essai.graphe.noeuds.len()))
}

/// Une coordonnée du nœud `i` du réseau élagué, à sa place d'avant l'essai : `k` vaut 0, 1 ou 2 pour `x`, `y` ou `z`,
/// en cases. `NaN` hors de portée et sans essai abouti.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_noeud(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    let Some(noeud) = essai(&verrou).and_then(|essai| essai.graphe.noeuds.get(i as usize)) else {
        return f64::NAN;
    };
    match k {
        0 => noeud.x,
        1 => noeud.y,
        2 => noeud.z,
        _ => f64::NAN,
    }
}

/// La plaque du nœud `i` : 0 s'il est libre, 1 s'il est dans la plaque du bas (tenu), 2 dans celle du haut (poussé).
/// `u32::MAX` hors de portée et sans essai abouti.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_plaque(i: u32) -> u32 {
    let verrou = verrou();
    match essai(&verrou).and_then(|essai| essai.graphe.plaques.get(i as usize)) {
        Some(Plaque::Aucune) => 0,
        Some(Plaque::Bas) => 1,
        Some(Plaque::Haut) => 2,
        None => u32::MAX,
    }
}

/// Un déplacement du nœud `i` dans l'essai : `k` vaut 0, 1 ou 2 pour `u`, `v` ou `w` (en cases), 3, 4 ou 5 pour les
/// rotations autour de `x`, `y` et `z` (en radians) ; le nœud poussé a `w = −`[`DELTA`]. `NaN` hors de portée, sans
/// essai abouti et pour un essai sans solution (issue 2).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_deplacement(i: u32, k: u32) -> f64 {
    let verrou = verrou();
    let Some(essai) = essai(&verrou) else {
        return f64::NAN;
    };
    let (Some(solution), true, true) =
        (essai.poussee.solution.as_ref(), (i as usize) < essai.graphe.noeuds.len(), k < 6)
    else {
        return f64::NAN;
    };
    solution.deplacements.get(6 * i as usize + k as usize).copied().unwrap_or(f64::NAN)
}

/// Le nombre de poutres du réseau élagué qui a été écrasé (issues 1 et 2) ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_poutres() -> u32 {
    essai(&verrou()).map_or(0, |essai| en_u32(essai.graphe.poutres.len()))
}

/// Un bout de la poutre `i` : `k` vaut 0 pour son nœud `a`, 1 pour son nœud `b` (des indices de
/// [`mycelium_colonie_piece_noeud`]). `u32::MAX` hors de portée et sans essai abouti.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_bout(i: u32, k: u32) -> u32 {
    let verrou = verrou();
    let Some(poutre) = essai(&verrou).and_then(|essai| essai.graphe.poutres.get(i as usize)) else {
        return u32::MAX;
    };
    match k {
        0 => en_u32(poutre.a),
        1 => en_u32(poutre.b),
        _ => u32::MAX,
    }
}

/// L'effort normal `N` de la poutre `i` ([`crate::poutres3d::Efforts3d::normal`]), en µN : positif en traction (la
/// poutre est tirée), négatif en compression. `NaN` hors de portée, sans essai abouti et sans solution (issue 2).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_effort(i: u32) -> f64 {
    let verrou = verrou();
    essai(&verrou)
        .and_then(|essai| essai.poussee.solution.as_ref())
        .and_then(|solution| solution.efforts.get(i as usize))
        .map_or(f64::NAN, |efforts| efforts.normal)
}

/// Le plus grand `|N|` des poutres de l'essai, en µN : partant de `0.0`, dans l'ordre des poutres, `max` de lui et de
/// `|N|`. `NaN` sans essai abouti et sans solution (issue 2).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_effort_max() -> f64 {
    let verrou = verrou();
    let Some(solution) = essai(&verrou).and_then(|essai| essai.poussee.solution.as_ref()) else {
        return f64::NAN;
    };
    solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
}

/// Le nombre de nœuds tenus par la plaque du bas (issues 1 et 2) ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_tenus() -> u32 {
    essai(&verrou()).map_or(0, |essai| en_u32(essai.poussee.tenus))
}

/// Le nombre de nœuds poussés par la plaque du haut (issues 1 et 2) ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_pousses() -> u32 {
    essai(&verrou()).map_or(0, |essai| en_u32(essai.poussee.pousses))
}

/// Le nombre de ponts d'anastomose du réseau élagué ([`crate::ecrasement::Reseau3d::ponts`]) (issues 1 et 2) ; 0
/// sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_ponts() -> u32 {
    essai(&verrou()).map_or(0, |essai| en_u32(essai.graphe.ponts()))
}

/// La taille du calcul : le nombre de termes de la factorisation `L` (issue 1), ou celui qu'il aurait fallu (issue 4,
/// au-delà du plafond du solveur), ramené à `u32::MAX` s'il le dépasse ; 0 sinon.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_colonie_piece_termes() -> u32 {
    verrou().piece.as_ref().map_or(0, termes_d_issue)
}

/// La taille du calcul d'un essai, ce que rend [`mycelium_colonie_piece_termes`] quand cet essai est gardé : le nombre
/// de termes de `L` s'il a une solution, celui qu'il aurait fallu si la pièce est trop grande
/// ([`ErreurReseau3d::TropGrand`]), ramené à `u32::MAX` s'il le dépasse ; 0 sinon.
pub fn termes_d_issue(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(0, |s| en_u32(s.statistiques.termes_de_l)),
        Err(ErreurReseau3d::TropGrand { termes_de_l }) => en_u32(*termes_de_l),
        Err(_) => 0,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Le nuage de la pièce, calculé d'avance.
// ---------------------------------------------------------------------------------------------------------------------

/// Une colonie du nuage de la pièce qui traverse : une ligne `point` de `references/nuage-piece.txt`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointPiece {
    /// La graine.
    pub graine: u64,
    /// Le nombre de pas joués.
    pub pas: u32,
    /// La densité, en cases⁻² ([`Cavite3d::densite`]).
    pub densite: f64,
    /// La raideur `K` de l'essai, en µN par case.
    pub raideur: f64,
    /// Le nombre de nœuds du réseau élagué.
    pub noeuds: usize,
    /// La raideur du même essai sans les ponts d'anastomose, ou `NaN` s'il n'a pas de raideur positive (`-` dans le
    /// fichier).
    pub sans_ponts: f64,
}

/// Une colonie du nuage écartée : une ligne `ecartee`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EcarteePiece {
    /// La graine.
    pub graine: u64,
    /// Le nombre de pas joués.
    pub pas: u32,
    /// Son code d'issue : 2 (elle ne traverse pas), 3 (mécanisme), 4 (trop grande) ou 5 (un autre refus).
    pub issue: u32,
}

/// Le nuage de la pièce : ses lignes, dans l'ordre du fichier, et ce qu'on en calcule.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NuagePiece {
    /// Les colonies qui traversent.
    pub points: Vec<PointPiece>,
    /// Les autres.
    pub ecartees: Vec<EcarteePiece>,
    /// La droite des points, par [`ajuster`] sur les paires `(densite, raideur)` dans l'ordre du fichier ; `None` si
    /// elle n'existe pas.
    pub droite: Option<Droite>,
    /// La médiane des rapports `raideur / sans_ponts` des points où `sans_ponts` est un nombre fini strictement positif :
    /// les rapports rangés par [`f64::total_cmp`], celui du milieu (pour un nombre impair), la demi-somme des deux du
    /// milieu (pour un nombre pair) ; `NaN` sans aucun rapport.
    pub facteur_des_ponts: f64,
}

/// Lit le texte du nuage de la pièce. Une ligne vide, ou qui commence par `#`, est sautée ; les autres sont, champs
/// séparés par des blancs :
///
/// - `point <graine> <pas> <densité> <raideur> <nœuds> <raideur sans les ponts>`, la dernière écrite `-` quand elle
///   n'existe pas ;
/// - `ecartee <graine> <pas> <issue>`, l'issue étant 2, 3, 4 ou 5.
///
/// Les nombres décimaux sont lus par `str::parse::<f64>` (l'arrondi correct : le texte écrit par `{}` redonne le
/// même `f64`, au bit près). Puis la droite et le facteur des ponts sont calculés (voir [`NuagePiece`]).
///
/// # Errors
///
/// Le numéro (à partir de 1) de la première ligne qui ne se lit pas : un mot inconnu, un champ de trop ou de moins, un
/// nombre illisible, une densité ou une raideur qui n'est pas un nombre fini strictement positif, une issue hors de 2
/// à 5.
pub fn lire_nuage_piece(texte: &str) -> Result<NuagePiece, usize> {
    let mut nuage = NuagePiece::default();
    let positif = |v: f64| v.is_finite() && v > 0.0;
    for (numero, ligne) in texte.lines().enumerate() {
        let numero = numero + 1;
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let champs: Vec<&str> = ligne.split_whitespace().collect();
        match champs.split_first() {
            Some((&"point", champs)) => {
                let point = lire_point(champs).filter(|p| positif(p.densite) && positif(p.raideur)).ok_or(numero)?;
                nuage.points.push(point);
            }
            Some((&"ecartee", champs)) => {
                let ecartee = lire_ecartee(champs)
                    .filter(|e| (ISSUE_NE_TRAVERSE_PAS..=ISSUE_REFUS).contains(&e.issue))
                    .ok_or(numero)?;
                nuage.ecartees.push(ecartee);
            }
            _ => return Err(numero),
        }
    }
    let paires: Vec<(f64, f64)> = nuage.points.iter().map(|p| (p.densite, p.raideur)).collect();
    nuage.droite = ajuster(&paires).ok();
    let mut rapports: Vec<f64> =
        nuage.points.iter().filter(|p| positif(p.sans_ponts)).map(|p| p.raideur / p.sans_ponts).collect();
    rapports.sort_by(f64::total_cmp);
    let n = rapports.len();
    nuage.facteur_des_ponts = match n {
        0 => f64::NAN,
        _ if n % 2 == 1 => rapports[n / 2],
        _ => (rapports[n / 2 - 1] + rapports[n / 2]) / 2.0,
    };
    Ok(nuage)
}

/// Les six champs d'une ligne `point`, après le mot ; `None` pour un champ de trop, de moins, ou illisible.
fn lire_point(champs: &[&str]) -> Option<PointPiece> {
    let [graine, pas, densite, raideur, noeuds, sans_ponts] = champs else {
        return None;
    };
    Some(PointPiece {
        graine: graine.parse().ok()?,
        pas: pas.parse().ok()?,
        densite: densite.parse().ok()?,
        raideur: raideur.parse().ok()?,
        noeuds: noeuds.parse().ok()?,
        sans_ponts: if *sans_ponts == "-" { f64::NAN } else { sans_ponts.parse().ok()? },
    })
}

/// Les trois champs d'une ligne `ecartee`, après le mot ; `None` pour un champ de trop, de moins, ou illisible.
fn lire_ecartee(champs: &[&str]) -> Option<EcarteePiece> {
    let [graine, pas, issue] = champs else {
        return None;
    };
    Some(EcarteePiece { graine: graine.parse().ok()?, pas: pas.parse().ok()?, issue: issue.parse().ok()? })
}

/// Le nuage embarqué, lu une fois ; vide s'il ne se lisait pas (un test vérifie qu'il se lit).
fn nuage() -> &'static NuagePiece {
    static NUAGE: OnceLock<NuagePiece> = OnceLock::new();
    NUAGE.get_or_init(|| lire_nuage_piece(NUAGE_PIECE).unwrap_or_default())
}

/// Le nombre de colonies du nuage : ses points et ses colonies écartées.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_colonies() -> u32 {
    let nuage = nuage();
    en_u32(nuage.points.len() + nuage.ecartees.len())
}

/// Le nombre de points du nuage : les colonies qui traversent.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_points() -> u32 {
    en_u32(nuage().points.len())
}

/// Un champ du point `i` du nuage, dans l'ordre du fichier : `k` vaut 0 pour la graine, 1 pour le pas, 2 pour la
/// densité (cases⁻²), 3 pour la raideur (µN par case), 4 pour le nombre de nœuds, 5 pour la raideur sans les ponts
/// (`NaN` si elle n'existe pas). `NaN` hors de portée.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_point(i: u32, k: u32) -> f64 {
    let Some(point) = nuage().points.get(i as usize) else {
        return f64::NAN;
    };
    match k {
        0 => point.graine as f64,
        1 => f64::from(point.pas),
        2 => point.densite,
        3 => point.raideur,
        4 => point.noeuds as f64,
        5 => point.sans_ponts,
        _ => f64::NAN,
    }
}

/// Le nombre de colonies écartées du nuage.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_ecartees() -> u32 {
    en_u32(nuage().ecartees.len())
}

/// Un champ de la colonie écartée `i`, dans l'ordre du fichier : `k` vaut 0 pour la graine, 1 pour le pas, 2 pour son
/// code d'issue (de 2 à 5). `NaN` hors de portée.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_ecartee(i: u32, k: u32) -> f64 {
    let Some(ecartee) = nuage().ecartees.get(i as usize) else {
        return f64::NAN;
    };
    match k {
        0 => ecartee.graine as f64,
        1 => f64::from(ecartee.pas),
        2 => f64::from(ecartee.issue),
        _ => f64::NAN,
    }
}

/// La droite du nuage, `logarithme(K) = ordonnee + pente · logarithme(ρ)` (logarithmes naturels,
/// [`crate::mesures::logarithme`]) : `k` vaut 0 pour la pente, 1 pour l'ordonnée, 2 pour `R²`, 3 pour le nombre de
/// points ajustés. `NaN` hors de portée, et si la droite n'existe pas.
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_droite(k: u32) -> f64 {
    let Some(droite) = nuage().droite else {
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

/// Le facteur des ponts : la médiane, sur les points du nuage, de la raideur avec les ponts d'anastomose divisée par la
/// raideur sans eux (voir [`NuagePiece::facteur_des_ponts`]).
#[unsafe(no_mangle)]
pub extern "C" fn mycelium_nuage_facteur_des_ponts() -> f64 {
    nuage().facteur_des_ponts
}
