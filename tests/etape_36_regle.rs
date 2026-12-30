//! Étape 36 : le bord du cube est un mur pour toutes les colonies, sans aucune ligne dans leur scénario.
//!
//! 1. `aucun_scenario_ne_regle_le_bord` : les onze scénarios de colonie en volume n'ont pas de ligne `bord`, et une telle
//!    ligne est refusée dans chacun ;
//! 2. `dans_toute_scene_a_thigmotropisme_une_pointe_avance_ou_s_arrete` : sept scènes telles que leurs fichiers les écrivent,
//!    au coût près (nul : la nourriture ne manque à aucune pointe) ; à `thigmotropisme 0`, le témoin, des pointes attendent ;
//! 3. `la_piece_longe_les_faces_et_s_y_arrete` : dans la pièce, sans obstacle, seule une face du cube peut donner une mémoire
//!    à une pointe, ou l'arrêter sans soudure ; le compte de ces arrêts est celui d'un second moteur, écrit à part ;
//! 4. `la_9850_pousse_dans_l_epaisseur_de_ses_parois` : aucun filament dans le creux, ni hors de la boîte ;
//! 5. `une_colonie_ecartee_du_nuage_se_lit_encore` : avec la règle, les quarante colonies du nuage relient leurs plaques ; le
//!    lecteur du pont garde les lignes `ecartee`, qu'aucun fichier du dépôt n'a plus.
//!
//! Les scénarios sont lus sur le disque. Aucune fonction de `f64` interdite.

use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, ErreurColonie3d, lire_scenario_colonie3d};
use mycelium_lab::contact3d::{Traversee3d, traverser_3d};
use mycelium_lab::moule3d::developper_3d;
use mycelium_lab::vitrine_colonie3d::{EcarteePiece, lire_nuage_piece};

/// Les onze scènes de la page qui ont un fichier, dans l'ordre de leurs numéros.
const SCENES: [&str; 11] =
    ["cube", "goutte", "chimio", "mur", "anastomose", "boule", "tore", "coquille", "labyrinthe", "piece", "piece-9850"];

/// Le scénario d'une scène, développé (sa ligne `moule`, s'il y en a une, devient des lignes `obstacle`).
fn scene(nom: &str) -> String {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("scenarios/colonie-{nom}.txt"));
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    developper_3d(&texte).unwrap_or_else(|e| panic!("{nom} : {e:?}"))
}

fn colonie(texte: &str, graine: u64) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(texte).unwrap_or_else(|e| panic!("{e:?}"));
    Colonie3d::nouvelle(&scenario, graine).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"))
}

/// La même scène, sa ligne `mot …` remplacée par `ligne`.
fn avec_la_ligne(texte: &str, mot: &str, ligne: &str) -> String {
    let est_elle = |l: &&str| l.split_whitespace().next() == Some(mot);
    assert_eq!(texte.lines().filter(est_elle).count(), 1, "une ligne « {mot} »");
    texte.lines().map(|l| if est_elle(&l) { format!("{ligne}\n") } else { format!("{l}\n") }).collect()
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn aucun_scenario_ne_regle_le_bord() {
    // Les scènes de la page sont tous les scénarios de colonie en volume : un fichier de plus se verrait ici.
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios");
    let mut fichiers: Vec<String> = std::fs::read_dir(&dossier)
        .unwrap_or_else(|e| panic!("{} : {e}", dossier.display()))
        .map(|entree| entree.expect("une entrée").file_name().into_string().expect("un nom en UTF-8"))
        .filter(|nom| nom.starts_with("colonie-") && nom.ends_with(".txt"))
        .collect();
    fichiers.sort();
    let mut attendus: Vec<String> = SCENES.iter().map(|nom| format!("colonie-{nom}.txt")).collect();
    attendus.sort();
    assert_eq!(fichiers, attendus, "les scénarios de colonie en volume");

    for nom in SCENES {
        let texte = scene(nom);
        assert!(!texte.lines().any(|l| l.trim_start().starts_with("bord")), "{nom} : une ligne « bord »");
        lire_scenario_colonie3d(&texte).unwrap_or_else(|e| panic!("{nom} : {e:?}"));
        let avec = format!("{}\nbord mur\n", texte.trim_end());
        let derniere = avec.lines().count();
        assert_eq!(lire_scenario_colonie3d(&avec), Err(ErreurColonie3d::LigneInvalide(derniere)), "{nom}");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn dans_toute_scene_a_thigmotropisme_une_pointe_avance_ou_s_arrete() {
    // Les pointes qui n'ont pas bougé pendant un pas, encore actives, et tous les pas de pointes regardés.
    let attentes = |texte: &str, graine: u64, pas: u32| -> (u64, u64) {
        let mut c = colonie(texte, graine);
        let (mut attendent, mut vus) = (0, 0);
        for _ in 0..pas {
            let avant: Vec<(bool, f64, f64, f64)> = c.apex().iter().map(|a| (a.actif, a.x, a.y, a.z)).collect();
            c.avancer();
            for (p, a) in avant.iter().zip(c.apex()).filter(|(p, _)| p.0) {
                attendent += u64::from(a.actif && (p.1, p.2, p.3) == (a.x, a.y, a.z));
                vus += 1;
            }
        }
        (attendent, vus)
    };
    let mut jugees = 0;
    for nom in SCENES {
        let texte = scene(nom);
        let couplage = texte.lines().find(|l| l.starts_with("couplage ")).expect("une ligne « couplage »");
        let affinite = couplage.split_whitespace().nth(1).expect("l'affinité");
        let texte = avec_la_ligne(&texte, "couplage", &format!("couplage {affinite} 0.0"));
        if !texte.lines().any(|l| l.trim() == "thigmotropisme 35") {
            assert!(!texte.contains("thigmotropisme"), "{nom} : un autre thigmotropisme");
            continue;
        }
        let sans = avec_la_ligne(&texte, "thigmotropisme", "thigmotropisme 0");
        // La pièce se ramifie deux fois plus vite que les autres scènes : moins de pas y suffisent.
        let pas = if nom.starts_with("piece") { 45 } else { 65 };
        let (mut attendent, mut vus, mut temoin) = (0, 0, 0);
        for graine in 1..=3 {
            let (a, v) = attentes(&texte, graine, pas);
            attendent += a;
            vus += v;
            temoin += attentes(&sans, graine, pas).0;
        }
        println!("{nom} : {vus} pas de pointes, {attendent} attentes ; à thigmotropisme 0, {temoin}");
        assert_eq!(attendent, 0, "{nom} : des pointes attendent devant un mur, sur {vus} pas de pointes");
        assert!(vus > 1_000, "{nom} : {vus} pas de pointes regardés");
        assert!(temoin > 0, "{nom} : à thigmotropisme 0, aucune pointe n'attend, le compte ne prouve rien");
        jugees += 1;
    }
    assert_eq!(jugees, 7, "les scènes qui ont un thigmotropisme");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_piece_longe_les_faces_et_s_y_arrete() {
    let texte = scene("piece");
    assert!(!texte.contains("obstacle"), "la pièce n'a pas d'obstacle : une mémoire ne vient que du bord");
    // Une pointe éteinte s'est soudée ou s'est arrêtée au bord : pointes = apex - soudures - arrêts.
    let arrets = |c: &Colonie3d| c.apex().len() - c.pointes() - c.nb_anastomoses() as usize;
    for (graine, attendus) in [(1, 602), (2, 593), (3, 652)] {
        let mut c = colonie(&texte, graine);
        let mut longent = 0;
        for _ in 0..c.duree() {
            c.avancer();
            for a in c.apex().iter().filter(|a| a.memoire.is_some()) {
                // Elle longe une face : à moins d'un pas (0,4 case) d'un des six côtés du cube.
                let ecart = [a.x, a.y, a.z].into_iter().map(|v| v.min(16.0 - v)).fold(f64::INFINITY, f64::min);
                assert!(a.actif && (0.0..=0.4).contains(&ecart), "graine {graine} : une mémoire loin du bord, {ecart}");
                longent += 1;
            }
        }
        assert_eq!(arrets(&c), attendus, "graine {graine} : les arrêts contre le bord");
        assert!(longent > 1_000, "graine {graine} : {longent} pas le long du bord");
    }
    let mut c = colonie(&avec_la_ligne(&texte, "thigmotropisme", "thigmotropisme 0"), 1);
    c.avancer_n(c.duree());
    assert_eq!(arrets(&c), 0, "à thigmotropisme 0, le bord n'arrête aucune pointe");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_9850_pousse_dans_l_epaisseur_de_ses_parois() {
    let texte = scene("piece-9850");
    let obstacles: Vec<&str> = texte.lines().filter(|l| l.starts_with("obstacle ")).collect();
    assert_eq!(obstacles, ["obstacle 14 0 0 15 15 15", "obstacle 2 2 2 11 13 13"], "le dehors, puis le creux");
    for graine in 1..=3 {
        let mut c = colonie(&texte, graine);
        c.avancer_n(c.duree());
        assert!(c.segments().len() > 10_000, "graine {graine} : la pièce a poussé");
        for s in c.segments() {
            for (x, y, z) in [(s.x0, s.y0, s.z0), (s.x1, s.y1, s.z1)] {
                let dans = |v: f64, bas: f64, haut: f64| v >= bas && v < haut;
                assert!(dans(x, 0.0, 14.0) && dans(y, 0.0, 16.0) && dans(z, 0.0, 16.0), "graine {graine} : dehors");
                let creux = dans(x, 2.0, 12.0) && dans(y, 2.0, 14.0) && dans(z, 2.0, 14.0);
                assert!(!creux, "graine {graine} : un bout de filament dans le creux, ({x}, {y}, {z})");
            }
            let trajet = traverser_3d(c.substrat(), (s.x0, s.y0, s.z0), (s.x1, s.y1, s.z1));
            assert_eq!(trajet, Traversee3d::Libre, "graine {graine} : un filament traverse une case bloquée");
        }
        // La masse : ce qui manque au substrat, les filaments l'ont mangé.
        let mange = c.scenario().cout * c.segments().iter().map(|s| s.longueur()).sum::<f64>();
        let depart = colonie(&texte, graine).substrat().masse_totale();
        let reste = c.substrat().masse_totale();
        assert!(
            ((depart - mange) / reste - 1.0).abs() < 1e-9,
            "graine {graine} : la masse, {depart} - {mange} = {reste}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn une_colonie_ecartee_du_nuage_se_lit_encore() {
    // Des lignes du nuage d'avant la règle, et une de chaque autre issue.
    let texte = "# le nuage\necartee 5 100 2\npoint 6 100 1 2 3 1\necartee 9 100 2\necartee 21 100 3\necartee 25 100 4\n\
                 ecartee 4294967296 100 5\n";
    let nuage = lire_nuage_piece(texte).expect("le nuage se lit");
    let ecartee = |graine, issue| EcarteePiece { graine, pas: 100, issue };
    let attendues = [ecartee(5, 2), ecartee(9, 2), ecartee(21, 3), ecartee(25, 4), ecartee(4_294_967_296, 5)];
    assert_eq!(nuage.ecartees, attendues, "les colonies écartées, dans l'ordre du texte");
    assert_eq!((nuage.points.len(), nuage.points[0].graine), (1, 6), "la colonie qui traverse");
    assert_eq!(nuage.facteur_des_ponts.to_bits(), 2.0f64.to_bits(), "une colonie écartée n'a pas de rapport");

    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("references/nuage-piece.txt");
    let fichier = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    let nuage = lire_nuage_piece(&fichier).expect("le nuage du dépôt se lit");
    assert_eq!((nuage.points.len(), nuage.ecartees.len()), (40, 0), "les quarante colonies relient leurs plaques");
}
