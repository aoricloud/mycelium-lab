//! Étape 35, seconde correction : la factorisation retranche chaque colonne dans une fonction à part, `retrancher`. Mêmes
//! opérations, dans le même ordre : mêmes bits. Seule l'attente change, dans le navigateur.
//!
//! 1. `la_piece_de_l_etape_30_garde_ses_bits` : la pièce de l'étape 30, graine 1, telle qu'elle poussait avant que le bord du
//!    cube soit un mur (à `thigmotropisme 0`, une pointe attend au bord, et la colonie est celle de l'étape 30, bit pour
//!    bit) : son réseau de 20 805 nœuds rend l'empreinte que `etape_30_colonie.rs` a gelée ;
//! 2. `des_reseaux_qui_se_remplissent_gardent_leurs_bits` : une grille cubique, où chaque colonne de `L` se remplit, et 60
//!    réseaux au hasard, dans les deux ordres d'élimination ;
//! 3. `la_colonne_se_retranche_dans_une_fonction_a_part` : la raison de la correction n'est pas dans les nombres, un test
//!    ne la verrait pas partir ; celui-ci lit le code.
//!
//! Les empreintes des tests 1 et 2 viennent du moteur d'avant l'étape 35 (`main` à `d755dbf`), pas du code qu'elles jugent.
//! Parmi les fonctions de `f64`, seulement `to_bits`.

#[path = "etape_13/outils.rs"]
mod outils;

#[path = "etape_29/donnees.rs"]
mod donnees;

use std::path::Path;

use donnees::{charges_au_hasard, grille_cubique, reseau3d};
use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::creux::{Renumerotation, TERMES_MAX};
use mycelium_lab::ecrasement::{HYPHE, Plaque, ecraser};
use mycelium_lab::empreinte::sha256_hex;
use mycelium_lab::poutres3d::{SolutionPoutres3d, resoudre_avec};
use mycelium_lab::raideur::Appui;
use outils::Hasard;

/// La pièce de l'étape 30 (`scenarios/colonie-piece.txt`, sans ses commentaires), à `thigmotropisme 0`.
const PIECE: &str = "\
cube 16 16 16
substrat 1.0 0.15
spore 8 8 0
croissance 0.4 6 35 20
couplage 0.1 0.5
thigmotropisme 0
anastomose 0.5 10
duree 100
";

/// L'empreinte des octets de la solution de la pièce de la graine 1, gelée à l'étape 30 (`etape_30_colonie.rs`).
const EMPREINTE_DE_LA_PIECE: &str = "f6ce7e52d878726527a666d7da0501b0faf56e610895b2385dfc865c79e674a1";

/// Range à la suite les octets de chaque nombre.
fn ranger(octets: &mut Vec<u8>, nombres: &[f64]) {
    for v in nombres {
        octets.extend_from_slice(&v.to_bits().to_le_bytes());
    }
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn la_piece_de_l_etape_30_garde_ses_bits() {
    let scenario = lire_scenario_colonie3d(PIECE).expect("la pièce se lit");
    let mut colonie = Colonie3d::nouvelle(&scenario, 1).expect("la pièce se construit");
    colonie.avancer_n(colonie.duree());
    let essai = ecraser(&colonie, HYPHE, 1, 1.0).expect("la pièce se résout");
    let solution = essai.poussee.solution.as_ref().expect("la pièce traverse");
    assert_eq!(
        (essai.graphe.noeuds.len(), solution.statistiques.termes_de_l),
        (20_805, 2_543_424),
        "la taille du calcul"
    );
    // Les mêmes octets, dans le même ordre, que `la_piece_de_la_graine_1_a_les_memes_bits_sur_toutes_les_machines`.
    let mut octets: Vec<u8> = Vec::new();
    for n in &essai.graphe.noeuds {
        ranger(&mut octets, &[n.x, n.y, n.z]);
    }
    for p in &essai.graphe.poutres {
        octets.extend_from_slice(&(p.a as u64).to_le_bytes());
        octets.extend_from_slice(&(p.b as u64).to_le_bytes());
    }
    octets.extend(essai.graphe.plaques.iter().map(|plaque| match plaque {
        Plaque::Aucune => 0u8,
        Plaque::Bas => 1,
        Plaque::Haut => 2,
    }));
    ranger(&mut octets, &solution.deplacements);
    ranger(&mut octets, &solution.reactions);
    ranger(&mut octets, &[essai.poussee.raideur, essai.poussee.energie]);
    assert_eq!(sha256_hex(&octets), EMPREINTE_DE_LA_PIECE, "les octets gelés à l'étape 30");
    assert_eq!(essai.poussee.raideur.to_bits(), 8.288874017047489f64.to_bits(), "K, en µN par case");
}

/// Range la solution entière : déplacements, réactions, énergie, plus petit mode, et les deux comptes de termes.
fn ranger_la_solution(octets: &mut Vec<u8>, solution: &SolutionPoutres3d) {
    ranger(octets, &solution.deplacements);
    ranger(octets, &solution.reactions);
    ranger(octets, &[solution.energie, solution.statistiques.plus_petit_mode]);
    octets.extend_from_slice(&(solution.statistiques.termes_de_a as u64).to_le_bytes());
    octets.extend_from_slice(&(solution.statistiques.termes_de_l as u64).to_le_bytes());
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn des_reseaux_qui_se_remplissent_gardent_leurs_bits() {
    let attendues = [
        (
            Renumerotation::DegreMinimal,
            "64cc8b9e05b3dd6daeedfa13c7983caa885026e254f280945dba067840fb462a",
            "abb157f9e7023f7fdc5245e0672490e8352a90e6f24a3e581a6c6ac88c3a8f26",
        ),
        (
            Renumerotation::Aucune,
            "ad34a774bf4b018b21eee08fc9df0854af5f882d4d67b7924f0f3a04015afd02",
            "2720b40fecfc59b1436ae126e2bfd58826df22f043695e0383c4370d66256f73",
        ),
    ];
    for (ordre, attendue_de_la_grille, attendue_du_hasard) in attendues {
        let (noeuds, poutres, appuis) = grille_cubique(8);
        let solution = resoudre_avec(&noeuds, &poutres, &appuis, &[], ordre, TERMES_MAX).expect("la grille se résout");
        let s = solution.statistiques;
        assert!(s.termes_de_l > 4 * s.termes_de_a, "{ordre:?} : la grille se remplit, {s:?}");
        let mut octets = Vec::new();
        ranger_la_solution(&mut octets, &solution);
        assert_eq!(sha256_hex(&octets), attendue_de_la_grille, "{ordre:?} : la grille cubique de 8 nœuds de côté");

        let mut h = Hasard(3503);
        let (mut octets, mut remplis) = (Vec::new(), 0);
        for essai in 0..60 {
            let (noeuds, poutres) = reseau3d(&mut h, 4);
            let charges = charges_au_hasard(&mut h, noeuds.len());
            let appuis: Vec<Appui> = (0..6).map(|axe| Appui { noeud: 0, axe, valeur: 0.0 }).collect();
            let solution = resoudre_avec(&noeuds, &poutres, &appuis, &charges, ordre, TERMES_MAX)
                .unwrap_or_else(|e| panic!("{ordre:?}, réseau {essai} : {e:?}"));
            remplis += usize::from(solution.statistiques.termes_de_l > solution.statistiques.termes_de_a);
            ranger_la_solution(&mut octets, &solution);
        }
        assert!(remplis > 30, "{ordre:?} : {remplis} réseaux sur 60 se remplissent");
        assert_eq!(sha256_hex(&octets), attendue_du_hasard, "{ordre:?} : les 60 réseaux au hasard");
    }
}

#[test]
#[cfg_attr(not(feature = "etape-35"), ignore)]
fn la_colonne_se_retranche_dans_une_fonction_a_part() {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/creux.rs");
    let code = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    assert_eq!(code.matches("\n#[inline(never)]\nfn retrancher(").count(), 1, "`retrancher` n'est jamais recopiée");
    let debut = code.find("\nfn factoriser(").expect("la factorisation dans src/creux.rs");
    let corps = &code[debut..debut + code[debut..].find("\n}\n").expect("la fin de la factorisation")];
    assert_eq!(corps.matches("retrancher(&mut x, ").count(), 1, "la factorisation appelle `retrancher` par colonne");
    assert!(!corps.contains("-= terme * valeurs"), "la factorisation ne retranche plus rien elle-même, hors du pivot");
}
