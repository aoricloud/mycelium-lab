//! La recherche de variantes de la pièce écrasée (étape 32) : tirer des variantes, les mesurer sur des graines, en faire
//! le bilan par critère, confirmer les meilleures sur des graines neuves, compter leurs échecs (étape 36) et dessiner une
//! pièce.
//!
//! ```text
//! cargo run --release --example recherche_piece -- variantes <graine du tirage> <n>          > variantes.txt
//! cargo run --release --example recherche_piece -- mesurer <variantes> <première> <dernière> <graine0> <graine1>
//! cargo run --release --example recherche_piece -- contact <variantes> <première> <dernière> <graine0> <graine1>
//! cargo run --release --example recherche_piece -- bilan <variantes> <mesures>…
//! cargo run --release --example recherche_piece -- confirmer <variantes> <mesures de la recherche> <mesures neuves>
//! cargo run --release --example recherche_piece -- rendre <variantes> <variante> <graine> <png>
//! ```
//!
//! - `variantes` écrit `n + 1` lignes `variante <numéro> <ligne>` : la 0 est l'ordinaire, puis `n` variantes tirées
//!   par [`tirer`] d'un seul [`Alea`] de la graine donnée ; `<ligne>` est [`ligne`], que [`lire`] relit au bit près.
//! - `mesurer` écrit une ligne [`ligne_de_mesure`] par variante (de la première à la dernière) et par graine (de
//!   `graine0` à `graine1`), variante par variante, graine par graine.
//! - `contact` fait pousser les mêmes colonies sans les écraser, et écrit une ligne `tenue <variante> <graine0> <graine1>
//!   <colonies> <échecs> <graines en échec>…` par variante, celle de `references/choix-piece.txt` : un échec est une graine
//!   avec laquelle la colonie n'a pas touché ses deux plaques à la fin de la scène.
//! - `bilan` lit des mesures (l'ordre des fichiers et des lignes n'y fait rien) et écrit, pour chaque critère, le
//!   classement (les 10 premières, la variante 0 et son rang), le bruit (l'écart entre graines contre l'écart entre
//!   variantes), les familles (forme, gouttes, spore au plancher) et une ligne `selection <critère> <5 variantes>` ; puis
//!   le premier contact contre le mi-remplissage.
//! - `confirmer` reprend les 5 meilleures de chaque critère (sur les mesures de la recherche) et la variante 0, et les
//!   juge sur les mesures neuves : médiane, quartiles, supériorité contre la 0 ; la gagnante confirmée est la meilleure
//!   médiane neuve des 5. Il écrit pour chaque critère deux lignes `rendre <critère> <rôle> <variante> <graine>` : la
//!   gagnante et la 0, chacune à la graine dont la valeur est la plus proche de sa médiane neuve (à égalité, la plus
//!   petite graine).
//! - `rendre` dessine la pièce écrasée vue de côté (256 × 256 pixels) : le moule en projection (plus la colonne de
//!   cases est bloquée selon `y`, plus le fond est gris-bleu), les deux plaques, le réseau élagué teinté selon l'effort
//!   normal comme `apercus_etape_30` (ou, si la pièce ne relie pas les plaques, les segments en gris), la spore en vert
//!   et les gouttes en orange.
//!
//! Ni fil ni horloge : le parallélisme se fait par plusieurs processus, lancés par le shell (`recherche.sh`).

use std::collections::BTreeMap;
use std::path::Path;

use mycelium_lab::alea::Alea;
use mycelium_lab::ecrasement::{self, HYPHE, Plaque, Plaques};
use mycelium_lab::image::ecrire_png;
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::recherche::{
    Bilan, COTE, Critere, Mesure, Moule, Sens, Variante, bilan, classer, colonie, ecart_interquartile, ligne,
    ligne_de_mesure, lire, lire_mesure, mediane, mesurer, quartiles, superiorite, tirer,
};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR};

/// Le nombre de variantes du classement écrit.
const PREMIERES: usize = 10;
/// Le nombre de variantes de chaque critère rejouées sur des graines neuves.
const CONFIRMEES: usize = 5;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mots: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let resultat = match mots.as_slice() {
        ["variantes", graine, n] => variantes(graine, n),
        ["mesurer", fichier, premiere, derniere, g0, g1] => mesurer_tranche(fichier, premiere, derniere, g0, g1),
        ["contact", fichier, premiere, derniere, g0, g1] => contact_tranche(fichier, premiere, derniere, g0, g1),
        ["bilan", fichier, mesures @ ..] if !mesures.is_empty() => bilan_de_la_recherche(fichier, mesures),
        ["confirmer", fichier, recherche, neuves] => confirmer(fichier, recherche, neuves),
        ["rendre", fichier, variante, graine, png] => rendre(fichier, variante, graine, png),
        _ => Err("usage : variantes <graine> <n> | mesurer <variantes> <première> <dernière> <graine0> <graine1> | \
                  contact <variantes> <première> <dernière> <graine0> <graine1> | \
                  bilan <variantes> <mesures>… | confirmer <variantes> <recherche> <neuves> | \
                  rendre <variantes> <variante> <graine> <png>"
            .to_string()),
    };
    if let Err(erreur) = resultat {
        eprintln!("{erreur}");
        std::process::exit(1);
    }
}

/// Un nombre lu dans un argument.
fn nombre<T: std::str::FromStr>(mot: &str, nom: &str) -> Result<T, String> {
    mot.parse().map_err(|_| format!("{nom} : « {mot} » n'est pas un nombre"))
}

/// Le texte d'un fichier.
fn lire_fichier(chemin: &str) -> Result<String, String> {
    std::fs::read_to_string(chemin).map_err(|e| format!("lecture de {chemin} : {e}"))
}

// ---------------------------------------------------------------------------------------------------------------------
// Les variantes
// ---------------------------------------------------------------------------------------------------------------------

/// Écrit les `n + 1` variantes : la 0, l'ordinaire, puis `n` tirées d'un seul `Alea::new(graine)`.
fn variantes(graine: &str, n: &str) -> Result<(), String> {
    let graine: u64 = nombre(graine, "graine")?;
    let n: usize = nombre(n, "n")?;
    println!("# Les variantes de la recherche (étape 32) : la 0 est la scène colonie-piece, puis {n} variantes tirées");
    println!(
        "# par recherche::tirer d'un seul Alea de graine {graine}. variante <numéro> <lignes qui changent, « ; »>"
    );
    println!("variante 0 {}", ligne(&Variante::ordinaire()));
    let mut alea = Alea::new(graine);
    for i in 1..=n {
        println!("variante {i} {}", ligne(&tirer(&mut alea)));
    }
    Ok(())
}

/// Les variantes d'un fichier écrit par `variantes`, par numéro.
fn lire_variantes(chemin: &str) -> Result<BTreeMap<usize, Variante>, String> {
    let mut variantes = BTreeMap::new();
    for (rang, brute) in lire_fichier(chemin)?.lines().enumerate() {
        let l = brute.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let mut morceaux = l.splitn(3, ' ');
        let (Some("variante"), Some(numero), Some(reste)) = (morceaux.next(), morceaux.next(), morceaux.next()) else {
            return Err(format!("{chemin}:{} : ligne mal écrite", rang + 1));
        };
        let numero: usize = nombre(numero, "variante")?;
        let v = lire(reste).map_err(|e| format!("{chemin}:{} : {e:?}", rang + 1))?;
        if variantes.insert(numero, v).is_some() {
            return Err(format!("{chemin}:{} : variante {numero} en double", rang + 1));
        }
    }
    Ok(variantes)
}

// ---------------------------------------------------------------------------------------------------------------------
// Les mesures
// ---------------------------------------------------------------------------------------------------------------------

/// Écrit une ligne par variante de `premiere` à `derniere` et par graine de `g0` à `g1`.
fn mesurer_tranche(fichier: &str, premiere: &str, derniere: &str, g0: &str, g1: &str) -> Result<(), String> {
    let variantes = lire_variantes(fichier)?;
    let (premiere, derniere): (usize, usize) = (nombre(premiere, "première")?, nombre(derniere, "dernière")?);
    let (g0, g1): (u64, u64) = (nombre(g0, "graine0")?, nombre(g1, "graine1")?);
    for numero in premiere..=derniere {
        let v = variantes.get(&numero).ok_or(format!("pas de variante {numero}"))?;
        for graine in g0..=g1 {
            let m = mesurer(v, graine).map_err(|e| format!("variante {numero}, graine {graine} : {e:?}"))?;
            println!("{}", ligne_de_mesure(numero, &m));
        }
    }
    Ok(())
}

/// Vrai si la colonie de cette variante, pour cette graine, touche ses deux plaques, à sa durée au plus tard : la règle du
/// premier contact de [`mesurer`], sans l'essai. Elle s'arrête au premier contact.
pub fn touche_ses_plaques(v: &Variante, graine: u64) -> Result<bool, String> {
    let mut colonie = colonie(v, graine).map_err(|e| format!("graine {graine} : {e:?}"))?;
    let duree = colonie.duree();
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: EPAISSEUR };
    let (mut bas, mut haut, mut lus) = (false, false, 0usize);
    loop {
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
            return Ok(true);
        }
        if colonie.temps() >= duree {
            return Ok(false);
        }
        colonie.avancer();
    }
}

/// La ligne `tenue` d'une variante sur les graines de `g0` à `g1` (voir la doc du fichier).
pub fn ligne_de_contact(numero: usize, v: &Variante, g0: u64, g1: u64) -> Result<String, String> {
    let mut echecs = Vec::new();
    for graine in g0..=g1 {
        if !touche_ses_plaques(v, graine).map_err(|e| format!("variante {numero}, {e}"))? {
            echecs.push(graine);
        }
    }
    let liste: String = echecs.iter().map(|graine| format!(" {graine}")).collect();
    Ok(format!("tenue {numero} {g0} {g1} {} {}{liste}", (g0..=g1).count(), echecs.len()))
}

/// Écrit une ligne `tenue` par variante de `premiere` à `derniere`, sur les graines de `g0` à `g1`.
fn contact_tranche(fichier: &str, premiere: &str, derniere: &str, g0: &str, g1: &str) -> Result<(), String> {
    let variantes = lire_variantes(fichier)?;
    let (premiere, derniere): (usize, usize) = (nombre(premiere, "première")?, nombre(derniere, "dernière")?);
    let (g0, g1): (u64, u64) = (nombre(g0, "graine0")?, nombre(g1, "graine1")?);
    for numero in premiere..=derniere {
        let v = variantes.get(&numero).ok_or(format!("pas de variante {numero}"))?;
        println!("{}", ligne_de_contact(numero, v, g0, g1)?);
    }
    Ok(())
}

/// Les mesures de ces fichiers, rangées par variante puis par graine ; une même (variante, graine) deux fois est
/// refusée.
fn lire_mesures(fichiers: &[&str]) -> Result<BTreeMap<usize, Vec<Mesure>>, String> {
    let mut par_variante: BTreeMap<usize, BTreeMap<u64, Mesure>> = BTreeMap::new();
    for chemin in fichiers {
        for (rang, brute) in lire_fichier(chemin)?.lines().enumerate() {
            let l = brute.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let (v, m) = lire_mesure(l).ok_or(format!("{chemin}:{} : mesure mal écrite", rang + 1))?;
            if par_variante.entry(v).or_default().insert(m.graine, m).is_some() {
                return Err(format!("{chemin}:{} : variante {v} mesurée deux fois à la même graine", rang + 1));
            }
        }
    }
    Ok(par_variante.into_iter().map(|(v, m)| (v, m.into_values().collect())).collect())
}

/// Les bilans de toutes les variantes mesurées, pour un critère, dans l'ordre des numéros.
fn bilans(mesures: &BTreeMap<usize, Vec<Mesure>>, critere: Critere) -> Vec<Bilan> {
    mesures.iter().filter_map(|(&v, m)| bilan(v, m, critere)).collect()
}

/// Les valeurs d'une variante pour un critère, dans l'ordre des graines.
fn valeurs(mesures: &[Mesure], critere: Critere) -> Vec<f64> {
    mesures.iter().map(|m| critere.valeur(m)).collect()
}

/// Un nombre court pour la lecture humaine (les fichiers de mesures gardent tous les chiffres).
fn court(x: f64) -> String {
    if x.is_infinite() {
        "inf".to_string()
    } else if x.is_nan() {
        "-".to_string()
    } else if x == x.floor() && x.abs() < 1e6 {
        format!("{x}")
    } else {
        format!("{x:.4}")
    }
}

/// Le sens d'un critère, en mots.
fn sens_en_mots(critere: Critere) -> &'static str {
    match critere.sens() {
        Sens::PlusGrand => "plus grand, meilleur",
        Sens::PlusPetit => "plus petit, meilleur",
    }
}

/// Une famille de variantes : un nom et le test qui dit si une variante en est.
type Famille = (&'static str, fn(&Variante) -> bool);

/// Les familles du bilan : la forme du moule, le nombre de gouttes, la spore au plancher.
const FAMILLES: [Famille; 8] = [
    ("plein", |v| v.moule == Moule::Plein),
    ("colonne", |v| matches!(v.moule, Moule::Colonne { .. })),
    ("coquille", |v| matches!(v.moule, Moule::Coquille { .. })),
    ("tube", |v| matches!(v.moule, Moule::Tube { .. })),
    ("0 goutte", |v| v.gouttes.is_empty()),
    ("1 goutte", |v| v.gouttes.len() == 1),
    ("2 gouttes", |v| v.gouttes.len() == 2),
    ("spore au plancher", |v| v.spore.2 == 0),
];

/// Le bilan de la recherche, critère par critère.
fn bilan_de_la_recherche(fichier: &str, fichiers: &[&str]) -> Result<(), String> {
    let variantes = lire_variantes(fichier)?;
    let mesures = lire_mesures(fichiers)?;
    let total: usize = mesures.values().map(Vec::len).sum();
    let graines: Vec<u64> = mesures.values().flat_map(|m| m.iter().map(|m| m.graine)).collect();
    let (gmin, gmax) = (graines.iter().min().copied().unwrap_or(0), graines.iter().max().copied().unwrap_or(0));
    println!(
        "# Bilan de la recherche : {} variantes mesurées, {total} mesures, graines {gmin} à {gmax}",
        mesures.len()
    );
    let refus: usize = mesures.values().flatten().filter(|m| m.issue > 2).count();
    let relient: usize = mesures.values().flatten().filter(|m| m.issue == 1).count();
    println!("# issues : {relient} relient les plaques, {} non, {refus} refus", total - relient - refus);
    for critere in Critere::TOUS {
        let b = bilans(&mesures, critere);
        if b.is_empty() {
            return Err("aucune mesure".to_string());
        }
        let ordre = classer(&b, critere);
        println!();
        println!("## {} ({})", critere.nom(), sens_en_mots(critere));
        println!("rang variante médiane q1 q3 min max relient/graines | variante");
        for (rang, &i) in ordre.iter().enumerate().take(PREMIERES) {
            let x = &b[i];
            let description = variantes.get(&x.variante).map_or_else(String::new, ligne);
            println!(
                "{:>3} {:>4} {} {} {} {} {} {}/{} | {description}",
                rang + 1,
                x.variante,
                court(x.mediane),
                court(x.q1),
                court(x.q3),
                court(x.min),
                court(x.max),
                x.relient,
                x.graines
            );
        }
        if let Some(rang) = ordre.iter().position(|&i| b[i].variante == 0) {
            let x = &b[ordre[rang]];
            println!(
                "variante 0 : rang {} sur {}, médiane {}, q1 {}, q3 {}, relient {}/{}",
                rang + 1,
                b.len(),
                court(x.mediane),
                court(x.q1),
                court(x.q3),
                x.relient,
                x.graines
            );
            let meilleures = b.iter().filter(|y| critere.sens().bat(y.mediane, x.mediane)).count();
            println!("variantes de médiane meilleure que la 0 : {meilleures} sur {}", b.len());
        }
        // Le bruit : l'écart entre graines d'une même variante, contre l'écart entre les médianes des variantes.
        let iqr: Vec<f64> = mesures.values().filter_map(|m| ecart_interquartile(&valeurs(m, critere))).collect();
        let entre_graines = mediane(&iqr).unwrap_or(f64::NAN);
        let de_la_0 = mesures.get(&0).and_then(|m| ecart_interquartile(&valeurs(m, critere))).unwrap_or(f64::NAN);
        let medianes: Vec<f64> = b.iter().map(|x| x.mediane).collect();
        let entre_variantes = ecart_interquartile(&medianes).unwrap_or(f64::NAN);
        let infinies = medianes.iter().filter(|x| x.is_infinite()).count();
        println!(
            "bruit : entre graines (médiane des écarts interquartiles) {} ; celui de la 0 {} ; entre variantes (écart \
             interquartile des médianes) {} ; rapport entre variantes / entre graines {}",
            court(entre_graines),
            court(de_la_0),
            court(entre_variantes),
            court(entre_variantes / entre_graines)
        );
        if infinies > 0 {
            println!("médianes infinies (mi-remplissage jamais atteint) : {infinies} variantes sur {}", b.len());
        }
        // Le premier contre la 0, sur les graines de la recherche.
        if let (Some(&premiere), Some(zero)) = (ordre.first(), mesures.get(&0)) {
            let v = b[premiere].variante;
            let s = superiorite(&valeurs(&mesures[&v], critere), &valeurs(zero, critere), critere.sens());
            println!("supériorité de la première ({v}) contre la 0, sur ces graines : {}", court(s));
        }
        // Les familles : la médiane des médianes des variantes de chaque famille.
        let mut familles = String::new();
        for (nom, test) in FAMILLES {
            let m: Vec<f64> =
                b.iter().filter(|x| variantes.get(&x.variante).is_some_and(test)).map(|x| x.mediane).collect();
            if let Some(q) = quartiles(&m) {
                familles.push_str(&format!(" {nom} (n={}) {} ;", m.len(), court(q[1])));
            }
        }
        println!("familles, médiane des médianes :{familles}");
        let selection: Vec<String> = ordre.iter().take(CONFIRMEES).map(|&i| b[i].variante.to_string()).collect();
        println!("selection {} {}", critere.nom(), selection.join(" "));
    }
    premier_contact_contre_remplissage(&mesures);
    Ok(())
}

/// Les rangs moyens (à égalité, la moyenne des rangs, de 1 à n) de ces valeurs, comparées par `total_cmp`.
fn rangs(valeurs: &[f64]) -> Vec<f64> {
    let mut ordre: Vec<usize> = (0..valeurs.len()).collect();
    ordre.sort_by(|&i, &j| valeurs[i].total_cmp(&valeurs[j]).then(i.cmp(&j)));
    let mut r = vec![0.0; valeurs.len()];
    let mut debut = 0;
    while debut < ordre.len() {
        let mut fin = debut;
        while fin + 1 < ordre.len() && valeurs[ordre[fin + 1]].total_cmp(&valeurs[ordre[debut]]).is_eq() {
            fin += 1;
        }
        let moyen = (debut + fin) as f64 / 2.0 + 1.0;
        for &i in &ordre[debut..=fin] {
            r[i] = moyen;
        }
        debut = fin + 1;
    }
    r
}

/// La corrélation de Spearman : celle de Pearson des rangs moyens.
fn spearman(a: &[f64], b: &[f64]) -> f64 {
    let (ra, rb) = (rangs(a), rangs(b));
    let n = ra.len() as f64;
    let (ma, mb) = (ra.iter().sum::<f64>() / n, rb.iter().sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for i in 0..ra.len() {
        sab += (ra[i] - ma) * (rb[i] - mb);
        saa += (ra[i] - ma) * (ra[i] - ma);
        sbb += (rb[i] - mb) * (rb[i] - mb);
    }
    sab / (saa * sbb).sqrt()
}

/// Le premier contact contre le mi-remplissage : deux définitions du « temps de remplissage ».
fn premier_contact_contre_remplissage(mesures: &BTreeMap<usize, Vec<Mesure>>) {
    let contact = |m: &Mesure| m.premier_contact.map_or(f64::INFINITY, f64::from);
    let toutes: Vec<&Mesure> = mesures.values().flatten().collect();
    let avec_contact = toutes.iter().filter(|m| m.premier_contact.is_some()).count();
    let avec_mi = toutes.iter().filter(|m| m.mi_remplissage.is_some()).count();
    let contacts: Vec<f64> = toutes.iter().filter_map(|m| m.premier_contact.map(f64::from)).collect();
    let mis: Vec<f64> = toutes.iter().filter_map(|m| m.mi_remplissage.map(f64::from)).collect();
    println!();
    println!("## premier contact contre mi-remplissage");
    println!(
        "colonies : {} ; avec un premier contact {avec_contact}, quartiles {:?} ; avec un mi-remplissage {avec_mi}, \
         quartiles {:?}",
        toutes.len(),
        quartiles(&contacts),
        quartiles(&mis)
    );
    // Par variante : la médiane de chacun (l'infini quand il manque), et leur corrélation de rangs.
    let med_contact: Vec<f64> =
        mesures.values().filter_map(|m| mediane(&m.iter().map(contact).collect::<Vec<_>>())).collect();
    let med_mi: Vec<f64> = mesures.values().filter_map(|m| mediane(&valeurs(m, Critere::Remplissage))).collect();
    println!("corrélation de rangs (Spearman) des médianes par variante : {}", court(spearman(&med_contact, &med_mi)));
    let iqr_contact: Vec<f64> =
        mesures.values().filter_map(|m| ecart_interquartile(&m.iter().map(contact).collect::<Vec<_>>())).collect();
    let entre_graines = mediane(&iqr_contact).unwrap_or(f64::NAN);
    let entre_variantes = ecart_interquartile(&med_contact).unwrap_or(f64::NAN);
    println!(
        "bruit du premier contact : entre graines {} ; entre variantes {} ; rapport {}",
        court(entre_graines),
        court(entre_variantes),
        court(entre_variantes / entre_graines)
    );
    let relient_sans_contact = toutes.iter().filter(|m| m.issue == 1 && m.premier_contact.is_none()).count();
    let contact_sans_relier = toutes.iter().filter(|m| m.issue == 2 && m.premier_contact.is_some()).count();
    println!(
        "relient sans premier contact : {relient_sans_contact} ; premier contact sans relier à la fin : \
         {contact_sans_relier}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// La confirmation
// ---------------------------------------------------------------------------------------------------------------------

/// La graine dont la valeur est la plus proche de la médiane (une valeur égale à la médiane est à distance 0, deux
/// infinis compris), à égalité la plus petite.
fn graine_mediane(mesures: &[Mesure], critere: Critere) -> Option<u64> {
    let med = mediane(&valeurs(mesures, critere))?;
    let distance = |m: &Mesure| {
        let x = critere.valeur(m);
        if x == med { 0.0 } else { (x - med).abs() }
    };
    let mut meilleure: Option<(f64, u64)> = None;
    for m in mesures {
        let d = distance(m);
        if meilleure.is_none_or(|(dm, gm)| d < dm || (d == dm && m.graine < gm)) {
            meilleure = Some((d, m.graine));
        }
    }
    meilleure.map(|(_, g)| g)
}

/// Rejuge les 5 meilleures de chaque critère et la variante 0 sur les mesures neuves.
fn confirmer(fichier: &str, recherche: &str, neuves: &str) -> Result<(), String> {
    let variantes = lire_variantes(fichier)?;
    let anciennes = lire_mesures(&[recherche])?;
    let nouvelles = lire_mesures(&[neuves])?;
    let zero = nouvelles.get(&0).ok_or("la variante 0 n'a pas de mesure neuve")?;
    let g: Vec<u64> = zero.iter().map(|m| m.graine).collect();
    println!(
        "# Confirmation sur des graines neuves ({} graines, de {} à {})",
        g.len(),
        g.first().copied().unwrap_or(0),
        g.last().copied().unwrap_or(0)
    );
    for critere in Critere::TOUS {
        let b = bilans(&anciennes, critere);
        let ordre = classer(&b, critere);
        let choisies: Vec<usize> = ordre.iter().take(CONFIRMEES).map(|&i| b[i].variante).collect();
        let zero_valeurs = valeurs(zero, critere);
        println!();
        println!("## {} ({})", critere.nom(), sens_en_mots(critere));
        println!(
            "variante | recherche : médiane | neuves : médiane q1 q3 min max relient/graines | supériorité contre la 0 \
             | variante"
        );
        let mut neufs: Vec<Bilan> = Vec::new();
        for &v in std::iter::once(&0).chain(&choisies) {
            let m = nouvelles.get(&v).ok_or(format!("la variante {v} n'a pas de mesure neuve"))?;
            let ancien = b.iter().find(|x| x.variante == v).map_or(f64::NAN, |x| x.mediane);
            let neuf = bilan(v, m, critere).ok_or("aucune mesure")?;
            let s = superiorite(&valeurs(m, critere), &zero_valeurs, critere.sens());
            println!(
                "{v:>4} | {} | {} {} {} {} {} {}/{} | {} | {}",
                court(ancien),
                court(neuf.mediane),
                court(neuf.q1),
                court(neuf.q3),
                court(neuf.min),
                court(neuf.max),
                neuf.relient,
                neuf.graines,
                court(s),
                variantes.get(&v).map_or_else(String::new, ligne)
            );
            if v != 0 {
                neufs.push(neuf);
            }
        }
        let gagnante = neufs[classer(&neufs, critere)[0]].variante;
        let m = &nouvelles[&gagnante];
        let s = superiorite(&valeurs(m, critere), &zero_valeurs, critere.sens());
        let med_0 = mediane(&zero_valeurs).unwrap_or(f64::NAN);
        let med_g = mediane(&valeurs(m, critere)).unwrap_or(f64::NAN);
        println!(
            "gagnante confirmée : {gagnante} (médiane neuve {} contre {} pour la 0) ; si on tire une colonie de chaque, \
             elle l'emporte {} fois sur 10",
            court(med_g),
            court(med_0),
            court(s * 10.0)
        );
        if !critere.sens().bat(med_g, med_0) {
            println!("attention : la gagnante ne bat pas la variante 0 en médiane sur les graines neuves");
        }
        let graine_g = graine_mediane(m, critere).ok_or("aucune mesure")?;
        let graine_0 = graine_mediane(zero, critere).ok_or("aucune mesure")?;
        println!("rendre {} gagnante {gagnante} {graine_g}", critere.nom());
        println!("rendre {} ordinaire 0 {graine_0}", critere.nom());
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Le rendu
// ---------------------------------------------------------------------------------------------------------------------

/// Le fond de l'image.
const FOND: [u8; 3] = [255, 255, 255];
/// Le moule, là où toute la colonne de cases selon `y` est bloquée.
const MOULE: [u8; 3] = [196, 204, 222];
/// Les deux plaques.
const PLAQUE: [u8; 3] = [220, 220, 220];
/// Le gris d'une poutre sans effort.
const GRIS: [u8; 3] = [180, 180, 180];
/// Le bleu d'une poutre comprimée au plus fort.
const BLEU: [u8; 3] = [0, 60, 255];
/// Le rouge d'une poutre tirée au plus fort.
const ROUGE: [u8; 3] = [255, 40, 0];
/// La spore.
const VERT: [u8; 3] = [0, 160, 60];
/// Une goutte.
const ORANGE: [u8; 3] = [255, 150, 0];
/// Côté d'une case, en pixels.
const PIXELS: usize = 16;
/// Côté de l'image, en pixels.
const IMAGE: usize = 256;
/// Longueur d'un pas de tracé, en pixels.
const PAS_PIXEL: f64 = 0.25;

/// Une image RGB, ligne par ligne, prête pour [`ecrire_png`].
struct Toile {
    pixels: Vec<u8>,
}

impl Toile {
    /// Une toile carrée de [`IMAGE`] pixels de côté, remplie de `fond`.
    fn nouvelle(fond: [u8; 3]) -> Toile {
        let mut pixels = Vec::with_capacity(IMAGE * IMAGE * 3);
        for _ in 0..IMAGE * IMAGE {
            pixels.extend_from_slice(&fond);
        }
        Toile { pixels }
    }

    /// Peint le pixel `(colonne, ligne)` en `couleur`, s'il est dans la toile.
    fn poser(&mut self, colonne: usize, ligne: usize, couleur: [u8; 3]) {
        if colonne >= IMAGE || ligne >= IMAGE {
            return;
        }
        let i = (ligne * IMAGE + colonne) * 3;
        self.pixels[i..i + 3].copy_from_slice(&couleur);
    }

    /// Peint la case `(x, z)` (en cases, `z = 0` en bas) en `couleur`.
    fn case(&mut self, x: usize, z: usize, couleur: [u8; 3]) {
        for i in 0..PIXELS {
            for j in 0..PIXELS {
                self.poser(x * PIXELS + i, IMAGE - 1 - (z * PIXELS + j), couleur);
            }
        }
    }

    /// Un carré de 5 pixels centré sur le centre de la case `(x, z)`.
    fn marque(&mut self, x: u32, z: u32, couleur: [u8; 3]) {
        let (cx, cz) = (f64::from(x) + 0.5, f64::from(z) + 0.5);
        let (c, l) = (colonne(cx), ligne_pixel(cz));
        for i in 0..5 {
            for j in 0..5 {
                self.poser((c + i).saturating_sub(2), (l + j).saturating_sub(2), couleur);
            }
        }
    }
}

/// La colonne d'une abscisse en cases : `floor(16 * x)`, bornée à `0..=255`.
fn colonne(x: f64) -> usize {
    (x * PIXELS as f64).floor().clamp(0.0, (IMAGE - 1) as f64) as usize
}

/// La ligne de pixels d'une hauteur `z` en cases, `z = 0` en bas : `255 - floor(16 * z)`, la hauteur bornée.
fn ligne_pixel(z: f64) -> usize {
    IMAGE - 1 - (z * PIXELS as f64).floor().clamp(0.0, (IMAGE - 1) as f64) as usize
}

/// `r = |N| / maximum`, nul si `maximum` l'est.
fn rapport(normal: f64, maximum: f64) -> f64 {
    if maximum > 0.0 { (normal.abs() / maximum).clamp(0.0, 1.0) } else { 0.0 }
}

/// Le mélange de `a` vers `b` en part `r`, arrondi à l'entier.
fn melange(a: [u8; 3], b: [u8; 3], r: f64) -> [u8; 3] {
    let mut sortie = [0u8; 3];
    for i in 0..3 {
        sortie[i] = (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * r).round() as u8;
    }
    sortie
}

/// La couleur d'une poutre d'effort normal `normal` : du gris au bleu si `N < 0`, du gris au rouge si `N > 0`.
fn couleur(normal: f64, maximum: f64) -> [u8; 3] {
    melange(GRIS, if normal < 0.0 { BLEU } else { ROUGE }, rapport(normal, maximum))
}

/// Trace un segment de `(x0, z0)` à `(x1, z1)` (en cases), par pas d'un quart de pixel au plus.
fn tracer(toile: &mut Toile, (x0, z0): (f64, f64), (x1, z1): (f64, f64), teinte: [u8; 3]) {
    let dx = (x1 - x0) * PIXELS as f64;
    let dz = (z1 - z0) * PIXELS as f64;
    let pas = ((dx * dx + dz * dz).sqrt() / PAS_PIXEL) as u64 + 1;
    for i in 0..=pas {
        let part = i as f64 / pas as f64;
        toile.poser(colonne(x0 + (x1 - x0) * part), ligne_pixel(z0 + (z1 - z0) * part), teinte);
    }
}

/// Dessine la pièce écrasée d'une variante à une graine dans `png`.
fn rendre(fichier: &str, variante: &str, graine: &str, png: &str) -> Result<(), String> {
    let variantes = lire_variantes(fichier)?;
    let numero: usize = nombre(variante, "variante")?;
    let graine: u64 = nombre(graine, "graine")?;
    let v = variantes.get(&numero).ok_or(format!("pas de variante {numero}"))?;
    let mut c = colonie(v, graine).map_err(|e| format!("{e:?}"))?;
    c.avancer_n(c.duree());
    let cavite = Cavite3d::de(&c);
    let mut toile = Toile::nouvelle(FOND);
    // Le moule en projection : la part des cases bloquées de chaque colonne selon `y`.
    let cote = COTE as usize;
    for z in 0..cote {
        for x in 0..cote {
            let bloquees = (0..cote).filter(|&y| !cavite.libres[(z * cote + y) * cote + x]).count();
            if bloquees > 0 {
                toile.case(x, z, melange(FOND, MOULE, bloquees as f64 / cote as f64));
            }
        }
    }
    // Les deux plaques, par-dessus.
    for x in 0..cote {
        toile.case(x, 0, PLAQUE);
        toile.case(x, cote - 1, PLAQUE);
    }
    let essai = ecrasement::ecraser(&c, HYPHE, EPAISSEUR, DELTA);
    let mut dessinees = 0;
    match essai.as_ref().ok().and_then(|e| e.poussee.solution.as_ref().map(|s| (e, s))) {
        Some((e, solution)) => {
            let mut maximum = 0.0f64;
            for efforts in &solution.efforts {
                maximum = maximum.max(efforts.normal.abs());
            }
            let mut ordre: Vec<(f64, usize)> =
                solution.efforts.iter().enumerate().map(|(rang, f)| (rapport(f.normal, maximum), rang)).collect();
            ordre.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(_, rang) in &ordre {
                let poutre = &e.graphe.poutres[rang];
                let (a, b) = (&e.graphe.noeuds[poutre.a], &e.graphe.noeuds[poutre.b]);
                tracer(&mut toile, (a.x, a.z), (b.x, b.z), couleur(solution.efforts[rang].normal, maximum));
                dessinees += 1;
            }
        }
        None => {
            for s in c.segments() {
                tracer(&mut toile, (s.x0, s.z0), (s.x1, s.z1), GRIS);
                dessinees += 1;
            }
        }
    }
    for g in &v.gouttes {
        toile.marque(g.x, g.z, ORANGE);
    }
    toile.marque(v.spore.0, v.spore.2, VERT);
    let octets = ecrire_png(IMAGE as u32, IMAGE as u32, &toile.pixels);
    std::fs::write(Path::new(png), octets).map_err(|e| format!("écriture de {png} : {e}"))?;
    let k = essai.as_ref().map(|e| e.poussee.raideur);
    println!("{png} : variante {numero}, graine {graine}, K {k:?} µN par case, {dessinees} traits ; {}", ligne(v));
    Ok(())
}
