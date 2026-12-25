//! Étape 36 : le mode `contact` de `examples/recherche_piece.rs`, qui compte les échecs d'une pièce sans l'écraser.
//!
//! 1. `le_mode_contact_ecrit_les_echecs_du_fichier_du_choix` : pour chaque pièce, autour d'un de ses échecs, sa ligne `tenue`
//!    est celle que donnent les échecs de `references/choix-piece.txt` ; un échec à la première ou à la dernière graine d'une
//!    tranche compte aussi ;
//! 2. `toucher_ses_plaques_est_le_premier_contact_de_mesurer` : l'exemple s'arrête au premier contact, `mesurer` va au bout ;
//!    ils disent la même chose, d'un échec, d'un contact au pas 98 et d'un autre au pas 100.
//!
//! Aucune fonction de `f64` interdite.

#[path = "etape_36/choix.rs"]
mod choix;
#[path = "../examples/recherche_piece.rs"]
#[allow(dead_code)]
mod exemple;

use mycelium_lab::recherche::{Variante, lire, mesurer};

/// La variante de ce numéro, relue dans `references/choix-piece.txt`.
fn variante(choix: &choix::Choix, numero: usize) -> Variante {
    let (_, suite) = choix.variantes.iter().find(|(n, _)| *n == numero).expect("la variante est dans le fichier");
    lire(suite).unwrap_or_else(|e| panic!("variante {numero} : {e:?}"))
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn le_mode_contact_ecrit_les_echecs_du_fichier_du_choix() {
    let choix = choix::lire_le_choix();
    for (numero, premiere) in [(9850, 5_209_381u64), (77, 660), (0, 5_239_558)] {
        let derniere = premiere + 19;
        let echecs: Vec<u64> = choix
            .tenues
            .iter()
            .filter(|t| t.variante == numero)
            .flat_map(|t| t.echecs.iter().copied())
            .filter(|graine| (premiere..=derniere).contains(graine))
            .collect();
        assert_eq!(echecs.len(), 1, "variante {numero} : un échec dans la tranche {premiere} à {derniere}");
        let attendue = format!("tenue {numero} {premiere} {derniere} 20 1 {}", echecs[0]);
        let obtenue = exemple::ligne_de_contact(numero, &variante(&choix, numero), premiere, derniere);
        assert_eq!(obtenue, Ok(attendue), "variante {numero}");
        // La même graine en tête, puis en queue de sa tranche : les deux bouts comptent.
        for (premiere, derniere) in [(echecs[0], echecs[0] + 1), (echecs[0] - 1, echecs[0])] {
            let attendue = format!("tenue {numero} {premiere} {derniere} 2 1 {}", echecs[0]);
            let obtenue = exemple::ligne_de_contact(numero, &variante(&choix, numero), premiere, derniere);
            assert_eq!(obtenue, Ok(attendue), "variante {numero}, de {premiere} à {derniere}");
        }
    }
    let sans_echec = exemple::ligne_de_contact(9850, &variante(&choix, 9850), 240, 249);
    assert_eq!(sans_echec, Ok("tenue 9850 240 249 10 0".to_string()), "une tranche sans échec");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn toucher_ses_plaques_est_le_premier_contact_de_mesurer() {
    let choix = choix::lire_le_choix();
    // La variante 9 de la recherche des 240 : avec la graine 970, elle touche ses plaques au dernier pas de la scène.
    let neuf = lire("substrat 0.58 0.15 ; moule pave 1 0 0 10 15 15 ; obstacle 5 4 0 6 11 15 ; spore 10 14 1")
        .expect("la variante 9 se lit");
    let choisie = variante(&choix, 9850);
    let cas = [(&choisie, 5_032_440, None), (&choisie, 244, Some(98)), (&neuf, 970, Some(100)), (&neuf, 125, None)];
    for (v, graine, contact) in cas {
        let m = mesurer(v, graine).unwrap_or_else(|e| panic!("graine {graine} : {e:?}"));
        assert_eq!(m.premier_contact, contact, "graine {graine} : le premier contact de `mesurer`");
        assert_eq!(exemple::touche_ses_plaques(v, graine), Ok(contact.is_some()), "graine {graine} : l'exemple");
    }
}
