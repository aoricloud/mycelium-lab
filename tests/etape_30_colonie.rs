//! Étape 30 (M4) : la colonie en volume écrasée entre deux plaques. La scène de la pièce (son empreinte, ses comptes), sa
//! raideur et les bits de sa solution, les contacts que `contacts` rejoue (comptés, vérifiés un à un contre un parcours de
//! tous les segments, puis avec des obstacles), la fonte des poutres trop courtes, l'élagage des branches pendantes et la
//! chaîne entière de `ecraser` selon l'épaisseur des plaques.
//!
//! Depuis l'étape 36, le bord du cube est un mur, et la pièce pousse autrement. Les trois derniers tests ne jugent pas la
//! scène, mais le calcul : ils gardent la colonie de l'étape 30 (`piece_de_l_etape_30`), et donc leurs nombres, que le
//! prototype et le juge de l'étape avaient trouvés chacun de son côté.
//!
//! Ces tests s'écrivent contre le contrat de `src/ecrasement.rs` : ils ne lisent aucun nombre dans le code. Ils
//! n'emploient, parmi les fonctions de `f64`, que `+`, `-`, `*`, `/`, `sqrt`, `abs` et `max` (et `to_bits`, pour les
//! octets de la solution).

use std::path::Path;

use mycelium_lab::anastomose3d::{Index3d, distance_au_segment_3d};
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{
    COURT, Contact, ErreurReseau3d, HYPHE, Plaque, Plaques, Reseau3d, contacts, ecraser, elaguer, extraire,
    extraire_avec, pousser,
};
use mycelium_lab::empreinte::sha256_hex;

/// L'empreinte SHA-256 des octets de la solution de la pièce de la graine 1 (le test des bits, plus bas).
const EMPREINTE_DES_OCTETS: &str = "9de01f58e83387357ed9d430ad8c130668f193b5b2c5df9d3b4394551a27f41e";

/// Le texte d'un fichier de `scenarios/` ou de `references/`.
fn lire(dossier: &str, nom: &str) -> String {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join(dossier).join(nom);
    std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()))
}

/// La colonie de ce texte de scénario, à cette graine, avancée de `pas`.
fn colonie_du_texte(texte: &str, graine: u64, pas: u32) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(texte).expect("le scénario se lit");
    let mut c = Colonie3d::nouvelle(&scenario, graine).expect("la colonie se construit");
    c.avancer_n(pas);
    c
}

/// La colonie de `scenarios/colonie-piece.txt` à cette graine, avancée de `pas`.
fn piece(graine: u64, pas: u32) -> Colonie3d {
    colonie_du_texte(&lire("scenarios", "colonie-piece.txt"), graine, pas)
}

/// La pièce telle qu'elle poussait à l'étape 30, à cette graine, avancée de `pas` : la même scène à `thigmotropisme 0`, où
/// une pointe attend au bord du cube au lieu de le longer. C'est la colonie de l'étape 30, segment pour segment.
fn piece_de_l_etape_30(graine: u64, pas: u32) -> Colonie3d {
    let texte = lire("scenarios", "colonie-piece.txt");
    assert_eq!(texte.lines().filter(|ligne| *ligne == "thigmotropisme 35").count(), 1, "la ligne à éteindre");
    colonie_du_texte(&texte.replace("\nthigmotropisme 35\n", "\nthigmotropisme 0\n"), graine, pas)
}

/// Les plaques d'une couche chacune dans une boîte de `profondeur` couches.
fn plaques(profondeur: u32) -> Plaques {
    Plaques { profondeur, epaisseur: 1 }
}

/// `|calcule / exact − 1|`, ou `|calcule|` si `exact == 0`.
fn ecart_relatif(calcule: f64, exact: f64) -> f64 {
    if exact == 0.0 { calcule.abs() } else { (calcule / exact - 1.0).abs() }
}

/// Le réseau entier de la colonie (sans élagage) : les ponts des contacts rejoués si `ponts`, sinon aucun contact ; les
/// plaques d'une couche ; la fonte `court`.
fn reseau_de(c: &Colonie3d, ponts: bool, court: f64) -> Reseau3d {
    let liste = if ponts { contacts(c) } else { Vec::new() };
    extraire_avec(c.segments(), &liste, HYPHE, plaques(c.scenario().profondeur), court).expect("le réseau s'extrait")
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_scene_de_la_piece_a_son_empreinte_et_ses_comptes() {
    // Le fichier : chacune de ces lignes y est, entière.
    let texte = lire("scenarios", "colonie-piece.txt");
    for ligne in [
        "cube 16 16 16",
        "substrat 1.0 0.15",
        "spore 8 8 0",
        "croissance 0.4 6 35 20",
        "couplage 0.1 0.5",
        "thigmotropisme 35",
        "anastomose 0.5 10",
    ] {
        assert!(texte.lines().any(|l| l == ligne), "la ligne « {ligne} » manque à colonie-piece.txt");
    }
    // La graine 1, à sa durée : l'empreinte du fichier de `references/` et les comptes.
    let reference = lire("references", "colonie-piece.empreinte");
    assert_eq!(reference.trim().lines().count(), 1, "l'empreinte de référence tient sur une ligne");
    let c = piece(1, 0);
    let duree = c.duree();
    let c = piece(1, duree);
    assert_eq!(c.empreinte(), reference.trim());
    assert_eq!((c.duree(), c.segments().len(), c.nb_ramifications(), c.nb_anastomoses()), (100, 41656, 7228, 5149));
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_piece_de_la_graine_1_a_sa_raideur() {
    // K à 1e-6 relatif : deux ordres d'élimination s'accordent à 3,5e-10 près (la règle « six chiffres » de la 2D) ; les
    // bits sont figés par le test suivant. Le plus petit mode mesuré est de 6,4e-10.
    const ATTENDU: (usize, usize, usize, usize, usize, f64) = (40818, 37799, 4759, 3861, 2995, 28.252724483);
    let c = piece(1, 100);
    let e = ecraser(&c, HYPHE, 1, 1.0).expect("la pièce se résout");
    let (entiers, noeuds, ponts, tenus, pousses) =
        (e.noeuds_entiers, e.graphe.noeuds.len(), e.graphe.ponts(), e.poussee.tenus, e.poussee.pousses);
    assert_eq!((entiers, noeuds, ponts, tenus, pousses), (ATTENDU.0, ATTENDU.1, ATTENDU.2, ATTENDU.3, ATTENDU.4));
    assert_eq!(e.contacts as u64, c.nb_anastomoses());
    let k = e.poussee.raideur;
    assert!(ecart_relatif(k, ATTENDU.5) < 1e-6, "K = {k}");
    let solution = e.poussee.solution.as_ref().expect("la pièce traverse");
    assert!(solution.statistiques.plus_petit_mode > 1e-10, "mode {}", solution.statistiques.plus_petit_mode);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn la_piece_de_la_graine_1_a_les_memes_bits_sur_toutes_les_machines() {
    let c = piece(1, 100);
    let e = ecraser(&c, HYPHE, 1, 1.0).expect("la pièce se résout");
    let solution = e.poussee.solution.as_ref().expect("la pièce traverse");
    assert!(!e.graphe.noeuds.is_empty() && !e.graphe.poutres.is_empty() && !solution.deplacements.is_empty());
    let mut octets: Vec<u8> = Vec::new();
    for n in &e.graphe.noeuds {
        for v in [n.x, n.y, n.z] {
            octets.extend_from_slice(&v.to_bits().to_le_bytes());
        }
    }
    for p in &e.graphe.poutres {
        octets.extend_from_slice(&(p.a as u64).to_le_bytes());
        octets.extend_from_slice(&(p.b as u64).to_le_bytes());
    }
    for p in &e.graphe.plaques {
        octets.push(match p {
            Plaque::Aucune => 0,
            Plaque::Bas => 1,
            Plaque::Haut => 2,
        });
    }
    for v in solution.deplacements.iter().chain(&solution.reactions) {
        octets.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    octets.extend_from_slice(&e.poussee.raideur.to_bits().to_le_bytes());
    octets.extend_from_slice(&e.poussee.energie.to_bits().to_le_bytes());
    assert_eq!(sha256_hex(&octets), EMPREINTE_DES_OCTETS);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_contacts_rejoues_sont_les_anastomoses_du_noyau() {
    // Graines 1 à 12, la même colonie lue aux pas 60, 90 et 120.
    let mut total = 0;
    for graine in 1..=12 {
        let mut c = piece(graine, 0);
        for pas in [60, 90, 120] {
            c.avancer_n(pas - c.temps());
            assert_eq!(c.temps(), pas);
            let liste = contacts(&c);
            assert_eq!(liste.len() as u64, c.nb_anastomoses(), "graine {graine}, pas {pas}");
            let segments = c.segments();
            for contact in &liste {
                let apex = segments[contact.pointe].apex;
                // Une pointe anastomosée s'arrête : aucun segment après le sien n'est de son apex.
                assert!(
                    segments[contact.pointe + 1..].iter().all(|s| s.apex != apex),
                    "graine {graine}, pas {pas} : l'apex {apex} continue après {contact:?}"
                );
                assert_ne!(segments[contact.cible].apex, apex, "graine {graine}, pas {pas} : {contact:?}");
            }
            total += liste.len();
        }
    }
    assert!(total > 1000, "{total} contacts seulement");
    // La scène de l'étape 24, à sa durée : le même compte.
    let texte = lire("scenarios", "colonie-anastomose.txt");
    let duree = colonie_du_texte(&texte, 1, 0).duree();
    let c = colonie_du_texte(&texte, 1, duree);
    assert!(c.nb_anastomoses() > 0, "colonie-anastomose s'anastomose");
    assert_eq!(contacts(&c).len() as u64, c.nb_anastomoses());
    // Sans la ligne `anastomose`, aucun contact.
    let c = colonie_du_texte(&lire("scenarios", "colonie-cube.txt"), 1, 20);
    assert!(!c.segments().is_empty(), "colonie-cube a poussé");
    assert_eq!(contacts(&c), Vec::new());
}

/// Les contacts d'une colonie par un parcours de tous les segments (sans obstacle) : pour chaque segment `s` de rang
/// `pointe`, parmi les segments de rang plus petit, d'un autre apex, assez anciens et à distance du bout de `s` au plus
/// égale au rayon, celui de plus petite distance, à égalité le premier rencontré.
fn contacts_par_parcours(c: &Colonie3d) -> Vec<Contact> {
    let reglage = c.scenario().anastomose.expect("le scénario s'anastomose");
    let segments = c.segments();
    let mut liste = Vec::new();
    for (pointe, s) in segments.iter().enumerate() {
        let mut meilleur: Option<(usize, f64)> = None;
        for (rang, autre) in segments[..pointe].iter().enumerate() {
            if autre.apex == s.apex || u64::from(s.temps) < u64::from(autre.temps) + u64::from(reglage.delai) {
                continue;
            }
            let d = distance_au_segment_3d((s.x1, s.y1, s.z1), autre);
            if d > reglage.rayon {
                continue;
            }
            meilleur = match meilleur {
                Some((_, vue)) if d >= vue => meilleur,
                _ => Some((rang, d)),
            };
        }
        if let Some((cible, _)) = meilleur {
            liste.push(Contact { pointe, cible });
        }
    }
    liste
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_cibles_rejouees_sont_celles_d_un_parcours_de_tous_les_segments() {
    // Mesuré : 2 052 et 3 140 contacts.
    for (graine, pas, nombre) in [(1, 80, 2052), (2, 90, 3140)] {
        let c = piece(graine, pas);
        let attendus = contacts_par_parcours(&c);
        assert_eq!(attendus.len(), nombre, "graine {graine}, pas {pas} : le parcours");
        let rejoues = contacts(&c);
        assert_eq!(rejoues.len(), nombre, "graine {graine}, pas {pas} : le rejeu");
        for (rang, (rejoue, attendu)) in rejoues.iter().zip(&attendus).enumerate() {
            assert_eq!(rejoue, attendu, "graine {graine}, pas {pas}, contact {rang}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn les_contacts_respectent_la_regle_de_l_obstacle() {
    // La scène de l'étape 24, au rayon 1,5, avec mille obstacles d'une case (la grille 10 × 10 × 10 des cases 2, 5, …, 29)
    // et le thigmotropisme : un candidat séparé du point par une case bloquée est écarté.
    let valeurs = [2, 5, 8, 11, 14, 17, 20, 23, 26, 29];
    let mut texte = String::new();
    let mut remplacee = false;
    for ligne in lire("scenarios", "colonie-anastomose.txt").lines() {
        remplacee |= ligne == "anastomose 0.5 10";
        texte.push_str(if ligne == "anastomose 0.5 10" { "anastomose 1.5 10" } else { ligne });
        texte.push('\n');
    }
    assert!(remplacee, "la ligne `anastomose 0.5 10` est dans colonie-anastomose.txt");
    for x in valeurs {
        for y in valeurs {
            for z in valeurs {
                texte.push_str(&format!("obstacle {x} {y} {z} {x} {y} {z}\n"));
            }
        }
    }
    texte.push_str("thigmotropisme 35\n");
    assert_eq!(texte.lines().filter(|l| l.starts_with("obstacle ")).count(), 1000);

    let mut sans_la_regle_differe = 0;
    let mut anastomoses = 0;
    for graine in 1..=4 {
        let duree = colonie_du_texte(&texte, graine, 0).duree();
        let c = colonie_du_texte(&texte, graine, duree);
        let noyau = c.nb_anastomoses();
        assert_eq!(contacts(&c).len() as u64, noyau, "graine {graine}");
        anastomoses += noyau;
        // Le même rejeu sans la règle de l'obstacle : un index, `ajouter` puis `chercher` à chaque segment.
        let reglage = c.scenario().anastomose.expect("le scénario s'anastomose");
        let mut index = Index3d::nouveau(32, 32, 32);
        let mut sans_regle = 0u64;
        for s in c.segments() {
            index.ajouter(*s);
            if index.chercher((s.x1, s.y1, s.z1), s.apex, s.temps, &reglage).is_some() {
                sans_regle += 1;
            }
        }
        if sans_regle != noyau {
            sans_la_regle_differe += 1;
        }
    }
    assert!(anastomoses > 0, "aucune anastomose : le test ne voit rien");
    // La règle compte : sans elle, le rejeu compte autre chose que le noyau pour 3 graines sur 4.
    assert_eq!(sans_la_regle_differe, 3);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn une_colonie_en_volume_se_resout_une_fois_ses_poutres_trop_courtes_fondues() {
    let c = piece_de_l_etape_30(2, 60);
    // Sans fonte, les poutres de 1e-5 case font un mécanisme du réseau.
    let brut = reseau_de(&c, false, 0.0);
    assert_eq!((brut.noeuds.len(), brut.poutres.len()), (3015, 3014));
    assert_eq!(pousser(&brut, 1.0).err(), Some(ErreurReseau3d::Mecanisme));
    // Fondu, il se résout : 3 011 nœuds, 4 nœuds poussés, la raideur du prototype de l'étape 29 (à cinq chiffres).
    let fondu = reseau_de(&c, false, COURT);
    assert_eq!(fondu.noeuds.len(), 3011);
    let p = pousser(&fondu, 1.0).expect("le réseau fondu se résout");
    assert_eq!(p.pousses, 4);
    let s = p.solution.as_ref().expect("la colonie traverse").statistiques;
    assert_eq!(s.termes_de_l, s.termes_de_a, "aucun remplissage : un arbre");
    assert!(s.plus_petit_mode > 5e-11, "mode {}", s.plus_petit_mode);
    assert!(ecart_relatif(p.raideur, 2.5619e-2) < 1e-4, "K = {}", p.raideur);
    // Avec ses 8 ponts, elle est plus raide.
    let avec_ponts = reseau_de(&c, true, COURT);
    assert_eq!(avec_ponts.ponts(), 8);
    let q = pousser(&avec_ponts, 1.0).expect("le réseau à ponts se résout");
    assert!(q.raideur > p.raideur, "K = {} avec les ponts, {} sans", q.raideur, p.raideur);
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn elaguer_les_branches_pendantes_ne_change_pas_la_raideur_et_releve_le_plus_petit_mode() {
    let c = piece_de_l_etape_30(2, 80);
    let entier = reseau_de(&c, false, COURT);
    let elague = elaguer(&entier).expect("le réseau s'élague");
    assert_eq!((entier.noeuds.len(), elague.noeuds.len()), (17251, 4722));
    // Sans contact, le réseau élagué est un arbre : un nœud de plus que de poutres.
    assert_eq!(elague.noeuds.len(), elague.poutres.len() + 1);
    let p_entier = pousser(&entier, 1.0).expect("l'entier se résout");
    let p_elague = pousser(&elague, 1.0).expect("l'élagué se résout");
    // La raideur et l'énergie ne changent pas (l'entier est mal conditionné : 1e-6).
    assert!(ecart_relatif(p_elague.raideur, p_entier.raideur) < 1e-6, "{} et {}", p_elague.raideur, p_entier.raideur);
    assert!(ecart_relatif(p_elague.energie, p_entier.energie) < 1e-6, "{} et {}", p_elague.energie, p_entier.energie);
    // Le plus petit mode remonte de plus de deux ordres de grandeur.
    let mode_entier = p_entier.solution.as_ref().expect("l'entier traverse").statistiques.plus_petit_mode;
    let mode_elague = p_elague.solution.as_ref().expect("l'élagué traverse").statistiques.plus_petit_mode;
    assert!(mode_entier < 1e-9, "mode de l'entier {mode_entier}");
    assert!(mode_elague > 1e-7, "mode de l'élagué {mode_elague}");
}

#[test]
#[cfg_attr(not(feature = "etape-30"), ignore)]
fn ecraser_est_la_chaine_et_suit_l_epaisseur() {
    // Épaisseur, nœuds et poutres de l'élagué, ponts, tenus, poussés, K.
    const TABLE: [(u32, usize, usize, usize, usize, usize, f64); 2] =
        [(1, 4155, 4402, 247, 177, 360, 1.265942529), (2, 4945, 5192, 247, 423, 950, 2.165373893)];
    let c = piece_de_l_etape_30(1, 80);
    let liste = contacts(&c);
    assert_eq!(liste.len(), 248);
    for (epaisseur, noeuds, poutres, ponts, tenus, pousses, k) in TABLE {
        let e = ecraser(&c, HYPHE, epaisseur, 1.0).expect("la chaîne se résout");
        // À la main : les contacts, l'extraction, l'élagage, la poussée.
        let entier = extraire(c.segments(), &liste, HYPHE, Plaques { profondeur: 16, epaisseur }).expect("extraire");
        let elague = elaguer(&entier).expect("elaguer");
        let poussee = pousser(&elague, 1.0).expect("pousser");
        assert_eq!(e.graphe, elague, "épaisseur {epaisseur}");
        assert_eq!(e.poussee, poussee, "épaisseur {epaisseur}");
        assert_eq!(
            (e.contacts, e.noeuds_entiers, e.poutres_entieres),
            (liste.len(), entier.noeuds.len(), entier.poutres.len()),
            "épaisseur {epaisseur}"
        );
        // Les nombres.
        assert_eq!((e.contacts, e.noeuds_entiers, e.poutres_entieres), (248, 8503, 8750), "épaisseur {epaisseur}");
        assert_eq!((e.graphe.noeuds.len(), e.graphe.poutres.len()), (noeuds, poutres), "épaisseur {epaisseur}");
        assert_eq!(e.graphe.ponts(), ponts, "épaisseur {epaisseur}");
        assert_eq!((e.poussee.tenus, e.poussee.pousses), (tenus, pousses), "épaisseur {epaisseur}");
        assert!(ecart_relatif(e.poussee.raideur, k) < 1e-6, "épaisseur {epaisseur} : K = {}", e.poussee.raideur);
    }
    // Une traction de 0,5 : la même raideur, et l'énergie ½ K delta².
    let e = ecraser(&c, HYPHE, 1, -0.5).expect("la traction se résout");
    assert!(ecart_relatif(e.poussee.raideur, 1.265942529) < 1e-6, "K = {}", e.poussee.raideur);
    assert!(ecart_relatif(e.poussee.energie, 0.5 * e.poussee.raideur * 0.25) < 1e-6, "énergie {}", e.poussee.energie);
    assert!(ecart_relatif(e.poussee.energie, 1.582428158e-1) < 1e-6, "énergie {}", e.poussee.energie);
}
