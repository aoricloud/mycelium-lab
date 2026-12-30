//! Étape 39 : le module de la page et le vrai fil de l'essai (`docs/ecrasement.js`), joués par Node sur des objets posés.
//!
//! `le_fil_ecrase_l_objet_comme_le_calcul_natif` : le champignon et des objets au hasard, à la fin et avant la fin ; la même
//! issue, les mêmes comptes et la même raideur, au bit près, que le moteur natif. Un objet trop plat et une empreinte fausse
//! sont refusés.

#[path = "etape_13/outils.rs"]
mod outils;

use std::path::Path;
use std::process::Command;

use mycelium_lab::colonie3d::{Colonie3d, lire_scenario_colonie3d};
use mycelium_lab::ecrasement::{HYPHE, ecraser};
use mycelium_lab::objet3d::{COTE, Cases, REGLAGES_A_ECRASER, decouper, lire_stl};
use mycelium_lab::vitrine_colonie3d::{DELTA, EPAISSEUR, code_d_issue};
use outils::Hasard;

/// Vrai si Node est là ; sur une machine de la CI, il doit l'être.
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

/// Une boîte pleine percée d'un pavé au hasard : une forme qui n'est pas la même selon les trois axes.
fn percee(h: &mut Hasard) -> Cases {
    let [largeur, hauteur, profondeur] = [0; 3].map(|_| 5 + h.jusqu_a(10));
    let trou = [largeur, hauteur, profondeur].map(|cote| {
        let debut = h.jusqu_a(cote - 1);
        (debut, debut + 1 + h.jusqu_a(cote / 2))
    });
    let libres = (0..largeur * hauteur * profondeur)
        .map(|i| {
            let case = [i % largeur, i / largeur % hauteur, i / (largeur * hauteur)];
            // Un coin reste toujours, d'un bout à l'autre : l'objet est d'un seul tenant, ou presque.
            !(0..3).all(|k| (trou[k].0..trou[k].1).contains(&case[k])) || case[0] == 0
        })
        .collect();
    Cases { largeur, hauteur, profondeur, libres }
}

/// La demande que `ecrasement-wasm.mjs` lit.
fn demande(c: &Cases, graine: u64, pas: u32, empreinte: &str) -> String {
    let rangees: Vec<String> = c
        .libres
        .chunks(c.largeur)
        .map(|r| format!("{:x}", r.iter().enumerate().fold(0u32, |mot, (x, &libre)| mot | u32::from(libre) << x)))
        .collect();
    format!("{},{},{}:{}:{graine}:{pas}:{empreinte}", c.largeur, c.hauteur, c.profondeur, rangees.join(","))
}

#[test]
#[cfg_attr(not(feature = "etape-39"), ignore)]
fn le_fil_ecrase_l_objet_comme_le_calcul_natif() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let stl = std::fs::read(racine.join("scenarios/objets/champignon.stl")).expect("le champignon");
    let champignon = lire_stl(&stl).and_then(|t| decouper(&t, COTE)).expect("il se découpe").cases;
    let mut h = Hasard(3901);
    let mut essais = vec![(champignon.clone(), 1, 150), (champignon.clone(), 25, 150), (champignon, 2, 60)];
    essais.extend((0..12).map(|n| (percee(&mut h), n + 1, if n % 3 == 0 { 40 } else { 150 })));
    let (mut demandes, mut attendues, mut relient) = (Vec::new(), Vec::new(), 0);
    for (cases, graine, pas) in &essais {
        let texte = cases.scenario(REGLAGES_A_ECRASER).expect("des cases");
        let mut colonie =
            Colonie3d::nouvelle(&lire_scenario_colonie3d(&texte).expect("il se lit"), *graine).expect("née");
        colonie.avancer_n(*pas);
        demandes.push(demande(cases, *graine, *pas, &colonie.empreinte()));
        let essai = ecraser(&colonie, HYPHE, EPAISSEUR, DELTA);
        let e = essai.as_ref().expect("un essai sans refus");
        relient += usize::from(e.poussee.raideur > 0.0);
        attendues.push(format!(
            "{} {:016x} {} {} {} {} {}",
            code_d_issue(&essai),
            e.poussee.raideur.to_bits(),
            e.poussee.tenus,
            e.poussee.pousses,
            e.graphe.ponts(),
            e.graphe.poutres.len(),
            e.graphe.noeuds.len()
        ));
    }
    assert!(relient >= 10 && relient < essais.len(), "des colonies qui relient, et d'autres non : {relient}");
    let plat = Cases { largeur: 6, hauteur: 6, profondeur: 2, libres: vec![true; 72] };
    demandes.push(demande(&plat, 1, 10, ""));
    attendues.push("erreur le moteur refuse l'objet".to_string());
    demandes.push(demande(&essais[3].0, 1, 40, "une autre"));
    attendues.push("erreur la colonie rejouée n'a pas l'empreinte de celle de la page".to_string());
    if !node_est_la() {
        return;
    }
    let sortie = Command::new("node")
        .arg(racine.join("tests/etape_39/ecrasement-wasm.mjs"))
        .args([racine.join("docs/mycelium.wasm"), racine.join("docs/ecrasement.js")])
        .args(&demandes)
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    assert!(sortie.status.success(), "ecrasement-wasm.mjs : {}", String::from_utf8_lossy(&sortie.stderr));
    let obtenu = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    let obtenues: Vec<&str> = obtenu.lines().collect();
    assert_eq!(obtenues, attendues);
}
