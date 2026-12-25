//! Étape 36 : le module de la page (`docs/mycelium.wasm`), et ce que demande l'essai le plus lourd que l'on connaisse.
//!
//! 1. `l_essai_le_plus_lourd_demande_moins_de_200_mo` : `tests/etape_36/memoire-wasm.mjs`, sous Node, écrase la pièce de la
//!    scène 10 par le fil de la page (`docs/ecrasement.js`), dans une instance neuve de `docs/mycelium.wasm`, avec la graine
//!    qui donne le plus gros réseau vu de cette pièce : 42 135 nœuds. La mémoire d'un module ne dépend pas du moteur qui le
//!    joue. Avant l'étape 35, le même essai en demandait 308 Mo ; au-delà de 200, un téléphone peut manquer de mémoire (étape
//!    31). La durée que le fil dit à la page est en secondes : elle tient dans la vie du fil, mesurée de dehors ;
//! 2. `le_module_a_le_calcul_de_l_etape_35_et_il_est_optimise` : la CI n'a pas la cible WebAssembly, et le module se construit à
//!    la main. Bâti sans l'une des deux corrections de l'étape 35, il rendrait les mêmes nombres, plus lentement ou avec plus
//!    de mémoire : on lit le nom de leurs fonctions, qu'il garde. Bâti sans `--release`, il pèserait six millions d'octets.
//!
//! Aucune fonction de `f64` interdite.

use std::path::Path;
use std::process::Command;

/// La graine du plus gros réseau de la 9850, parmi les 110 000 qu'on a comptées sans les écraser (0 à 9 999, puis 5 000 001 à
/// 5 100 000).
const GRAINE_LA_PLUS_LOURDE: &str = "5025990";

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
fn l_essai_le_plus_lourd_demande_moins_de_200_mo() {
    if !node_est_la() {
        return;
    }
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sortie = Command::new("node")
        .arg(racine.join("tests/etape_36/memoire-wasm.mjs"))
        .arg(racine.join("docs/mycelium.wasm"))
        .arg(racine.join("docs/ecrasement.js"))
        .arg(GRAINE_LA_PLUS_LOURDE)
        .output()
        .unwrap_or_else(|e| panic!("le lancement de Node échoue : {e}"));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(sortie.status.success(), "memoire-wasm.mjs : {erreur}");
    let texte = String::from_utf8(sortie.stdout).expect("de l'UTF-8");
    let nombres: Vec<f64> = texte.split_whitespace().map(|m| m.parse().expect("un nombre")).collect();
    assert_eq!(nombres[..3], [1.0, 42_135.0, 6_944_748.0], "l'issue, les nœuds et les termes : {texte}");
    let memoire = nombres[3];
    assert!((100.0..200.0).contains(&memoire), "la mémoire de l'essai, en Mo : {memoire}");
    // Le fil rejoue aussi la colonie et recopie ses nombres : l'essai en est une grande part, jamais le tout.
    let (duree, du_fil) = (nombres[4], nombres[5]);
    assert!(0.2 * du_fil < duree && duree < du_fil, "la durée de l'essai, {duree} s, dans celle du fil, {du_fil} s");
}

#[test]
#[cfg_attr(not(feature = "etape-36"), ignore)]
fn le_module_a_le_calcul_de_l_etape_35_et_il_est_optimise() {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/mycelium.wasm");
    let module = std::fs::read(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
    for fonction in ["depuis_blocs", "retrancher"] {
        let present = module.windows(fonction.len()).any(|octets| octets == fonction.as_bytes());
        assert!(present, "le module n'a pas `{fonction}` : il est bâti sans le calcul de l'étape 35");
    }
    assert!(module.len() < 1_000_000, "le module fait {} octets : est-il bâti avec `--release` ?", module.len());
}
