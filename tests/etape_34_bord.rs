//! Étape 34 : le bord du cube est un mur (la ligne `bord mur` d'une colonie en volume).
//!
//! 1. `le_bord_vaut_une_couche_de_cases_bloquees` : l'oracle. La colonie d'un cube au bord mur est celle du même cube
//!    entouré de cases bloquées, que joue le moteur de l'étape 23 sans la ligne : mêmes apex, mêmes directions, mêmes
//!    mémoires et même substrat au bit près, mêmes segments à 1e-9 près (seules les positions sont décalées) ; la pièce,
//!    la 77 et le mur percé, puis un petit cube où un pas franchit plusieurs cases, à quatre angles critiques ;
//! 2. `sans_sortie_du_cube_la_ligne_ne_change_rien` : huit scènes gardent l'empreinte de leur fichier avec la ligne (les
//!    quatre moules, dont aucun pas ne sort du cube, et quatre scènes à `thigmotropisme 0`) ;
//! 3. `la_colonie_ne_change_qu_a_la_premiere_sortie` : avec et sans la ligne, les mêmes octets tant qu'aucun pas n'est
//!    sorti du cube, d'autres octets au premier pas qui en sort ;
//! 4. `a_thigmotropisme_zero_la_ligne_ne_change_rien` : les mêmes octets, bien que des pointes attendent au bord ;
//! 5. `aucune_pointe_n_attend_contre_un_mur` : tant qu'il y a de la nourriture, une pointe avance ou s'arrête ;
//! 6. `une_pointe_seule_longe_la_face_puis_l_arete_et_s_arrete_au_coin` et
//! 7. `une_pointe_de_face_s_arrete_et_se_partage` : deux cas suivis à la main ;
//! 8. `la_face_haute_est_dehors_et_la_face_basse_dedans` : dans un couloir d'une case, des positions exactes, suivies à la
//!    main : une arrivée posée sur la face haute est dehors, posée sur la face basse elle est dedans ;
//! 9. `la_ligne_bord_mur_se_lit_et_ses_fautes_sont_refusees` ;
//! 10. `la_ligne_n_ajoute_rien_a_l_ecriture_canonique` ;
//! 11. `les_empreintes_de_la_piece_de_la_77_et_du_mur_au_bord_mur` : trois empreintes de la graine 1 et leurs comptes,
//!     refaits par un second moteur, écrit à part d'après le contrat ;
//! 12. `la_colonie_au_bord_mur_garde_ses_invariants` : tout dans le cube, rien dans un obstacle, la masse, le
//!     déterminisme ;
//! 13. `la_77_repousse_avec_la_graine_150_mais_pas_avec_toute_graine` : la graine que la page donne en exemple d'échec, et
//!     une graine où la règle éteint une colonie qui tenait ;
//! 14. `sans_la_ligne_une_pointe_attend_au_bord_comme_avant` : la conduite par défaut, gelée par les empreintes du moteur
//!     d'avant la règle.
//!
//! Les scènes de la pièce, de la 77 et du mur sont écrites ici, pour que ces tests ne changent pas le jour où les fichiers
//! de `scenarios/` prendront la ligne. La ligne est provisoire : `au_bord_mur` est seule à l'ajouter, hors du test 9.
//! Aucune fonction de `f64` interdite.

use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, ErreurColonie3d, ScenarioColonie3d, lire_scenario_colonie3d};
use mycelium_lab::contact3d::{Traversee3d, traverser_3d};
use mycelium_lab::croissance::SIN;
use mycelium_lab::direction3d::Direction3d;
use mycelium_lab::moule3d::developper_3d;

/// La pièce écrasée de l'étape 30 (`scenarios/colonie-piece.txt`, sans ses commentaires).
const PIECE: &str = "\
cube 16 16 16
substrat 1.0 0.15
spore 8 8 0
croissance 0.4 6 35 20
couplage 0.1 0.5
thigmotropisme 35
anastomose 0.5 10
duree 100
";

/// La variante 77 de la recherche (`scenarios/colonie-piece-77.txt`, sans ses commentaires).
const PIECE_77: &str = "\
cube 16 16 16
substrat 1.74 0.15
moule pave 3 3 0 7 11 15
obstacle 5 5 0 5 9 15
nourriture 7 11 4 850
nourriture 5 4 3 750
spore 4 9 5
croissance 0.4 6 35 20
couplage 0.1 0.5
thigmotropisme 35
anastomose 0.5 10
duree 100
";

/// Le mur percé de l'étape 23 (`scenarios/colonie-mur.txt`, sans ses commentaires).
const MUR: &str = "\
cube 32 32 32
substrat 0.1 0.15
obstacle 16 0 0 17 13 31
obstacle 16 18 0 17 31 31
obstacle 16 14 0 17 17 13
obstacle 16 14 18 17 17 31
nourriture 24 16 16 30000.0
spore 8 16 16
croissance 1.0 12 35 20
couplage 0.1 0.2
duree 100
chimiotropisme 10
thigmotropisme 35
";

/// Un petit cube, un obstacle, et un pas de 2,5 cases au plus : une arrivée peut sortir par deux ou trois faces à la fois.
const PETIT: &str = "\
cube 7 5 6
substrat 1.0 0.15
obstacle 5 1 0 5 3 3
spore 3 2 2
croissance 2.5 5 35 20
couplage 0.1 0.05
anastomose 0.5 10
duree 30
";

/// Une pointe seule, droite, dans un cube dont la nourriture ne s'épuise pas : un pas vaut 1 / 1,1 case.
const SEULE: &str = "\
cube 8 8 8
substrat 1.0 0.0
spore 4 4 4
croissance 1.0 infini 30 0
couplage 0.1 0.0
duree 60
";

/// Un couloir d'une case de section, dont la nourriture ne bouge ni ne s'épuise : un pas vaut 3 × 1 / (1 + 1), exactement
/// 1,5 case, et la spore est à 4,5 cases, exactement trois pas, de chaque bout.
const COULOIR: &str = "\
cube 1 1 9
substrat 1.0 0.0
spore 0 0 4
croissance 3.0 infini 30 0
couplage 1.0 0.0
thigmotropisme 90
duree 6
";

/// Le petit scénario valide des erreurs de lecture, une directive par ligne.
const LIGNES: [&str; 6] =
    ["cube 8 8 8", "substrat 1.0 0.1", "spore 4 4 4", "croissance 0.5 6 30 20", "couplage 0.1 0.5", "duree 10"];

/// Le texte suivi de cette ligne.
fn avec(texte: &str, ligne: &str) -> String {
    format!("{}\n{ligne}\n", texte.trim_end())
}

/// Le même scénario, le bord de son cube étant un mur.
fn au_bord_mur(texte: &str) -> String {
    avec(texte, "bord mur")
}

/// Un fichier du dépôt, lu sur le disque.
fn lire_fichier(chemin: &str) -> String {
    let complet = Path::new(env!("CARGO_MANIFEST_DIR")).join(chemin);
    std::fs::read_to_string(&complet).unwrap_or_else(|e| panic!("{} : {e}", complet.display()))
}

/// Le scénario d'un texte, sa ligne `moule` développée.
fn scenario(texte: &str) -> ScenarioColonie3d {
    let developpe = developper_3d(texte).unwrap_or_else(|e| panic!("moule refusé {e:?} :\n{texte}"));
    lire_scenario_colonie3d(&developpe).unwrap_or_else(|e| panic!("scénario refusé {e:?} :\n{texte}"))
}

/// La colonie d'un texte de scénario, au temps 0.
fn colonie(texte: &str, graine: u64) -> Colonie3d {
    Colonie3d::nouvelle(&scenario(texte), graine).unwrap_or_else(|e| panic!("construction refusée {e:?} :\n{texte}"))
}

/// Le même scénario au milieu d'un cube plus grand de `e` cases de chaque côté, toutes bloquées : chaque coordonnée
/// décalée de `e`, et six pavés de plus. Le texte ne porte pas la ligne `bord mur`.
fn entourer(texte: &str, e: u32) -> String {
    let developpe = developper_3d(texte).unwrap_or_else(|erreur| panic!("moule refusé {erreur:?}"));
    let mut rendu = String::new();
    let mut cotes = [0u32; 3];
    for ligne in developpe.lines() {
        let mots: Vec<&str> = ligne.split_whitespace().collect();
        let entier = |i: usize| -> u32 { mots[i].parse().unwrap_or_else(|_| panic!("un entier : {ligne}")) };
        match mots[0] {
            "cube" => {
                cotes = [entier(1), entier(2), entier(3)];
                rendu.push_str(&format!("cube {} {} {}\n", cotes[0] + 2 * e, cotes[1] + 2 * e, cotes[2] + 2 * e));
            }
            "obstacle" => {
                let decale: Vec<String> = (1..7).map(|i| (entier(i) + e).to_string()).collect();
                rendu.push_str(&format!("obstacle {}\n", decale.join(" ")));
            }
            "spore" => rendu.push_str(&format!("spore {} {} {}\n", entier(1) + e, entier(2) + e, entier(3) + e)),
            "nourriture" => {
                let (x, y, z) = (entier(1) + e, entier(2) + e, entier(3) + e);
                rendu.push_str(&format!("nourriture {x} {y} {z} {}\n", mots[4]));
            }
            "bord" => panic!("la ligne `bord` n'a pas sa place dans le cube entouré"),
            _ => {
                rendu.push_str(ligne);
                rendu.push('\n');
            }
        }
    }
    let [l, h, p] = cotes.map(|c| c + 2 * e - 1);
    let (x, y, z) = (cotes[0] + e, cotes[1] + e, cotes[2] + e);
    let d = e - 1;
    rendu.push_str(&format!("obstacle 0 0 0 {d} {h} {p}\nobstacle {x} 0 0 {l} {h} {p}\n"));
    rendu.push_str(&format!("obstacle 0 0 0 {l} {d} {p}\nobstacle 0 {y} 0 {l} {h} {p}\n"));
    rendu.push_str(&format!("obstacle 0 0 0 {l} {h} {d}\nobstacle 0 0 {z} {l} {h} {p}\n"));
    rendu
}

/// Compare la colonie au bord mur à celle du cube entouré de `e` couches de cases bloquées.
fn comparer(mure: &Colonie3d, entouree: &Colonie3d, e: u32, cas: &str) {
    let comptes =
        |c: &Colonie3d| (c.temps(), c.segments().len(), c.nb_ramifications(), c.nb_anastomoses(), c.pointes());
    assert_eq!(comptes(mure), comptes(entouree), "{cas} : temps, segments, ramifications, anastomoses, pointes");
    let decalage = f64::from(e);
    let pareil = |a: f64, b: f64| (b - decalage - a).abs() <= 1e-9;
    for (a, b) in mure.segments().iter().zip(entouree.segments()) {
        assert_eq!((a.apex, a.temps), (b.apex, b.temps), "{cas} : l'apex et le pas d'un segment");
        let bouts = [(a.x0, b.x0), (a.y0, b.y0), (a.z0, b.z0), (a.x1, b.x1), (a.y1, b.y1), (a.z1, b.z1)];
        assert!(bouts.iter().all(|&(a, b)| pareil(a, b)), "{cas} : {a:?} contre {b:?}");
    }
    assert_eq!(mure.apex().len(), entouree.apex().len(), "{cas} : le nombre d'apex");
    for (a, b) in mure.apex().iter().zip(entouree.apex()) {
        // Les directions ne dépendent que des tirages, du substrat et des faces touchées : égales au bit près.
        assert_eq!((a.id, a.actif, a.direction, a.memoire), (b.id, b.actif, b.direction, b.memoire), "{cas}");
        assert!(pareil(a.x, b.x) && pareil(a.y, b.y) && pareil(a.z, b.z), "{cas} : {a:?} contre {b:?}");
    }
    let (dedans, dehors) = (mure.substrat(), entouree.substrat());
    for z in 0..dedans.profondeur() {
        for y in 0..dedans.hauteur() {
            for x in 0..dedans.largeur() {
                let (xe, ye, ze) = (x + e as usize, y + e as usize, z + e as usize);
                assert_eq!(dedans.est_bloquee(x, y, z), dehors.est_bloquee(xe, ye, ze), "{cas} : ({x}, {y}, {z})");
                assert_eq!(
                    dedans.valeur(x, y, z).to_bits(),
                    dehors.valeur(xe, ye, ze).to_bits(),
                    "{cas} : le substrat de la case ({x}, {y}, {z})"
                );
            }
        }
    }
}

/// Les apex avant un pas : `(actif, x, y, z)`.
fn apex_avant(colonie: &Colonie3d) -> Vec<(bool, f64, f64, f64)> {
    colonie.apex().iter().map(|a| (a.actif, a.x, a.y, a.z)).collect()
}

/// Le nombre de pointes qui ont attendu pendant ce pas : actives avant et après, sans avoir bougé. Une pointe attend si sa
/// case n'a plus de nourriture, ou si le bord du cube ou, à `thigmotropisme 0`, un obstacle l'arrête.
fn attentes(avant: &[(bool, f64, f64, f64)], colonie: &Colonie3d) -> u32 {
    avant.iter().zip(colonie.apex()).filter(|(p, a)| p.0 && a.actif && (p.1, p.2, p.3) == (a.x, a.y, a.z)).count()
        as u32
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn le_bord_vaut_une_couche_de_cases_bloquees() {
    // La pièce, la 77, le mur percé : un pas reste sous une case, une couche de cases bloquées suffit.
    for (nom, texte, graines) in [("la pièce", PIECE, [1u64, 2]), ("la 77", PIECE_77, [1, 2]), ("le mur", MUR, [1, 3])]
    {
        for graine in graines {
            let mut mure = colonie(&au_bord_mur(texte), graine);
            let mut entouree = colonie(&entourer(texte, 1), graine);
            for _ in 0..mure.duree() {
                mure.avancer();
                entouree.avancer();
            }
            comparer(&mure, &entouree, 1, &format!("{nom}, graine {graine}"));
            assert!(mure.segments().len() > 1000, "{nom}, graine {graine} : la colonie a poussé");
        }
    }
    // Le petit cube : un pas sous 2,5 cases, trois couches ; le seuil nul, le plus petit, celui de la maison, le plus grand.
    for seuil in [0u32, 1, 35, 90] {
        let texte = avec(PETIT, &format!("thigmotropisme {seuil}"));
        let mut arrets = 0u64;
        for graine in 1..=12u64 {
            let mut mure = colonie(&au_bord_mur(&texte), graine);
            let mut entouree = colonie(&entourer(&texte, 3), graine);
            for _ in 0..mure.duree() {
                mure.avancer();
                entouree.avancer();
            }
            comparer(&mure, &entouree, 3, &format!("le petit cube, seuil {seuil}, graine {graine}"));
            arrets += mure.apex().iter().filter(|a| !a.actif).count() as u64 - mure.nb_anastomoses();
        }
        assert_eq!(arrets > 0, seuil > 0, "seuil {seuil} : {arrets} arrêts contre une face");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn sans_sortie_du_cube_la_ligne_ne_change_rien() {
    for nom in ["boule", "tore", "coquille", "labyrinthe", "cube", "goutte", "chimio", "anastomose"] {
        let texte = lire_fichier(&format!("scenarios/colonie-{nom}.txt"));
        let mut colonie = colonie(&au_bord_mur(&texte), 1);
        assert!(colonie.scenario().bord_mur, "{nom} : la ligne est lue");
        colonie.avancer_n(colonie.duree());
        let reference = lire_fichier(&format!("references/colonie-{nom}.empreinte"));
        assert_eq!(colonie.empreinte(), reference.trim(), "{nom} : l'empreinte de son fichier, avec la ligne");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_colonie_ne_change_qu_a_la_premiere_sortie() {
    // Le premier pas dont une arrivée sort du cube, graines 1 à 5, dans le moteur de l'étape 33 : compté deux fois à part, par
    // un compteur posé dans une copie du dépôt, puis par un second moteur écrit en Python d'après le contrat.
    let premieres = [
        ("la pièce", PIECE, [12u32, 30, 2, 6, 5]),
        ("la 77", PIECE_77, [26, 38, 20, 21, 20]),
        ("le mur", MUR, [61, 56, 29, 25, 47]),
    ];
    for (nom, texte, sorties) in premieres {
        for (graine, sortie) in (1..=5u64).zip(sorties) {
            let mut sans = colonie(texte, graine);
            let mut mure = colonie(&au_bord_mur(texte), graine);
            for pas in 1..=sortie {
                sans.avancer();
                mure.avancer();
                let memes = mure.ecrire_canonique() == sans.ecrire_canonique();
                assert_eq!(
                    memes,
                    pas < sortie,
                    "{nom}, graine {graine}, pas {pas} : la première sortie est au pas {sortie}"
                );
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn a_thigmotropisme_zero_la_ligne_ne_change_rien() {
    // À coût nul, la nourriture ne s'épuise pas : une pointe qui attend est au bord.
    let texte = PIECE.replace("couplage 0.1 0.5", "couplage 0.1 0.0").replace("thigmotropisme 35\n", "");
    for ligne in ["", "thigmotropisme 0"] {
        let texte = avec(&texte, ligne);
        let mut sans = colonie(&texte, 1);
        let mut mure = colonie(&au_bord_mur(&texte), 1);
        let mut au_bord = 0;
        for _ in 0..40 {
            let avant = apex_avant(&sans);
            sans.avancer();
            mure.avancer();
            au_bord += attentes(&avant, &sans);
        }
        assert!(au_bord > 100, "« {ligne} » : des pointes attendent au bord, {au_bord} fois");
        assert!(mure.ecrire_canonique() == sans.ecrire_canonique(), "« {ligne} » : les mêmes octets");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn aucune_pointe_n_attend_contre_un_mur() {
    // Un coût nul : la nourriture ne s'épuise pas, et la seule raison d'attendre serait le bord.
    let texte = "cube 8 8 8\nsubstrat 1.0 0.15\nobstacle 2 2 0 3 3 7\nspore 5 5 5\ncroissance 0.4 9 35 20\n\
                 couplage 0.1 0.0\nthigmotropisme 35\nanastomose 0.5 10\nduree 45\n";
    let (mut attentes_sans, mut pas_de_pointes) = (0u32, 0u64);
    for graine in 1..=20u64 {
        let mut sans = colonie(texte, graine);
        let mut mure = colonie(&au_bord_mur(texte), graine);
        for _ in 0..mure.duree() {
            let avant = apex_avant(&sans);
            sans.avancer();
            attentes_sans += attentes(&avant, &sans);
            let (avant, segments) = (apex_avant(&mure), mure.segments().len());
            mure.avancer();
            let mut avancees = 0;
            for (p, a) in avant.iter().zip(mure.apex()).filter(|(p, _)| p.0) {
                let a_bouge = (p.1, p.2, p.3) != (a.x, a.y, a.z);
                assert!(a_bouge || !a.actif, "graine {graine}, pas {} : l'apex {} attend", mure.temps(), a.id);
                avancees += usize::from(a_bouge);
                pas_de_pointes += 1;
            }
            assert_eq!(
                mure.segments().len(),
                segments + avancees,
                "graine {graine} : un segment par pointe qui avance"
            );
        }
    }
    assert!(attentes_sans > 100, "sans la ligne, des pointes attendent : {attentes_sans} fois");
    assert!(pas_de_pointes > 10_000, "beaucoup de pas regardés : {pas_de_pointes}");
}

/// Les composantes d'une direction, dans l'ordre `x`, `y`, `z`.
fn composantes(d: Direction3d) -> [f64; 3] {
    [d.x(), d.y(), d.z()]
}

/// La projection de `d` sur le plan de la face d'axe `axe` (0, 1 ou 2), normée.
fn projection(d: Direction3d, axe: usize) -> Direction3d {
    let mut v = composantes(d);
    v[axe] = 0.0;
    Direction3d::nouvelle(v[0], v[1], v[2]).expect("une projection non nulle")
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn une_pointe_seule_longe_la_face_puis_l_arete_et_s_arrete_au_coin() {
    let texte = au_bord_mur(&avec(SEULE, "thigmotropisme 90"));
    let pas = 1.0 / 1.1;
    let mut suivies = 0;
    for graine in 1..=40u64 {
        let mut c = colonie(&texte, graine);
        // Les axes des faces longées, dans l'ordre ; à chaque pas la pointe laisse un segment, jusqu'à l'arrêt.
        let mut axes: Vec<usize> = Vec::new();
        while c.apex()[0].actif {
            assert!(c.temps() < 60, "graine {graine} : la pointe finit dans un coin");
            let (avant, segments) = (c.apex()[0], c.segments().len());
            c.avancer();
            let apres = c.apex()[0];
            if !apres.actif {
                break;
            }
            assert_eq!(c.segments().len(), segments + 1, "graine {graine} : un segment par pas");
            assert_eq!(c.apex().len(), 1, "graine {graine} : aucune naissance avant l'arrêt");
            if apres.memoire == avant.memoire {
                continue;
            }
            // Une face de plus : la mémoire est (d, g), g la projection de d, et le segment reste à la même distance d'elle.
            let (cap, g) = apres.memoire.expect("une pointe qui longe a une mémoire, et le bord n'a pas de bout");
            let axe = (0..3)
                .find(|a| !axes.contains(a) && composantes(g)[*a] == 0.0)
                .unwrap_or_else(|| panic!("graine {graine} : une face nouvelle"));
            assert_eq!(g, projection(cap, axe), "graine {graine} : g est la projection du cap");
            assert_eq!(apres.direction, g, "graine {graine} : la pointe prend la direction g");
            if let Some((_, ancienne)) = avant.memoire {
                assert_eq!(cap, ancienne, "graine {graine} : le cap est la direction du pas, celle où elle longeait");
            }
            let (position, vers) = ([apres.x, apres.y, apres.z][axe], composantes(cap)[axe]);
            let a_la_face = if vers > 0.0 { 8.0 - position } else { position };
            assert!((0.0..pas).contains(&a_la_face), "graine {graine} : à moins d'un pas de la face, {a_la_face}");
            axes.push(axe);
        }
        let arretee = c.apex()[0];
        assert!(arretee.memoire.is_none(), "graine {graine} : une pointe arrêtée n'a pas de mémoire");
        let nues = composantes(arretee.direction).iter().filter(|&&v| v == 0.0).count();
        if axes.len() == 2 {
            // Au bout de l'arête, elle touche la troisième face de front : une seule branche a la place.
            assert_eq!(nues, 2, "graine {graine} : le long de l'arête, la direction est celle d'un axe");
            assert_eq!(c.apex().len(), 2, "graine {graine} : une naissance, l'autre n'a pas la place");
            let branche = c.apex()[1];
            assert_eq!((branche.x, branche.y, branche.z), (arretee.x, arretee.y, arretee.z), "graine {graine}");
            assert!(branche.actif && branche.memoire.is_none(), "graine {graine} : une branche neuve");
            // L'axe de la branche est le premier du plan de la face : y contre une face d'axe x, x sinon ; elle s'éloigne.
            let contre = (0..3).find(|a| !axes.contains(a)).expect("la troisième face");
            let axe = usize::from(contre == 0);
            let position = [arretee.x, arretee.y, arretee.z][axe];
            let mut attendue = [0.0; 3];
            attendue[axe] = if position > 4.0 { -1.0 } else { 1.0 };
            assert_eq!(composantes(branche.direction), attendue, "graine {graine} : la branche fuit la face longée");
            suivies += 1;
        }
    }
    assert!(suivies >= 20, "au moins la moitié des graines vont jusqu'au coin par l'arête : {suivies}");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn une_pointe_de_face_s_arrete_et_se_partage() {
    let texte = au_bord_mur(&avec(SEULE, "thigmotropisme 1"));
    let mut partagees = 0;
    for graine in 1..=20u64 {
        let mut c = colonie(&texte, graine);
        let mut segments = 0;
        while c.apex()[0].actif {
            assert!(c.temps() < 30, "graine {graine} : la pointe touche le bord");
            segments = c.segments().len();
            c.avancer();
        }
        let mere = c.apex()[0];
        assert_eq!(c.segments().len(), segments, "graine {graine} : une pointe qui s'arrête ne laisse pas de segment");
        assert!(mere.memoire.is_none(), "graine {graine}");
        // La face touchée : la première que la droite franchit.
        let (position, d) = ([mere.x, mere.y, mere.z], composantes(mere.direction));
        let t = |a: usize| if d[a] > 0.0 { (8.0 - position[a]) / d[a] } else { position[a] / -d[a] };
        let axe = (0..3).min_by(|&a, &b| t(a).total_cmp(&t(b))).expect("trois axes");
        assert!(d[axe].abs() >= SIN[1], "graine {graine} : sous plus d'un degré");
        let plus = projection(mere.direction, axe);
        let moins = Direction3d::nouvelle(-plus.x(), -plus.y(), -plus.z()).expect("une direction");
        let libre = |p: Direction3d| (0..3).all(|a| (0.0..8.0).contains(&(position[a] + composantes(p)[a])));
        let attendues: Vec<Direction3d> = [plus, moins].into_iter().filter(|&p| libre(p)).collect();
        assert_eq!(c.apex().len(), 1 + attendues.len(), "graine {graine} : une naissance par branche libre");
        assert_eq!(
            c.nb_ramifications(),
            attendues.len() as u64,
            "graine {graine} : chaque naissance est une ramification"
        );
        for (rang, (branche, attendue)) in c.apex()[1..].iter().zip(&attendues).enumerate() {
            assert_eq!(branche.id as usize, rang + 1, "graine {graine} : les identifiants suivent, +p puis −p");
            assert!(branche.actif && branche.memoire.is_none(), "graine {graine}");
            assert_eq!([branche.x, branche.y, branche.z], position, "graine {graine} : née où la mère s'arrête");
            assert!(branche.direction.scalaire(attendue) > 1.0 - 1e-12, "graine {graine} : {branche:?}, {attendue:?}");
        }
        partagees += u32::from(attendues.len() == 2);
    }
    assert!(partagees >= 10, "au moins la moitié des graines laissent deux branches : {partagees}");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_face_haute_est_dehors_et_la_face_basse_dedans() {
    let texte = au_bord_mur(COULOIR);
    let mut suivies = 0;
    for graine in 1..=40u64 {
        let mut c = colonie(&texte, graine);
        c.avancer();
        if c.apex()[0].actif {
            continue;
        }
        // Le premier pas sortait par un côté du couloir, et le pas refait par l'autre : un coin concave. La pointe s'arrête
        // au centre de sa case ; ses deux branches partent exactement le long du couloir, d'un pas plein (3 cases) libre.
        suivies += 1;
        assert_eq!((c.segments().len(), c.apex().len()), (0, 3), "graine {graine} : un coin, deux branches");
        let sens = composantes(c.apex()[1].direction)[2];
        assert_eq!(sens.abs(), 1.0, "graine {graine}");
        for (branche, attendue) in c.apex()[1..].iter().zip([sens, -sens]) {
            assert_eq!(composantes(branche.direction), [0.0, 0.0, attendue], "graine {graine} : +p puis −p");
            assert_eq!([branche.x, branche.y, branche.z], [0.5, 0.5, 4.5], "graine {graine}");
        }
        c.avancer_n(5);
        let trajet = |apex: u32| -> Vec<(u32, f64, f64)> {
            c.segments().iter().filter(|g| g.apex == apex).map(|g| (g.temps, g.z0, g.z1)).collect()
        };
        let (monte, descend) = if sens > 0.0 { (1, 2) } else { (2, 1) };
        // En montant, le troisième pas finirait à 9, posé sur la face haute : il en sort. En descendant, il finit à 0, posé
        // sur la face basse : il est dans le cube, et c'est le quatrième qui en sort.
        assert_eq!(trajet(monte), [(2, 4.5, 6.0), (3, 6.0, 7.5)], "graine {graine} : celle qui monte");
        assert_eq!(
            trajet(descend),
            [(2, 4.5, 3.0), (3, 3.0, 1.5), (4, 1.5, 0.0)],
            "graine {graine} : celle qui descend"
        );
        assert!(c.segments().iter().all(|g| [g.x0, g.y0, g.x1, g.y1] == [0.5; 4]), "graine {graine} : tout droit");
        // De front contre un bout, aucune branche n'a la place dans un couloir d'une case.
        assert_eq!((c.pointes(), c.apex().len()), (0, 3), "graine {graine} : les deux s'arrêtent");
        assert_eq!([c.apex()[monte as usize].z, c.apex()[descend as usize].z], [7.5, 0.0], "graine {graine}");
    }
    assert!(suivies >= 10, "au moins dix graines commencent par un coin : {suivies}");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_ligne_bord_mur_se_lit_et_ses_fautes_sont_refusees() {
    let base = LIGNES.join("\n");
    let lire = |ligne: &str| lire_scenario_colonie3d(&avec(&base, ligne));
    assert!(!lire("").expect("le petit scénario est valide").bord_mur, "sans la ligne, le bord n'est pas un mur");
    for ligne in ["bord mur", "  bord \t mur  "] {
        assert!(lire(ligne).unwrap_or_else(|e| panic!("« {ligne} » : {e:?}")).bord_mur, "« {ligne} »");
    }
    for ligne in ["bord", "bord Mur", "bord murs", "bord 1", "bord arret", "bord mur 1", "bord mur mur", "bordmur"] {
        assert_eq!(lire(ligne), Err(ErreurColonie3d::LigneInvalide(7)), "« {ligne} », à la ligne 7");
    }
    let deux = avec(&avec(&base, "bord mur"), "bord mur");
    assert_eq!(lire_scenario_colonie3d(&deux), Err(ErreurColonie3d::EnDouble("bord")), "deux lignes `bord mur`");
    let fautive = avec(&avec(&base, "bord mur"), "bord");
    assert_eq!(
        lire_scenario_colonie3d(&fautive),
        Err(ErreurColonie3d::LigneInvalide(8)),
        "mal formée avant le doublon"
    );
    // Sa place dans le texte ne compte pas, et elle ne change rien d'autre au scénario.
    let devant = lire_scenario_colonie3d(&format!("bord mur\n{base}\n")).expect("la ligne en tête");
    let mut derriere = lire("bord mur").expect("la ligne en fin");
    assert_eq!(devant, derriere, "en tête ou en fin");
    derriere.bord_mur = false;
    assert_eq!(derriere, lire("").expect("sans la ligne"), "rien d'autre ne change");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_ligne_n_ajoute_rien_a_l_ecriture_canonique() {
    for texte in [PIECE, PIECE_77, MUR, SEULE] {
        let (sans, mut mure) = (colonie(texte, 1), colonie(&au_bord_mur(texte), 1));
        assert!(mure.ecrire_canonique() == sans.ecrire_canonique(), "au temps 0, les mêmes octets");
        mure.avancer_n(30);
        let s = mure.scenario();
        let (apex, obstacles) = (mure.apex().len(), s.obstacles.len());
        let cases = (s.largeur * s.hauteur * s.profondeur) as usize;
        let mut attendue = 4 + 8 + 56 * mure.segments().len() + 8 + 53 * apex + 8 + 24 + 8 * cases;
        if s.chimiotropisme != 0.0 {
            attendue += 8;
        }
        if obstacles > 0 || s.thigmotropisme != 0 {
            attendue += 8 + 24 * obstacles + 4 + 49 * apex;
        }
        if s.anastomose.is_some() {
            attendue += 20;
        }
        assert_eq!(mure.ecrire_canonique().len(), attendue, "après 30 pas, la longueur du contrat des étapes 20 à 24");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn les_empreintes_de_la_piece_de_la_77_et_du_mur_au_bord_mur() {
    // Graine 1, à la fin : segments, ramifications, anastomoses, pointes, empreinte. Un second moteur, écrit à part en Python
    // d'après le contrat, où la première face touchée se calcule en fractions exactes, donne les mêmes, bit pour bit.
    let attendues = [
        ("la pièce", PIECE, "41656 7228 5149 1478 14cb5005ff5867fb33aa3cf6e759b52f04f6e056b50df688b6f47f536d05de64"),
        ("la 77", PIECE_77, "13321 3284 2517 0 577d03f6b824cf2216150741dd1b3e1ef76343c04a9af07994e68049ee07d2f2"),
        ("le mur", MUR, "5052 532 0 492 48b6b836a2fa5418e4642bc847a9c297671dfbf0f7ce53f287e534e74299068a"),
    ];
    for (nom, texte, attendue) in attendues {
        let mut c = colonie(&au_bord_mur(texte), 1);
        c.avancer_n(c.duree());
        let (segments, ramifications, anastomoses) = (c.segments().len(), c.nb_ramifications(), c.nb_anastomoses());
        let obtenue = format!("{segments} {ramifications} {anastomoses} {} {}", c.pointes(), c.empreinte());
        assert_eq!(obtenue, attendue, "{nom}, graine 1, au bord mur");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_colonie_au_bord_mur_garde_ses_invariants() {
    for (nom, texte) in [("la pièce", PIECE), ("la 77", PIECE_77), ("le mur", MUR)] {
        let texte = au_bord_mur(texte);
        let mut empreintes = Vec::new();
        for graine in 1..=3u64 {
            let mut c = colonie(&texte, graine);
            let masse = c.substrat().masse_totale();
            c.avancer_n(c.duree());
            let (s, substrat) = (c.scenario(), c.substrat());
            let cotes = [f64::from(s.largeur), f64::from(s.hauteur), f64::from(s.profondeur)];
            let dedans = |p: [f64; 3]| (0..3).all(|a| (0.0..cotes[a]).contains(&p[a]));
            let mut consomme = 0.0;
            for g in c.segments() {
                assert!(dedans([g.x0, g.y0, g.z0]) && dedans([g.x1, g.y1, g.z1]), "{nom}, graine {graine} : {g:?}");
                let traversee = traverser_3d(substrat, (g.x0, g.y0, g.z0), (g.x1, g.y1, g.z1));
                assert_eq!(traversee, Traversee3d::Libre, "{nom}, graine {graine} : {g:?}");
                assert!(g.longueur() <= s.pas * (1.0 + 1e-12), "{nom}, graine {graine} : {g:?}");
                consomme += s.cout * g.longueur();
            }
            let reste = substrat.masse_totale();
            assert!(((masse - consomme) / reste - 1.0).abs() <= 1e-9, "{nom}, graine {graine} : la masse");
            assert_eq!(c.apex().len() as u64, 1 + c.nb_ramifications(), "{nom}, graine {graine} : les apex");
            for a in c.apex() {
                assert!(dedans([a.x, a.y, a.z]), "{nom}, graine {graine} : {a:?}");
                assert!(
                    !substrat.est_bloquee(a.x as usize, a.y as usize, a.z as usize),
                    "{nom}, graine {graine} : {a:?}"
                );
                assert!(a.actif || a.memoire.is_none(), "{nom}, graine {graine} : un inactif n'a pas de mémoire");
            }
            let mut encore = colonie(&texte, graine);
            for _ in 0..encore.duree() {
                encore.avancer();
            }
            assert!(encore.ecrire_canonique() == c.ecrire_canonique(), "{nom}, graine {graine} : pas à pas");
            empreintes.push(c.empreinte());
        }
        empreintes.sort();
        empreintes.dedup();
        assert_eq!(empreintes.len(), 3, "{nom} : trois graines, trois colonies");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_77_repousse_avec_la_graine_150_mais_pas_avec_toute_graine() {
    // Sans la ligne, la graine 150 est l'échec que la page montre : 441 segments, le haut jamais touché.
    let touche_les_deux = |c: &Colonie3d| {
        let bouts = || c.segments().iter().flat_map(|g| [g.z0, g.z1]);
        bouts().any(|z| z < 1.0) && bouts().any(|z| z >= 15.0)
    };
    let mut sans = colonie(PIECE_77, 150);
    sans.avancer_n(100);
    assert_eq!((sans.segments().len(), touche_les_deux(&sans)), (441, false), "sans la ligne");
    let mut mure = colonie(&au_bord_mur(PIECE_77), 150);
    mure.avancer_n(100);
    assert!(touche_les_deux(&mure), "avec la ligne, la colonie relie ses deux plaques");
    assert!(mure.segments().len() > 3000, "et elle a poussé : {} segments", mure.segments().len());

    // Ce que la règle ne ferme pas. La première pointe s'arrête au plancher, dans un coin du tube, où une seule branche a la
    // place ; cette branche s'arrête contre le moule, où aucune ne l'a.
    let mut sans = colonie(PIECE_77, 3_025_821);
    sans.avancer_n(100);
    assert!(touche_les_deux(&sans), "graine 3 025 821 : sans la ligne, elle relie ses deux plaques");
    let mut mure = colonie(&au_bord_mur(PIECE_77), 3_025_821);
    mure.avancer_n(20);
    assert_eq!(
        (mure.pointes(), mure.apex().len(), mure.nb_anastomoses()),
        (0, 2, 0),
        "avec elle, elle s'éteint au pas 20"
    );
    mure.avancer_n(80);
    assert_eq!((mure.segments().len(), touche_les_deux(&mure)), (18, false), "et ne repart pas");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn sans_la_ligne_une_pointe_attend_au_bord_comme_avant() {
    // Les trois scènes sans la ligne, graines 2 et 3 (la graine 1 est dans `references/`). Ces empreintes viennent du moteur
    // d'avant la règle (`main` à 7296e06), pas du code qu'elles jugent ; le second moteur, à part, donne les mêmes.
    let attendues = [
        (
            "la pièce",
            PIECE,
            [
                "51d9b9dd22febdf25a22bd4ba4e9bd023994028d60470764c700363e524d5fb2",
                "719929dbe8dd3f5fbae4908181dfe5fb418a3c3f06417802a94abcbd612483f6",
            ],
        ),
        (
            "la 77",
            PIECE_77,
            [
                "13e8deee28e22d912a258acc67a1934ec5696bb08bea5daa52c1b7f983d2b054",
                "769956df68ff36a836cc21c3815c478fc4afb90b1c6858a357e0f3ad60d483a1",
            ],
        ),
        (
            "le mur",
            MUR,
            [
                "a5a0681191974a9d926afb6d55e29083a54f1675d51692b45340df59f1ffacac",
                "02d945847ae6e282ac93c1e860e62354609cf65a00b27d9b3d4303dd082b586b",
            ],
        ),
    ];
    for (nom, texte, empreintes) in attendues {
        for (graine, attendue) in [2u64, 3].into_iter().zip(empreintes) {
            let mut c = colonie(texte, graine);
            c.avancer_n(c.duree());
            assert_eq!(c.empreinte(), attendue, "{nom}, graine {graine}, sans la ligne");
        }
    }
    // Une pointe seule, qui va tout droit : arrivée au bord, elle y reste, active, sans mémoire et sans naissance.
    for graine in 1..=10u64 {
        let mut c = colonie(&avec(SEULE, "thigmotropisme 35"), graine);
        c.avancer_n(20);
        let (avant, segments) = (c.apex()[0], c.segments().len());
        assert!((1..20).contains(&segments), "graine {graine} : elle a touché le bord, {segments} segments");
        c.avancer_n(40);
        let apres = c.apex()[0];
        assert_eq!((apres.x, apres.y, apres.z), (avant.x, avant.y, avant.z), "graine {graine} : elle n'a pas bougé");
        assert!(apres.actif && apres.memoire.is_none(), "graine {graine} : active, sans mémoire");
        assert_eq!((c.segments().len(), c.apex().len()), (segments, 1), "graine {graine} : ni segment, ni naissance");
    }
}
