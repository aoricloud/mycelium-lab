//! Les mesures de l'étape 30 (M4) : la pièce écrasée entre deux plaques, sur la scène `colonie-piece`. Le temps se
//! mesure **de l'extérieur**, jamais ici.
//!
//! ```text
//! cargo run --release --example mesure_ecrasement -- campagne <g0> <g1> <pas…>
//! cargo run --release --example mesure_ecrasement -- regles <g0> <g1> <pas…>
//! cargo run --release --example mesure_ecrasement -- poisson <g0> <g1> <pas…>
//! cargo run --release --example mesure_ecrasement -- nuage <g0> <g1> <pas…>
//! cargo run --release --example mesure_ecrasement -- une <graine> <pas>
//! cargo run --release --example mesure_ecrasement -- simulation <graine> <pas>
//! ```
//!
//! Chaque graine est jouée une fois, pas à pas ; la colonie est lue à chaque pas demandé (dans l'ordre croissant).

use mycelium_lab::anastomose3d::Index3d;
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{
    self, COURT, ErreurReseau3d, HYPHE, Hyphe3d, Plaque, Plaques, Reseau3d, contacts, elaguer, extraire_avec, pousser,
};
use mycelium_lab::nuage3d::{Cavite3d, Nuage3d, Raison3d};

/// Le texte de la scène.
const SCENE: &str = include_str!("../scenarios/colonie-piece.txt");

fn colonie(graine: u64) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(SCENE).expect("la scène se lit");
    Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît")
}

/// Les raideurs d'une hyphe pour un coefficient de Poisson `nu` : `GJ = EI / (1 + nu)`.
fn hyphe(nu: f64) -> Hyphe3d {
    Hyphe3d { gj: HYPHE.ei / (1.0 + nu), ..HYPHE }
}

/// Le réseau entier (fonte `court`, plaques d'`epaisseur` couches, règle « avant la fonte »), avec ou sans ponts.
fn entier(c: &Colonie3d, h: Hyphe3d, epaisseur: u32, court: f64, ponts: bool) -> Result<Reseau3d, ErreurReseau3d> {
    let trouves = if ponts { contacts(c) } else { Vec::new() };
    let plaques = Plaques { profondeur: c.scenario().profondeur, epaisseur };
    extraire_avec(c.segments(), &trouves, h, plaques, court)
}

/// Le même réseau, ses plaques relues sur la position des nœuds après la fonte (la règle « après », celle de la 2D).
fn regle_apres(mut g: Reseau3d, epaisseur: u32, profondeur: u32) -> Reseau3d {
    let plaques = Plaques { profondeur, epaisseur };
    g.plaques = g.noeuds.iter().map(|n| plaques.plaque(n.z)).collect();
    g
}

fn compter(g: &Reseau3d, p: Plaque) -> usize {
    g.plaques.iter().filter(|&&q| q == p).count()
}

/// `K` d'un réseau, élagué puis écrasé ; le texte d'une erreur sinon.
fn raideur(g: &Reseau3d) -> String {
    match elaguer(g).and_then(|e| pousser(&e, 1.0)) {
        Ok(p) => format!("{:.9e}", p.raideur),
        Err(e) => format!("{e:?}"),
    }
}

fn lire_pas(mots: &[String]) -> (u64, u64, Vec<u32>) {
    let g0 = mots[0].parse().expect("g0");
    let g1 = mots[1].parse().expect("g1");
    let pas = mots[2..].iter().map(|m| m.parse().expect("pas")).collect();
    (g0, g1, pas)
}

/// Une ligne par colonie : tailles, plaques, calcul, raideur, densité.
fn campagne(mots: &[String]) {
    let (g0, g1, pas) = lire_pas(mots);
    println!(
        "graine pas segments plus_court courts anastomoses contacts noeuds_entiers poutres_entieres noeuds poutres ponts \
         tenus pousses inconnues termes_a termes_l mode raideur_uN_case raideur_N_m densite"
    );
    for graine in g0..=g1 {
        let mut c = colonie(graine);
        for &p in &pas {
            c.avancer_n(p - c.temps());
            let segments = c.segments();
            let plus_court = segments.iter().map(|s| s.longueur()).fold(f64::INFINITY, f64::min);
            let courts = segments.iter().filter(|s| s.longueur() < COURT).count();
            let rho = Cavite3d::de(&c).densite(segments).map_or("-".to_string(), |r| format!("{r:.6e}"));
            let debut = format!(
                "{graine} {p} {} {plus_court:.3e} {courts} {} {}",
                segments.len(),
                c.nb_anastomoses(),
                contacts(&c).len()
            );
            match ecrasement::ecraser(&c, HYPHE, 1, 1.0) {
                Ok(e) => {
                    let g = &e.graphe;
                    let (tenus, pousses) = (compter(g, Plaque::Bas), compter(g, Plaque::Haut));
                    let (inconnues, ta, tl, mode) = match &e.poussee.solution {
                        Some(s) => {
                            let st = s.statistiques;
                            (
                                st.inconnues.to_string(),
                                st.termes_de_a.to_string(),
                                st.termes_de_l.to_string(),
                                format!("{:.2e}", st.plus_petit_mode),
                            )
                        }
                        None => ("-".into(), "-".into(), "-".into(), "-".into()),
                    };
                    println!(
                        "{debut} {} {} {} {} {} {tenus} {pousses} {inconnues} {ta} {tl} {mode} {:.9e} {:.9e} {rho}",
                        e.noeuds_entiers,
                        e.poutres_entieres,
                        g.noeuds.len(),
                        g.poutres.len(),
                        g.ponts(),
                        e.poussee.raideur,
                        ecrasement::en_newtons_par_metre(e.poussee.raideur)
                    );
                }
                Err(erreur) => println!("{debut} refus {erreur:?} {rho}"),
            }
        }
    }
}

/// La règle des plaques et `COURT` : `K` pour chaque fonte, règle « avant » (B) puis « après » (A).
fn regles(mots: &[String]) {
    let (g0, g1, pas) = lire_pas(mots);
    let fontes = [0.001, 0.003, 0.01, 0.03];
    print!("graine pas");
    for f in fontes {
        print!(" B{f} A{f} pousses_B{f} pousses_A{f}");
    }
    println!();
    for graine in g0..=g1 {
        let mut c = colonie(graine);
        let profondeur = c.scenario().profondeur;
        for &p in &pas {
            c.avancer_n(p - c.temps());
            print!("{graine} {p}");
            for f in fontes {
                match entier(&c, HYPHE, 1, f, true) {
                    Ok(b) => {
                        let a = regle_apres(b.clone(), 1, profondeur);
                        let (pb, pa) = (compter(&b, Plaque::Haut), compter(&a, Plaque::Haut));
                        print!(" {} {} {pb} {pa}", raideur(&b), raideur(&a));
                    }
                    Err(e) => print!(" {e:?} - - -"),
                }
            }
            println!();
        }
    }
}

/// La sensibilité au coefficient de Poisson et à l'épaisseur des plaques.
fn poisson(mots: &[String]) {
    let (g0, g1, pas) = lire_pas(mots);
    println!("graine pas nu0 nu0.3 nu0.5 epaisseur2 sans_ponts");
    for graine in g0..=g1 {
        let mut c = colonie(graine);
        for &p in &pas {
            c.avancer_n(p - c.temps());
            let k = |h: Hyphe3d, epaisseur: u32, ponts: bool| match entier(&c, h, epaisseur, COURT, ponts) {
                Ok(g) => raideur(&g),
                Err(e) => format!("{e:?}"),
            };
            println!(
                "{graine} {p} {} {} {} {} {}",
                k(hyphe(0.0), 1, true),
                k(hyphe(0.3), 1, true),
                k(hyphe(0.5), 1, true),
                k(HYPHE, 2, true),
                k(HYPHE, 1, false)
            );
        }
    }
}

/// Le nuage, avec et sans les ponts.
fn nuage(mots: &[String]) {
    let (g0, g1, pas) = lire_pas(mots);
    let (mut avec, mut sans) = (Nuage3d::default(), Nuage3d::default());
    for graine in g0..=g1 {
        let mut c = colonie(graine);
        for &p in &pas {
            c.avancer_n(p - c.temps());
            let rho = Cavite3d::de(&c).densite(c.segments());
            for (n, ponts) in [(&mut avec, true), (&mut sans, false)] {
                let issue = entier(&c, HYPHE, 1, COURT, ponts)
                    .and_then(|g| elaguer(&g))
                    .and_then(|g| pousser(&g, 1.0).map(|r| (r.raideur, g.noeuds.len())))
                    .map_err(Raison3d::from);
                n.ranger(graine, p, rho, issue);
            }
        }
    }
    for (nom, n) in [("avec les ponts", &avec), ("sans les ponts", &sans)] {
        println!("# {nom} : {:?}", n.comptes());
        for e in &n.ecartes {
            if !matches!(e.raison, Raison3d::NeTraversePas) {
                println!("# écartée {} {} {:?}", e.graine, e.pas, e.raison);
            }
        }
        println!("# droite : {:?}", n.droite());
        for p in &n.points {
            println!("{nom} {} {} {:.9e} {:.9e} {}", p.graine, p.pas, p.densite, p.raideur, p.noeuds);
        }
    }
}

fn main() {
    let mots: Vec<String> = std::env::args().skip(1).collect();
    match mots.first().map(String::as_str) {
        Some("campagne") => campagne(&mots[1..]),
        Some("regles") => regles(&mots[1..]),
        Some("poisson") => poisson(&mots[1..]),
        Some("nuage") => nuage(&mots[1..]),
        Some("une") => {
            let (graine, p): (u64, u32) = (mots[1].parse().unwrap(), mots[2].parse().unwrap());
            let mut c = colonie(graine);
            c.avancer_n(p);
            let e = ecrasement::ecraser(&c, HYPHE, 1, 1.0).expect("la pièce s'écrase");
            println!("{} {} {:.9e}", e.graphe.noeuds.len(), e.poussee.pousses, e.poussee.raideur);
        }
        Some("empreinte") => {
            let graine: u64 = mots[1].parse().unwrap();
            let mut c = colonie(graine);
            c.avancer_n(c.duree());
            println!(
                "{} {} {} {} {}",
                c.duree(),
                c.empreinte(),
                c.segments().len(),
                c.nb_ramifications(),
                c.nb_anastomoses()
            );
            let e = ecrasement::ecraser(&c, HYPHE, 1, 1.0).expect("la pièce s'écrase");
            let p = &e.poussee;
            println!(
                "{} {} {} {} {} {:.15e} {:.3e}",
                e.noeuds_entiers,
                e.graphe.noeuds.len(),
                e.graphe.ponts(),
                p.tenus,
                p.pousses,
                p.raideur,
                p.solution.as_ref().map_or(0.0, |s| s.statistiques.plus_petit_mode)
            );
        }
        Some("obstacle") => {
            // La règle de l'obstacle compte-t-elle ? Le compte du noyau, celui du rejeu, et celui d'un rejeu sans la règle,
            // pour une scène donnée par son fichier, graines g0 à g1.
            let texte = std::fs::read_to_string(&mots[1]).expect("la scène se lit");
            let scenario = lire_scenario_colonie3d(&texte).expect("la scène est valide");
            let (g0, g1): (u64, u64) = (mots[2].parse().unwrap(), mots[3].parse().unwrap());
            for graine in g0..=g1 {
                let mut c = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
                c.avancer_n(c.duree());
                let reglage = scenario.anastomose.expect("une ligne anastomose");
                let s = c.scenario();
                let mut index = Index3d::nouveau(s.largeur as usize, s.hauteur as usize, s.profondeur as usize);
                let mut sans_regle = 0;
                for seg in c.segments() {
                    index.ajouter(*seg);
                    if index.chercher((seg.x1, seg.y1, seg.z1), seg.apex, seg.temps, &reglage).is_some() {
                        sans_regle += 1;
                    }
                }
                println!("{graine} {} {} {sans_regle}", c.nb_anastomoses(), contacts(&c).len());
            }
        }
        Some("precision") => {
            // La précision de K : le même réseau, ses nœuds numérotés à rebours (le degré minimal élimine alors dans un
            // autre ordre), graines g0 à g1 aux pas donnés.
            let (g0, g1, pas) = lire_pas(&mots[1..]);
            for graine in g0..=g1 {
                let mut c = colonie(graine);
                for &p in &pas {
                    c.avancer_n(p - c.temps());
                    let g = elaguer(&entier(&c, HYPHE, 1, COURT, true).unwrap()).unwrap();
                    let n = g.noeuds.len();
                    let mut inverse = g.clone();
                    inverse.noeuds.reverse();
                    inverse.plaques.reverse();
                    for poutre in &mut inverse.poutres {
                        (poutre.a, poutre.b) = (n - 1 - poutre.a, n - 1 - poutre.b);
                    }
                    match (pousser(&g, 1.0), pousser(&inverse, 1.0)) {
                        (Ok(a), Ok(b)) if a.raideur > 0.0 => {
                            let mode =
                                |q: &ecrasement::Poussee3d| q.solution.as_ref().unwrap().statistiques.plus_petit_mode;
                            println!(
                                "{graine} {p} {:.12e} {:.3e} {:.2e} {:.2e}",
                                a.raideur,
                                (b.raideur / a.raideur - 1.0).abs(),
                                mode(&a),
                                mode(&b)
                            );
                        }
                        (Ok(_), Ok(_)) => println!("{graine} {p} ne traverse pas"),
                        (x, y) => println!("{graine} {p} {:?} {:?}", x.err(), y.err()),
                    }
                }
            }
        }
        Some("modes") => {
            // Le plus petit mode et K selon la fonte (règle « avant »), graines g0 à g1 aux pas donnés, avec les ponts ;
            // puis, sans les ponts (un arbre), K selon la règle, pour revoir le cas relevé à l'étape 29.
            let (g0, g1, pas) = lire_pas(&mots[1..]);
            for graine in g0..=g1 {
                let mut c = colonie(graine);
                let profondeur = c.scenario().profondeur;
                for &p in &pas {
                    c.avancer_n(p - c.temps());
                    print!("{graine} {p}");
                    for f in [0.0, 0.001, 0.003, 0.01, 0.03] {
                        match entier(&c, HYPHE, 1, f, true).and_then(|g| elaguer(&g)).and_then(|g| pousser(&g, 1.0)) {
                            Ok(q) => match q.solution {
                                Some(s) => print!(" {:.2e}", s.statistiques.plus_petit_mode),
                                None => print!(" -"),
                            },
                            Err(e) => print!(" {e:?}"),
                        }
                    }
                    for f in [0.001, 0.01] {
                        if let Ok(b) = entier(&c, HYPHE, 1, f, false) {
                            let a = regle_apres(b.clone(), 1, profondeur);
                            print!(
                                " arbre{f} B {} A {} {} {}",
                                raideur(&b),
                                raideur(&a),
                                compter(&b, Plaque::Haut),
                                compter(&a, Plaque::Haut)
                            );
                        }
                    }
                    println!();
                }
            }
        }
        Some("divers") => {
            // Les graines qui s'arrêtent : pointes actives, anastomoses, segments au pas donné ; et la scène sans sa ligne
            // `thigmotropisme` : les mêmes segments tant qu'aucune pointe n'a touché le bord du cube, qui est un mur depuis
            // l'étape 36 (avant, cette ligne ne changeait rien à la croissance, faute d'obstacle).
            let (g0, g1, pas) = lire_pas(&mots[1..]);
            let sans: String =
                SCENE.lines().filter(|l| !l.starts_with("thigmotropisme")).map(|l| format!("{l}\n")).collect();
            let scenario_sans = lire_scenario_colonie3d(&sans).expect("la scène sans thigmotropisme se lit");
            for graine in g0..=g1 {
                for &p in &pas {
                    let mut c = colonie(graine);
                    c.avancer_n(p);
                    let mut d = Colonie3d::nouvelle(&scenario_sans, graine).unwrap();
                    d.avancer_n(p);
                    let memes = c.segments() == d.segments() && c.nb_anastomoses() == d.nb_anastomoses();
                    if c.segments().len() < 20 {
                        for a in c.apex().iter().filter(|a| a.actif) {
                            let s = c.substrat().valeur(a.x as usize, a.y as usize, a.z as usize);
                            let dir = a.direction;
                            println!(
                                "  pointe {} en ({:.4}, {:.4}, {:.6}), direction ({:.3}, {:.3}, {:.3}), substrat {s:.3e}",
                                a.id,
                                a.x,
                                a.y,
                                a.z,
                                dir.x(),
                                dir.y(),
                                dir.z()
                            );
                        }
                    }
                    println!(
                        "{graine} {p} pointes {} apex {} anastomoses {} segments {} ramifications {} ; sans thigmotropisme : mêmes segments {memes}",
                        c.pointes(),
                        c.apex().len(),
                        c.nb_anastomoses(),
                        c.segments().len(),
                        c.nb_ramifications()
                    );
                }
            }
        }
        Some("enquete") => {
            // Le cas relevé à l'étape 29 : l'arbre (sans ponts) d'une graine à un pas, sans fonte ; ses poutres de moins de
            // `seuil` après l'élagage, avec la plaque et le nombre de poutres de chaque bout ; puis K sans fonte et avec.
            let (graine, p): (u64, u32) = (mots[1].parse().unwrap(), mots[2].parse().unwrap());
            let seuil: f64 = mots[3].parse().unwrap();
            let mut c = colonie(graine);
            c.avancer_n(p);
            let g = elaguer(&entier(&c, HYPHE, 1, 0.0, false).unwrap()).unwrap();
            let mut degre = vec![0; g.noeuds.len()];
            for q in &g.poutres {
                degre[q.a] += 1;
                degre[q.b] += 1;
            }
            for (k, q) in g.poutres.iter().enumerate() {
                let (a, b) = (g.noeuds[q.a], g.noeuds[q.b]);
                let l = ((b.x - a.x) * (b.x - a.x) + (b.y - a.y) * (b.y - a.y) + (b.z - a.z) * (b.z - a.z)).sqrt();
                if l < seuil {
                    println!(
                        "poutre {k} ({:?}) de {} ({:?}, {} poutres, z {:.6}) à {} ({:?}, {} poutres, z {:.6}) : {l:.3e}",
                        g.origines[k], q.a, g.plaques[q.a], degre[q.a], a.z, q.b, g.plaques[q.b], degre[q.b], b.z
                    );
                }
            }
            for f in [0.0, 0.0001, 0.0003, 0.001, 0.01] {
                let b = entier(&c, HYPHE, 1, f, false).unwrap();
                let e = elaguer(&b).unwrap();
                // Les mêmes, sans les poutres dont les deux bouts sont dans la même plaque (elles bougent d'un bloc : aucune
                // force, mais leurs réactions portent l'arrondi de leur raideur).
                let mut sans = e.clone();
                let garder: Vec<bool> = sans
                    .poutres
                    .iter()
                    .map(|q| sans.plaques[q.a] == Plaque::Aucune || sans.plaques[q.a] != sans.plaques[q.b])
                    .collect();
                let mut k = 0;
                sans.poutres.retain(|_| {
                    k += 1;
                    garder[k - 1]
                });
                let mut k = 0;
                sans.origines.retain(|_| {
                    k += 1;
                    garder[k - 1]
                });
                let ks = pousser(&sans, 1.0).map(|q| format!("{:.9e}", q.raideur)).unwrap_or_else(|e| format!("{e:?}"));
                println!(
                    "fonte {f} : {} nœuds, {} poussés, K {} ; sans les poutres d'une même plaque : {ks}",
                    e.noeuds.len(),
                    compter(&e, Plaque::Haut),
                    raideur(&b)
                );
            }
        }
        Some("simulation") => {
            let (graine, p): (u64, u32) = (mots[1].parse().unwrap(), mots[2].parse().unwrap());
            let mut c = colonie(graine);
            c.avancer_n(p);
            println!("{}", c.segments().len());
        }
        _ => panic!("mode inconnu : {mots:?}"),
    }
}
