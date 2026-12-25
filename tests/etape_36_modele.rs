//! Étape 36 : la section de `MODELE.md` sur la règle du bord partout et la 9850, et les nombres que la règle change dans les
//! sections d'avant.
//!
//! 1. `la_section_de_modele_md_dit_la_regle_la_recherche_la_piece_et_les_limites` : `MODELE.md` porte une seule fois le titre
//!    de l'étape 36, après celui de l'étape 35, et la section dit l'essentiel ;
//! 2. `les_nombres_de_la_section_sont_ceux_du_fichier_du_choix` : son tableau, la borne, les échecs et les comptes du tri,
//!    refaits depuis `references/choix-piece.txt` ; la 9850 à la graine 1 et à la 244, par le moteur ;
//! 3. `la_section_25_dit_le_passage_du_mur` : la part des filaments de l'autre côté du mur percé, par le moteur ;
//! 4. `les_sections_30_et_31_disent_les_nombres_du_nuage` : refaits depuis `references/nuage-piece.txt` ;
//! 5. `la_section_32_dit_les_nombres_de_la_recherche` : refaits depuis `references/recherche-piece.txt`, sans le code de
//!    `recherche`.
//!
//! Aucune fonction de `f64` interdite.

#[path = "etape_36/choix.rs"]
mod choix;

use choix::{a_la_francaise, lire_fichier, lire_le_choix, mediane, rangees, sans_blancs};
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::nuage::ajuster;
use mycelium_lab::recherche::{Variante, lire, mesurer};

const TITRE: &str = "# La règle du bord partout, et la 9850 sur la page (étape 36)";

/// La section de `MODELE.md` qui porte ce titre, sans blancs superflus.
fn section_de(titre: &str) -> String {
    let modele = lire_fichier("MODELE.md");
    let titre_ecrit = format!("\n{titre}\n");
    assert_eq!(modele.matches(&titre_ecrit).count(), 1, "le titre « {titre} » est écrit une seule fois");
    let section = &modele[modele.find(&titre_ecrit).expect("le titre") + 1..];
    let section = &section[..section.find("\n# ").unwrap_or(section.len())];
    let lignes = section.lines().count();
    assert!(lignes > 30, "la section « {titre} » est lue en entier : {lignes} lignes, il en faut plus de 30");
    sans_blancs(section)
}

/// La section de l'étape 36, sans blancs superflus.
fn section() -> String {
    let modele = lire_fichier("MODELE.md");
    let place = |titre: &str| modele.find(&format!("\n{titre}\n")).unwrap_or_else(|| panic!("« {titre} » manque"));
    assert!(place("# Le calcul plus léger (étape 35)") < place(TITRE), "l'étape 36 suit l'étape 35");
    section_de(TITRE)
}

/// Exige que la section dise chaque phrase, une fois au moins.
fn exiger(section: &str, phrases: &[String]) {
    for phrase in phrases {
        assert!(section.contains(phrase.as_str()), "MODELE.md ne dit pas « {phrase} »");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_section_de_modele_md_dit_la_regle_la_recherche_la_piece_et_les_limites() {
    let section = section();
    for mot in [
        "**le bord du cube est un mur pour toutes les colonies**",
        "l'attente au bord ne reste qu'à `thigmotropisme 0`",
        "| 3 227 ; 7,4 % | 5 052 ; 19,3 % |",
        "| 25 548 ; pas 66 ; 8,29 µN par case | 41 656 ; pas 65 ; 28,3 µN par case |",
        "étaient écrits et figés avant la première mesure",
        "`recherche::tirer`",
        "était exigé, il ne la juge pas",
        "recopiés de cet outil",
        "n'ont donc pas été jugées",
        "**boîte fermée et creuse** de 14 × 16 cases, haute de 16, aux parois de 2 cases",
        "**Échouer**, c'est ne pas toucher ses deux plaques au bout des 100 pas",
        "**C'est une plus grosse pièce**",
        "mesuré, pas prouvé",
        "4,9 s (3,7 puis 1,2) avec la 5 025 990",
        "179 Mo au plus",
        "Selon la graine, c'est plus ou moins qu'avec la page d'avant.",
        "Edge 159",
        "Rien n'est mesuré sur un téléphone.",
        "`src/vitrine_recherche.rs`",
        "Rien ne dit que c'est la plus raide des 24 000",
        "ne prédit pas la résistance d'un vrai matériau",
        "`etape_36_regle.rs`",
        "`etape_36_choix.rs`",
        "`etape_36_page.rs`",
        "`etape_36_artefact.rs`",
        "`etape_36_exemple.rs`",
    ] {
        assert!(section.contains(mot), "la section de l'étape 36 ne dit pas « {mot} » (cherché dans MODELE.md)");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_nombres_de_la_section_sont_ceux_du_fichier_du_choix() {
    let (section, choix) = (section(), lire_le_choix());
    let dit = |phrase: String| exiger(&section, &[phrase]);
    // Le tableau, d'un seul tenant : ses en-têtes, puis ses trois lignes dans leur ordre.
    let mut tableau = "| | Raideur médiane, 1 000 graines | Échecs, graines 0 à 9 999 | Échecs, 300 000 autres | \
                       |---|---|---|---|"
        .to_string();
    for (numero, nom) in [(9850, "la 9850"), (77, "la 77"), (0, "l'ordinaire")] {
        let milieu = a_la_francaise(choix.mediane(numero, |r| r.raideur), 1);
        let echecs = |rang: usize| choix.tenue(numero, rang).echecs.len();
        tableau.push_str(&format!(" | {nom} | {milieu} µN par case | {} | {} |", echecs(0), echecs(1)));
    }
    dit(tableau);
    // Les échecs de la 9850, un par un ; la borne à 99 % ; les comptes du tri. Les milliers s'écrivent avec une espace.
    let milliers = |n: u64| {
        let texte = format!("{n:>9}");
        sans_blancs(&format!("{} {} {}", &texte[..3], &texte[3..6], &texte[6..]))
    };
    let echecs: Vec<String> = choix.tenue(9850, 1).echecs.iter().map(|&g| milliers(g)).collect();
    dit(format!("avec les graines {} et {}", echecs[..3].join(", "), echecs[3]));
    let borne = choix.raideurs_rangees(9850)[450] / choix.raideurs_rangees(77)[549];
    dit(format!("sûr à 99 % ({})", a_la_francaise(borne, 2)));
    dit(format!("d'au moins {:.0} %, sûr à 99 %", (100.0 * (borne - 1.0)).floor()));
    dit("La borne compare la 451ᵉ de ses mille raideurs à la 550ᵉ de celles de la 77".to_string());
    let [tirees, poussees, tiennent, ecrasees, gardees, sans_echec] = choix.tri[..] else {
        panic!("six comptes du tri")
    };
    dit(format!("{} variantes, tirées par", milliers(tirees)));
    dit(format!("{} pièces ont poussé, et {} ont touché leurs plaques", milliers(poussees), milliers(tiennent)));
    dit(format!("en a désigné {}, qu'on a écrasées ; les {gardees} plus raides sont restées", milliers(ecrasees)));
    dit(format!("Les {sans_echec} premières sans un échec de 0 à 9 999"));
    let [premiere, autres @ ..] = &choix.finalistes[..] else { panic!("des finalistes") };
    assert_eq!(*premiere, 9850);
    dit(format!("**Les trois autres ({}, {} et {})", autres[0], autres[1], autres[2]));

    // Ce que le moteur donne : la 9850 à la graine 1, puis à la 244, où l'ordinaire est la plus raide.
    let (_, suite) = choix.variantes.iter().find(|(numero, _)| *numero == 9850).expect("la 9850 est dans le fichier");
    let choisie = lire(suite).expect("la 9850 se lit");
    let mesure = |v: &Variante, graine: u64| {
        let m = mesurer(v, graine).expect("la pièce se mesure");
        (m.premier_contact.expect("elle touche ses plaques"), m.raideur.expect("une raideur"))
    };
    let (contact, raideur) = mesure(&choisie, 1);
    dit(format!(
        "À la graine 1, elle touche ses plaques au pas {contact}, et vaut {} µN par case au pas 100.",
        a_la_francaise(raideur, 1)
    ));
    let ((contact, raideur), (_, d_en_face)) = (mesure(&choisie, 244), mesure(&Variante::ordinaire(), 244));
    dit(format!(
        "Avec la 244, elle ne les touche qu'au pas {contact}, et sa raideur tombe à {} µN par case, sous celle de \
         l'ordinaire ({}).",
        a_la_francaise(raideur, 2),
        a_la_francaise(d_en_face, 1)
    ));
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_section_25_dit_le_passage_du_mur() {
    let scenario = lire_scenario_colonie3d(&lire_fichier("scenarios/colonie-mur.txt")).expect("la scène du mur se lit");
    // La part, en %, des segments dont l'arrivée est au-delà du mur.
    let part = |graine: u64| {
        let mut c = Colonie3d::nouvelle(&scenario, graine).expect("la colonie naît");
        c.avancer_n(c.duree());
        let au_dela = c.segments().iter().filter(|s| s.x1 >= 18.0).count();
        100.0 * au_dela as f64 / c.segments().len() as f64
    };
    let mut parts: Vec<(f64, u64)> = (1..=20).map(|graine| (part(graine), graine)).collect();
    let a_la_graine_1 = parts[0].0;
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ((la_moindre, la_sienne), (la_plus_grande, l_autre)) = (parts[0], parts[19]);
    let phrase = format!(
        "scène du mur, graines 1 à 20, de {} % (graine {la_sienne}) à {} % (graine {l_autre}) des segments dont l'arrivée est \
         au-delà du mur (`x ≥ 18`), {} % à la graine 1, et aucun à la graine 38",
        a_la_francaise(la_moindre, 1),
        a_la_francaise(la_plus_grande, 1),
        a_la_francaise(a_la_graine_1, 1)
    );
    assert_eq!(part(38), 0.0, "aucun à la graine 38");
    exiger(&section_de("# Les scènes du volume sur la page (étape 25, marche 2 de la 3D)"), &[phrase]);
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_sections_30_et_31_disent_les_nombres_du_nuage() {
    // Une ligne : point <graine> <pas> <densité> <raideur> <nœuds> <raideur sans les ponts>.
    let texte = lire_fichier("references/nuage-piece.txt");
    let points: Vec<Vec<f64>> = texte
        .lines()
        .filter_map(|ligne| ligne.strip_prefix("point "))
        .map(|ligne| ligne.split(' ').map(|mot| mot.parse().expect("un nombre")).collect())
        .collect();
    assert_eq!(points.len(), 40, "les quarante points du nuage");
    let valeurs = |f: fn(&Vec<f64>) -> f64| rangees(&points.iter().map(f).collect::<Vec<f64>>());
    let (densites, raideurs, ponts) = (valeurs(|p| p[2]), valeurs(|p| p[3]), valeurs(|p| p[3] / p[5]));
    let paires: Vec<(f64, f64)> = points.iter().map(|p| (p[2], p[3])).collect();
    let droite = ajuster(&paires).expect("la droite du nuage");
    let ecrit = a_la_francaise;

    exiger(
        &section_de("# La pièce écrasée et le nuage en volume (étape 30, marche 4 de la 3D)"),
        &[
            format!(
                "`K` va de {} à {} µN par case, de médiane {} µN par case, soit {} N/m",
                ecrit(raideurs[0], 1),
                ecrit(raideurs[39], 1),
                ecrit(mediane(&raideurs), 1),
                ecrit(mediane(&raideurs) / 7.0, 2)
            ),
            format!(
                "**les ponts d'anastomose le multiplient par {}** (de {} à {} selon la colonie",
                ecrit(mediane(&ponts), 0),
                ecrit(ponts[0], 1),
                ecrit(ponts[39], 0)
            ),
        ],
    );
    exiger(
        &section_de("# La pièce écrasée sur la page (étape 31, marche 4 de la 3D)"),
        &[
            "**les 40 colonies relient les deux plaques**".to_string(),
            format!(
                "la pente est **{}** et le `R²` **{}** ; les ponts multiplient la raideur par **{}** en médiane, de **{} à {}** \
                 selon la colonie. Ces densités vont de {} à {}",
                ecrit(droite.pente, 3),
                ecrit(droite.r2, 3),
                ecrit(mediane(&ponts), 2),
                ecrit(ponts[0], 2),
                ecrit(ponts[39], 1),
                ecrit(densites[0], 2),
                ecrit(densites[39], 2)
            ),
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_section_32_dit_les_nombres_de_la_recherche() {
    let texte = lire_fichier("references/recherche-piece.txt");
    let (avant, apres) = texte.split_at(texte.find("\nselection ").expect("les sélections"));
    // Un champ des mesures d'une variante, dans l'ordre du fichier : 5 le mi-remplissage, 10 `K`, 12 `K / L`.
    let champ = |partie: &str, variante: usize, rang: usize| -> Vec<f64> {
        let debut = format!("mesure {variante} ");
        let lignes = partie.lines().filter(|ligne| ligne.starts_with(&debut));
        lignes.map(|ligne| ligne.split(' ').nth(rang).expect("le champ").parse().unwrap_or(f64::INFINITY)).collect()
    };
    // La part des paires où `a` l'emporte, une égalité comptant pour moitié ; en « fois sur 10 ».
    let bat = |a: &[f64], b: &[f64], petit: bool| -> f64 {
        let gagne = |x: f64, y: f64| if petit { x < y } else { x > y };
        let points: u32 =
            a.iter().flat_map(|&x| b.iter().map(move |&y| 2 * u32::from(gagne(x, y)) + u32::from(x == y))).sum();
        10.0 * f64::from(points) / (2 * a.len() * b.len()) as f64
    };
    let section = section_de("# La recherche de variantes de la pièce (étape 32, marche 5 de la 3D)");
    let (mut contre_la_piece, mut contre_la_deuxieme) = (Vec::new(), Vec::new());
    let mut places = Vec::new();
    for (critere, rang, petit) in [("raideur", 10, false), ("raideur-par-poids", 12, false), ("remplissage", 5, true)] {
        let ligne =
            apres.lines().find_map(|ligne| ligne.strip_prefix(&format!("selection {critere} "))).expect("la ligne");
        let cinq: Vec<usize> = ligne.split(' ').map(|mot| mot.parse().expect("une variante")).collect();
        // Les cinq, rangées par la médiane de leurs graines neuves.
        let mut neuves: Vec<(usize, Vec<f64>)> = cinq.iter().map(|&v| (v, champ(apres, v, rang))).collect();
        assert!(neuves.iter().all(|(_, valeurs)| valeurs.len() == 40), "{critere} : quarante graines neuves");
        neuves.sort_by(|(_, a), (_, b)| mediane(a).total_cmp(&mediane(b)));
        if !petit {
            neuves.reverse();
        }
        let piece = champ(apres, 0, rang);
        contre_la_piece.extend(neuves.iter().map(|(_, valeurs)| bat(valeurs, &piece, petit)));
        contre_la_deuxieme.push(a_la_francaise(bat(&neuves[0].1, &neuves[1].1, petit), 1));
        places.extend(cinq.iter().copied());
        let ((premiere, valeurs), fois) = (&neuves[0], bat(&neuves[0].1, &piece, petit));
        let (la_sienne, la_piece) = (mediane(valeurs), mediane(&piece));
        exiger(
            &section,
            &[match critere {
                "raideur" => format!(
                    "le classement des graines 1 à 6 est {} ; la meilleure des cinq sur les graines neuves est la variante \
                     {premiere} (un tube de 11 × 13 cases, paroi de 5, 1,89 fois la nourriture), médiane {} µN par case contre \
                     {} pour la pièce ; elle l'emporte {} fois sur 10",
                    ligne.replace(' ', ", "),
                    a_la_francaise(la_sienne, 1),
                    a_la_francaise(la_piece, 1),
                    a_la_francaise(fois, 2)
                ),
                "raideur-par-poids" => format!(
                    "la variante {premiere} (une colonne de 4 × 3 cases, 1,59 fois la nourriture), médiane {} contre {} (µN par \
                     case et par case de filament) ; {fois} fois sur 10",
                    a_la_francaise(la_sienne, 4),
                    a_la_francaise(la_piece, 4)
                ),
                _ => format!(
                    "la variante {premiere} encore, {la_sienne} pas contre {} ; {fois} fois sur 10",
                    a_la_francaise(la_piece, 1)
                ),
            }],
        );
    }
    let contre_la_piece = rangees(&contre_la_piece);
    places.sort_unstable();
    places.dedup();
    exiger(
        &section,
        &[format!(
            "**les 15 places des trois sélections** ({} variantes) battent toutes la pièce, de {} à {} fois sur 10 ; mais \
                 la meilleure ne bat la deuxième que {}, {} et {} fois sur 10",
            places.len(),
            a_la_francaise(contre_la_piece[0], 2),
            contre_la_piece[14],
            contre_la_deuxieme[0],
            contre_la_deuxieme[1],
            contre_la_deuxieme[2]
        )],
    );
    // 241 variantes sur 6 graines, puis 12 sur 40 : 1 926 colonies.
    let mesures: Vec<&str> = texte.lines().filter(|ligne| ligne.starts_with("mesure ")).collect();
    let (milliers, reste) = (mesures.len() / 1000, mesures.len() % 1000);
    let phrase =
        format!("{milliers} {reste:03} colonies, aucun refus du calcul, et **toutes relient leurs deux plaques**");
    exiger(&section, &[phrase]);
    assert!(mesures.iter().all(|ligne| ligne.split(' ').nth(3) == Some("1")), "toutes relient leurs deux plaques");
    assert_eq!(avant.lines().filter(|ligne| ligne.starts_with("mesure ")).count(), 241 * 6, "les graines 1 à 6");
}
