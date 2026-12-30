//! Étape 36 : ce que la page dit de la pièce montrée, et des scènes que la règle du bord change. Chaque nombre écrit est
//! refait ici, depuis `references/choix-piece.txt` ou par le moteur.
//!
//! 1. `le_tableau_du_choix_dit_les_nombres_du_fichier` : ses trois lignes, cellule par cellule ;
//! 2. `chaque_nombre_du_bloc_du_choix_a_sa_preuve` : le texte entier qui suit le tableau, phrase par phrase, écrit depuis les
//!    nombres refaits ; un mot de plus, de moins ou changé se voit ;
//! 3. `les_deux_graines_de_la_page_font_ce_qu_elle_en_dit` : la 5 032 440 et la 244 ;
//! 4. `les_descriptions_disent_ce_que_le_moteur_fait` : les scènes 3, 9 et 10 ;
//! 5. `la_page_n_ecrit_aucun_des_mots_trop_forts` ;
//! 6. `la_9850_est_a_gauche_et_l_ordinaire_a_droite` : dans la légende, la description, les colonnes de la comparaison ;
//! 7. `l_attente_annoncee_est_celle_qu_on_a_mesuree` : les secondes de la page sont celles de `MODELE.md` ;
//! 8. `les_nombres_du_bloc_ne_se_coupent_pas_au_bout_d_une_ligne` : sur un téléphone étroit, « 300 000 » reste entier ;
//! 9. `la_page_ouverte_par_ses_liens_dit_l_echec_et_la_justesse` : `tests/etape_36/page-wasm.mjs` l'ouvre à quatre adresses,
//!    dont les deux liens du bloc, et ce qu'elle affiche est `tests/etape_36/page-attendue.txt` ; à l'écran aussi, la 9850 est
//!    à gauche.
//!
//! Aucune fonction de `f64` interdite.

#[path = "etape_36/choix.rs"]
mod choix;

use std::path::Path;
use std::process::Command;

use choix::{GRAINES_DE_LA_RAIDEUR, PLAGES, a_la_francaise, au_plus, lire_fichier, lire_le_choix, sans_blancs};
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::moule3d::developper_3d;
use mycelium_lab::recherche::{COTE, Moule, Variante, colonie, lire, mesurer};

/// La graine où la pièce montrée échoue, et celle où elle tient de justesse, telles que la page les donne.
const EN_ECHEC: u64 = 5_032_440;
const DE_JUSTESSE: u64 = 244;

/// Un entier avec une espace entre les milliers, comme la page l'écrit.
fn milliers(n: u64) -> String {
    let chiffres = n.to_string();
    let mut sortie = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i).is_multiple_of(3) {
            sortie.push(' ');
        }
        sortie.push(c);
    }
    sortie
}

/// Le bloc `bloc-choix` de la page, de sa balise à la fin de sa section, sans blancs superflus.
fn bloc_du_choix() -> String {
    let html = lire_fichier("docs/colonie.html");
    let debut = html.find("<section class=\"bloc choix\" id=\"bloc-choix\" hidden>").expect("le bloc du choix");
    let fin = html[debut..].find("</section>").expect("la fin du bloc du choix");
    sans_blancs(&html[debut..debut + fin])
}

/// Le texte d'un morceau de HTML, sans ses balises, les entités de la page remplacées.
fn sans_balises(html: &str) -> String {
    let mut sortie = String::new();
    let mut dans_une_balise = false;
    for c in html.chars() {
        match c {
            '<' => dans_une_balise = true,
            '>' => dans_une_balise = false,
            _ if !dans_une_balise => sortie.push(c),
            _ => {}
        }
    }
    sans_blancs(&sortie.replace("&amp;", "&"))
}

/// Les cellules de chaque rangée (`<tr`) d'un morceau de HTML, sans balises, avec la classe de la rangée.
fn rangees(html: &str) -> Vec<(bool, Vec<String>)> {
    html.split("<tr")
        .skip(1)
        .map(|rangee| {
            let montree = rangee.starts_with(" class=\"montree\"");
            let rangee = &rangee[..rangee.find("</tr>").expect("une rangée fermée")];
            let cellules = rangee
                .split("<t")
                .skip(1)
                .map(|cellule| sans_balises(&cellule[cellule.find('>').expect("une cellule") + 1..]))
                .collect();
            (montree, cellules)
        })
        .collect()
}

/// La pièce montrée, relue dans le fichier du choix.
fn la_choisie() -> Variante {
    let choix = lire_le_choix();
    let (_, suite) = choix.variantes.iter().find(|(numero, _)| *numero == 9850).expect("la 9850 est dans le fichier");
    lire(suite).unwrap_or_else(|e| panic!("la 9850 : {e:?}"))
}

/// Une scène de la page, son moule développé.
fn scene(nom: &str, graine: u64) -> Colonie3d {
    let texte = developper_3d(&lire_fichier(&format!("scenarios/colonie-{nom}.txt"))).expect("le moule se développe");
    Colonie3d::nouvelle(&lire_scenario_colonie3d(&texte).expect("la scène se lit"), graine).expect("la colonie naît")
}

/// Vrai si des bouts de filament touchent les deux plaques : la première et la dernière couche de cases.
fn touche_ses_plaques(c: &Colonie3d) -> bool {
    let bouts = || c.segments().iter().flat_map(|s| [s.z0, s.z1]);
    bouts().any(|z| z < 1.0) && bouts().any(|z| z >= 15.0)
}

/// Le premier pas où la colonie touche ses deux plaques, `au_plus_tard` compris (au-delà de la scène s'il le faut).
fn premier_contact(c: &mut Colonie3d, au_plus_tard: u32) -> Option<u32> {
    while c.temps() < au_plus_tard {
        c.avancer();
        if touche_ses_plaques(c) {
            return Some(c.temps());
        }
    }
    None
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn le_tableau_du_choix_dit_les_nombres_du_fichier() {
    let choix = lire_le_choix();
    let bloc = bloc_du_choix();
    let debut = bloc.find("<table class=\"tableau\" id=\"choix\"").expect("le tableau du choix");
    let fin = bloc.find("</table>").expect("la fin du tableau");
    let lues = rangees(&bloc[debut..fin]);
    let mots = |rangee: [&str; 4]| rangee.map(str::to_string).to_vec();
    assert_eq!(
        lues[0],
        (
            false,
            mots(["La pièce", "Raideur médiane", "Échecs, graines 0 à 9 999", "Échecs sur 300 000 autres graines"])
        ),
        "l'en-tête du tableau"
    );
    let attendues: Vec<(bool, Vec<String>)> =
        [(9850, "La 9850, montrée ici"), (77, "La 77, montrée avant"), (0, "L'ordinaire")]
            .into_iter()
            .map(|(numero, nom)| {
                let milieu = a_la_francaise(choix.mediane(numero, |r| r.raideur), 1);
                let echecs = |rang: usize| choix.tenue(numero, rang).echecs.len().to_string();
                (numero == 9850, vec![nom.to_string(), format!("{milieu} µN par case"), echecs(0), echecs(1)])
            })
            .collect();
    assert_eq!(lues[1..], attendues, "les trois lignes, refaites depuis references/choix-piece.txt");
    // Les mêmes, écrites en clair : un fichier et une page qui changeraient ensemble se verraient ici.
    let en_clair: Vec<String> = attendues.iter().map(|(_, cellules)| cellules.join(" | ")).collect();
    assert_eq!(
        en_clair,
        [
            "La 9850, montrée ici | 85,6 µN par case | 0 | 4",
            "La 77, montrée avant | 44,5 µN par case | 1 | 8",
            "L'ordinaire | 28,0 µN par case | 0 | 13",
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn chaque_nombre_du_bloc_du_choix_a_sa_preuve() {
    let choix = lire_le_choix();
    let (choisie, d_avant) = (choix.raideurs_rangees(9850), choix.raideurs_rangees(77));
    // Le risque des deux bornes ensemble, chacune ratée si 450 tirages au plus tombent du mauvais côté.
    assert!(2.0 * au_plus(450, 1000) < 0.01, "sûr à 99 %");
    let au_moins = (100.0 * (choisie[450] / d_avant[549] - 1.0)).floor();
    let milieu = |f: fn(&choix::Raideur) -> f64| choix.mediane(9850, f) / choix.mediane(77, f);
    let environ = (100.0 * (milieu(|r| r.raideur) - 1.0)).round();
    let filament = a_la_francaise(milieu(|r| r.longueur), 1);
    let de_moins = (100.0 * (1.0 - milieu(|r| r.raideur / r.longueur))).round();
    let graines = GRAINES_DE_LA_RAIDEUR.1 - GRAINES_DE_LA_RAIDEUR.0 + 1;
    let [montree, avant, ordinaire] = [9850, 77, 0].map(|numero| choix.tenue(numero, 1).echecs.len() as u32);
    for (peu, beaucoup) in [(montree, avant), (montree, ordinaire), (avant, ordinaire)] {
        assert!(au_plus(peu, peu + beaucoup) > 0.01, "{peu} contre {beaucoup} échecs : trop peu pour être sûr à 99 %");
    }
    assert!(choix.tenue(9850, 1).echecs.contains(&EN_ECHEC), "la page donne une graine en échec du fichier");
    assert_eq!(choix.finalistes.len(), 4, "« les quatre dernières en lice », « les trois autres »");
    assert_eq!(choix.finalistes[0], 9850, "« première du classement »");
    assert!(choix.tenue(9850, 0).echecs.is_empty(), "« elle n'échoue avec aucune graine de 0 à 9 999 »");
    let ((_, derniere), neuves) = (PLAGES[0], milliers(PLAGES[1].1 - PLAGES[1].0 + 1));
    let petites = format!("de {} à {}", PLAGES[0].0, milliers(derniere));
    let justesse = mesurer(&la_choisie(), DE_JUSTESSE).expect("la 9850 se mesure");
    let raideur = a_la_francaise(justesse.raideur.expect("une raideur"), 2);
    let contact = justesse.premier_contact.expect("elle touche ses plaques");
    let d_en_face = mesurer(&Variante::ordinaire(), DE_JUSTESSE).expect("l'ordinaire se mesure");
    assert!(d_en_face.raideur > justesse.raideur, "« l'ordinaire est alors la plus raide » : {:?}", d_en_face.raideur);
    // Laissée pousser au-delà des 100 pas de la scène, la colonie en échec finit par toucher ses deux plaques.
    let mut en_echec = colonie(&la_choisie(), EN_ECHEC).expect("la 9850 naît");
    let trop_tard = premier_contact(&mut en_echec, 110).expect("elle touche ses plaques, trop tard");
    let duree = en_echec.duree();
    assert_eq!(trop_tard, duree + 2, "« deux pas trop tard »");

    // Le texte entier qui suit le tableau : chaque nombre vient de ce qui précède, et aucun mot n'y change sans ce test.
    let tirees = milliers(choix.tri[0]);
    let phrases = [
        format!(
            "La raideur médiane : sur {} graines jamais vues pendant le tri, la moitié des colonies sont plus raides, la \
             moitié moins.",
            milliers(graines)
        ),
        format!(
            "Échouer, c'est ne pas toucher ses deux plaques au bout des {duree} pas : la raideur est alors nulle."
        ),
        format!(
            "La 9850 n'a pu être retenue que parce qu'elle n'échoue avec aucune graine {petites} ; les {neuves} autres \
             n'ont servi qu'à la juger."
        ),
        format!(
            "Comment elle a été choisie : {tirees} pièces ont été tirées au hasard (le moule, la spore et la nourriture \
             changent, pas le champignon)."
        ),
        format!("Un premier tri en a retenu {}, écrasées puis classées par leur raideur.", milliers(choix.tri[3])),
        "Les quatre dernières en lice devaient passer, sur des graines jamais vues, des conditions écrites avant de mesurer."
            .to_string(),
        "La 9850, première du classement, a été jugée d'abord, et les a toutes passées ; les trois autres n'ont donc pas \
         été jugées."
            .to_string(),
        format!(
            "Ce qu'elle vaut : sa raideur médiane dépasse celle de la 77 d'au moins {au_moins} %, on en est sûr à 99 % ; la \
             mesure donne environ {environ} %."
        ),
        format!(
            "C'est aussi une plus grosse pièce : son filament fait environ {filament} fois la longueur de celui de la 77."
        ),
        format!(
            "Rapportée à cette longueur, sa raideur est même plus basse que celle de la 77, d'environ {de_moins} % : c'est \
             mesuré, pas prouvé."
        ),
        "Elle échoue rarement, mais cela arrive.".to_string(),
        format!("Avec la graine {EN_ECHEC}, elle n'arriverait en haut qu'au pas {trop_tard} : deux pas trop tard."),
        format!(
            "Avec la graine {DE_JUSTESSE}, elle tient de justesse : elle ne touche ses deux plaques qu'au pas {contact} sur \
             {duree}, et sa raideur tombe à {raideur} µN par case ; l'ordinaire est alors la plus raide."
        ),
        format!(
            "Entre {montree}, {avant} et {ordinaire} échecs sur {neuves}, l'écart est trop petit pour être sûr à 99 % de \
             celle qui échoue le moins."
        ),
        format!(
            "Ce que cela ne dit pas. Une autre des {tirees} est peut-être plus raide : le tri a pu la manquer, et il a écarté \
             exprès les pièces trop grosses pour la page et celles qui échouaient, même une seule fois, {petites}."
        ),
        "La 9850 ne tient pas avec toute graine.".to_string(),
        "Et ces raideurs sont celles du réseau simulé, avec les choix du banc (les raideurs d'hyphe, les ponts \
         d'anastomose, des plaques d'une couche) ; le banc ne prédit pas la résistance d'un vrai matériau."
            .to_string(),
    ];
    let bloc = bloc_du_choix();
    let fin_du_tableau = bloc.find("</table>").expect("la fin du tableau");
    let texte = sans_balises(&bloc[fin_du_tableau..]);
    let mut reste = texte.as_str();
    for phrase in &phrases {
        reste = reste
            .strip_prefix(phrase.as_str())
            .unwrap_or_else(|| panic!("après {phrase:?}, attendu ici, la page dit {reste:?}"));
        reste = reste.trim_start();
    }
    assert_eq!(reste, "", "la page en dit plus que ce qui est refait ici");

    // Les phrases en clair des nombres : la page et le fichier ne changent pas ensemble sans que ce test le dise.
    for phrase in [
        "au moins 82 %, on en est sûr à 99 %",
        "environ 92 %",
        "environ 2,3 fois",
        "environ 18 %",
        "à 3,11 µN par case",
    ] {
        assert!(phrases.iter().any(|p| p.contains(phrase)), "« {phrase} » n'est plus ce que disent les nombres");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_deux_graines_de_la_page_font_ce_qu_elle_en_dit() {
    let bloc = bloc_du_choix();
    for graine in [EN_ECHEC, DE_JUSTESSE] {
        let lien =
            format!("<a href=\"colonie.html?scene=10&amp;pas=100&amp;graine={graine}\">Avec la graine {graine}</a>");
        assert_eq!(bloc.matches(&lien).count(), 1, "le lien de la graine {graine}");
    }
    assert_eq!(bloc.matches("<a ").count(), 2, "les liens du bloc");

    let mut c = colonie(&la_choisie(), EN_ECHEC).expect("la 9850 naît");
    assert_eq!(c.duree(), 100, "la scène dure 100 pas");
    assert_eq!(premier_contact(&mut c, 100), None, "graine {EN_ECHEC} : elle ne touche pas ses plaques en 100 pas");
    assert!(c.pointes() > 1000, "elle n'est pas éteinte, mais en retard : {} pointes", c.pointes());
    assert_eq!(premier_contact(&mut c, 110), Some(102), "graine {EN_ECHEC} : deux pas trop tard");

    let mut c = colonie(&la_choisie(), DE_JUSTESSE).expect("la 9850 naît");
    assert_eq!(premier_contact(&mut c, 100), Some(98), "graine {DE_JUSTESSE} : au pas 98");
    let m = mesurer(&la_choisie(), DE_JUSTESSE).expect("la 9850 se mesure");
    assert_eq!((m.issue, m.premier_contact, m.noeuds), (1, Some(98), 12_466), "graine {DE_JUSTESSE} : écrasée");
    assert_eq!(m.raideur.map(f64::to_bits), Some(3.108037989029853f64.to_bits()), "graine {DE_JUSTESSE} : sa raideur");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_descriptions_disent_ce_que_le_moteur_fait() {
    // Les morceaux d'une description se rejoignent : `" + "` disparaît.
    let code = sans_blancs(&lire_fichier("docs/colonie.js")).replace("\" + \"", "");
    let dit = |phrase: &str| assert!(code.contains(phrase), "docs/colonie.js ne dit pas « {phrase} »");

    // La scène 3 : les filaments de l'autre côté du mur (x de 18 à 32), à la fin de la scène.
    let au_dela = |graine: u64| {
        let mut c = scene("mur", graine);
        c.avancer_n(c.duree());
        (c.segments().iter().filter(|s| s.x1 >= 18.0).count(), c.segments().len())
    };
    assert_eq!((au_dela(1), au_dela(38)), ((973, 5052), (0, 3172)), "le mur, graines 1 et 38");
    dit(&format!(
        "avec la 1, {:.0} % des filaments finissent de l'autre côté ; avec la 38, aucun.",
        100.0 * 973.0 / 5052.0
    ));
    dit(
        "Une pointe qui touche le mur, ou le bord du cube, sous moins de 35 degrés le longe ; plus de face, elle s'arrête et",
    );

    // La scène 9 : le pas où la pièce touche le plafond.
    let contact = premier_contact(&mut scene("piece", 1), 100).expect("la pièce touche ses plaques");
    dit(&format!("avec la graine 1, la colonie touche le plafond au pas {contact}."));
    assert_eq!(contact, 65, "la scène 9, graine 1");
    dit("Le bord du cube est un mur : une pointe qui le touche le longe, ou s'arrête et se partage.");

    // La scène 10 : la boîte, sa nourriture, ses gouttes et le pas où elle touche ses plaques.
    let v = la_choisie();
    let Moule::Coquille { x0, y0, x1, y1, epaisseur } = v.moule else { panic!("la 9850 n'est pas une boîte creuse") };
    dit(&format!(
        "une boîte fermée et creuse de {} × {} cases, haute de {COTE}, aux parois de {epaisseur} cases.",
        x1 - x0 + 1,
        y1 - y0 + 1
    ));
    let milieu = |z: u32| v.moule.libre((x0 + x1) / 2, (y0 + y1) / 2, z);
    assert!(milieu(0) && milieu(COTE - 1) && !milieu(COTE / 2), "fermée en bas et en haut, creuse au milieu");
    dit("Le champignon pousse dans l'épaisseur des parois, pas dans le creux.");
    let nourriture = a_la_francaise(v.substrat / Variante::ordinaire().substrat, 2);
    assert_eq!(v.gouttes.len(), 2, "deux gouttes");
    dit(&format!("Chaque case y a {nourriture} fois la nourriture de l'ordinaire, et deux gouttes s'y ajoutent ;"));
    let contact = premier_contact(&mut scene("piece-9850", 1), 100).expect("la 9850 touche ses plaques");
    dit(&format!("avec la graine 1, elle touche ses deux plaques au pas {contact}."));
    assert_eq!(contact, 59, "la scène 10, graine 1");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_page_n_ecrit_aucun_des_mots_trop_forts() {
    // Le HTML sans son style, et le code sans ses lignes de commentaire.
    let html = lire_fichier("docs/colonie.html");
    let corps = &html[html.find("<body>").expect("le corps de la page")..];
    let js: Vec<String> = lire_fichier("docs/colonie.js")
        .lines()
        .filter(|ligne| !ligne.trim_start().starts_with("//"))
        .map(str::to_string)
        .collect();
    let js = sans_blancs(&js.join("\n")).replace("\" + \"", "");
    for (nom, texte) in [("colonie.html", sans_balises(corps)), ("colonie.js", js)] {
        let texte = texte.to_lowercase();
        assert!(texte.len() > 5_000, "{nom} est lu : {} octets", texte.len());
        for interdit in [
            "tient toujours",
            "garanti",
            "la meilleure",
            "la plus raide des 24 000",
            "24 000 pièces écrasées",
            "24 000 écrasées",
            "plus solide",
            "plus résistant",
        ] {
            assert!(!texte.contains(interdit), "{nom} écrit « {interdit} »");
        }
        assert_eq!(
            texte.matches("jamais").count(),
            texte.matches("jamais vues").count(),
            "{nom} : « jamais » ne s'écrit que dans « jamais vues »"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_9850_est_a_gauche_et_l_ordinaire_a_droite() {
    let html = sans_blancs(&lire_fichier("docs/colonie.html"));
    let legende =
        "<span id=\"legende-cote\" hidden>à gauche, la pièce choisie (la 9850) ; à droite, la pièce ordinaire</span>";
    assert_eq!(html.matches(legende).count(), 1, "la légende dit de quel côté est la 9850");
    let code = sans_blancs(&lire_fichier("docs/colonie.js")).replace("\" + \"", "");
    for phrase in ["À gauche, la 9850, choisie dans", "À droite, la pièce ordinaire, celle de la scène précédente."]
    {
        assert_eq!(code.matches(phrase).count(), 1, "la description de la scène 10 dit « {phrase} »");
    }

    // La comparaison : ses deux colonnes, et, ligne par ligne, la sortie de la choisie dans la première.
    let debut = html.find("<table class=\"comparaison\">").expect("la comparaison");
    let table = &html[debut..debut + html[debut..].find("</table>").expect("la fin de la comparaison")];
    let noms = [
        ("Raideur", "raideur"),
        ("soit", "si"),
        ("Nœuds tenus / poussés", "appuis"),
        ("Poutres", "poutres"),
        ("Ponts d'anastomose", "ponts"),
        ("Plus grand effort", "effort"),
    ];
    let lues = rangees(table);
    assert_eq!(lues.len(), 1 + noms.len(), "une ligne d'en-têtes, puis une par mesure");
    assert_eq!(lues[0].1, ["", "La choisie (la 9850)", "L'ordinaire"], "les colonnes de la comparaison");
    for (titre, nom) in noms {
        let rangee = format!(
            "<th scope=\"row\">{titre}</th><td><output id=\"{nom}-choisie\">—</output></td> \
             <td><output id=\"{nom}-ordinaire\">—</output></td></tr>"
        );
        assert_eq!(table.matches(&rangee).count(), 1, "la ligne « {titre} » : la choisie, puis l'ordinaire");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn les_nombres_du_bloc_ne_se_coupent_pas_au_bout_d_une_ligne() {
    // Le texte brut : ici, `sans_blancs` cacherait la différence entre une espace qui se coupe et une insécable.
    let html = lire_fichier("docs/colonie.html");
    let debut = html.find("<section class=\"bloc choix\" id=\"bloc-choix\" hidden>").expect("le bloc du choix");
    let bloc: Vec<char> = html[debut..debut + html[debut..].find("</section>").expect("sa fin")].chars().collect();
    let (mut insecables, mut i) = (0, 0);
    while i < bloc.len() {
        let suite = bloc[i..].iter().take_while(|c| c.is_whitespace()).count();
        let apres = bloc.get(i + suite).is_some_and(|c| c.is_ascii_digit() || *c == '%');
        if suite > 0 && i > 0 && bloc[i - 1].is_ascii_digit() && apres {
            let autour: String = bloc[i.saturating_sub(12)..(i + suite + 8).min(bloc.len())].iter().collect();
            assert_eq!(bloc[i..i + suite], ['\u{a0}'], "un nombre peut se couper dans {autour:?}");
            insecables += 1;
        }
        i += suite.max(1);
    }
    assert!(insecables >= 15, "{insecables} nombres à plusieurs groupes, ou en %");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn l_attente_annoncee_est_celle_qu_on_a_mesuree() {
    // Les durées sont mesurées dans un vrai navigateur, à la main : `MODELE.md` les écrit, la page arrondit la plus
    // courte, et la plus longue au-dessus.
    let modele = sans_blancs(&lire_fichier("MODELE.md"));
    let debut = "« Écraser les deux » a pris de ";
    assert_eq!(modele.matches(debut).count(), 1, "MODELE.md dit les durées mesurées, une fois");
    let suite = &modele[modele.find(debut).expect("les durées") + debut.len()..];
    let mots: Vec<&str> = suite.split(' ').take(4).collect();
    let duree = |mot: &str| mot.replace(',', ".").parse::<f64>().unwrap_or_else(|e| panic!("« {mot} » : {e}"));
    let (courte, longue) = (duree(mots[0]), duree(mots[2]));
    assert!(mots[1] == "à" && mots[3].starts_with('s') && courte < longue, "de … à … s : {mots:?}");
    let phrase = format!(
        "Il faut {courte:.0} à {:.0} secondes sur le PC des essais, avec Edge ; un téléphone peut être plus lent.",
        longue.ceil()
    );
    let html = sans_blancs(&lire_fichier("docs/colonie.html"));
    assert_eq!(html.matches(&phrase).count(), 1, "la page dit « {phrase} »");
    assert!(phrase.contains("4 à 7 secondes"), "ce que les mesures donnent aujourd'hui : {phrase}");
}

/// Vrai si Node est là ; sur une machine de la CI, il doit l'être.
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn la_page_ouverte_par_ses_liens_dit_l_echec_et_la_justesse() {
    // Les deux liens du bloc, dans leur ordre, puis la scène 9 : la graine 1, et une graine où la pièce ne tient pas.
    let bloc = bloc_du_choix();
    let mut adresses: Vec<String> = bloc
        .split("href=\"colonie.html")
        .skip(1)
        .map(|suite| suite[..suite.find('"').expect("la fin du lien")].replace("&amp;", "&"))
        .collect();
    adresses.push("?scene=9&pas=100".to_string());
    adresses.push("?scene=9&pas=100&graine=5014372".to_string());

    let attendu = lire_fichier("tests/etape_36/page-attendue.txt");
    assert!(!attendu.contains('\r'), "tests/etape_36/page-attendue.txt contient un retour chariot");
    let titres: Vec<&str> = attendu.lines().filter_map(|ligne| ligne.strip_prefix("# ")).collect();
    assert_eq!(titres, adresses, "les adresses de tests/etape_36/page-attendue.txt");
    // Avant Node : ce que la page doit afficher de ces quatre colonies.
    for ligne in [
        "etat=Avec la graine 5032440, la pièce choisie ne touche pas ses deux plaques à la fin de la scène : elle ne tient pas, sa raideur est nulle. [etat] bouton éteint",
        "choisie=3,11 µN par case | 0,444 N/m | 3 898 / 9 | 13 974 (12 466 nœuds) | 1 502 | 1,49 µN",
        "etat=Avec la graine 5014372, la colonie ne touche pas le plafond à la fin de la scène : elle ne tient pas, sa raideur est nulle. [etat] bouton éteint",
        "piece=28,3 µN par case |  soit 4,04 N/m | 3 861 / 2 995 | 42 629 (37 799 nœuds) | 4 759 | 2,62 µN |  Son point est celui de la graine 1 du nuage, au bit près.",
    ] {
        assert!(attendu.lines().any(|l| l == ligne), "tests/etape_36/page-attendue.txt n'a pas la ligne « {ligne} »");
    }
    // Ce que la page dessine : la 9850 à gauche, l'ordinaire à droite, chacune avec ses filaments, comptés ici.
    for (adresse, graine) in adresses.iter().zip([EN_ECHEC, DE_JUSTESSE]) {
        let filaments = |v: &Variante| {
            let mut c = colonie(v, graine).expect("la colonie naît");
            c.avancer_n(c.duree());
            c.segments().len()
        };
        let (a_gauche, a_droite) = (filaments(&la_choisie()), filaments(&Variante::ordinaire()));
        let ligne = format!("cubes=à gauche {a_gauche} filaments, à droite {a_droite} filaments");
        let page = attendu.split("# ").find(|page| page.starts_with(&format!("{adresse}\n"))).expect("cette adresse");
        assert!(page.lines().any(|l| l == ligne), "à « {adresse} », page-attendue.txt n'a pas la ligne « {ligne} »");
    }

    if !node_est_la() {
        return;
    }
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut obtenu = String::new();
    for adresse in &adresses {
        let sortie = Command::new("node")
            .arg(racine.join("tests/etape_36/page-wasm.mjs"))
            .arg(racine.join("docs"))
            .arg(adresse)
            .output()
            .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        assert!(sortie.status.success(), "la page à « {adresse} » : {erreur}");
        obtenu.push_str(&format!("# {adresse}\n"));
        obtenu.push_str(&String::from_utf8(sortie.stdout).expect("de l'UTF-8"));
    }
    for (rang, (o, a)) in obtenu.lines().zip(attendu.lines()).enumerate() {
        assert_eq!(o, a, "la ligne {} de tests/etape_36/page-attendue.txt", rang + 1);
    }
    assert_eq!(obtenu, attendu, "ce que la page affiche");
}
