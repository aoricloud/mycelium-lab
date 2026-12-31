//! Des filaments en volume écrits dans un fichier STL, pour les ouvrir dans un outil 3D (étape 40, marche 6 de la 3D).
//!
//! Un filament du moteur est une suite de traits sans épaisseur ; un outil 3D attend des surfaces. Ce module enchaîne les
//! traits ([`enchainer`]), en fait des tubes fermés ([`tubes`]) et les écrit en STL binaire ([`entete`], [`fiches`]), le
//! format que [`crate::objet3d::lire_stl`] relit. Il ne lit que des traits : il ne change rien à la colonie.
//!
//! # Les chaînes
//!
//! Deux traits se suivent si le bout de l'un est exactement le bout de l'autre. À un nœud où plusieurs partent, la chaîne
//! prend celui qui tourne le moins, à égalité le premier donné, et s'arrête s'il tourne de plus de 60 degrés
//! ([`COSINUS_DU_COUDE`]). Chaque trait est dans une chaîne au plus ; un trait de longueur nulle n'est dans aucune.
//!
//! Là où la nourriture s'épuise, le moteur laisse des traits minuscules par milliers : tous les écrire ferait, pour la colonie
//! qui remplit un objet, un fichier de deux à quatre fois et demie plus gros, pour des détails plus petits que le tube. Un point à moins de [`ESPACE`] case du dernier point gardé est donc
//! sauté. Un **raccord** (un nœud d'où partent d'autres traits) n'est sauté qu'à moins de [`ESPACE_DU_RACCORD`] rayons : le
//! filament qui en part recouvre alors encore le tube. Le bout de la chaîne compte comme un raccord, et prend la place du
//! dernier point gardé s'il en est trop près. Une chaîne qui ne s'éloigne pas d'autant de son départ n'est pas écrite.
//!
//! # Les tubes
//!
//! Un tube a [`COTES`] côtés. À chaque point de la chaîne, un anneau de [`COTES`] sommets est posé dans le plan qui coupe le
//! coude en deux ; il suit la chaîne sans se tordre (la direction de son premier sommet est celle de l'anneau d'avant,
//! ramenée dans son plan). Les deux bouts sont fermés par un plat. Deux anneaux voisins ne se croisent jamais : là où un
//! coude est trop serré pour la longueur de ses traits, le tube s'arrête et un autre repart du même point.
//!
//! Chaque sommet est calculé une fois, puis partagé par ses triangles : chaque tube est une surface fermée, tournée vers le
//! dehors. Les tubes se recouvrent là où les filaments se touchent : c'est leur réunion qui est l'objet, comme
//! [`crate::objet3d`] la lit.
//!
//! # Le déterminisme
//!
//! `+ - * /`, `sqrt`, `abs`, `min`, `max`, `as`, des tris et des `Vec` : les mêmes traits donnent les mêmes octets sur toutes les machines.

use crate::objet3d::Triangle;

/// Un point, en cases.
pub type Point3d = [f64; 3];

/// Un trait : son départ et son arrivée, en cases.
pub type Trait3d = [Point3d; 2];

/// Le rayon d'un tube, en cases : un **choix**, pour que les filaments se voient sans boucher les vides.
pub const RAYON: f64 = 0.15;

/// Le nombre de côtés d'un tube.
pub const COTES: usize = 6;

/// Deux points gardés de suite sont au moins à cette distance, en cases, si le second n'est pas un raccord.
pub const ESPACE: f64 = 0.3;

/// Deux points gardés de suite sont à cette part du rayon, au moins, si le second est un raccord.
pub const ESPACE_DU_RACCORD: f64 = 0.4;

/// Le cosinus du plus grand coude d'une chaîne : 60 degrés.
pub const COSINUS_DU_COUDE: f64 = 0.5;

/// Le nombre d'octets avant les fiches des triangles.
pub const OCTETS_DE_L_ENTETE: usize = 84;

/// Le nombre d'octets d'un triangle.
pub const OCTETS_PAR_TRIANGLE: usize = 50;

/// Les six sommets d'un anneau, `(c, s)` à multiplier par le rayon le long des deux axes de son plan : un hexagone régulier.
/// `RACINE_DE_TROIS_SUR_DEUX` est l'arrondi correct de la valeur exacte.
const RACINE_DE_TROIS_SUR_DEUX: f64 = 0.866_025_403_784_438_6;
const HEXAGONE: [(f64, f64); COTES] = [
    (1.0, 0.0),
    (0.5, RACINE_DE_TROIS_SUR_DEUX),
    (-0.5, RACINE_DE_TROIS_SUR_DEUX),
    (-1.0, 0.0),
    (-0.5, -RACINE_DE_TROIS_SUR_DEUX),
    (0.5, -RACINE_DE_TROIS_SUR_DEUX),
];

/// Où les cases sont posées dans le repère d'un fichier : le point `(x, y, z)`, en cases, y est `origine + cote · (x, y, z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Le côté d'une case, dans l'unité du fichier.
    pub cote: f64,
    /// Le coin de la case `(0, 0, 0)`.
    pub origine: Point3d,
}

fn moins(a: Point3d, b: Point3d) -> Point3d {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scalaire(a: Point3d, b: Point3d) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vectoriel(a: Point3d, b: Point3d) -> Point3d {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// La longueur de `a` et sa direction ; `None` si la longueur calculée est nulle ou n'est pas un nombre fini.
fn direction(a: Point3d) -> Option<(f64, Point3d)> {
    let longueur = scalaire(a, a).sqrt();
    (longueur > 0.0 && longueur.is_finite()).then(|| (longueur, a.map(|v| v / longueur)))
}

/// Les chaînes de `traits` (voir « Les chaînes » dans la doc du module), pour des tubes de ce `rayon`, dans l'ordre de leur
/// premier trait.
pub fn enchainer(traits: &[Trait3d], rayon: f64) -> Vec<Vec<Point3d>> {
    // Les deux bouts de chaque trait, triés par leur lieu : ceux d'un même nœud se suivent. Le bout `2 i + b` est le bout `b`
    // du trait `i`.
    let lieu = |bout: u32| traits[bout as usize / 2][bout as usize % 2];
    let cle = |bout: u32| lieu(bout).map(f64::to_bits);
    let directions: Vec<Option<Point3d>> =
        traits.iter().map(|&[depart, arrivee]| direction(moins(arrivee, depart)).map(|(_, d)| d)).collect();
    let mut bouts: Vec<u32> =
        (0..2 * traits.len() as u32).filter(|&bout| directions[bout as usize / 2].is_some()).collect();
    bouts.sort_unstable_by_key(|&bout| (cle(bout), bout));
    // La place de chaque bout dans la liste triée.
    let mut rangs = vec![0u32; 2 * traits.len()];
    for (rang, &bout) in bouts.iter().enumerate() {
        rangs[bout as usize] = rang as u32;
    }
    // La direction dans laquelle on quitte un nœud par son bout `bout`.
    let depart = |bout: u32| {
        let d = directions[bout as usize / 2].unwrap_or([0.0; 3]);
        if bout.is_multiple_of(2) { d } else { d.map(|v| -v) }
    };
    let mut pris: Vec<bool> = directions.iter().map(Option::is_none).collect();
    // Depuis le bout `arrive`, où finit un trait : le bout par lequel le trait suivant part.
    let suivant = |arrive: u32, pris: &[bool]| {
        let cap = depart(arrive).map(|v| -v);
        let rang = rangs[arrive as usize] as usize;
        let meme = |autre: &&u32| cle(**autre) == cle(arrive);
        let voisins = bouts[..rang].iter().rev().take_while(meme).chain(bouts[rang + 1..].iter().take_while(meme));
        let mut meilleur: Option<(f64, u32)> = None;
        for &autre in voisins.filter(|&&autre| !pris[autre as usize / 2]) {
            let cosinus = scalaire(cap, depart(autre));
            let mieux = meilleur.is_none_or(|(c, b)| cosinus > c || (cosinus == c && autre < b));
            if cosinus >= COSINUS_DU_COUDE && mieux {
                meilleur = Some((cosinus, autre));
            }
        }
        meilleur.map(|(_, bout)| bout)
    };
    // Un nœud, et s'il est un raccord : plus de deux traits y ont un bout.
    let noeud = |bout: u32| {
        let rang = rangs[bout as usize] as usize;
        let meme = |i: usize| bouts.get(i).is_some_and(|&autre| cle(autre) == cle(bout));
        let avant = usize::from(rang >= 1 && meme(rang - 1)) + usize::from(rang >= 2 && meme(rang - 2));
        (lieu(bout), avant + usize::from(meme(rang + 1)) + usize::from(meme(rang + 2)) >= 2)
    };
    let mut chaines = Vec::new();
    for premier in 0..traits.len() as u32 {
        if pris[premier as usize] {
            continue;
        }
        pris[premier as usize] = true;
        // En arrière depuis le départ du premier trait, puis en avant depuis son arrivée.
        let mut points = Vec::new();
        for sens in [0, 1] {
            let mut bout = 2 * premier + sens;
            points.push(noeud(bout));
            while let Some(part) = suivant(bout, &pris) {
                pris[part as usize / 2] = true;
                bout = part ^ 1;
                points.push(noeud(bout));
            }
            if sens == 0 {
                points.reverse();
            }
        }
        let points = alleger(&points, ESPACE_DU_RACCORD * rayon);
        if points.len() > 1 {
            chaines.push(points);
        }
    }
    chaines
}

/// La chaîne sans ses points trop serrés : `points` dit de chacun s'il est un raccord, et `espace` est l'espace d'un raccord.
fn alleger(points: &[(Point3d, bool)], espace: f64) -> Vec<Point3d> {
    let loin = |a: Point3d, b: Point3d, espace: f64| {
        let d = moins(a, b);
        scalaire(d, d) >= espace * espace
    };
    let mut gardes: Vec<Point3d> = Vec::new();
    for (i, &(p, raccord)) in points.iter().enumerate() {
        let bout = i + 1 == points.len();
        // Le bout prend la place des points trop près de lui, sauf du premier.
        while bout && gardes.len() > 1 && gardes.last().is_some_and(|&dernier| !loin(p, dernier, espace)) {
            gardes.pop();
        }
        let espace = if raccord || bout { espace } else { espace.max(ESPACE) };
        if gardes.last().is_none_or(|&dernier| loin(p, dernier, espace)) {
            gardes.push(p);
        }
    }
    gardes
}

/// Les triangles des tubes de `rayon` cases autour d'une chaîne, posés à leur `place`, chacun dans le sens direct vu du dehors
/// (voir « Les tubes » dans la doc du module). Leur nombre est pair.
pub fn tubes(chaine: &[Point3d], rayon: f64, place: Place) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    let pas: Vec<(f64, Point3d)> =
        chaine.windows(2).map(|p| direction(moins(p[1], p[0])).unwrap_or((0.0, [0.0, 0.0, 1.0]))).collect();
    let mut debut = 0;
    for i in 0..pas.len() {
        if i + 1 == pas.len() || coupe(pas[i], pas[i + 1], rayon) {
            tube(&chaine[debut..i + 2], &pas[debut..=i], rayon, place, &mut triangles);
            debut = i + 1;
        }
    }
    triangles
}

/// Vrai si un tube ne peut pas suivre le coude entre deux traits : il tourne de plus de 60 degrés, ou l'anneau, penché de la
/// moitié du coude, dépasserait le milieu d'un des deux traits.
fn coupe((avant, a): (f64, Point3d), (apres, b): (f64, Point3d), rayon: f64) -> bool {
    let cosinus = scalaire(a, b);
    let court = avant.min(apres);
    // Le carré du sinus de la moitié du coude est (1 − cos) / 2.
    cosinus < COSINUS_DU_COUDE || 2.0 * rayon * rayon * (1.0 - cosinus) > court * court
}

/// Ajoute à `triangles` ceux d'un seul tube, le long de `points`, dont `pas` a les longueurs et les directions.
fn tube(points: &[Point3d], pas: &[(f64, Point3d)], rayon: f64, place: Place, triangles: &mut Vec<Triangle>) {
    // Le premier axe de l'anneau : l'axe du repère le moins aligné avec le départ, ramené ensuite dans chaque plan.
    let d = pas[0].1.map(f64::abs);
    let mut axe = [0.0; 3];
    axe[if d[0] <= d[1] && d[0] <= d[2] { 0 } else { usize::from(d[1] > d[2]) + 1 }] = 1.0;
    let mut anneaux: Vec<[[f32; 3]; COTES]> = Vec::with_capacity(points.len());
    for (i, point) in points.iter().enumerate() {
        let (avant, apres) = (pas[i.max(1) - 1].1, pas[i.min(pas.len() - 1)].1);
        let somme = [avant[0] + apres[0], avant[1] + apres[1], avant[2] + apres[2]];
        let normale = direction(somme).map_or(apres, |(_, n)| n);
        let part = scalaire(axe, normale);
        let dans_le_plan: Point3d = std::array::from_fn(|k| axe[k] - part * normale[k]);
        axe = direction(dans_le_plan).map_or(axe, |(_, u)| u);
        let autre = vectoriel(normale, axe);
        anneaux.push(HEXAGONE.map(|(c, s)| {
            std::array::from_fn(|k| {
                let en_cases = point[k] + rayon * (c * axe[k] + s * autre[k]);
                (place.origine[k] + place.cote * en_cases) as f32
            })
        }));
    }
    let (premier, dernier) = (anneaux[0], anneaux[anneaux.len() - 1]);
    for i in 1..COTES - 1 {
        triangles.push([premier[0], premier[i + 1], premier[i]]);
    }
    for paire in anneaux.windows(2) {
        for i in 0..COTES {
            let j = (i + 1) % COTES;
            triangles.push([paire[0][i], paire[0][j], paire[1][j]]);
            triangles.push([paire[0][i], paire[1][j], paire[1][i]]);
        }
    }
    for i in 1..COTES - 1 {
        triangles.push([dernier[0], dernier[i], dernier[i + 1]]);
    }
}

/// Les 84 premiers octets d'un STL binaire de `triangles` triangles. Ils ne commencent pas par `solid`, que des outils
/// prennent pour un STL en texte.
pub fn entete(triangles: u32) -> [u8; OCTETS_DE_L_ENTETE] {
    let mut octets = [b' '; OCTETS_DE_L_ENTETE];
    let titre = b"Mycelium Lab, des filaments en tubes";
    octets[..titre.len()].copy_from_slice(titre);
    octets[OCTETS_DE_L_ENTETE - 4..].copy_from_slice(&triangles.to_le_bytes());
    octets
}

/// Les fiches des triangles, 50 octets chacune : la normale, les trois sommets et deux octets nuls.
pub fn fiches(triangles: &[Triangle]) -> Vec<u8> {
    let mut octets = Vec::with_capacity(triangles.len() * OCTETS_PAR_TRIANGLE);
    for t in triangles {
        let [a, b, c] = t.map(|sommet| sommet.map(f64::from));
        let normale = direction(vectoriel(moins(b, a), moins(c, a))).map_or([0.0; 3], |(_, n)| n);
        for nombre in normale.map(|v| v as f32).iter().chain(t.iter().flatten()) {
            octets.extend(nombre.to_le_bytes());
        }
        octets.extend([0, 0]);
    }
    octets
}
