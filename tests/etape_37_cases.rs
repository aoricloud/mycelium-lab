//! Étape 37 : les cases d'un objet et le scénario de la colonie qui y pousse (`objet3d::Cases`), et les corrections du calcul
//! de raideur.
//!
//! 1. `le_plus_grand_morceau_est_garde_et_sa_boite_resserree` : par les faces seulement ; à égalité, le premier ;
//! 2. `la_spore_est_au_coeur` : une des cases les plus profondes, la plus proche de leur milieu, recomptée ici ;
//! 3. `le_scenario_bloque_tout_ce_qui_n_est_pas_l_objet` ;
//! 4. `la_colonie_ne_sort_pas_de_l_objet`, l'empreinte du champignon (`references/colonie-objet.empreinte`), et la même
//!    colonie dans un pavé que dans le moule `pave` de `moule3d` ;
//! 5. `une_liste_mal_rangee_n_est_pas_un_motif` et `un_noeud_absent_n_est_pas_dans_un_motif` : `MatriceCreuse::depuis_blocs`
//!    refuse ce que sa doc interdit ;
//! 6. `chaque_poutre_n_est_calculee_qu_une_fois_a_l_assemblage` ;
//! 7. `chaque_programme_est_joue_une_fois_par_une_seule_file` et `chaque_preuve_a_son_dossier` :
//!    `examples/preuve_par_lots.rs`.

#[path = "etape_13/outils.rs"]
mod outils;
#[path = "../examples/preuve_par_lots.rs"]
#[allow(dead_code)]
mod preuve;

use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::creux::MatriceCreuse;
use mycelium_lab::moule3d::developper_3d;
use mycelium_lab::objet3d::{COTE, Cases, REGLAGES, decouper, lire_stl};
use outils::Hasard;

/// Une boîte dont les cases prises sont celles que `dedans` désigne.
fn boite(l: usize, h: usize, p: usize, dedans: impl Fn(usize, usize, usize) -> bool) -> Cases {
    let libres = (0..l * h * p).map(|i| dedans(i % l, i / l % h, i / (l * h))).collect();
    Cases { largeur: l, hauteur: h, profondeur: p, libres }
}

fn lire(chemin: &str) -> Vec<u8> {
    let entier = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read(&entier).unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

fn champignon() -> Cases {
    let triangles = lire_stl(&lire("scenarios/objets/champignon.stl")).expect("le champignon se lit");
    decouper(&triangles, COTE).expect("le champignon se découpe").cases
}

fn colonie(cases: &Cases, graine: u64) -> Colonie3d {
    let texte = cases.scenario(REGLAGES).expect("l'objet a des cases");
    let scenario = lire_scenario_colonie3d(&texte).unwrap_or_else(|e| panic!("{e:?} dans\n{texte}"));
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
    colonie.avancer_n(scenario.duree);
    colonie
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_plus_grand_morceau_est_garde_et_sa_boite_resserree() {
    // Un petit morceau, un grand en L, et une case qui ne touche le grand que par une arête.
    let grand = |x, y, z| z == 2 && ((x == 3 && (1..5).contains(&y)) || (y == 4 && (3..7).contains(&x)));
    let cases = boite(8, 6, 4, |x, y, z| (x < 2 && y == 0 && z == 0) || grand(x, y, z) || (x, y, z) == (2, 1, 3));
    let (gardees, morceaux) = cases.plus_grand_morceau().expect("des cases");
    assert_eq!(morceaux, 3);
    assert_eq!(gardees, boite(4, 4, 1, |x, y, _| x == 0 || y == 3));
    // À égalité, celui de la case de plus petit indice : z d'abord, puis y, puis x.
    let egaux =
        boite(5, 3, 2, |x, y, z| (y, z) == (2, 0) && x < 2 || (x, z) == (4, 0) && y < 2 || z == 1 && x < 2 && y == 0);
    let (gardees, morceaux) = egaux.plus_grand_morceau().expect("des cases");
    assert_eq!((morceaux, gardees), (3, boite(1, 2, 1, |_, _, _| true)));
    assert_eq!(boite(3, 3, 3, |_, _, _| false).plus_grand_morceau(), None);
    let plein = boite(3, 4, 5, |_, _, _| true);
    assert_eq!(plein.plus_grand_morceau(), Some((plein.clone(), 1)));
}

/// La profondeur d'une case : la plus courte marche de face en face, le long des axes, jusqu'à une case hors de l'objet.
fn profondeur(cases: &Cases, x: usize, y: usize, z: usize) -> usize {
    let mut plus_court = usize::MAX;
    for dz in -33i64..=33 {
        for dy in -33i64..=33 {
            for dx in -33i64..=33 {
                let (a, b, c) = (x as i64 + dx, y as i64 + dy, z as i64 + dz);
                let dans = |v: i64, n: usize| (0..n as i64).contains(&v);
                let libre = dans(a, cases.largeur)
                    && dans(b, cases.hauteur)
                    && dans(c, cases.profondeur)
                    && cases.libres[(c as usize * cases.hauteur + b as usize) * cases.largeur + a as usize];
                if !libre {
                    plus_court = plus_court.min((dx.abs() + dy.abs() + dz.abs()) as usize);
                }
            }
        }
    }
    plus_court
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn la_spore_est_au_coeur() {
    assert_eq!(boite(5, 7, 9, |_, _, _| true).spore(), Some((2, 3, 4)));
    assert_eq!(boite(1, 1, 1, |_, _, _| true).spore(), Some((0, 0, 0)));
    assert_eq!(boite(4, 1, 1, |_, _, _| true).spore(), Some((1, 0, 0)), "à égalité, le plus petit indice");
    assert_eq!(boite(2, 2, 2, |_, _, _| false).spore(), None);
    assert_eq!(champignon().spore(), Some((15, 15, 21)), "sous le chapeau, pas dans le pied");
    // Des objets au hasard : la spore est une case de l'objet, et aucune n'est plus profonde ; parmi les plus profondes,
    // aucune n'est plus près de leur milieu.
    let mut h = Hasard(3706);
    for essai in 0..20 {
        let trous: Vec<[usize; 3]> = (0..8).map(|_| std::array::from_fn(|_| h.jusqu_a(9))).collect();
        let cases = boite(9, 8, 7, |x, y, z| !trous.contains(&[x, y, z]));
        let prises: Vec<(usize, usize, usize)> =
            (0..9 * 8 * 7).filter(|&i| cases.libres[i]).map(|i| (i % 9, i / 9 % 8, i / 72)).collect();
        let fonds: Vec<usize> = prises.iter().map(|&(x, y, z)| profondeur(&cases, x, y, z)).collect();
        let fond = *fonds.iter().max().expect("des cases");
        let coeur: Vec<_> = prises.iter().zip(&fonds).filter(|(_, f)| **f == fond).map(|(p, _)| *p).collect();
        let n = coeur.len() as i64;
        let somme = coeur.iter().fold([0i64; 3], |s, c| [s[0] + c.0 as i64, s[1] + c.1 as i64, s[2] + c.2 as i64]);
        let ecart = |c: &(usize, usize, usize)| {
            let d = [n * c.0 as i64 - somme[0], n * c.1 as i64 - somme[1], n * c.2 as i64 - somme[2]];
            d.iter().map(|d| d * d).sum::<i64>()
        };
        let attendue = coeur.iter().min_by_key(|c| ecart(c)).copied();
        assert_eq!(cases.spore(), attendue, "essai {essai}, {} cases à {fond} pas du dehors", coeur.len());
    }
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn le_scenario_bloque_tout_ce_qui_n_est_pas_l_objet() {
    let mut h = Hasard(3707);
    for _ in 0..20 {
        let choix: Vec<bool> = (0..7 * 5 * 6).map(|_| h.jusqu_a(3) > 0).collect();
        let cases = Cases { largeur: 7, hauteur: 5, profondeur: 6, libres: choix };
        let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES).expect("des cases")).expect("il se lit");
        assert_eq!((scenario.largeur, scenario.hauteur, scenario.profondeur), (7, 5, 6));
        let mut bloquee = vec![0; cases.libres.len()];
        for o in &scenario.obstacles {
            for z in o.z0..=o.z1 {
                for y in o.y0..=o.y1 {
                    for x in o.x0..=o.x1 {
                        bloquee[((z * 5 + y) * 7 + x) as usize] += 1;
                    }
                }
            }
        }
        for (i, (&fois, &libre)) in bloquee.iter().zip(&cases.libres).enumerate() {
            assert_eq!(fois, usize::from(!libre), "la case {i}");
        }
    }
    assert_eq!(boite(2, 2, 2, |_, _, _| false).scenario(REGLAGES), None);
    let seul = boite(1, 1, 2, |_, _, _| true).scenario("duree 3\n");
    assert_eq!(seul.as_deref(), Some("cube 1 1 2\nspore 0 0 0\nduree 3\n"));
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn la_colonie_ne_sort_pas_de_l_objet() {
    let cases = champignon();
    let pousse = colonie(&cases, 1);
    assert!(pousse.segments().len() > 100_000, "{} segments", pousse.segments().len());
    for s in pousse.segments() {
        for (x, y, z) in [(s.x0, s.y0, s.z0), (s.x1, s.y1, s.z1)] {
            let i = (z as usize * cases.hauteur + y as usize) * cases.largeur + x as usize;
            assert!(cases.libres[i], "un bout de filament en ({x}, {y}, {z}), hors de l'objet");
        }
    }
    let ecrite = String::from_utf8(lire("references/colonie-objet.empreinte")).expect("du texte");
    assert_eq!(pousse.empreinte(), ecrite.trim(), "l'empreinte du champignon, graine 1");

    // Un pavé : la même colonie que dans le moule `pave`, qui ne passe pas par `objet3d`.
    let pave = boite(12, 9, 14, |_, _, _| true);
    let texte = format!("cube 12 9 14\nmoule pave 0 0 0 11 8 13\nspore 5 4 6\n{REGLAGES}");
    let scenario = lire_scenario_colonie3d(&developper_3d(&texte).expect("le moule")).expect("il se lit");
    let mut temoin = Colonie3d::nouvelle(&scenario, 7).expect("la colonie naît");
    temoin.avancer_n(scenario.duree);
    assert_eq!(pave.spore(), Some((5, 4, 6)));
    assert_eq!(colonie(&pave, 7).empreinte(), temoin.empreinte());
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
#[should_panic(expected = "n'est pas un motif")]
fn une_liste_mal_rangee_n_est_pas_un_motif() {
    MatriceCreuse::depuis_blocs(2, &[vec![0, 1], vec![1, 0]], |_| {});
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
#[should_panic(expected = "n'est pas un motif")]
fn une_liste_qui_se_repete_n_est_pas_un_motif() {
    MatriceCreuse::depuis_blocs(2, &[vec![0, 1], vec![1, 1]], |_| {});
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
#[should_panic(expected = "n'est pas un motif")]
fn un_noeud_absent_n_est_pas_dans_un_motif() {
    MatriceCreuse::depuis_blocs(2, &[vec![0, 2], vec![1]], |_| {});
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn chaque_poutre_n_est_calculee_qu_une_fois_a_l_assemblage() {
    let code = String::from_utf8(lire("src/poutres3d.rs")).expect("du texte");
    let debut = code.find("\npub fn matrice_de_raideur(").expect("l'assemblage");
    let corps = &code[debut..debut + code[debut..].find("\n}\n").expect("sa fin")];
    assert_eq!(corps.matches("poutre_calculee(").count(), 1, "une seule passe calcule les matrices");
    assert_eq!(corps.matches("controler_la_poutre(").count(), 1, "l'autre ne fait que contrôler");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn chaque_programme_est_joue_une_fois_par_une_seule_file() {
    let dossier = std::env::temp_dir().join(format!("mycelium-lots-{}", std::process::id()));
    std::fs::create_dir_all(&dossier).expect("un dossier");
    // Le binaire du dépôt refuse les arguments qu'une file donne aux programmes de tests : il est donc rouge ; `cargo` les
    // accepte, montre son aide et sort en vert.
    let programmes = [env!("CARGO_BIN_EXE_mycelium"), "cargo", env!("CARGO_BIN_EXE_mycelium"), "cargo", "cargo"];
    std::fs::write(dossier.join("liste.txt"), programmes.join("\n")).expect("la liste");
    // Le programme 3 est déjà pris par une autre file : celle-ci le laisse.
    std::fs::write(dossier.join("3.prise"), "").expect("une prise");
    preuve::jouer_une_file(&dossier).expect("la file va au bout");
    let existe = |nom: String| dossier.join(nom).exists();
    let joues: Vec<bool> = (0..5).map(|n| existe(format!("{n}.txt"))).collect();
    let verts: Vec<bool> = (0..5).map(|n| existe(format!("{n}.vert"))).collect();
    assert_eq!(joues, [true, true, true, false, true], "joués");
    assert_eq!(verts, [false, true, false, false, true], "verts");
    let chemins = programmes.map(std::path::PathBuf::from);
    let (compte, rouges) = preuve::lire_les_sorties(&dossier, &chemins).expect("les sorties se lisent");
    // L'aide de `cargo` n'est pas un bilan : sans marque verte ou sans bilan, un programme est rouge, même jamais joué.
    assert_eq!((compte, rouges.len()), ([0, 0, 0], 5), "aucun des cinq n'a de bilan");
    std::fs::write(dossier.join("1.txt"), "test result: ok. 12 passed; 0 failed; 3 ignored; 0 measured\n")
        .expect("un bilan");
    std::fs::write(dossier.join("4.txt"), "test result: FAILED. 5 passed; 2 failed; 0 ignored; 0 measured\n")
        .expect("un bilan");
    let (compte, rouges) = preuve::lire_les_sorties(&dossier, &chemins).expect("les sorties");
    assert_eq!(compte, [17, 2, 3]);
    // Le programme 1 est le seul vert : marqué, et son bilan sans échec. Le 4 a sa marque verte, mais son bilan dit deux
    // échecs : la marque seule ne suffit pas, une file d'une preuve interrompue peut l'avoir posée.
    assert_eq!(rouges.len(), 4, "les programmes 0, 2, 3 et 4 : {rouges:?}");
    assert_eq!(rouges.iter().filter(|nom| nom.as_str() == "cargo").count(), 2, "le 3, jamais joué, et le 4");
    // Un bon bilan sans marque verte : le programme 0 a fini en rouge après l'avoir écrit. Il reste rouge.
    std::fs::write(dossier.join("0.txt"), "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured\n")
        .expect("un bilan");
    let (compte, rouges) = preuve::lire_les_sorties(&dossier, &chemins).expect("les sorties");
    assert_eq!((compte, rouges.len()), ([20, 2, 3], 4), "le bilan seul ne suffit pas non plus : {rouges:?}");
    // Deux bilans dans une sortie : l'un des deux a un échec.
    std::fs::write(
        dossier.join("1.txt"),
        "test result: ok. 1 passed; 0 failed; 0 ignored;\ntest result: FAILED. 0 passed; 1 failed; 0 ignored;\n",
    )
    .expect("deux bilans");
    assert_eq!(preuve::lire_les_sorties(&dossier, &chemins).expect("les sorties").1.len(), 5);
    std::fs::remove_dir_all(&dossier).expect("le dossier s'efface");
}

#[test]
#[cfg_attr(not(feature = "etape-37"), ignore)]
fn chaque_preuve_a_son_dossier() {
    // Deux preuves, deux dossiers, sous le même `target/lots` que chacune efface en partant : la file encore en vie d'une
    // preuve interrompue n'écrit pas dans le dossier de la suivante.
    let racine = Path::new("un-depot");
    let (une, autre) = (preuve::dossier_de_la_preuve(racine, 41), preuve::dossier_de_la_preuve(racine, 42));
    assert_ne!(une, autre);
    assert_eq!(une.parent(), Some(racine.join("target").join("lots").as_path()));
    assert_eq!(une.parent(), autre.parent());
    // Et la preuve prend le sien, par le numéro de son processus.
    let code = String::from_utf8(lire("examples/preuve_par_lots.rs")).expect("du texte");
    assert_eq!(code.matches("let dossier = dossier_de_la_preuve(racine, std::process::id());").count(), 1);
    assert_eq!(code.matches(".join(\"lots\")").count(), 1, "aucun autre chemin vers les lots");
}
