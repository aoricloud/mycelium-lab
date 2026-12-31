//! L'objet déposé : lire un fichier STL et le découper en cases, pour en faire un moule (étape 37, marche 6 de la 3D).
//!
//! Un fichier STL décrit la surface d'un objet par des triangles. Ce module la lit ([`lire_stl`]), la pose dans une boîte
//! de [`COTE`] cases au plus de côté, et rend les cases que l'objet occupe, même un peu ([`decouper`]). Ces cases sont la
//! cavité d'un moule : [`Cases::scenario`] écrit le scénario de la colonie qui y pousse, dont les obstacles sont les autres
//! cases ([`crate::moule3d::obstacles_des_cases`]). Le noyau de la colonie n'est pas touché.
//!
//! **Le fichier vient d'un inconnu.** Aucune fonction ne panique, quels que soient ses octets : ce qui ne se lit pas est
//! refusé par une [`ErreurObjet`]. La mémoire prise est bornée : cinq octets par point d'essai de la boîte le temps du vote
//! (84 Mo pour une boîte pleine de [`COTE`] cases de côté, quelle que soit la taille du fichier), et quelques fois la taille
//! du fichier, elle-même bornée par [`OCTETS_MAX`].
//!
//! # Le format
//!
//! Le STL n'a pas de norme ; la description suivie est celle de M. Burns, *Automated Fabrication*, Prentice Hall, 1993,
//! section 6.5 (le format de 3D Systems, 1989). Deux écritures :
//!
//! - **binaire** : 80 octets libres, le nombre `n` de triangles (`u32`), puis `n` fiches de 50 octets, petit-boutistes : la
//!   normale (trois `f32`), les trois sommets (neuf `f32`), deux octets libres. Un fichier est lu comme binaire si et
//!   seulement si sa taille est `84 + 50 n` ;
//! - **texte** : sinon, s'il commence par `solid`. Une ligne par mot-clé (`solid`, `facet`, `outer`, `vertex`, `endloop`,
//!   `endfacet`, `endsolid`), en majuscules ou non ; plusieurs `solid` peuvent se suivre.
//!
//! La normale écrite est ignorée (beaucoup de fichiers l'ont fausse ou nulle) : le côté d'un triangle est donné par l'ordre
//! de ses sommets, dans le sens direct vus du dehors. Un nombre en texte est lu en `f32`, l'arrondi correct : écrit
//! avec assez de chiffres (neuf suffisent), l'objet donne les mêmes cases que son binaire. Le STL n'a pas d'unité.
//!
//! # La découpe, en entiers
//!
//! **La pose.** Le plus grand côté de la boîte de l'objet fait [`COTE`] cases. Chaque sommet est arrondi au point le plus
//! proche d'une grille de [`FINESSE`] pas par case ; tout le reste se calcule en entiers, sans arrondi. Les deux autres
//! côtés prennent le nombre de cases qu'il leur faut, et l'objet y est centré. Le `z` du fichier est la hauteur.
//!
//! **Une case.** Chaque case a `SOUS³` = 512 **points d'essai**, un tous les huitièmes de case. Elle est dans l'objet si
//! [`SEUIL`] d'entre eux au moins y sont : un choix, pour qu'une paroi mince reste d'un seul tenant, même penchée (mesuré : à
//! partir d'un cinquième de case). En échange, l'objet en cases est un peu plus épais que le vrai, et un jour plus étroit
//! qu'une case peut se boucher.
//!
//! **Dedans ou dehors.** Un point est dans l'objet si son **indice** n'est pas nul : on suit une droite depuis le point, et
//! chaque triangle qu'elle traverse compte `+1` si elle y sort de l'objet, `−1` si elle y entre. Deux pièces qui se
//! recouvrent donnent leur réunion, et une surface intérieure tournée vers le vide creuse l'objet. Pour qu'une droite ne
//! passe jamais par une arête ni par un sommet, chaque point est déplacé de `(ε, ε², ε³)`, `ε` étant plus petit que tout :
//! un déterminant nul prend le signe du premier de ses termes en `ε` qui ne l'est pas (l'idée de H. Edelsbrunner et
//! E. P. Mücke, *Simulation of Simplicity*, ACM Transactions on Graphics 9(1), 1990).
//!
//! **Un fichier mal fermé.** La surface est **fermée** si chaque arête est parcourue autant de fois dans un sens que dans
//! l'autre, une fois les sommets arrondis. Alors toute droite entre autant de fois qu'elle sort, et les trois droites, en
//! `x`, en `y` et en `z`, donnent la même réponse. Sinon, une droite qui n'entre pas autant
//! qu'elle ne sort est passée par un trou : elle ne compte pas. Les autres votent, à la majorité, et une égalité met le point
//! dehors. (Une droite qui passe par deux trous peut se tromper sans se voir : les deux autres sont là pour la contredire.) Un point est
//! **sûr** si deux droites au moins comptent et que toutes celles qui comptent disent la même chose ; sinon il est
//! **douteux**. Plus d'un point douteux pour [`DOUTE_MAX`] points dans l'objet, et le fichier est refusé.
//!
//! **D'un seul tenant.** Une colonie part d'une seule spore : seul le plus grand morceau est gardé, les cases se touchant par
//! une face (à égalité, le morceau de la case de plus petit indice). Un fichier de plusieurs pièces écartées se réduirait
//! ainsi à quelques cases : les triangles des autres morceaux sont donc ôtés, quand ils se séparent des siens, et le plus
//! grand est redécoupé seul, plus gros. À la fin, la boîte est resserrée sur ses cases.
//!
//! # Le déterminisme
//!
//! Parmi les fonctions de `f64`, le module n'emploie que `+`, `-`, `*`, `/`, `min`, `max`, `round`, `is_finite` et les
//! conversions `as`, et pas de `HashMap` : les mêmes octets donnent les mêmes cases sur toutes les machines.

use crate::moule3d::obstacles_des_cases;

/// Le plus grand côté de l'objet, en cases.
pub const COTE: usize = 32;

/// Le nombre de pas de la grille des sommets par case.
pub const FINESSE: i64 = 1024;

/// Le nombre de points d'essai par côté de case : une case en a `SOUS³`.
pub const SOUS: usize = 8;

/// L'écart entre deux points d'essai voisins, en pas de la grille.
const ECART: i64 = FINESSE / SOUS as i64;

/// La taille du plus gros fichier lu, en octets.
pub const OCTETS_MAX: usize = 32 * 1024 * 1024;

/// Le nombre de points d'essai qu'il faut dans l'objet pour que la case y soit : 8 sur 512.
pub const SEUIL: usize = 8;

/// Un fichier mal fermé est refusé s'il a plus d'un point douteux pour ce nombre de points dans l'objet.
pub const DOUTE_MAX: usize = 5;

/// Au-delà de ce nombre d'opérations, une découpe est trop longue pour un fichier venu d'un inconnu ([`trop_long`]) : un choix. On
/// compte, à chaque tour, une opération par triangle, et pour chacune des trois directions, une par point d'essai de la boîte et
/// une par droite à comparer à un triangle.
pub const TRAVAIL_MAX: u64 = 1_000_000_000;

/// Les lignes du scénario de la page, en plus de l'objet : la nourriture de `colonie-cube`, partout la même, et le
/// thigmotropisme des moules. La croissance est un choix : un pas plus court que celui des moules (0,6 case au lieu de 1),
/// parce qu'à un pas d'une case la colonie meurt plus souvent près de la spore dans un objet mince.
pub const REGLAGES: &str =
    "substrat 1.0 0.15\ncroissance 0.6 12 35 20\ncouplage 0.1 0.5\nthigmotropisme 35\nduree 150\n";

/// Les lignes du scénario de la colonie qu'on écrase : celles de [`REGLAGES`], avec le pas d'une case des moules, et
/// l'anastomose de la pièce (`colonie-piece`). Un choix : la colonie de [`REGLAGES`], sans soudures, laisse des segments de
/// longueur nulle là où elle a épuisé la nourriture, et l'essai la refuse presque toujours ; avec les soudures et le pas de 0,6
/// case, une boule demande jusqu'à 17,6 millions de termes à factoriser (trois graines), près du plafond
/// ([`crate::creux::TERMES_MAX`]), contre 6,9 millions au plus au pas d'une case (cent graines).
pub const REGLAGES_A_ECRASER: &str =
    "substrat 1.0 0.15\ncroissance 1.0 12 35 20\ncouplage 0.1 0.5\nanastomose 0.5 10\nthigmotropisme 35\nduree 150\n";

/// Le moins de couches de cases, en hauteur, pour écraser un objet : une pour chaque plaque, et une entre les deux.
pub const COUCHES_A_ECRASER: usize = 3;

/// Un triangle : ses trois sommets, dans l'ordre du fichier.
pub type Triangle = [[f32; 3]; 3];

/// Pourquoi un fichier est refusé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurObjet {
    /// Plus de [`OCTETS_MAX`] octets.
    TropGros,
    /// Ni un STL binaire (la taille n'est pas celle du nombre de triangles annoncé), ni un STL en texte.
    PasUnStl,
    /// Un STL en texte mal formé, ou coupé ; porte le numéro de la ligne, à partir de 1.
    TexteInvalide(usize),
    /// Un sommet qui n'est pas un nombre fini ; porte le rang du triangle, à partir de 1.
    NombreInvalide(usize),
    /// Aucun triangle.
    SansTriangle,
    /// Aucune case : l'objet est plat, ou partout plus mince qu'une case.
    TropMince,
    /// La surface a trop de trous pour dire où est le dedans ; porte le nombre de points douteux.
    TropOuvert(usize),
}

/// Les cases d'un moule : `libres[(z * hauteur + y) * largeur + x]` est vrai si la case `(x, y, z)` est dans l'objet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cases {
    /// Le nombre de cases en `x`.
    pub largeur: usize,
    /// Le nombre de cases en `y`.
    pub hauteur: usize,
    /// Le nombre de cases en `z`.
    pub profondeur: usize,
    /// Les cases, `x` rapide, puis `y`, puis `z`.
    pub libres: Vec<bool>,
}

/// Un objet découpé, et ce que la découpe a vu.
#[derive(Clone, Debug, PartialEq)]
pub struct Objet {
    /// Les cases gardées : un seul morceau, dans la plus petite boîte qui le contient.
    pub cases: Cases,
    /// Le nombre de triangles du fichier.
    pub triangles: usize,
    /// Le côté d'une case, dans l'unité du fichier.
    pub cote_de_case: f64,
    /// Le coin de la case `(0, 0, 0)` de `cases`, dans le repère du fichier : un point `(x, y, z)`, en cases, y est à
    /// `origine + cote_de_case · (x, y, z)`.
    pub origine: [f64; 3],
    /// Le nombre d'arêtes qui ne sont pas parcourues autant de fois dans un sens que dans l'autre ; 0 : surface fermée.
    pub aretes_ouvertes: usize,
    /// Le nombre de points d'essai dans l'objet, à la dernière découpe : ceux du morceau gardé, et aussi ceux des autres
    /// morceaux qu'elle a encore, et des cases qui n'en ont pas [`SEUIL`].
    pub points_dedans: usize,
    /// Le nombre de points d'essai douteux, à la dernière découpe : ceux des triangles ôtés avec les autres morceaux n'y
    /// sont plus ; 0 si la surface est fermée.
    pub points_douteux: usize,
    /// Le nombre de morceaux de l'objet entier, dont seul le plus grand est gardé.
    pub morceaux: usize,
}

// ---------------------------------------------------------------------------------------------------------------------
// La lecture
// ---------------------------------------------------------------------------------------------------------------------

/// Lit les triangles d'un fichier STL, binaire ou en texte (voir « Le format » dans la doc du module).
///
/// # Errors
///
/// Dans cet ordre : [`ErreurObjet::TropGros`] ; [`ErreurObjet::PasUnStl`] ou [`ErreurObjet::TexteInvalide`] ;
/// [`ErreurObjet::SansTriangle`] ; [`ErreurObjet::NombreInvalide`], pour le premier triangle qui a un sommet non fini.
pub fn lire_stl(octets: &[u8]) -> Result<Vec<Triangle>, ErreurObjet> {
    if octets.len() > OCTETS_MAX {
        return Err(ErreurObjet::TropGros);
    }
    let triangles = match lire_binaire(octets) {
        Some(triangles) => triangles,
        None => lire_texte(octets)?,
    };
    if triangles.is_empty() {
        return Err(ErreurObjet::SansTriangle);
    }
    match triangles.iter().position(|t| t.iter().flatten().any(|v| !v.is_finite())) {
        Some(rang) => Err(ErreurObjet::NombreInvalide(rang + 1)),
        None => Ok(triangles),
    }
}

/// Les triangles d'un STL binaire, ou `None` si la taille n'est pas celle du nombre de triangles annoncé.
fn lire_binaire(octets: &[u8]) -> Option<Vec<Triangle>> {
    let annonce = u32::from_le_bytes(octets.get(80..84)?.try_into().ok()?);
    let fiches = octets.get(84..)?;
    if fiches.len() as u64 != 50 * u64::from(annonce) {
        return None;
    }
    let nombre = |fiche: &[u8; 50], i: usize| {
        let debut = 12 + 4 * i;
        f32::from_le_bytes([fiche[debut], fiche[debut + 1], fiche[debut + 2], fiche[debut + 3]])
    };
    let triangle = |fiche: &[u8; 50]| std::array::from_fn(|s| std::array::from_fn(|k| nombre(fiche, 3 * s + k)));
    Some(fiches.as_chunks::<50>().0.iter().map(triangle).collect())
}

/// Les triangles d'un STL en texte.
fn lire_texte(octets: &[u8]) -> Result<Vec<Triangle>, ErreurObjet> {
    // La marque que certains éditeurs mettent en tête d'un texte en UTF-8.
    let octets = octets.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(octets);
    // Où l'on en est : hors d'un solide, dans un solide, dans une facette, dans sa boucle, après sa boucle.
    #[derive(Clone, Copy, PartialEq)]
    enum Etat {
        Dehors,
        Solide,
        Facette,
        Boucle(usize),
        Fermee,
    }
    let mut triangles = Vec::new();
    let mut courant: Triangle = [[0.0; 3]; 3];
    let mut etat = Etat::Dehors;
    let mut derniere = 0;
    let mut vu = false;
    for (rang, ligne) in octets.split(|&o| o == b'\n').enumerate() {
        derniere = rang + 1;
        let invalide = ErreurObjet::TexteInvalide(derniere);
        let mut mots = ligne.split(u8::is_ascii_whitespace).filter(|mot| !mot.is_empty());
        let Some(premier) = mots.next() else { continue };
        let est = |mot: &str| premier.eq_ignore_ascii_case(mot.as_bytes());
        etat = match etat {
            Etat::Dehors if est("solid") => Etat::Solide,
            // Avant le premier `solid`, ce n'est pas un STL ; après, c'est un texte mal formé.
            Etat::Dehors if !vu => return Err(ErreurObjet::PasUnStl),
            Etat::Solide if est("facet") => Etat::Facette,
            Etat::Solide if est("endsolid") => Etat::Dehors,
            Etat::Facette if est("outer") => Etat::Boucle(0),
            Etat::Boucle(n) if n < 3 && est("vertex") => {
                for v in &mut courant[n] {
                    let mot = mots.next().and_then(|mot| std::str::from_utf8(mot).ok()).ok_or(invalide)?;
                    *v = mot.parse().map_err(|_| invalide)?;
                }
                Etat::Boucle(n + 1)
            }
            Etat::Boucle(3) if est("endloop") => Etat::Fermee,
            Etat::Fermee if est("endfacet") => {
                triangles.push(courant);
                Etat::Solide
            }
            _ => return Err(invalide),
        };
        vu = true;
    }
    match etat {
        Etat::Dehors if vu => Ok(triangles),
        Etat::Dehors => Err(ErreurObjet::PasUnStl),
        _ => Err(ErreurObjet::TexteInvalide(derniere)),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// La découpe
// ---------------------------------------------------------------------------------------------------------------------

/// Un sommet sur la grille : de 0 à `COTE * FINESSE` sur chaque axe.
type Point = [i64; 3];

/// Un objet posé : sa boîte de cases, ses triangles sur la grille, et le côté d'une case dans l'unité du fichier.
struct Pose {
    boite: [usize; 3],
    points: Vec<[Point; 3]>,
    /// Le coin de la boîte, dans le repère du fichier.
    coin: [f64; 3],
    cote_de_case: f64,
}

/// Vrai si le premier tour de [`decouper`] demanderait plus de [`TRAVAIL_MAX`] opérations : un fichier fait exprès, de grands
/// triangles par dizaines de milliers, l'occuperait des minutes. Les tours suivants, eux, s'arrêtent d'eux-mêmes à cette borne. Faux pour
/// des triangles que [`decouper`] refuse avant de commencer.
pub fn trop_long(triangles: &[Triangle], cote: usize) -> bool {
    poser(triangles, cote.clamp(1, COTE)).is_ok_and(|pose| travail(&pose) > TRAVAIL_MAX)
}

/// Découpe la surface en cases, `cote` au plus par côté (voir « La découpe, en entiers » dans la doc du module). Les
/// sommets doivent être finis, ce que [`lire_stl`] vérifie. `cote` va de 1 à [`COTE`].
///
/// # Errors
///
/// [`ErreurObjet::SansTriangle`], [`ErreurObjet::NombreInvalide`], [`ErreurObjet::TropMince`] pour un objet sans étendue,
/// puis [`ErreurObjet::TropOuvert`], puis [`ErreurObjet::TropMince`].
pub fn decouper(triangles: &[Triangle], cote: usize) -> Result<Objet, ErreurObjet> {
    let cote = cote.clamp(1, COTE);
    let mut pose = poser(triangles, cote)?;
    let mut reste = TRAVAIL_MAX.saturating_sub(travail(&pose));
    let mut objet = decouper_la_pose(&pose)?;
    let (aretes_ouvertes, morceaux) = (compter_les_aretes_ouvertes(&pose.points), objet.morceaux);
    // Tant qu'il y a plusieurs morceaux, les triangles des autres s'en vont, et le plus grand se redécoupe seul, plus gros. À
    // chaque tour il reste moins de triangles.
    let mut restants = triangles.to_vec();
    while objet.morceaux > 1 {
        let gardes = triangles_du_morceau(&pose, &objet.masque);
        if gardes.iter().all(|&garde| garde) {
            break;
        }
        let mut garde = gardes.into_iter();
        restants.retain(|_| garde.next().unwrap_or(false));
        // Un morceau qui, seul, ne se découpe plus, ou plus dans le travail qui reste, garde sa découpe d'avant.
        let Ok(suivante) = poser(&restants, cote) else { break };
        let Some(apres) = reste.checked_sub(travail(&suivante)) else { break };
        let Ok(suivant) = decouper_la_pose(&suivante) else { break };
        reste = apres;
        (pose, objet) = (suivante, suivant);
    }
    let coin = objet.masque.coin();
    let (cases, _) = objet.masque.plus_grand_morceau().ok_or(ErreurObjet::TropMince)?;
    Ok(Objet {
        cases,
        triangles: triangles.len(),
        cote_de_case: pose.cote_de_case,
        origine: std::array::from_fn(|k| pose.coin[k] + coin[k] as f64 * pose.cote_de_case),
        aretes_ouvertes,
        points_dedans: objet.dedans,
        points_douteux: objet.douteux,
        morceaux,
    })
}

/// Une pose découpée : le plus grand morceau, dans la boîte entière, le nombre de morceaux, et ses points d'essai.
struct Decoupe {
    masque: Cases,
    morceaux: usize,
    dedans: usize,
    douteux: usize,
}

/// Découpe un objet posé (voir « Une case », « Dedans ou dehors » et « Un fichier mal fermé » dans la doc du module).
fn decouper_la_pose(pose: &Pose) -> Result<Decoupe, ErreurObjet> {
    let boite = pose.boite;
    let fine = boite.map(|cases| cases * SOUS);

    let mut votes = vec![0u8; fine[0] * fine[1] * fine[2]];
    for axe in 0..3 {
        voter(&pose.points, fine, axe, &mut votes);
    }
    // Pour chaque case, le nombre de ses points qui sont dans l'objet.
    let mut par_case = vec![0usize; boite[0] * boite[1] * boite[2]];
    let (mut dedans, mut douteux) = (0, 0);
    let mut suite = votes.iter();
    for z in 0..fine[2] {
        for y in 0..fine[1] {
            let rangee = ((z / SOUS) * boite[1] + y / SOUS) * boite[0];
            for (x, vote) in suite.by_ref().take(fine[0]).enumerate() {
                let (pour, contre) = (vote % DEHORS, vote / DEHORS);
                // Sûr : deux droites au moins, et aucune qui les contredise.
                douteux += usize::from(!(pour >= 2 && contre == 0) && !(contre >= 2 && pour == 0));
                if pour > contre {
                    dedans += 1;
                    par_case[rangee + x / SOUS] += 1;
                }
            }
        }
    }
    if douteux > dedans / DOUTE_MAX {
        return Err(ErreurObjet::TropOuvert(douteux));
    }
    let libres = par_case.iter().map(|&n| n >= SEUIL).collect();
    let entier = Cases { largeur: boite[0], hauteur: boite[1], profondeur: boite[2], libres };
    let (masque, morceaux) = entier.isoler().ok_or(ErreurObjet::TropMince)?;
    Ok(Decoupe { masque, morceaux, dedans, douteux })
}

/// Pour chaque triangle, vrai s'il fait partie du morceau `masque` : les triangles se tiennent par leurs sommets, et une nappe
/// de triangles est gardée tout entière si un de ses sommets est dans une case du morceau, ou dans une case qui en touche une.
fn triangles_du_morceau(pose: &Pose, masque: &Cases) -> Vec<bool> {
    // Chaque sommet a pour chef un sommet de même place ; les trois sommets d'un triangle ont le même chef.
    let mut sommets: Vec<(u64, usize)> =
        pose.points.iter().flatten().enumerate().map(|(rang, p)| (cle(p), rang)).collect();
    sommets.sort_unstable();
    let mut chefs: Vec<usize> = (0..sommets.len()).collect();
    for paire in sommets.windows(2) {
        if paire[0].0 == paire[1].0 {
            unir(&mut chefs, paire[0].1, paire[1].1);
        }
    }
    for t in 0..pose.points.len() {
        unir(&mut chefs, 3 * t, 3 * t + 1);
        unir(&mut chefs, 3 * t, 3 * t + 2);
    }
    let boite = pose.boite;
    let touche = |p: &Point| {
        let autour = |k: usize| {
            let case = (p[k] / FINESSE) as usize;
            case.saturating_sub(1)..(case + 2).min(boite[k])
        };
        autour(2).any(|z| autour(1).any(|y| autour(0).any(|x| masque.libres[masque.indice(x, y, z)])))
    };
    let mut gardes = vec![false; chefs.len()];
    for (rang, p) in pose.points.iter().flatten().enumerate() {
        if touche(p) {
            let chef = chef_de(&mut chefs, rang);
            gardes[chef] = true;
        }
    }
    (0..pose.points.len()).map(|t| gardes[chef_de(&mut chefs, 3 * t)]).collect()
}

/// Le chef d'un sommet ; le chemin parcouru se raccourcit de moitié.
fn chef_de(chefs: &mut [usize], mut i: usize) -> usize {
    while chefs[i] != i {
        chefs[i] = chefs[chefs[i]];
        i = chefs[i];
    }
    i
}

/// Donne le même chef à deux sommets : le plus petit des deux.
fn unir(chefs: &mut [usize], i: usize, j: usize) {
    let (a, b) = (chef_de(chefs, i), chef_de(chefs, j));
    chefs[a.max(b)] = a.min(b);
}

/// Un point de la grille en un seul nombre : ses coordonnées vont de 0 à 32 768, 16 bits chacune.
fn cle(p: &Point) -> u64 {
    ((p[2] as u64) << 32) | ((p[1] as u64) << 16) | p[0] as u64
}

/// Pose l'objet dans sa boîte (voir « La pose » dans la doc du module).
fn poser(triangles: &[Triangle], cote: usize) -> Result<Pose, ErreurObjet> {
    let (mut bas, mut haut) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for (rang, sommet) in triangles.iter().enumerate().flat_map(|(rang, t)| t.iter().map(move |s| (rang, s))) {
        for k in 0..3 {
            let v = f64::from(sommet[k]);
            if !v.is_finite() {
                return Err(ErreurObjet::NombreInvalide(rang + 1));
            }
            bas[k] = bas[k].min(v);
            haut[k] = haut[k].max(v);
        }
    }
    if triangles.is_empty() {
        return Err(ErreurObjet::SansTriangle);
    }
    let etendue = (haut[0] - bas[0]).max(haut[1] - bas[1]).max(haut[2] - bas[2]);
    if etendue <= 0.0 {
        return Err(ErreurObjet::TropMince);
    }
    let echelle = (cote as i64 * FINESSE) as f64 / etendue;
    let sur_la_grille = |v: f64| (v * echelle).round() as i64;
    let mut boite = [0; 3];
    let mut marge = [0; 3];
    for k in 0..3 {
        // Le nombre de cases qu'il faut, une au moins. La marge est d'une demi-case au plus : le centre de la première
        // case et celui de la dernière sont entre le bas et le haut de l'objet.
        let taille = sur_la_grille(haut[k] - bas[k]);
        let cases = ((taille + FINESSE - 1) / FINESSE).max(1);
        boite[k] = cases as usize;
        marge[k] = (cases * FINESSE - taille) / 2;
    }
    let point = |s: &[f32; 3]| std::array::from_fn(|k| sur_la_grille(f64::from(s[k]) - bas[k]) + marge[k]);
    let points = triangles.iter().map(|t| [point(&t[0]), point(&t[1]), point(&t[2])]).collect();
    let coin = std::array::from_fn(|k| bas[k] - marge[k] as f64 / echelle);
    Ok(Pose { boite, points, coin, cote_de_case: etendue / cote as f64 })
}

/// Le nombre d'arêtes, entre deux points de la grille, qui ne sont pas parcourues autant de fois dans un sens que dans
/// l'autre.
fn compter_les_aretes_ouvertes(points: &[[Point; 3]]) -> usize {
    let mut aretes: Vec<(u64, u64, i8)> = Vec::with_capacity(3 * points.len());
    for t in points {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (cle(&t[a]), cle(&t[b]));
            if a != b {
                aretes.push(if a < b { (a, b, 1) } else { (b, a, -1) });
            }
        }
    }
    aretes.sort_unstable();
    aretes
        .chunk_by(|p, q| (p.0, p.1) == (q.0, q.1))
        .filter(|memes| memes.iter().map(|m| i64::from(m.2)).sum::<i64>() != 0)
        .count()
}

/// Ce qu'une droite ajoute au vote d'un point qu'elle dit dedans, et d'un point qu'elle dit dehors. Trois droites votent :
/// `vote % DEHORS` est le nombre de celles qui disent dedans, `vote / DEHORS` de celles qui disent dehors.
const DEDANS: u8 = 1;
const DEHORS: u8 = 4;

/// Les rangs des points d'essai entre les coordonnées extrêmes d'un triangle selon l'axe `k`, bornes comprises.
fn entre(&[a, b, c]: &[Point; 3], fine: [usize; 3], k: usize) -> std::ops::Range<usize> {
    let (bas, haut) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
    ((bas + ECART / 2 - 1) / ECART) as usize..(((haut + ECART / 2) / ECART) as usize).min(fine[k])
}

/// Les opérations d'un tour de la découpe (voir [`TRAVAIL_MAX`]).
fn travail(pose: &Pose) -> u64 {
    let fine = pose.boite.map(|cases| cases * SOUS);
    let droites = |t: &[Point; 3]| {
        let [x, y, z] = [0, 1, 2].map(|k| entre(t, fine, k).len() as u64);
        x * y + y * z + z * x
    };
    3 * (fine[0] * fine[1] * fine[2]) as u64 + pose.points.iter().map(|t| 1 + droites(t)).sum::<u64>()
}

/// Ajoute aux `votes` ce que les droites parallèles à `axe` disent de chaque point d'une boîte de `fine` points.
fn voter(points: &[[Point; 3]], fine: [usize; 3], axe: usize, votes: &mut [u8]) {
    // Les deux autres axes, dans l'ordre qui garde le sens direct.
    let (u, v) = ((axe + 1) % 3, (axe + 2) % 3);
    let pas = [1, fine[0], fine[0] * fine[1]];
    // Le long de chaque droite, au dernier point d'avant chaque traversée, le sens de cette traversée.
    let mut traversees = vec![0i32; votes.len()];
    let mut totaux = vec![0i32; fine[u] * fine[v]];
    let lieu = |i: usize| i as i64 * ECART + ECART / 2;
    for t in points {
        let &[a, b, c] = t;
        let ab: Point = std::array::from_fn(|k| b[k] - a[k]);
        let ac: Point = std::array::from_fn(|k| c[k] - a[k]);
        let normale: Point =
            std::array::from_fn(|k| ab[(k + 1) % 3] * ac[(k + 2) % 3] - ab[(k + 2) % 3] * ac[(k + 1) % 3]);
        let sens = normale[axe].signum();
        if sens == 0 {
            continue;
        }
        for j in entre(t, fine, v) {
            for i in entre(t, fine, u) {
                let mut q: Point = [0; 3];
                q[u] = lieu(i);
                q[v] = lieu(j);
                if [(a, b), (b, c), (c, a)].iter().any(|&(p, r)| cote_de_l_arete(p, r, q, u, v) != sens) {
                    continue;
                }
                // La droite traverse le triangle. Le nombre de points d'avant la traversée, par dichotomie.
                let (mut avant, mut apres) = (0, fine[axe]);
                while avant < apres {
                    let milieu = (avant + apres) / 2;
                    q[axe] = lieu(milieu);
                    let hauteur = (0..3).map(|m| normale[m] * (q[m] - a[m])).sum();
                    if premier_signe([hauteur, normale[0], normale[1], normale[2]]) == sens {
                        apres = milieu;
                    } else {
                        avant = milieu + 1;
                    }
                }
                totaux[j * fine[u] + i] += sens as i32;
                if avant > 0 {
                    traversees[(avant - 1) * pas[axe] + i * pas[u] + j * pas[v]] += sens as i32;
                }
            }
        }
    }
    // L'indice d'un point : la somme des sens des traversées qui sont après lui sur sa droite. Les points se lisent du dernier au
    // premier, dans l'ordre de la mémoire : chaque droite avance alors de sa fin vers son début.
    let mut indices = vec![0i32; totaux.len()];
    let mut point = votes.len();
    for z in (0..fine[2]).rev() {
        for y in (0..fine[1]).rev() {
            for x in (0..fine[0]).rev() {
                point -= 1;
                let lieu = [x, y, z];
                let droite = lieu[v] * fine[u] + lieu[u];
                indices[droite] += traversees[point];
                if totaux[droite] == 0 {
                    votes[point] += if indices[droite] != 0 { DEDANS } else { DEHORS };
                }
            }
        }
    }
}

/// De quel côté de l'arête `p → r`, vue dans le plan `(u, v)`, est le point `q` déplacé de `(ε, ε², ε³)` : `1` à gauche,
/// `−1` à droite, `0` seulement si l'arête y est réduite à un point.
fn cote_de_l_arete(p: Point, r: Point, q: Point, u: usize, v: usize) -> i64 {
    let (du, dv) = (r[u] - p[u], r[v] - p[v]);
    let mut termes = [du * (q[v] - p[v]) - dv * (q[u] - p[u]), 0, 0, 0];
    termes[1 + u] = -dv;
    termes[1 + v] = du;
    premier_signe(termes)
}

/// Le signe du premier terme non nul : celui de la somme `t₀ + t₁ ε + t₂ ε² + t₃ ε³`, `ε` étant plus petit que tout.
fn premier_signe(termes: [i64; 4]) -> i64 {
    termes.iter().map(|t| t.signum()).find(|&s| s != 0).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------------
// Les cases
// ---------------------------------------------------------------------------------------------------------------------

impl Cases {
    /// L'indice de la case `(x, y, z)` dans [`Cases::libres`].
    fn indice(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.hauteur + y) * self.largeur + x
    }

    /// La case `(x, y, z)` d'un indice.
    fn case(&self, i: usize) -> (usize, usize, usize) {
        (i % self.largeur, i / self.largeur % self.hauteur, i / (self.largeur * self.hauteur))
    }

    /// Le nombre de cases de l'objet.
    pub fn nombre(&self) -> usize {
        self.libres.iter().filter(|&&libre| libre).count()
    }

    /// Le plus grand morceau d'un seul tenant (par les faces), dans la même boîte, et le nombre de morceaux ; `None` s'il n'y a
    /// aucune case. À égalité, le morceau de la case de plus petit indice.
    fn isoler(&self) -> Option<(Cases, usize)> {
        let mut morceau = vec![0usize; self.libres.len()];
        let mut nombre = 0;
        let mut meilleur = (0, 0);
        for depart in 0..self.libres.len() {
            if !self.libres[depart] || morceau[depart] != 0 {
                continue;
            }
            nombre += 1;
            morceau[depart] = nombre;
            let mut pile = vec![depart];
            let mut taille = 0;
            while let Some(i) = pile.pop() {
                taille += 1;
                for voisine in self.voisines(i).into_iter().flatten() {
                    if self.libres[voisine] && morceau[voisine] == 0 {
                        morceau[voisine] = nombre;
                        pile.push(voisine);
                    }
                }
            }
            if taille > meilleur.0 {
                meilleur = (taille, nombre);
            }
        }
        if nombre == 0 {
            return None;
        }
        let libres = morceau.iter().map(|&m| m == meilleur.1).collect();
        Some((Cases { libres, ..*self }, nombre))
    }

    /// Les cases de l'objet, dans l'ordre de leurs indices.
    fn occupees(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        (0..self.libres.len()).filter(|&i| self.libres[i]).map(|i| self.case(i))
    }

    /// Le coin du bas de la plus petite boîte qui contient les cases de l'objet ; la case `(0, 0, 0)` s'il n'y en a aucune.
    fn coin(&self) -> [usize; 3] {
        self.occupees()
            .map(|(x, y, z)| [x, y, z])
            .reduce(|b, c| std::array::from_fn(|k| b[k].min(c[k])))
            .unwrap_or_default()
    }

    /// Le plus grand morceau d'un seul tenant (par les faces), dans la plus petite boîte qui le contient, et le nombre de
    /// morceaux ; `None` s'il n'y a aucune case. À égalité, le morceau de la case de plus petit indice.
    pub fn plus_grand_morceau(&self) -> Option<(Cases, usize)> {
        let (seul, nombre) = self.isoler()?;
        let gardees = || seul.occupees();
        let bas = seul.coin();
        let haut = gardees().fold([0; 3], |h, (x, y, z)| [h[0].max(x), h[1].max(y), h[2].max(z)]);
        let [largeur, hauteur, profondeur] = std::array::from_fn(|k| haut[k] - bas[k] + 1);
        let mut cases = Cases { largeur, hauteur, profondeur, libres: vec![false; largeur * hauteur * profondeur] };
        for (x, y, z) in gardees() {
            let i = cases.indice(x - bas[0], y - bas[1], z - bas[2]);
            cases.libres[i] = true;
        }
        Some((cases, nombre))
    }

    /// La case de la spore, au cœur de l'objet : parmi les cases les plus profondes, la plus proche de leur milieu ; à
    /// égalité, celle de plus petit indice. `None` s'il n'y a aucune case.
    ///
    /// La profondeur d'une case est le nombre de pas, de face en face, qu'il faut pour en sortir. Au fond d'un coin, une
    /// pointe peut s'arrêter dès son premier pas, et la colonie avec elle : au cœur, elle a de la place.
    pub fn spore(&self) -> Option<(usize, usize, usize)> {
        // On ôte la peau de l'objet, couche après couche ; les dernières cases ôtées sont les plus profondes.
        let mut reste = self.clone();
        let mut couche: Vec<usize>;
        loop {
            couche = (0..reste.libres.len()).filter(|&i| reste.libres[i] && reste.au_bord(i)).collect();
            if couche.len() == reste.nombre() {
                break;
            }
            for &i in &couche {
                reste.libres[i] = false;
            }
        }
        // Les distances au milieu, multipliées par le nombre de cases : des entiers.
        let n = couche.len() as i64;
        let lieu = |i: usize| {
            let (x, y, z) = self.case(i);
            [x as i64, y as i64, z as i64]
        };
        let somme = couche.iter().fold([0; 3], |s, &i| std::array::from_fn(|k| s[k] + lieu(i)[k]));
        let ecart = |i: usize| (0..3).map(|k| n * lieu(i)[k] - somme[k]).map(|d| d * d).sum::<i64>();
        couche.into_iter().min_by_key(|&i| ecart(i)).map(|i| self.case(i))
    }

    /// Les six cases voisines de la case d'indice `i`, par les faces ; `None` hors de la boîte.
    fn voisines(&self, i: usize) -> [Option<usize>; 6] {
        let (x, y, z) = self.case(i);
        let tranche = self.largeur * self.hauteur;
        [
            (x > 0).then(|| i - 1),
            (x + 1 < self.largeur).then(|| i + 1),
            (y > 0).then(|| i - self.largeur),
            (y + 1 < self.hauteur).then(|| i + self.largeur),
            (z > 0).then(|| i - tranche),
            (z + 1 < self.profondeur).then(|| i + tranche),
        ]
    }

    /// Vrai si une des six voisines de la case d'indice `i` n'est pas dans l'objet.
    fn au_bord(&self, i: usize) -> bool {
        self.voisines(i).iter().any(|voisine| voisine.is_none_or(|j| !self.libres[j]))
    }

    /// Le scénario de la colonie qui pousse dans l'objet, tel que [`crate::colonie3d::lire_scenario_colonie3d`] le lit : la
    /// boîte, la spore ([`Cases::spore`]), un obstacle par pavé de cases hors de l'objet, et `reglages`, les autres lignes.
    /// `None` s'il n'y a aucune case.
    pub fn scenario(&self, reglages: &str) -> Option<String> {
        let (x, y, z) = self.spore()?;
        let mut texte = format!("cube {} {} {}\nspore {x} {y} {z}\n", self.largeur, self.hauteur, self.profondeur);
        for o in obstacles_des_cases(self.largeur, self.hauteur, self.profondeur, &self.libres) {
            texte.push_str(&format!("obstacle {} {} {} {} {} {}\n", o.x0, o.y0, o.z0, o.x1, o.y1, o.z1));
        }
        texte.push_str(reglages);
        Some(texte)
    }
}
