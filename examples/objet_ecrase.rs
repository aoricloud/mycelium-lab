//! Le champignon de l'exemple, écrasé avec beaucoup de graines (étape 39) : écrit `references/objet-ecrase.txt`.
//!
//! `cargo run --release --example objet_ecrase > references/objet-ecrase.txt`
//!
//! Une ligne par colonie, poussée jusqu'à la fin puis écrasée comme la page le fait : `<colonie> <graine> <issue> <raideur>
//! <part>`, où `colonie` vaut `a-ecraser` (`REGLAGES_A_ECRASER`, graines 1 à 100) ou `remplit` (`REGLAGES`, graines 1 à 20),
//! `issue` est le code de la page (1 : relie les deux plaques, 2 : ne les relie pas, 5 : une donnée refusée), `raideur` est en
//! µN par case (0 sans calcul) et `part` est la part des cases atteintes. Il faut quelques minutes.
//!
//! `cargo run --release --example objet_ecrase -- <graine> <image.png>` dessine cette colonie écrasée, vue de côté : `x` en
//! largeur, `z` en hauteur, 8 pixels par case, l'objet en gris. Chaque poutre est un trait, bleu si elle est comprimée, rouge
//! si elle est tirée, d'autant plus vif qu'elle porte : son effort rapporté à celui que seule une poutre sur cent dépasse,
//! comme sur la page. Les déplacements ne sont pas dessinés.

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{Ecrasement, HYPHE, ecraser};
use mycelium_lab::image::ecrire_png;
use mycelium_lab::moule3d::part_remplie;
use mycelium_lab::objet3d::{COTE, Cases, REGLAGES, REGLAGES_A_ECRASER, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR, code_d_issue};

/// Le côté d'une case, en pixels.
const CASE: usize = 8;
const FOND: [f64; 3] = [8.0, 9.0, 12.0];
const OBJET: [f64; 3] = [30.0, 36.0, 41.0];
const BLEU: [f64; 3] = [77.0, 150.0, 255.0];
const ROUGE: [f64; 3] = [255.0, 92.0, 72.0];

fn main() {
    let triangles = lire_stl(include_bytes!("../scenarios/objets/champignon.stl")).expect("le champignon se lit");
    let cases = decouper(&triangles, COTE).expect("il se découpe").cases;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let [graine, image] = arguments.as_slice() {
        let scenario = lire_scenario_colonie3d(&cases.scenario(REGLAGES_A_ECRASER).expect("des cases")).expect("lu");
        let mut colonie = Colonie3d::nouvelle(&scenario, graine.parse().expect("une graine")).expect("elle démarre");
        colonie.avancer_n(colonie.duree());
        let essai = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA).expect("elle s'écrase");
        let png =
            ecrire_png((cases.largeur * CASE) as u32, (cases.profondeur * CASE) as u32, &dessiner(&cases, &essai));
        std::fs::write(image, png).expect("l'image s'écrit");
        return;
    }
    println!(
        "# Le champignon de la page, écrasé (étape 39). Écrit par examples/objet_ecrase.rs, qui dit chaque colonne."
    );
    for (nom, reglages, graines) in [("a-ecraser", REGLAGES_A_ECRASER, 100), ("remplit", REGLAGES, 20)] {
        let texte = cases.scenario(reglages).expect("il a des cases");
        let scenario = lire_scenario_colonie3d(&texte).expect("le scénario se lit");
        for graine in 1..=graines {
            let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie démarre");
            colonie.avancer_n(colonie.duree());
            let essai = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA);
            let raideur = essai.as_ref().map_or(0.0, |e| e.poussee.raideur);
            println!("{nom} {graine} {} {raideur:?} {:?}", code_d_issue(&essai), part_remplie(&colonie));
        }
    }
}

/// Les pixels de la vue de côté, ligne par ligne, du haut vers le bas ; les poutres les plus chargées par-dessus.
fn dessiner(cases: &Cases, essai: &Ecrasement) -> Vec<u8> {
    let (largeur, hauteur) = (cases.largeur * CASE, cases.profondeur * CASE);
    let mut pixels = vec![FOND; largeur * hauteur];
    for z in 0..hauteur {
        for x in 0..largeur {
            let case = |y: usize| (z / CASE * cases.hauteur + y) * cases.largeur + x / CASE;
            if (0..cases.hauteur).any(|y| cases.libres[case(y)]) {
                pixels[(hauteur - 1 - z) * largeur + x] = OBJET;
            }
        }
    }
    let efforts: Vec<f64> = essai
        .poussee
        .solution
        .as_ref()
        .expect("elle relie les deux plaques")
        .efforts
        .iter()
        .map(|e| e.normal)
        .collect();
    let mut rangs: Vec<usize> = (0..efforts.len()).collect();
    rangs.sort_by(|&i, &j| efforts[i].abs().total_cmp(&efforts[j].abs()));
    let fort = efforts[rangs[(rangs.len() - 1) * 99 / 100]].abs();
    for i in rangs {
        let poutre = &essai.graphe.poutres[i];
        let (a, b) = (essai.graphe.noeuds[poutre.a], essai.graphe.noeuds[poutre.b]);
        let teinte = if efforts[i] < 0.0 { BLEU } else { ROUGE };
        let vif = (efforts[i].abs() / fort).clamp(0.03, 1.0);
        let (dx, dz) = ((b.x - a.x) * CASE as f64, (b.z - a.z) * CASE as f64);
        // Des points distants de moins d'un pixel : le trait est continu.
        let pas = dx.abs().max(dz.abs()).floor() as usize + 1;
        for n in 0..pas {
            let part = n as f64 / pas as f64;
            let (x, z) = ((a.x * CASE as f64 + dx * part) as usize, (a.z * CASE as f64 + dz * part) as usize);
            let pixel = &mut pixels[(hauteur - 1 - z.min(hauteur - 1)) * largeur + x.min(largeur - 1)];
            *pixel = std::array::from_fn(|k| pixel[k] + (teinte[k] - pixel[k]) * vif);
        }
    }
    pixels.iter().flatten().map(|&v| v as u8).collect()
}
