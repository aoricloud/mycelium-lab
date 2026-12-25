//! Étape 31 : le pont de la pièce écrasée (`src/vitrine_colonie3d.rs`) rend les nombres de l'essai au bit près.
//!
//! Le fichier tient en quatre tests :
//!
//! 1. `le_pont_rend_les_nombres_de_l_essai_au_bit_pres` : la suite commune S, jouée par les fonctions du pont, égale
//!    celle que le côté natif recalcule sans `vitrine_colonie3d` (mêmes lectures, mêmes essais, même nuage), ligne à
//!    ligne puis en entier ; puis les nombres figés de la graine 1 (états, essais, premier contact au pas 65).
//! 2. `chaque_issue_a_son_code_et_l_essai_ses_choix` : les six codes d'issue, `termes_d_issue`, et les deux choix de
//!    l'essai (`EPAISSEUR`, `DELTA`) sur deux hyphes verticaux faits à la main.
//! 3. `le_premier_contact_des_quarante_graines` : le premier pas où les bouts des filaments touchent les deux plaques,
//!    pour les graines 1 à 40, et une graine avec laquelle ils ne les touchent pas.
//! 4. `toucher_les_deux_plaques_annonce_l_essai` : `touchees == 3` si et seulement si l'essai a des nœuds tenus et des
//!    nœuds poussés, et le code d'issue qui s'ensuit.
//!
//! La scène est lue **sur le disque** (`scenarios/colonie-piece.txt`), jamais par `include_str!`. Les `f64` ne
//! s'emploient que par `+`, `-`, `*`, `/`, `abs`, `max`, `floor`, `round`, `to_bits`, `to_le_bytes`, `from_bits` et les
//! comparaisons (et `total_cmp`, pour le tri que demande la médiane). La suite S écrit les `f64` au bit près : les seize
//! chiffres hexadécimaux minuscules de `to_bits`, `NaN` valant `7ff8000000000000`.

#![allow(clippy::type_complexity)]

use std::path::Path;
use std::sync::Mutex;

use mycelium_lab::colonie3d::{Colonie3d, ScenarioColonie3d, Segment3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{
    Ecrasement, ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser, elaguer, en_newtons_par_metre, extraire, pousser,
};
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::nuage::ajuster;
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::vitrine_colonie3d::{
    DELTA, EPAISSEUR, ISSUE_AUCUNE, ISSUE_MECANISME, ISSUE_NE_TRAVERSE_PAS, ISSUE_REFUS, ISSUE_TRAVERSE,
    ISSUE_TROP_GRANDE, code_d_issue, mycelium_colonie_avancer, mycelium_colonie_choisir, mycelium_colonie_demarrer,
    mycelium_colonie_densite, mycelium_colonie_dimension, mycelium_colonie_duree, mycelium_colonie_ecraser,
    mycelium_colonie_empreinte_mot, mycelium_colonie_issue, mycelium_colonie_nb_segments, mycelium_colonie_piece_bout,
    mycelium_colonie_piece_delta, mycelium_colonie_piece_deplacement, mycelium_colonie_piece_effort,
    mycelium_colonie_piece_effort_max, mycelium_colonie_piece_epaisseur, mycelium_colonie_piece_noeud,
    mycelium_colonie_piece_noeuds, mycelium_colonie_piece_plaque, mycelium_colonie_piece_ponts,
    mycelium_colonie_piece_pousses, mycelium_colonie_piece_poutres, mycelium_colonie_piece_tenus,
    mycelium_colonie_piece_termes, mycelium_colonie_plaques_touchees, mycelium_colonie_raideur,
    mycelium_colonie_raideur_newtons_par_metre, mycelium_colonie_temps, mycelium_nuage_colonies, mycelium_nuage_droite,
    mycelium_nuage_ecartee, mycelium_nuage_ecartees, mycelium_nuage_facteur_des_ponts, mycelium_nuage_point,
    mycelium_nuage_points, termes_d_issue,
};

/// Le verrou du fichier : un seul test touche l'état global du pont, et il le tient.
static VERROU: Mutex<()> = Mutex::new(());

/// La raideur de la pièce de la graine 1, au pas 100, en µN par case : le point de la graine 1 de
/// `references/nuage-piece.txt`, figé au bit.
const RAIDEUR_DE_LA_PIECE: f64 = 28.25272448279334;

/// L'effort normal le plus grand de la pièce de la graine 1, au pas 100.
const EFFORT_MAX_DE_LA_PIECE: f64 = 2.6185959600039874;

/// La cinquième ligne de la suite S : au pas 101 l'essai se refait (code 1), `choisir` ne le touche pas (issue 1),
/// `demarrer` l'oublie (issue 0, aucun nœud, raideur `NaN`).
const OUBLI: &str = "oubli=1,1,0,0,7ff8000000000000";

/// Le texte d'un fichier du dépôt, lu sur le disque.
fn lire(dossier: &str, nom: &str) -> String {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join(dossier).join(nom);
    std::fs::read_to_string(&chemin).unwrap_or_else(|erreur| panic!("{} : {erreur}", chemin.display()))
}

/// Les seize chiffres hexadécimaux minuscules des bits d'un `f64`.
fn bits(valeur: f64) -> String {
    format!("{:016x}", valeur.to_bits())
}

/// Le `f64` dont le texte est l'écriture hexadécimale des bits.
fn de_bits(texte: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(texte, 16).unwrap_or_else(|erreur| panic!("{texte} : {erreur}")))
}

/// Une ligne `nom=valeurs`, valeurs séparées par des virgules.
fn ligne(nom: &str, valeurs: &[String]) -> String {
    let mut texte = String::with_capacity(nom.len() + 1 + 16 * valeurs.len());
    texte.push_str(nom);
    texte.push('=');
    texte.push_str(&valeurs.join(","));
    texte
}

/// Les valeurs d'une ligne de la suite, par son nom.
fn valeurs_de(suite: &[String], nom: &str) -> Vec<String> {
    let prefixe = format!("{nom}=");
    let trouvee = suite
        .iter()
        .find(|ligne| ligne.starts_with(&prefixe))
        .unwrap_or_else(|| panic!("la ligne « {nom} » manque à la suite"));
    trouvee[prefixe.len()..].split(',').map(str::to_string).collect()
}

/// Un `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse (la règle du pont).
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Le code d'issue d'un essai, calculé ici comme le contrat du pont le dit (sans `code_d_issue`).
fn code_natif(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) if essai.poussee.solution.is_some() => 1,
        Ok(_) => 2,
        Err(ErreurReseau3d::Mecanisme) => 3,
        Err(ErreurReseau3d::TropGrand { .. }) => 4,
        Err(ErreurReseau3d::DonneeInvalide(_)) => 5,
    }
}

/// La taille du calcul d'un essai, calculée ici comme le contrat du pont le dit.
fn termes_natif(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(0, |solution| en_u32(solution.statistiques.termes_de_l)),
        Err(ErreurReseau3d::TropGrand { termes_de_l }) => en_u32(*termes_de_l),
        Err(_) => 0,
    }
}

/// Les plaques que les bouts des filaments d'une colonie atteignent : 1 bas, 2 haut, 3 les deux, 0 aucune.
fn plaques_touchees_de(colonie: &Colonie3d) -> u32 {
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: 1 };
    if plaques.verifier().is_err() {
        return 0;
    }
    let mut touchees = 0;
    for segment in colonie.segments() {
        for z in [segment.z0, segment.z1] {
            touchees |= match plaques.plaque(z) {
                Plaque::Bas => 1,
                Plaque::Haut => 2,
                Plaque::Aucune => 0,
            };
        }
        if touchees == 3 {
            break;
        }
    }
    touchees
}

/// La scène de la pièce, lue sur le disque.
fn scenario_de_la_piece() -> ScenarioColonie3d {
    lire_scenario_colonie3d(&lire("scenarios", "colonie-piece.txt")).expect("la scène de la pièce se lit")
}

// ---------------------------------------------------------------------------------------------------------------------
// Le côté natif : la même suite, sans `vitrine_colonie3d`.
// ---------------------------------------------------------------------------------------------------------------------

/// L'état du pont, refait ici : la colonie en cours, la scène du prochain démarrage et l'essai gardé.
struct Pont {
    colonie: Option<Colonie3d>,
    choix: usize,
    piece: Option<Result<Ecrasement, ErreurReseau3d>>,
}

impl Pont {
    fn nouveau() -> Pont {
        Pont { colonie: None, choix: 0, piece: None }
    }

    /// La scène que construira le prochain démarrage : la 9 est celle de la pièce.
    fn choisir(&mut self, numero: u32) -> u32 {
        if (numero as usize) < 11 {
            self.choix = numero as usize;
            1
        } else {
            0
        }
    }

    /// Construit la colonie de la scène 9 (la pièce) avec la graine donnée, au temps 0.
    fn demarrer(&mut self, graine: u32) {
        assert_eq!(self.choix, 9, "la suite ne démarre que la scène de la pièce");
        let scenario = scenario_de_la_piece();
        let colonie = Colonie3d::nouvelle(&scenario, u64::from(graine)).expect("la colonie de la pièce naît");
        self.colonie = Some(colonie);
        self.piece = None;
    }

    fn avancer(&mut self, n: u32) {
        let Pont { colonie, piece, .. } = self;
        let Some(colonie) = colonie.as_mut() else {
            return;
        };
        if n > 0 {
            *piece = None;
        }
        colonie.avancer_n(n);
    }

    fn ecraser(&mut self) -> u32 {
        self.piece = None;
        let resultat = match self.colonie.as_ref() {
            None => return 0,
            Some(colonie) => ecraser(colonie, HYPHE, 1, 1.0),
        };
        let code = code_natif(&resultat);
        self.piece = Some(resultat);
        code
    }

    fn essai(&self) -> Option<&Ecrasement> {
        self.piece.as_ref().and_then(|resultat| resultat.as_ref().ok())
    }

    fn issue(&self) -> u32 {
        self.piece.as_ref().map_or(0, code_natif)
    }

    fn raideur(&self) -> f64 {
        self.essai().map_or(f64::NAN, |essai| essai.poussee.raideur)
    }

    fn newtons(&self) -> f64 {
        self.essai().map_or(f64::NAN, |essai| en_newtons_par_metre(essai.poussee.raideur))
    }

    fn piece_noeuds(&self) -> u32 {
        self.essai().map_or(0, |essai| en_u32(essai.graphe.noeuds.len()))
    }

    fn piece_poutres(&self) -> u32 {
        self.essai().map_or(0, |essai| en_u32(essai.graphe.poutres.len()))
    }

    fn piece_noeud(&self, i: u32, k: u32) -> f64 {
        let Some(noeud) = self.essai().and_then(|essai| essai.graphe.noeuds.get(i as usize)) else {
            return f64::NAN;
        };
        match k {
            0 => noeud.x,
            1 => noeud.y,
            2 => noeud.z,
            _ => f64::NAN,
        }
    }

    fn piece_plaque(&self, i: u32) -> u32 {
        match self.essai().and_then(|essai| essai.graphe.plaques.get(i as usize)) {
            Some(Plaque::Aucune) => 0,
            Some(Plaque::Bas) => 1,
            Some(Plaque::Haut) => 2,
            None => u32::MAX,
        }
    }

    fn piece_deplacement(&self, i: u32, k: u32) -> f64 {
        let Some(essai) = self.essai() else {
            return f64::NAN;
        };
        let (Some(solution), true, true) =
            (essai.poussee.solution.as_ref(), (i as usize) < essai.graphe.noeuds.len(), k < 6)
        else {
            return f64::NAN;
        };
        solution.deplacements.get(6 * i as usize + k as usize).copied().unwrap_or(f64::NAN)
    }

    fn piece_bout(&self, i: u32, k: u32) -> u32 {
        let Some(poutre) = self.essai().and_then(|essai| essai.graphe.poutres.get(i as usize)) else {
            return u32::MAX;
        };
        match k {
            0 => en_u32(poutre.a),
            1 => en_u32(poutre.b),
            _ => u32::MAX,
        }
    }

    fn piece_effort(&self, i: u32) -> f64 {
        self.essai()
            .and_then(|essai| essai.poussee.solution.as_ref())
            .and_then(|solution| solution.efforts.get(i as usize))
            .map_or(f64::NAN, |efforts| efforts.normal)
    }

    fn piece_effort_max(&self) -> f64 {
        let Some(solution) = self.essai().and_then(|essai| essai.poussee.solution.as_ref()) else {
            return f64::NAN;
        };
        solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
    }

    fn piece_tenus(&self) -> u32 {
        self.essai().map_or(0, |essai| en_u32(essai.poussee.tenus))
    }

    fn piece_pousses(&self) -> u32 {
        self.essai().map_or(0, |essai| en_u32(essai.poussee.pousses))
    }

    fn piece_ponts(&self) -> u32 {
        self.essai().map_or(0, |essai| en_u32(essai.graphe.ponts()))
    }

    fn termes(&self) -> u32 {
        self.piece.as_ref().map_or(0, termes_natif)
    }

    fn densite(&self) -> f64 {
        self.colonie
            .as_ref()
            .map_or(f64::NAN, |colonie| Cavite3d::de(colonie).densite(colonie.segments()).unwrap_or(f64::NAN))
    }

    fn plaques_touchees(&self) -> u32 {
        self.colonie.as_ref().map_or(0, plaques_touchees_de)
    }

    /// Les seize lectures de la suite `avant`, `ecraser` excepté.
    fn lectures(&self) -> Vec<String> {
        vec![
            self.issue().to_string(),
            bits(self.raideur()),
            bits(self.newtons()),
            self.piece_noeuds().to_string(),
            self.piece_poutres().to_string(),
            self.piece_plaque(0).to_string(),
            self.piece_bout(0, 0).to_string(),
            bits(self.piece_deplacement(0, 0)),
            bits(self.piece_effort(0)),
            bits(self.piece_effort_max()),
            self.piece_tenus().to_string(),
            self.piece_pousses().to_string(),
            self.piece_ponts().to_string(),
            self.termes().to_string(),
            bits(self.densite()),
            self.plaques_touchees().to_string(),
        ]
    }

    fn etat_line(&self, nom: &str) -> String {
        let colonie = self.colonie.as_ref().expect("la colonie est démarrée");
        let valeurs = vec![
            colonie.temps().to_string(),
            colonie.duree().to_string(),
            colonie.scenario().largeur.to_string(),
            colonie.scenario().hauteur.to_string(),
            colonie.scenario().profondeur.to_string(),
            (colonie.segments().len() as u32).to_string(),
            self.plaques_touchees().to_string(),
            bits(self.densite()),
            colonie.empreinte(),
        ];
        ligne(nom, &valeurs)
    }

    fn essai_line(&mut self, nom: &str) -> String {
        let code = self.ecraser();
        let valeurs = vec![
            code.to_string(),
            self.issue().to_string(),
            bits(self.raideur()),
            bits(self.newtons()),
            self.piece_noeuds().to_string(),
            self.piece_poutres().to_string(),
            self.piece_tenus().to_string(),
            self.piece_pousses().to_string(),
            self.piece_ponts().to_string(),
            self.termes().to_string(),
            bits(self.piece_effort_max()),
            "1".to_string(),
            bits(1.0),
            self.noeuds_sha(),
            self.poutres_sha(),
        ];
        ligne(nom, &valeurs)
    }

    fn bords_line(&self, nom: &str) -> String {
        let n = self.piece_noeuds();
        let p = self.piece_poutres();
        let valeurs = vec![
            bits(self.piece_noeud(n, 0)),
            bits(self.piece_noeud(0, 3)),
            self.piece_plaque(n).to_string(),
            bits(self.piece_deplacement(n, 0)),
            bits(self.piece_deplacement(0, 6)),
            self.piece_bout(p, 0).to_string(),
            self.piece_bout(0, 2).to_string(),
            bits(self.piece_effort(p)),
        ];
        ligne(nom, &valeurs)
    }

    /// SHA-256 des nœuds du réseau élagué : `x, y, z` (`f64` petit-boutistes), la plaque (`u32`), les six
    /// déplacements (`f64` ; `NaN` sans solution).
    fn noeuds_sha(&self) -> String {
        let mut octets = Vec::new();
        if let Some(essai) = self.essai() {
            let solution = essai.poussee.solution.as_ref();
            for (i, noeud) in essai.graphe.noeuds.iter().enumerate() {
                for valeur in [noeud.x, noeud.y, noeud.z] {
                    octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
                }
                let plaque = match essai.graphe.plaques.get(i) {
                    Some(Plaque::Bas) => 1_u32,
                    Some(Plaque::Haut) => 2,
                    _ => 0,
                };
                octets.extend_from_slice(&plaque.to_le_bytes());
                for k in 0..6 {
                    let deplacement =
                        solution.and_then(|solution| solution.deplacements.get(6 * i + k)).copied().unwrap_or(f64::NAN);
                    octets.extend_from_slice(&deplacement.to_bits().to_le_bytes());
                }
            }
        }
        sha256_hex(&octets)
    }

    /// SHA-256 des poutres du réseau élagué : `a`, `b` (`u32`) et l'effort normal (`f64` ; `NaN` sans solution).
    fn poutres_sha(&self) -> String {
        let mut octets = Vec::new();
        if let Some(essai) = self.essai() {
            let solution = essai.poussee.solution.as_ref();
            for (i, poutre) in essai.graphe.poutres.iter().enumerate() {
                octets.extend_from_slice(&en_u32(poutre.a).to_le_bytes());
                octets.extend_from_slice(&en_u32(poutre.b).to_le_bytes());
                let effort = solution.and_then(|solution| solution.efforts.get(i)).map_or(f64::NAN, |e| e.normal);
                octets.extend_from_slice(&effort.to_bits().to_le_bytes());
            }
        }
        sha256_hex(&octets)
    }
}

/// Un point du nuage, tel que la ligne `point` le donne.
struct PointTexte {
    graine: u64,
    pas: u32,
    densite: f64,
    raideur: f64,
    noeuds: usize,
    sans_ponts: f64,
}

/// Une colonie écartée du nuage, telle que la ligne `ecartee` la donne.
struct EcarteeTexte {
    graine: u64,
    pas: u32,
    issue: u32,
}

/// Lit `references/nuage-piece.txt` sur le disque (un lecteur écrit ici, pas celui du pont).
fn lire_nuage_natif() -> (Vec<PointTexte>, Vec<EcarteeTexte>) {
    let texte = lire("references", "nuage-piece.txt");
    let mut points = Vec::new();
    let mut ecartees = Vec::new();
    for brute in texte.lines() {
        let ligne = brute.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let champs: Vec<&str> = ligne.split_whitespace().collect();
        match champs.as_slice() {
            ["point", graine, pas, densite, raideur, noeuds, sans_ponts] => points.push(PointTexte {
                graine: graine.parse().unwrap_or_else(|erreur| panic!("{graine} : {erreur}")),
                pas: pas.parse().unwrap_or_else(|erreur| panic!("{pas} : {erreur}")),
                densite: densite.parse().unwrap_or_else(|erreur| panic!("{densite} : {erreur}")),
                raideur: raideur.parse().unwrap_or_else(|erreur| panic!("{raideur} : {erreur}")),
                noeuds: noeuds.parse().unwrap_or_else(|erreur| panic!("{noeuds} : {erreur}")),
                sans_ponts: if *sans_ponts == "-" {
                    f64::NAN
                } else {
                    sans_ponts.parse().unwrap_or_else(|erreur| panic!("{sans_ponts} : {erreur}"))
                },
            }),
            ["ecartee", graine, pas, issue] => ecartees.push(EcarteeTexte {
                graine: graine.parse().unwrap_or_else(|erreur| panic!("{graine} : {erreur}")),
                pas: pas.parse().unwrap_or_else(|erreur| panic!("{pas} : {erreur}")),
                issue: issue.parse().unwrap_or_else(|erreur| panic!("{issue} : {erreur}")),
            }),
            _ => panic!("ligne du nuage illisible : « {ligne} »"),
        }
    }
    // Depuis l'étape 36, aucune des quarante colonies n'est écartée : c'est leur nombre qui dit que le fichier est lu.
    assert!(!points.is_empty(), "le nuage lu n'a aucun point");
    assert_eq!(points.len() + ecartees.len(), 40, "le nuage lu n'a pas ses quarante colonies");
    (points, ecartees)
}

/// La médiane des rapports `raideur / sans_ponts` des points, triés par `total_cmp`.
fn facteur_des_ponts(points: &[PointTexte]) -> f64 {
    let mut rapports: Vec<f64> = points
        .iter()
        .filter(|point| point.sans_ponts > 0.0 && point.sans_ponts < f64::INFINITY)
        .map(|point| point.raideur / point.sans_ponts)
        .collect();
    rapports.sort_by(f64::total_cmp);
    match rapports.len() {
        0 => f64::NAN,
        n if n % 2 == 1 => rapports[n / 2],
        n => (rapports[n / 2 - 1] + rapports[n / 2]) / 2.0,
    }
}

/// Les quatre lignes du nuage, calculées ici : `nuage`, `nuage_points`, `nuage_ecartees`, `nuage_bords`.
fn lignes_du_nuage_natif() -> Vec<String> {
    let (points, ecartees) = lire_nuage_natif();
    let paires: Vec<(f64, f64)> = points.iter().map(|point| (point.densite, point.raideur)).collect();
    let droite = ajuster(&paires).expect("le nuage de la pièce s'ajuste");
    let nuage = ligne(
        "nuage",
        &[
            (points.len() + ecartees.len()).to_string(),
            points.len().to_string(),
            ecartees.len().to_string(),
            bits(droite.pente),
            bits(droite.ordonnee),
            bits(droite.r2),
            bits(droite.points as f64),
            bits(facteur_des_ponts(&points)),
        ],
    );
    let mut octets = Vec::new();
    for point in &points {
        for valeur in [
            point.graine as f64,
            f64::from(point.pas),
            point.densite,
            point.raideur,
            point.noeuds as f64,
            point.sans_ponts,
        ] {
            octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
        }
    }
    let nuage_points = ligne("nuage_points", &[sha256_hex(&octets)]);
    let mut octets = Vec::new();
    for ecartee in &ecartees {
        for valeur in [ecartee.graine as f64, f64::from(ecartee.pas), f64::from(ecartee.issue)] {
            octets.extend_from_slice(&valeur.to_bits().to_le_bytes());
        }
    }
    let nuage_ecartees = ligne("nuage_ecartees", &[sha256_hex(&octets)]);
    let nuage_bords =
        ligne("nuage_bords", &[bits(f64::NAN), bits(f64::NAN), bits(f64::NAN), bits(f64::NAN), bits(f64::NAN)]);
    vec![nuage, nuage_points, nuage_ecartees, nuage_bords]
}

/// La suite S, calculée sans le pont.
fn suite_native() -> Vec<String> {
    let mut suite = Vec::new();
    let mut pont = Pont::nouveau();
    let lectures = pont.lectures();
    let code = pont.ecraser();
    let mut avant = lectures.clone();
    avant.push(code.to_string());
    suite.push(ligne("avant", &avant));
    let c1 = pont.choisir(11);
    let apres_11 = pont.lectures();
    let c2 = pont.choisir(u32::MAX);
    let apres_max = pont.lectures();
    assert_eq!(apres_11, lectures, "choisir(11) a changé une des seize lectures");
    assert_eq!(apres_max, lectures, "choisir(u32::MAX) a changé une des seize lectures");
    let c3 = pont.choisir(9);
    suite.push(ligne("choix", &[c1.to_string(), c2.to_string(), c3.to_string()]));
    pont.demarrer(1);
    suite.push(pont.etat_line("etat_0"));
    pont.avancer(10);
    suite.push(pont.etat_line("etat_10"));
    suite.push(pont.essai_line("essai_10"));
    suite.push(pont.bords_line("bords_10"));
    pont.avancer(54);
    suite.push(pont.etat_line("etat_64"));
    pont.avancer(1);
    suite.push(pont.etat_line("etat_65"));
    pont.avancer(35);
    suite.push(pont.etat_line("etat_100"));
    suite.push(pont.essai_line("essai_100"));
    suite.push(pont.bords_line("bords_100"));
    pont.avancer(0);
    let garde_0 = pont.issue();
    pont.avancer(1);
    let garde_1 = pont.issue();
    let garde_2 = bits(pont.raideur());
    suite.push(ligne("garde", &[garde_0.to_string(), garde_1.to_string(), garde_2]));
    let oubli_0 = pont.ecraser();
    pont.choisir(9);
    let oubli_1 = pont.issue();
    pont.demarrer(1);
    let oubli_2 = pont.issue();
    let oubli_3 = pont.piece_noeuds();
    let oubli_4 = bits(pont.raideur());
    suite.push(ligne(
        "oubli",
        &[oubli_0.to_string(), oubli_1.to_string(), oubli_2.to_string(), oubli_3.to_string(), oubli_4],
    ));
    suite.extend(lignes_du_nuage_natif());
    suite
}

// ---------------------------------------------------------------------------------------------------------------------
// Le côté du pont : la même suite, par les fonctions de `vitrine_colonie3d`.
// ---------------------------------------------------------------------------------------------------------------------

/// L'empreinte de la colonie en cours, ses huit mots mis bout à bout.
fn empreinte_du_pont() -> String {
    let mut empreinte = String::with_capacity(64);
    for i in 0..8 {
        empreinte.push_str(&format!("{:08x}", mycelium_colonie_empreinte_mot(i)));
    }
    empreinte
}

/// Les seize lectures de la suite `avant`, `ecraser` excepté, par les fonctions du pont.
fn lectures_du_pont() -> Vec<String> {
    vec![
        mycelium_colonie_issue().to_string(),
        bits(mycelium_colonie_raideur()),
        bits(mycelium_colonie_raideur_newtons_par_metre()),
        mycelium_colonie_piece_noeuds().to_string(),
        mycelium_colonie_piece_poutres().to_string(),
        mycelium_colonie_piece_plaque(0).to_string(),
        mycelium_colonie_piece_bout(0, 0).to_string(),
        bits(mycelium_colonie_piece_deplacement(0, 0)),
        bits(mycelium_colonie_piece_effort(0)),
        bits(mycelium_colonie_piece_effort_max()),
        mycelium_colonie_piece_tenus().to_string(),
        mycelium_colonie_piece_pousses().to_string(),
        mycelium_colonie_piece_ponts().to_string(),
        mycelium_colonie_piece_termes().to_string(),
        bits(mycelium_colonie_densite()),
        mycelium_colonie_plaques_touchees().to_string(),
    ]
}

/// La ligne d'état d'un instant, par les fonctions du pont.
fn etat_du_pont(nom: &str) -> String {
    let valeurs = vec![
        mycelium_colonie_temps().to_string(),
        mycelium_colonie_duree().to_string(),
        mycelium_colonie_dimension(0).to_string(),
        mycelium_colonie_dimension(1).to_string(),
        mycelium_colonie_dimension(2).to_string(),
        mycelium_colonie_nb_segments().to_string(),
        mycelium_colonie_plaques_touchees().to_string(),
        bits(mycelium_colonie_densite()),
        empreinte_du_pont(),
    ];
    ligne(nom, &valeurs)
}

/// SHA-256 des nœuds de l'essai gardé, lu nœud par nœud par les fonctions du pont.
fn noeuds_sha_du_pont() -> String {
    let mut octets = Vec::new();
    for i in 0..mycelium_colonie_piece_noeuds() {
        for k in 0..3 {
            octets.extend_from_slice(&mycelium_colonie_piece_noeud(i, k).to_bits().to_le_bytes());
        }
        octets.extend_from_slice(&mycelium_colonie_piece_plaque(i).to_le_bytes());
        for k in 0..6 {
            octets.extend_from_slice(&mycelium_colonie_piece_deplacement(i, k).to_bits().to_le_bytes());
        }
    }
    sha256_hex(&octets)
}

/// SHA-256 des poutres de l'essai gardé, lue poutre par poutre par les fonctions du pont.
fn poutres_sha_du_pont() -> String {
    let mut octets = Vec::new();
    for i in 0..mycelium_colonie_piece_poutres() {
        octets.extend_from_slice(&mycelium_colonie_piece_bout(i, 0).to_le_bytes());
        octets.extend_from_slice(&mycelium_colonie_piece_bout(i, 1).to_le_bytes());
        octets.extend_from_slice(&mycelium_colonie_piece_effort(i).to_bits().to_le_bytes());
    }
    sha256_hex(&octets)
}

/// La ligne d'un essai, par les fonctions du pont ; `ecraser` est appelé d'abord.
fn essai_du_pont(nom: &str) -> String {
    let code = mycelium_colonie_ecraser();
    let valeurs = vec![
        code.to_string(),
        mycelium_colonie_issue().to_string(),
        bits(mycelium_colonie_raideur()),
        bits(mycelium_colonie_raideur_newtons_par_metre()),
        mycelium_colonie_piece_noeuds().to_string(),
        mycelium_colonie_piece_poutres().to_string(),
        mycelium_colonie_piece_tenus().to_string(),
        mycelium_colonie_piece_pousses().to_string(),
        mycelium_colonie_piece_ponts().to_string(),
        mycelium_colonie_piece_termes().to_string(),
        bits(mycelium_colonie_piece_effort_max()),
        mycelium_colonie_piece_epaisseur().to_string(),
        bits(mycelium_colonie_piece_delta()),
        noeuds_sha_du_pont(),
        poutres_sha_du_pont(),
    ];
    ligne(nom, &valeurs)
}

/// La ligne des bords de l'essai gardé, par les fonctions du pont.
fn bords_du_pont(nom: &str) -> String {
    let n = mycelium_colonie_piece_noeuds();
    let p = mycelium_colonie_piece_poutres();
    let valeurs = vec![
        bits(mycelium_colonie_piece_noeud(n, 0)),
        bits(mycelium_colonie_piece_noeud(0, 3)),
        mycelium_colonie_piece_plaque(n).to_string(),
        bits(mycelium_colonie_piece_deplacement(n, 0)),
        bits(mycelium_colonie_piece_deplacement(0, 6)),
        mycelium_colonie_piece_bout(p, 0).to_string(),
        mycelium_colonie_piece_bout(0, 2).to_string(),
        bits(mycelium_colonie_piece_effort(p)),
    ];
    ligne(nom, &valeurs)
}

/// Les quatre lignes du nuage, par les fonctions du pont.
fn lignes_du_nuage_du_pont() -> Vec<String> {
    let muage = ligne(
        "nuage",
        &[
            mycelium_nuage_colonies().to_string(),
            mycelium_nuage_points().to_string(),
            mycelium_nuage_ecartees().to_string(),
            bits(mycelium_nuage_droite(0)),
            bits(mycelium_nuage_droite(1)),
            bits(mycelium_nuage_droite(2)),
            bits(mycelium_nuage_droite(3)),
            bits(mycelium_nuage_facteur_des_ponts()),
        ],
    );
    let mut octets = Vec::new();
    for i in 0..mycelium_nuage_points() {
        for k in 0..6 {
            octets.extend_from_slice(&mycelium_nuage_point(i, k).to_bits().to_le_bytes());
        }
    }
    let nuage_points = ligne("nuage_points", &[sha256_hex(&octets)]);
    let mut octets = Vec::new();
    for i in 0..mycelium_nuage_ecartees() {
        for k in 0..3 {
            octets.extend_from_slice(&mycelium_nuage_ecartee(i, k).to_bits().to_le_bytes());
        }
    }
    let nuage_ecartees = ligne("nuage_ecartees", &[sha256_hex(&octets)]);
    let nuage_bords = ligne(
        "nuage_bords",
        &[
            bits(mycelium_nuage_point(mycelium_nuage_points(), 0)),
            bits(mycelium_nuage_point(0, 6)),
            bits(mycelium_nuage_ecartee(mycelium_nuage_ecartees(), 0)),
            bits(mycelium_nuage_ecartee(0, 3)),
            bits(mycelium_nuage_droite(4)),
        ],
    );
    vec![muage, nuage_points, nuage_ecartees, nuage_bords]
}

/// La suite S, jouée par les fonctions du pont.
fn suite_du_pont() -> Vec<String> {
    let mut suite = Vec::new();
    let lectures = lectures_du_pont();
    let code = mycelium_colonie_ecraser();
    let mut avant = lectures.clone();
    avant.push(code.to_string());
    suite.push(ligne("avant", &avant));
    let c1 = mycelium_colonie_choisir(11);
    let apres_11 = lectures_du_pont();
    let c2 = mycelium_colonie_choisir(u32::MAX);
    let apres_max = lectures_du_pont();
    assert_eq!(apres_11, lectures, "choisir(11) a changé une des seize lectures");
    assert_eq!(apres_max, lectures, "choisir(u32::MAX) a changé une des seize lectures");
    let c3 = mycelium_colonie_choisir(9);
    suite.push(ligne("choix", &[c1.to_string(), c2.to_string(), c3.to_string()]));
    mycelium_colonie_demarrer(1);
    suite.push(etat_du_pont("etat_0"));
    mycelium_colonie_avancer(10);
    suite.push(etat_du_pont("etat_10"));
    suite.push(essai_du_pont("essai_10"));
    suite.push(bords_du_pont("bords_10"));
    mycelium_colonie_avancer(54);
    suite.push(etat_du_pont("etat_64"));
    mycelium_colonie_avancer(1);
    suite.push(etat_du_pont("etat_65"));
    mycelium_colonie_avancer(35);
    suite.push(etat_du_pont("etat_100"));
    suite.push(essai_du_pont("essai_100"));
    suite.push(bords_du_pont("bords_100"));
    mycelium_colonie_avancer(0);
    let garde_0 = mycelium_colonie_issue();
    mycelium_colonie_avancer(1);
    let garde_1 = mycelium_colonie_issue();
    let garde_2 = bits(mycelium_colonie_raideur());
    suite.push(ligne("garde", &[garde_0.to_string(), garde_1.to_string(), garde_2]));
    let oubli_0 = mycelium_colonie_ecraser();
    mycelium_colonie_choisir(9);
    let oubli_1 = mycelium_colonie_issue();
    mycelium_colonie_demarrer(1);
    let oubli_2 = mycelium_colonie_issue();
    let oubli_3 = mycelium_colonie_piece_noeuds();
    let oubli_4 = bits(mycelium_colonie_raideur());
    suite.push(ligne(
        "oubli",
        &[oubli_0.to_string(), oubli_1.to_string(), oubli_2.to_string(), oubli_3.to_string(), oubli_4],
    ));
    suite.extend(lignes_du_nuage_du_pont());
    suite
}

// ---------------------------------------------------------------------------------------------------------------------
// Les tests.
// ---------------------------------------------------------------------------------------------------------------------

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_pont_rend_les_nombres_de_l_essai_au_bit_pres() {
    // Le seul test du fichier qui touche l'état global : il le tient sous le verrou du fichier.
    let _verrou = VERROU.lock().unwrap_or_else(|empoisonne| empoisonne.into_inner());
    let du_pont = suite_du_pont();
    let native = suite_native();
    assert_eq!(du_pont.len(), native.len(), "les deux suites n'ont pas le même nombre de lignes");
    assert_eq!(
        du_pont.len(),
        17,
        "la suite S a dix-sept lignes (avant, choix, six états et essais, garde, oubli, nuage)"
    );
    for (pont, natif) in du_pont.iter().zip(&native) {
        assert_eq!(pont, natif, "la suite du pont et la suite native diffèrent");
    }
    assert_eq!(du_pont.join("\n"), native.join("\n"), "les deux suites entières diffèrent");

    // Les lignes fixes de la suite S.
    let nan = bits(f64::NAN);
    assert_eq!(
        valeurs_de(&native, "avant").join(","),
        format!("0,{nan},{nan},0,0,4294967295,4294967295,{nan},{nan},{nan},0,0,0,0,{nan},0,0")
    );
    assert_eq!(valeurs_de(&native, "choix").join(","), "0,0,1");
    assert_eq!(valeurs_de(&native, "garde").join(","), format!("1,0,{nan}"));
    assert_eq!(native.iter().find(|ligne| ligne.starts_with("oubli=")), Some(&OUBLI.to_string()));
    let bords = format!("{nan},{nan},4294967295,{nan},{nan},4294967295,4294967295,{nan}");
    assert_eq!(valeurs_de(&native, "bords_10").join(","), bords);
    assert_eq!(valeurs_de(&native, "bords_100").join(","), bords);
    assert_eq!(valeurs_de(&native, "nuage_bords").join(","), format!("{nan},{nan},{nan},{nan},{nan}"));

    // Les états de la graine 1, figés sur la suite native.
    assert_eq!(valeurs_de(&native, "etat_0")[..8].join(","), "0,100,16,16,16,0,0,0000000000000000");
    assert_eq!(valeurs_de(&native, "etat_64")[6], "1", "au pas 64, la plaque du bas seule");
    assert_eq!(valeurs_de(&native, "etat_65")[6], "3", "au pas 65, les deux plaques");
    let etat_100 = valeurs_de(&native, "etat_100");
    assert_eq!(etat_100[5], "41656", "les segments de la graine 1 au pas 100");
    let empreinte = lire("references", "colonie-piece.empreinte");
    assert_eq!(etat_100[8], empreinte.trim(), "l'empreinte du pas 100 est celle de references/colonie-piece.empreinte");

    // L'essai du pas 10 : elle ne relie pas les deux plaques.
    let essai_10 = valeurs_de(&native, "essai_10");
    assert_eq!(essai_10[..2].join(","), "2,2");
    assert_eq!(essai_10[2], bits(0.0), "la raideur de l'essai qui ne traverse pas");
    assert_eq!(essai_10[3], bits(0.0), "les newtons de l'essai qui ne traverse pas");
    assert_eq!(essai_10[4..10].join(","), "13,12,13,0,0,0");
    assert_eq!(essai_10[10], nan, "l'effort max de l'essai sans solution");

    // L'essai du pas 100 : elle traverse.
    let essai_100 = valeurs_de(&native, "essai_100");
    assert_eq!(essai_100[..2].join(","), "1,1");
    assert_eq!(essai_100[4..10].join(","), "37799,42629,3861,2995,4759,5121543");
    let raideur = de_bits(&essai_100[2]);
    assert_eq!(raideur.to_bits(), RAIDEUR_DE_LA_PIECE.to_bits(), "K au bit");
    assert!((raideur - 28.252724483).abs() < 1e-6, "K = {raideur}");
    assert_eq!(essai_100[3], bits(raideur / 7.0), "les newtons sont K / 7");
    let effort_max = de_bits(&essai_100[10]);
    assert!((effort_max - EFFORT_MAX_DE_LA_PIECE).abs() < 1e-9, "l'effort max = {effort_max}");

    // Après la suite : la graine 1 touche les deux plaques au pas 65.
    assert_eq!(mycelium_colonie_choisir(9), 1);
    mycelium_colonie_demarrer(1);
    let mut pas = 0;
    while mycelium_colonie_plaques_touchees() != 3 && pas < 100 {
        mycelium_colonie_avancer(1);
        pas += 1;
    }
    assert_eq!(mycelium_colonie_plaques_touchees(), 3, "la graine 1 touche les deux plaques");
    assert_eq!(pas, 65, "le premier contact de la graine 1 est au pas 65");
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn chaque_issue_a_son_code_et_l_essai_ses_choix() {
    // Les six codes, dans l'ordre de la doc du module.
    assert_eq!(
        (ISSUE_AUCUNE, ISSUE_TRAVERSE, ISSUE_NE_TRAVERSE_PAS, ISSUE_MECANISME, ISSUE_TROP_GRANDE, ISSUE_REFUS),
        (0, 1, 2, 3, 4, 5)
    );
    // Les deux choix de l'essai.
    assert_eq!(EPAISSEUR, 1);
    assert_eq!(DELTA.to_bits(), 1.0_f64.to_bits());
    assert_eq!(mycelium_colonie_piece_epaisseur(), 1);
    assert_eq!(mycelium_colonie_piece_delta().to_bits(), 1.0_f64.to_bits());

    let relie = essai_de(&hyphe_verticale(3.5));
    let ne_relie_pas = essai_de(&hyphe_verticale(2.5));
    assert_eq!(code_d_issue(&relie), 1, "l'hyphe de 0,5 à 3,5 relie les deux plaques");
    assert_eq!(code_d_issue(&ne_relie_pas), 2, "l'hyphe de 0,5 à 2,5 ne les relie pas");
    assert_eq!(code_d_issue(&Err(ErreurReseau3d::Mecanisme)), 3);
    assert_eq!(code_d_issue(&Err(ErreurReseau3d::TropGrand { termes_de_l: 7 })), 4);
    assert_eq!(code_d_issue(&Err(ErreurReseau3d::DonneeInvalide("x"))), 5);
    // La taille du calcul.
    assert_eq!(termes_d_issue(&Err(ErreurReseau3d::TropGrand { termes_de_l: 7 })), 7);
    assert_eq!(termes_d_issue(&Err(ErreurReseau3d::TropGrand { termes_de_l: usize::MAX })), u32::MAX);
    assert_eq!(termes_d_issue(&Err(ErreurReseau3d::Mecanisme)), 0);
    assert_eq!(termes_d_issue(&Err(ErreurReseau3d::DonneeInvalide("x"))), 0);
    assert_eq!(termes_d_issue(&ne_relie_pas), 0, "l'hyphe qui ne relie pas n'a pas de calcul");
    let termes = match &relie {
        Ok(essai) => {
            essai.poussee.solution.as_ref().expect("l'hyphe qui relie a une solution").statistiques.termes_de_l
        }
        Err(erreur) => panic!("l'hyphe qui relie est refusé : {erreur:?}"),
    };
    assert!(termes > 0, "l'hyphe qui relie a un calcul ({termes} termes)");
    assert_eq!(termes_d_issue(&relie), en_u32(termes));
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn le_premier_contact_des_quarante_graines() {
    const ATTENDU: [u32; 40] = [
        65, 58, 56, 53, 77, 47, 65, 48, 67, 57, 60, 57, 56, 68, 50, 50, 54, 55, 52, 66, 56, 47, 48, 56, 65, 50, 57, 69,
        53, 59, 49, 46, 53, 68, 53, 47, 52, 46, 54, 58,
    ];
    /// Une graine avec laquelle la pièce ne touche pas ses deux plaques (`references/choix-piece.txt`).
    const EN_ECHEC: u64 = 5_014_372;
    let scenario = scenario_de_la_piece();
    let premier_contact = |graine: u64| {
        let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie de la pièce naît");
        for pas in 1..=100 {
            colonie.avancer_n(1);
            if plaques_touchees_de(&colonie) == 3 {
                return (pas, colonie);
            }
        }
        (0, colonie)
    };
    let premiers: Vec<u32> = (1_u64..=40).map(|graine| premier_contact(graine).0).collect();
    assert_eq!(premiers, ATTENDU, "les premiers contacts des graines 1 à 40");
    // Les graines écartées du nuage sont exactement celles qui ne touchent jamais les deux plaques.
    let (_, ecartees) = lire_nuage_natif();
    let mut graines_ecartees: Vec<u32> = ecartees.iter().map(|ecartee| ecartee.graine as u32).collect();
    graines_ecartees.sort_unstable();
    let sans_contact: Vec<u32> =
        (1_u64..=40).filter(|&graine| premiers[(graine - 1) as usize] == 0).map(|graine| graine as u32).collect();
    assert!(sans_contact.is_empty(), "les 40 graines touchent les deux plaques, sauf {sans_contact:?}");
    assert_eq!(graines_ecartees, sans_contact, "les graines écartées de references/nuage-piece.txt");
    // Une graine qui ne les touche pas : la même règle la voit, et l'essai ne relie rien.
    let (premier, colonie) = premier_contact(EN_ECHEC);
    assert_eq!((premier, colonie.temps()), (0, 100), "graine {EN_ECHEC} : jouée jusqu'au bout sans toucher les deux");
    assert_eq!(
        code_natif(&ecraser(&colonie, HYPHE, 1, 1.0)),
        2,
        "graine {EN_ECHEC} : l'essai ne relie pas les plaques"
    );
}

#[test]
#[cfg_attr(not(feature = "etape-31"), ignore)]
fn toucher_les_deux_plaques_annonce_l_essai() {
    let scenario = scenario_de_la_piece();
    let essai_de_la_graine = |graine: u64, pas: u32| {
        let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie de la pièce naît");
        colonie.avancer_n(pas);
        let touchees = plaques_touchees_de(&colonie);
        let resultat = ecraser(&colonie, HYPHE, 1, 1.0);
        (touchees, resultat)
    };
    // Graines 1 à 4, aux pas 55, 66 et 80 : les deux comptes vont ensemble, et l'issue suit.
    for graine in 1..=4 {
        for pas in [55, 66, 80] {
            let (touchees, resultat) = essai_de_la_graine(graine, pas);
            let essai = match &resultat {
                Ok(essai) => essai,
                Err(erreur) => panic!("graine {graine}, pas {pas} : l'essai est refusé ({erreur:?})"),
            };
            let (tenus, pousses) = (essai.poussee.tenus, essai.poussee.pousses);
            assert_eq!(
                touchees == 3,
                tenus > 0 && pousses > 0,
                "graine {graine}, pas {pas} : {touchees} plaques, {tenus} tenus, {pousses} poussés"
            );
            assert_eq!(code_natif(&resultat), if touchees == 3 { 1 } else { 2 }, "graine {graine}, pas {pas}");
        }
    }
    // Le premier contact de quatre graines, et le pas d'avant : 1 au contact, 2 avant.
    for (graine, contact) in [(1, 65), (14, 68), (18, 55), (33, 53)] {
        let (touchees, resultat) = essai_de_la_graine(graine, contact - 1);
        assert_ne!(
            touchees, 3,
            "graine {graine} : un pas avant le contact ({contact}), les deux plaques ne sont pas touchées"
        );
        assert_eq!(code_natif(&resultat), 2, "graine {graine}, pas {}", contact - 1);
        let (touchees, resultat) = essai_de_la_graine(graine, contact);
        assert_eq!(touchees, 3, "graine {graine} : le contact est au pas {contact}");
        let essai = match &resultat {
            Ok(essai) => essai,
            Err(erreur) => panic!("graine {graine}, pas {contact} : l'essai est refusé ({erreur:?})"),
        };
        assert!(essai.poussee.tenus > 0 && essai.poussee.pousses > 0, "graine {graine}, pas {contact}");
        assert_eq!(code_natif(&resultat), 1, "graine {graine}, pas {contact}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Les hyphes faits à la main du test 2.
// ---------------------------------------------------------------------------------------------------------------------

/// Un segment vertical de `(8, 8, z0)` à `(8, 8, z1)`.
fn segment_vertical(z0: f64, z1: f64) -> Segment3d {
    Segment3d { apex: 0, temps: 1, x0: 8.0, y0: 8.0, z0, x1: 8.0, y1: 8.0, z1 }
}

/// L'hyphe verticale faite à la main : un segment par couche, du centre de la couche 0 (z = 0,5) au centre de la
/// couche du haut. Les nœuds intermédiaires restent libres, ce qui donne à l'essai qui relie un calcul non vide.
fn hyphe_verticale(haut: f64) -> Vec<Segment3d> {
    let mut segments = Vec::new();
    let mut bas = 0.5;
    while bas < haut {
        let fin = bas + 1.0;
        segments.push(segment_vertical(bas, fin));
        bas = fin;
    }
    segments
}

/// L'essai d'une hyphe dans une boîte de 4 couches : `extraire`, `elaguer`, `pousser(…, 1.0)`.
fn essai_de(segments: &[Segment3d]) -> Result<Ecrasement, ErreurReseau3d> {
    let plaques = Plaques { profondeur: 4, epaisseur: 1 };
    let entier = extraire(segments, &[], HYPHE, plaques)?;
    let elague = elaguer(&entier)?;
    let poussee = pousser(&elague, 1.0)?;
    Ok(Ecrasement {
        contacts: 0,
        noeuds_entiers: entier.noeuds.len(),
        poutres_entieres: entier.poutres.len(),
        graphe: elague,
        poussee,
    })
}
