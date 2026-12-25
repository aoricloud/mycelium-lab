//! Étape 34 : le bord du cube est un mur. Une ligne `bord mur` l'allumait, scénario par scénario ; depuis l'étape 36, c'est
//! la conduite de toutes les colonies, et la ligne n'existe plus.
//!
//! 1. `le_bord_vaut_une_couche_de_cases_bloquees` : l'oracle. La colonie d'un cube est celle du même cube entouré de cases
//!    bloquées, où seule joue la règle de l'étape 23 : mêmes apex, mêmes directions, mêmes mémoires et même substrat au bit
//!    près, mêmes segments à 1e-9 près (seules les positions sont décalées) ; la pièce, la 77 et le mur percé, puis un petit
//!    cube où un pas franchit plusieurs cases, à quatre angles critiques ;
//! 2. `sans_sortie_du_cube_le_mur_ne_change_rien` : huit scènes gardent l'empreinte de leur fichier, celle d'avant le mur (les
//!    quatre moules, dont aucun pas ne sort du cube, et quatre scènes à `thigmotropisme 0`) ;
//! 3. `la_colonie_ne_change_qu_a_la_premiere_sortie` : les empreintes du moteur d'avant le mur, pas à pas, tant qu'aucun pas
//!    n'est sorti du cube, et une autre au premier pas qui en sort ;
//! 4. `a_thigmotropisme_zero_une_pointe_attend_au_bord_comme_avant` : les empreintes du moteur d'avant le mur, bien que des
//!    pointes attendent au bord ; et une pointe seule, qui y reste, active et sans mémoire ;
//! 5. `aucune_pointe_n_attend_contre_un_mur` : tant qu'il y a de la nourriture, une pointe avance ou s'arrête ;
//! 6. `une_pointe_seule_longe_la_face_puis_l_arete_et_s_arrete_au_coin` et
//! 7. `une_pointe_de_face_s_arrete_et_se_partage` : deux cas suivis à la main ;
//! 8. `la_face_haute_est_dehors_et_la_face_basse_dedans` : dans un couloir d'une case, des positions exactes, suivies à la
//!    main : une arrivée posée sur la face haute est dehors, posée sur la face basse elle est dedans ;
//! 9. `la_ligne_bord_mur_n_existe_plus` : une ligne `bord …`, quelle qu'elle soit, est refusée à son numéro ;
//! 10. `le_mur_n_ajoute_rien_a_l_ecriture_canonique` ;
//! 11. `les_empreintes_de_la_piece_de_la_77_et_du_mur_au_bord_mur` : trois empreintes de la graine 1 et leurs comptes,
//!     refaits par un second moteur, écrit à part d'après le contrat ;
//! 12. `la_colonie_au_bord_mur_garde_ses_invariants` : tout dans le cube, rien dans un obstacle, la masse, le
//!     déterminisme ;
//! 13. `la_77_repousse_avec_la_graine_150_mais_pas_avec_toute_graine` : une graine où la première pointe restait bloquée au
//!     bord, et une graine où la règle éteint la colonie ;
//! 14. `les_graines_2_et_3_sont_celles_de_la_ligne_bord_mur` : la règle pour toutes les colonies est celle que la ligne
//!     allumait ; les empreintes viennent du moteur de l'étape 34, avec la ligne.
//!
//! Les scènes de la pièce, de la 77 et du mur sont écrites ici, pour que ces tests ne dépendent pas des fichiers de
//! `scenarios/`. Aucune fonction de `f64` interdite.

use std::path::Path;

use mycelium_lab::colonie3d::{Colonie3d, ErreurColonie3d, ScenarioColonie3d, lire_scenario_colonie3d};
use mycelium_lab::contact3d::{Traversee3d, traverser_3d};
use mycelium_lab::croissance::SIN;
use mycelium_lab::direction3d::Direction3d;
use mycelium_lab::empreinte::sha256_hex;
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

/// La variante 77 de la recherche, que la page montrait de l'étape 33 à l'étape 36.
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
/// décalée de `e`, et six pavés de plus. Aucune pointe n'y atteint le bord du grand cube.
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

/// Compare la colonie d'un cube à celle du même cube entouré de `e` couches de cases bloquées.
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
/// case n'a plus de nourriture, ou si, à `thigmotropisme 0`, un obstacle ou le bord du cube l'arrête.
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
            let mut mure = colonie(texte, graine);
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
            let mut mure = colonie(&texte, graine);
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
fn sans_sortie_du_cube_le_mur_ne_change_rien() {
    for nom in ["boule", "tore", "coquille", "labyrinthe", "cube", "goutte", "chimio", "anastomose"] {
        let mut colonie = colonie(&lire_fichier(&format!("scenarios/colonie-{nom}.txt")), 1);
        colonie.avancer_n(colonie.duree());
        let reference = lire_fichier(&format!("references/colonie-{nom}.empreinte"));
        assert_eq!(colonie.empreinte(), reference.trim(), "{nom} : l'empreinte de son fichier, d'avant le mur");
    }
}

/// Le premier pas d'une colonie qui sort du cube ; dans le moteur d'avant le mur, l'empreinte de la suite des empreintes
/// jusqu'au pas d'avant, et celle de ce pas-là.
type Sortie = (u32, &'static str, &'static str);

/// L'empreinte de la suite des empreintes d'une colonie, du pas 1 au pas `n` compris : chaque pas compte.
fn suite_des_empreintes(colonie: &mut Colonie3d, n: u32) -> String {
    let mut suite = String::new();
    for _ in 0..n {
        colonie.avancer();
        suite.push_str(&colonie.empreinte());
    }
    sha256_hex(suite.as_bytes())
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn la_colonie_ne_change_qu_a_la_premiere_sortie() {
    // Le premier pas dont une arrivée sort du cube, graines 1 à 5 : compté deux fois à part, par un compteur posé dans une
    // copie du dépôt, puis par un second moteur écrit en Python d'après le contrat. Pour chacune, dans le moteur de l'étape 34
    // sans sa ligne (`main` à d755dbf), où une pointe attendait au bord : la suite des empreintes jusqu'au pas d'avant, puis
    // l'empreinte de ce pas-là.
    let premieres: [(&str, &str, [Sortie; 5]); 3] = [
        (
            "la pièce",
            PIECE,
            [
                (
                    12,
                    "3d57c2ae8b2cdc3dd8e1f439841789d31a7876df84c77ce6606b0bdc42878aec",
                    "9fee4d79f9f455a9f92b7d5a7311a491dd14dd60c60813f1a0b5746b3ca26120",
                ),
                (
                    30,
                    "4f9183c2e90935fa083bd9e7863ed4188fb3f59036f3af75a76294564db62bc8",
                    "250ab092f1bc60ed7fa4ee753d42cbb1f7d44ad592e96464d9abb0baef8cece9",
                ),
                (
                    2,
                    "b6373ee731f368a875f44ac97831655f619fd881f7910af5f8813db745494b88",
                    "138b22bea50e38f1b9fdd9f16f5b70490f063729042f4e3c1a63317317548857",
                ),
                (
                    6,
                    "64e07ea927e536c8f6a5dd2ca6673243630aa7a8f3fd5a7ddf6f6a463a2ef7bb",
                    "6c873999ba666f06917bbdadaebf42319e278feaa0eabba1afaa9cdff9a76ce2",
                ),
                (
                    5,
                    "d148b5877d6eafe992102159dd9f6a00e24af0cbb96318c4f7aaccb24c9f1aa1",
                    "9577c0a4b04d12ccd0c031db9040cd12d31a4c76cead9782961da8500d79e3a5",
                ),
            ],
        ),
        (
            "la 77",
            PIECE_77,
            [
                (
                    26,
                    "eb2343d7eb55a3778672f37722af2737713cc7fb37207f4844cec1fb02fab635",
                    "75b3f0abf8553bf1723599046fc6fc72b2b28cbfebc150ae78f5430bd7a161ae",
                ),
                (
                    38,
                    "636aa40d5e0df3be4b2a8a6c00ae51bd862fdb66b0247c8236bcaf40ad68566f",
                    "e6929c02214f3c05568af675897d19113c278404de995e2021e3e22c07990a23",
                ),
                (
                    20,
                    "f3a5daf96ba9505218dbfc97e07ab6011b50fc6686f31677a907e4523dad4be9",
                    "4a789717a6a6015a7213e67e34310c4f71b4dff6083fd00cacdbd02b16dd38bc",
                ),
                (
                    21,
                    "c26a2c82bd3bf1c2e91e21e98a760f93ad4678425b1849ab53b237aba3a2230c",
                    "1e898f19e74fb5521166f7ec382b760e8dfbbed7d39c707f8060dc029c4d5b14",
                ),
                (
                    20,
                    "f5b48b9dad767af08011cb3931b3adf583283b0b0802b1978b8d7dcaadd61e42",
                    "e3699c6f98013f1898ade27b64dc55f5925e86dd0f73aa6920e2e5bea028a41b",
                ),
            ],
        ),
        (
            "le mur",
            MUR,
            [
                (
                    61,
                    "eb5d666be24c61562762cc3060f095bab81b2af32f7f02bd65388ad33e1ee3ba",
                    "84305f5436d2042e22a86a9f1f5820af6e54a983d01ef38661120c71ba1cfca8",
                ),
                (
                    56,
                    "53211d7e5db7fd2c90978a49c20d4715d3399cfe396e6727d7d96c9244a90dc2",
                    "a6c5311d1fc4f6fd1fa1ff442cebdbcaef005fc0e5ca2a199d75dc4c7f3ba726",
                ),
                (
                    29,
                    "858b5426d9dff781a9cc013ebbe873ba5ade352391693004ffb8e78966b70644",
                    "916968bbf5cd893abcaa43c00fcc3129a8cbaafc64c4c13f3dc1e59b790ffa70",
                ),
                (
                    25,
                    "9355e1d0f85188aba1fbea1f43d2093b284fc7da61ef6474ff13eeba382b850e",
                    "57d495fb643b26cc92a36dd9e44efc9edb9de243bf00f35a60b5acb6de20468d",
                ),
                (
                    47,
                    "f56e2169faaf634a1c5070baa8f351ba1fb318aa7a87c406104309775b27f8b1",
                    "43d07e332f355c47c4953f71baebf3e8aebe842c71e95164f67a50077a00498c",
                ),
            ],
        ),
    ];
    for (nom, texte, sorties) in premieres {
        for (graine, (sortie, avant, au_pas)) in (1..=5u64).zip(sorties) {
            let mut mure = colonie(texte, graine);
            let suite = suite_des_empreintes(&mut mure, sortie - 1);
            assert_eq!(suite, avant, "{nom}, graine {graine} : rien ne change avant le pas {sortie}");
            mure.avancer();
            assert_ne!(mure.empreinte(), au_pas, "{nom}, graine {graine} : la première sortie est au pas {sortie}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn a_thigmotropisme_zero_une_pointe_attend_au_bord_comme_avant() {
    // À coût nul, la nourriture ne s'épuise pas : une pointe qui attend est au bord. La suite des empreintes des 40 pas vient
    // du moteur de l'étape 34 sans sa ligne (`main` à d755dbf).
    const AVANT: &str = "7922624d9e6983d8ee7db9a848ce7ff37bb338d23c20bd4fa3d156e92d0efd64";
    let texte = PIECE.replace("couplage 0.1 0.5", "couplage 0.1 0.0").replace("thigmotropisme 35\n", "");
    for ligne in ["", "thigmotropisme 0"] {
        let texte = avec(&texte, ligne);
        assert_eq!(suite_des_empreintes(&mut colonie(&texte, 1), 40), AVANT, "« {ligne} » : les mêmes empreintes");
        let mut c = colonie(&texte, 1);
        let mut au_bord = 0;
        for _ in 0..40 {
            let avant = apex_avant(&c);
            c.avancer();
            au_bord += attentes(&avant, &c);
        }
        assert!(au_bord > 100, "« {ligne} » : des pointes attendent au bord, {au_bord} fois");
    }
    // Une pointe seule, qui va tout droit : arrivée au bord, elle y reste, active, sans mémoire et sans naissance.
    for graine in 1..=10u64 {
        let mut c = colonie(&avec(SEULE, "thigmotropisme 0"), graine);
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

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn aucune_pointe_n_attend_contre_un_mur() {
    // Un coût nul : la nourriture ne s'épuise pas, et la seule raison d'attendre serait le bord.
    let texte = "cube 8 8 8\nsubstrat 1.0 0.15\nobstacle 2 2 0 3 3 7\nspore 5 5 5\ncroissance 0.4 9 35 20\n\
                 couplage 0.1 0.0\nthigmotropisme 35\nanastomose 0.5 10\nduree 45\n";
    // Le témoin : la même scène à `thigmotropisme 0`, où une pointe attend devant une face ; le compte les voit.
    let sans_seuil = texte.replace("thigmotropisme 35\n", "");
    let (mut attentes_sans, mut pas_de_pointes) = (0u32, 0u64);
    for graine in 1..=20u64 {
        let mut sans = colonie(&sans_seuil, graine);
        let mut mure = colonie(texte, graine);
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
    assert!(attentes_sans > 100, "à thigmotropisme 0, des pointes attendent : {attentes_sans} fois");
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
    let texte = avec(SEULE, "thigmotropisme 90");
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
    let texte = avec(SEULE, "thigmotropisme 1");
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
    let mut suivies = 0;
    for graine in 1..=40u64 {
        let mut c = colonie(COULOIR, graine);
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
fn la_ligne_bord_mur_n_existe_plus() {
    let base = LIGNES.join("\n");
    let lire = |ligne: &str| lire_scenario_colonie3d(&avec(&base, ligne));
    lire("").expect("le petit scénario est valide");
    for ligne in [
        "bord mur",
        "  bord \t mur  ",
        "bord",
        "bord Mur",
        "bord murs",
        "bord 1",
        "bord arret",
        "bord mur 1",
        "bord mur mur",
        "bordmur",
    ] {
        assert_eq!(lire(ligne), Err(ErreurColonie3d::LigneInvalide(7)), "« {ligne} », à la ligne 7");
    }
    // Où qu'elle soit, la première est refusée à son numéro ; il n'y a plus de doublon.
    let devant = format!("bord mur\n{base}\n");
    assert_eq!(lire_scenario_colonie3d(&devant), Err(ErreurColonie3d::LigneInvalide(1)), "en tête");
    let deux = avec(&avec(&base, "bord mur"), "bord mur");
    assert_eq!(lire_scenario_colonie3d(&deux), Err(ErreurColonie3d::LigneInvalide(7)), "deux lignes `bord mur`");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn le_mur_n_ajoute_rien_a_l_ecriture_canonique() {
    for texte in [PIECE, PIECE_77, MUR, SEULE] {
        let mut mure = colonie(texte, 1);
        for pas in [0, 30] {
            mure.avancer_n(pas);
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
            assert_eq!(
                mure.ecrire_canonique().len(),
                attendue,
                "après {pas} pas, la longueur du contrat des étapes 20 à 24"
            );
        }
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
        let mut c = colonie(texte, 1);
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
        let mut empreintes = Vec::new();
        for graine in 1..=3u64 {
            let mut c = colonie(texte, graine);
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
            let mut encore = colonie(texte, graine);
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
    // Avant le mur, la graine 150 était l'échec que la page montrait : 441 segments, le haut jamais touché.
    let touche_les_deux = |c: &Colonie3d| {
        let bouts = || c.segments().iter().flat_map(|g| [g.z0, g.z1]);
        bouts().any(|z| z < 1.0) && bouts().any(|z| z >= 15.0)
    };
    let mut mure = colonie(PIECE_77, 150);
    mure.avancer_n(100);
    assert!(touche_les_deux(&mure), "graine 150 : la colonie relie ses deux plaques");
    assert!(mure.segments().len() > 3000, "et elle a poussé : {} segments", mure.segments().len());

    // Ce que la règle ne ferme pas : une graine où la 77 reliait ses deux plaques avant le mur. La première pointe s'arrête au
    // plancher, dans un coin du tube, où une seule branche a la place ; cette branche s'arrête contre le moule, où aucune ne
    // l'a.
    let mut mure = colonie(PIECE_77, 3_025_821);
    mure.avancer_n(20);
    assert_eq!(
        (mure.pointes(), mure.apex().len(), mure.nb_anastomoses()),
        (0, 2, 0),
        "graine 3 025 821 : elle s'éteint au pas 20"
    );
    mure.avancer_n(80);
    assert_eq!((mure.segments().len(), touche_les_deux(&mure)), (18, false), "et ne repart pas");
}

#[test]
#[cfg_attr(not(feature = "etape-34"), ignore)]
fn les_graines_2_et_3_sont_celles_de_la_ligne_bord_mur() {
    // Les trois scènes, graines 2 et 3 (la graine 1 est au test 11). Ces empreintes viennent du moteur de l'étape 34 avec sa
    // ligne `bord mur`, sous Windows et sous Linux, pas du code qu'elles jugent ; le second moteur, à part, donne les mêmes.
    let attendues = [
        (
            "la pièce",
            PIECE,
            [
                "171088ba57577e87ee73bea1c6c72e78e94ce4150c752be8a30b8dfa0557b650",
                "d8634a00e45b4f5d8fae806a587222ae04225f0e56c27abc472296c3ff085f5d",
            ],
        ),
        (
            "la 77",
            PIECE_77,
            [
                "8181a5cdb07bbc0a3878f0bb8fb71aebdaebf582d862d0045c9df4b38b98de26",
                "d97684d09dd4d973841075ccc26a398cccce134e6f59c3b165b591f6595c3f9e",
            ],
        ),
        (
            "le mur",
            MUR,
            [
                "c091f155c8cf9ac2407dd6763c487fd1c22eb2455387b5671495d0243fa4abc5",
                "e37126b2a3ec0deea24715897e022ca86018ad08dfe2858354ffe1ebd6f3d4f6",
            ],
        ),
    ];
    for (nom, texte, empreintes) in attendues {
        for (graine, attendue) in [2u64, 3].into_iter().zip(empreintes) {
            let mut c = colonie(texte, graine);
            c.avancer_n(c.duree());
            assert_eq!(c.empreinte(), attendue, "{nom}, graine {graine}, comme avec la ligne");
        }
    }
}
