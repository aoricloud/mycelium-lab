//! Le nuage de la pièce écrasée (étape 31) : la scène `colonie-piece`, graines 1 à 40, chacune jouée jusqu'à sa durée,
//! puis écrasée entre deux plaques comme dans la page de la colonie. Il écrit `references/nuage-piece.txt`, que le
//! module de la page embarque (`src/vitrine_colonie3d.rs`).
//!
//! ```text
//! cargo run --release --example nuage_piece                 # écrit references/nuage-piece.txt
//! cargo run --release --example nuage_piece -- <fichier>    # l'écrit ailleurs
//! ```
//!
//! Le calcul prend une minute environ sur un PC (40 essais, chacun deux fois : avec et sans les ponts d'anastomose). Un
//! test recalcule chaque ligne par [`ligne`] et la compare au fichier, octet pour octet.

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, Plaques, ecraser, elaguer, extraire, pousser};
use mycelium_lab::nuage3d::{Cavite3d, Nuage3d, Raison3d};
use mycelium_lab::vitrine_colonie3d::{
    DELTA, EPAISSEUR, ISSUE_MECANISME, ISSUE_NE_TRAVERSE_PAS, ISSUE_REFUS, ISSUE_TROP_GRANDE,
};

/// Le texte de la scène : celui que le module embarque.
pub const SCENE: &str = include_str!("../scenarios/colonie-piece.txt");

/// Les graines du nuage, de la première à la dernière.
pub const GRAINES: std::ops::RangeInclusive<u64> = 1..=40;

/// Les lignes de commentaire du haut du fichier.
pub const ENTETE: &str = "\
# Le nuage de la pièce écrasée (étape 31) : la scène scenarios/colonie-piece.txt, graines 1 à 40, chacune jouée
# jusqu'à sa durée, puis écrasée entre deux plaques (ecrasement::ecraser avec HYPHE, des plaques d'une couche de
# cases, la plaque du haut descendue d'une case), comme dans la page de la colonie.
# Écrit par `cargo run --release --example nuage_piece` ; un test recalcule chaque ligne au bit près.
# point <graine> <pas> <densité, cases⁻²> <raideur, µN par case> <nœuds élagués> <raideur sans les ponts, ou ->
# ecartee <graine> <pas> <issue : 2 ne traverse pas, 3 mécanisme, 4 trop grande, 5 autre refus>
";

/// La colonie de la scène pour cette graine, jouée jusqu'à sa durée.
pub fn colonie(graine: u64) -> Colonie3d {
    let scenario = lire_scenario_colonie3d(SCENE).expect("la scène de la pièce se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, graine).expect("la colonie de la pièce naît");
    colonie.avancer_n(colonie.duree());
    colonie
}

/// La raideur du même essai sans les ponts d'anastomose (aucun contact), écrite par `{}` ; `-` si elle n'est pas un
/// nombre fini strictement positif ou si l'essai est refusé.
fn sans_les_ponts(colonie: &Colonie3d) -> String {
    let plaques = Plaques { profondeur: colonie.scenario().profondeur, epaisseur: EPAISSEUR };
    let essai = extraire(colonie.segments(), &[], HYPHE, plaques)
        .and_then(|entier| elaguer(&entier))
        .and_then(|elague| pousser(&elague, DELTA));
    match essai {
        Ok(poussee) if poussee.raideur.is_finite() && poussee.raideur > 0.0 => format!("{}", poussee.raideur),
        _ => "-".to_string(),
    }
}

/// Le code d'issue d'une colonie écartée, celui de la page (`vitrine_colonie3d`).
fn issue(raison: &Raison3d) -> u32 {
    match raison {
        Raison3d::NeTraversePas => ISSUE_NE_TRAVERSE_PAS,
        Raison3d::Mecanisme => ISSUE_MECANISME,
        Raison3d::TropGrande { .. } => ISSUE_TROP_GRANDE,
        Raison3d::Refus(_) => ISSUE_REFUS,
    }
}

/// La ligne d'une graine, fin de ligne comprise : la colonie jouée jusqu'à sa durée, écrasée, puis rangée par
/// [`Nuage3d::ranger`] (un point, ou une colonie écartée avec sa raison). Les `f64` sont écrits par `{}` : le texte
/// le plus court qui redonne le même nombre, au bit près.
pub fn ligne(graine: u64) -> String {
    let colonie = colonie(graine);
    let pas = colonie.temps();
    let densite = Cavite3d::de(&colonie).densite(colonie.segments());
    let resultat = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA);
    let mut nuage = Nuage3d::default();
    nuage.ranger(
        graine,
        pas,
        densite,
        resultat.as_ref().map(|essai| (essai.poussee.raideur, essai.graphe.noeuds.len())).map_err(|&e| e.into()),
    );
    match (nuage.points.first(), nuage.ecartes.first()) {
        (Some(p), _) => format!(
            "point {} {} {} {} {} {}\n",
            p.graine,
            p.pas,
            p.densite,
            p.raideur,
            p.noeuds,
            sans_les_ponts(&colonie)
        ),
        (None, Some(e)) => format!("ecartee {} {} {}\n", e.graine, e.pas, issue(&e.raison)),
        (None, None) => unreachable!("ranger range toujours la colonie"),
    }
}

/// Le texte entier du fichier : l'en-tête, puis les lignes données, dans leur ordre.
pub fn fichier(lignes: &[String]) -> String {
    let mut texte = ENTETE.to_string();
    for ligne in lignes {
        texte.push_str(ligne);
    }
    texte
}

fn main() {
    let chemin = std::env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/references/nuage-piece.txt").to_string());
    let mut lignes = Vec::new();
    for graine in GRAINES {
        let texte = ligne(graine);
        eprint!("{texte}");
        lignes.push(texte);
    }
    std::fs::write(&chemin, fichier(&lignes)).unwrap_or_else(|erreur| panic!("{chemin} : {erreur}"));
    eprintln!("écrit : {chemin}");
}
