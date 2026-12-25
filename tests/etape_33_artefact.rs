//! Tests d'acceptation de l'étape 33 : la pièce choisie, dans `docs/mycelium.wasm`.
//!
//! Comme aux étapes 4, 8, 11, 16, 18, 21, 25, 28 et 31, la CI n'a pas la cible WebAssembly : le module est construit à
//! la main puis commité, et la preuve qu'il est bon est qu'il tourne, sous Node, et donne la même chose que le code
//! natif.
//!
//! 1. `le_module_n_exporte_plus_le_classement` : le module n'importe rien, toute fonction exportée commence par
//!    `mycelium`, les exportations qui ne sont pas des fonctions sont `[("memory", 2)]`, et aucune fonction exportée ne
//!    commence par `mycelium_recherche` : le classement de la recherche a quitté la page à l'étape 36 ;
//! 2. `node_donne_les_memes_lignes_que_le_calcul_natif` : la suite de l'étape 33, lue par
//!    `tests/etape_33/piece-wasm.mjs` sous Node, est chaîne pour chaîne celle que calcule le code natif **sans passer par
//!    `vitrine_colonie3d`** : le choix, et pour trois graines la pièce choisie (`scenarios/colonie-piece-9850.txt`) jouée
//!    pas à pas jusqu'au pas 100 puis écrasée : la 1, la 244, qui ne touche ses plaques qu'au pas 98, et la 5 032 440, qui
//!    ne les touche pas ;
//! 3. `le_fil_ecrase_les_deux_pieces_comme_le_calcul_natif` : le fil de l'essai (`tests/etape_33/fil-wasm.mjs`, posé par
//!    Lydite) exécute le texte de `docs/ecrasement.js` et rend, pour les graines 244 et 5 014 372, la pièce choisie (scène
//!    10) puis la pièce ordinaire (scène 9, qui ne relie pas ses plaques avec la seconde), les nombres du calcul natif.
//!
//! Les scènes sont lues **sur le disque**, jamais par `include_str!`. Les `f64` ne s'emploient, parmi les fonctions de
//! `f64`, que par `max`, `abs`, `to_bits` et les comparaisons (`f64::NAN` compris).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use mycelium_lab::ecrasement::{Ecrasement, ErreurReseau3d, HYPHE, Plaque, Plaques, ecraser, en_newtons_par_metre};
use mycelium_lab::nuage3d::Cavite3d;
use mycelium_lab::recherche::{colonie, lire};

// ---------------------------------------------------------------------------------------------------------------
// Un petit lecteur du format binaire WebAssembly : les sections d'importations et d'exportations (le même que celui de
// `etape_31_artefact.rs`, sans les types).
// ---------------------------------------------------------------------------------------------------------------

/// Les graines de la pièce choisie jouées par le module et par le code natif.
const GRAINES: [u64; 3] = [1, 244, 5_032_440];
/// Les graines que le fil écrase, dans les deux scènes.
const GRAINES_DU_FIL: [u64; 2] = [244, 5_014_372];
fn racine() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Le texte d'un fichier du dépôt, lu sur le disque ; panique avec le chemin.
fn lire_fichier(chemin: &str) -> String {
    let complet = racine().join(chemin);
    std::fs::read_to_string(&complet).unwrap_or_else(|erreur| panic!("{} : {erreur}", complet.display()))
}

fn chemin_module() -> PathBuf {
    racine().join("docs").join("mycelium.wasm")
}

/// Le chemin d'un script de `tests/etape_33/` : `piece-wasm.mjs` ou `fil-wasm.mjs`.
fn chemin_script(nom: &str) -> PathBuf {
    racine().join("tests").join("etape_33").join(nom)
}

fn lire_module() -> Vec<u8> {
    std::fs::read(chemin_module()).unwrap_or_else(|erreur| panic!("docs/mycelium.wasm se lit : {erreur}"))
}

/// Un lecteur d'octets avec une position.
struct Lecteur<'a> {
    octets: &'a [u8],
    position: usize,
}

impl<'a> Lecteur<'a> {
    fn new(octets: &'a [u8]) -> Lecteur<'a> {
        Lecteur { octets, position: 0 }
    }

    fn fini(&self) -> bool {
        self.position >= self.octets.len()
    }

    fn octet(&mut self) -> u8 {
        let octet = *self.octets.get(self.position).expect("fin inattendue du module");
        self.position += 1;
        octet
    }

    /// Un entier non signé de 32 bits en LEB128 : 7 bits par octet, le bit de poids fort dit qu'il y en a un autre.
    fn entier(&mut self) -> u32 {
        let mut valeur: u64 = 0;
        for rang in 0..5 {
            let octet = self.octet();
            valeur |= u64::from(octet & 0x7F) << (7 * rang);
            if octet & 0x80 == 0 {
                return u32::try_from(valeur).expect("entier LEB128 trop grand pour 32 bits");
            }
        }
        panic!("entier LEB128 de plus de 5 octets");
    }

    fn tranche(&mut self, longueur: usize) -> &'a [u8] {
        let fin = self.position.checked_add(longueur).filter(|fin| *fin <= self.octets.len());
        let fin = fin.expect("section plus longue que le module");
        let tranche = &self.octets[self.position..fin];
        self.position = fin;
        tranche
    }

    fn nom(&mut self) -> String {
        let longueur = self.entier() as usize;
        String::from_utf8(self.tranche(longueur).to_vec()).expect("nom en UTF-8")
    }
}

/// Une exportation : son nom et son genre (0 fonction, 1 table, 2 mémoire, 3 globale).
struct Exportation {
    nom: String,
    genre: u8,
}

/// Ce que le test lit d'un module.
struct Module {
    /// Le nombre d'importations (0 si la section est absente).
    importations: u32,
    exportations: Vec<Exportation>,
}

/// Analyse un module : l'en-tête (`\0asm` puis la version 1), puis les sections repérées par leur numéro.
fn analyser(octets: &[u8]) -> Module {
    assert!(octets.len() >= 8, "module trop court : {} octets", octets.len());
    assert_eq!(&octets[0..4], b"\0asm", "le module ne commence pas par \\0asm");
    assert_eq!(octets[4..8], [1, 0, 0, 0], "le module n'est pas en version 1");

    let mut module = Module { importations: 0, exportations: Vec::new() };
    let mut lecteur = Lecteur::new(&octets[8..]);
    while !lecteur.fini() {
        let numero = lecteur.octet();
        let taille = lecteur.entier() as usize;
        let mut section = Lecteur::new(lecteur.tranche(taille));
        match numero {
            2 => module.importations = section.entier(),
            7 => {
                for _ in 0..section.entier() {
                    let nom = section.nom();
                    let genre = section.octet();
                    // L'indice de l'exportation ne sert pas ici ; il faut seulement avancer le lecteur.
                    section.entier();
                    module.exportations.push(Exportation { nom, genre });
                }
            }
            _ => {}
        }
    }
    module
}

/// Vérifie la forme des exportations : toute fonction exportée porte un nom qui commence par `mycelium` et n'est pas du
/// classement de la recherche, un nom n'est exporté qu'une fois, et les exportations qui ne sont pas des fonctions sont
/// exactement `[("memory", 2)]`.
fn verifier_les_exportations(module: &Module) {
    let fonctions: BTreeSet<&str> =
        module.exportations.iter().filter(|e| e.genre == 0).map(|e| e.nom.as_str()).collect();
    assert!(!fonctions.is_empty(), "le module n'exporte aucune fonction");
    for nom in &fonctions {
        assert!(nom.starts_with("mycelium"), "fonction exportée inattendue : « {nom} » ne commence pas par mycelium");
        assert!(!nom.starts_with("mycelium_recherche"), "« {nom} » : le classement a quitté le module à l'étape 36");
    }

    let noms: Vec<&str> = module.exportations.iter().map(|e| e.nom.as_str()).collect();
    let uniques: BTreeSet<&str> = noms.iter().copied().collect();
    assert_eq!(uniques.len(), noms.len(), "un nom est exporté deux fois");

    let autres: Vec<(&str, u8)> =
        module.exportations.iter().filter(|e| e.genre != 0).map(|e| (e.nom.as_str(), e.genre)).collect();
    assert_eq!(autres, vec![("memory", 2)], "les exportations qui ne sont pas des fonctions");
    assert_eq!(module.exportations.len(), fonctions.len() + autres.len(), "le nombre d'exportations du module");
}

/// 1. Le module n'importe rien ; toute fonction exportée commence par `mycelium`, aucune par `mycelium_recherche` ; les
///    exportations qui ne sont pas des fonctions sont `[("memory", 2)]`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn le_module_n_exporte_plus_le_classement() {
    let module = analyser(&lire_module());
    assert_eq!(module.importations, 0, "le module a {} importation(s)", module.importations);
    verifier_les_exportations(&module);
}

// ---------------------------------------------------------------------------------------------------------------
// Node.
// ---------------------------------------------------------------------------------------------------------------

/// Vrai si Node est là. Sinon : le test échoue si la variable d'environnement `CI` est définie (les machines de la
/// CI ont Node, et un test qui ne vérifie rien n'y est pas acceptable) ; autrement une note sur la sortie d'erreur
/// et le test passe (un poste sans Node ne bloque pas le développement).
fn node_est_la() -> bool {
    let present = Command::new("node").arg("--version").output().map(|sortie| sortie.status.success()).unwrap_or(false);
    if !present {
        assert!(std::env::var_os("CI").is_none(), "Node est introuvable alors que la variable CI est définie");
        eprintln!("note : Node est absent, ce test ne vérifie rien sur ce poste");
    }
    present
}

/// Lance un script de `tests/etape_33/` avec ses arguments et rend sa sortie standard, en exigeant qu'il réussisse.
fn sortie_du_script(nom: &str, arguments: &[&Path]) -> String {
    let script = chemin_script(nom);
    let mut commande = Command::new("node");
    commande.arg(&script);
    for argument in arguments {
        commande.arg(argument);
    }
    let sortie: Output = commande.output().unwrap_or_else(|erreur| panic!("le lancement de Node échoue : {erreur}"));
    assert!(
        sortie.status.success(),
        "{nom} : {:?}, sortie d'erreur : {}",
        sortie.status,
        String::from_utf8_lossy(&sortie.stderr)
    );
    String::from_utf8(sortie.stdout).expect("la sortie du script est en UTF-8")
}

/// Compare deux suites, ligne à ligne puis en entier ; chaque message nomme la ligne jugée.
fn comparer_les_suites(sortie: &str, native: &str, cas: &str) {
    let lignes_sortie: Vec<&str> = sortie.lines().collect();
    let lignes_natives: Vec<&str> = native.lines().collect();
    assert_eq!(
        lignes_sortie.len(),
        lignes_natives.len(),
        "{cas} : {} ligne(s) sous Node, {} en natif",
        lignes_sortie.len(),
        lignes_natives.len()
    );
    for (rang, (obtenue, attendue)) in lignes_sortie.iter().zip(&lignes_natives).enumerate() {
        let cle = attendue.split('=').next().unwrap_or("");
        assert_eq!(obtenue, attendue, "{cas} : ligne {} (« {cle} ») sous Node, contre le natif", rang + 1);
    }
    assert_eq!(sortie, native, "{cas} : la suite entière, sous Node contre le natif");
}

// ---------------------------------------------------------------------------------------------------------------
// Le calcul natif, sans passer par `vitrine_colonie3d`.
// ---------------------------------------------------------------------------------------------------------------

/// Les seize chiffres hexadécimaux minuscules du motif de bits d'un `f64`.
fn bits(valeur: f64) -> String {
    format!("{:016x}", valeur.to_bits())
}

/// Un `usize` en `u32`, ramené à `u32::MAX` s'il le dépasse (la règle du pont).
fn en_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Le code d'issue d'un essai : 1 s'il a une solution, 2 s'il n'en a pas, 3, 4 ou 5 selon l'erreur.
fn code_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) if essai.poussee.solution.is_some() => 1,
        Ok(_) => 2,
        Err(ErreurReseau3d::Mecanisme) => 3,
        Err(ErreurReseau3d::TropGrand { .. }) => 4,
        Err(ErreurReseau3d::DonneeInvalide(_)) => 5,
    }
}

/// La raideur de l'essai gardé, ou `NaN` s'il est refusé.
fn raideur_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> f64 {
    match resultat {
        Ok(essai) => essai.poussee.raideur,
        Err(_) => f64::NAN,
    }
}

/// Les nœuds du réseau élagué, ou 0 si l'essai est refusé.
fn noeuds_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.noeuds.len()),
        Err(_) => 0,
    }
}

/// Les poutres du réseau élagué, ou 0 si l'essai est refusé.
fn poutres_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.poutres.len()),
        Err(_) => 0,
    }
}

/// Les nœuds tenus par la plaque du bas, ou 0 si l'essai est refusé.
fn tenus_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.poussee.tenus),
        Err(_) => 0,
    }
}

/// Les nœuds poussés par la plaque du haut, ou 0 si l'essai est refusé.
fn pousses_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.poussee.pousses),
        Err(_) => 0,
    }
}

/// Les ponts du réseau élagué, ou 0 si l'essai est refusé.
fn ponts_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => en_u32(essai.graphe.ponts()),
        Err(_) => 0,
    }
}

/// La taille du calcul de l'essai : les termes de `L` s'il a une solution, ceux qu'il aurait fallu s'il est trop grand,
/// 0 sinon.
fn termes_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> u32 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(0, |solution| en_u32(solution.statistiques.termes_de_l)),
        Err(ErreurReseau3d::TropGrand { termes_de_l }) => en_u32(*termes_de_l),
        Err(_) => 0,
    }
}

/// Le plus grand `|N|` des poutres, ou `NaN` sans solution.
fn effort_max_du_resultat(resultat: &Result<Ecrasement, ErreurReseau3d>) -> f64 {
    match resultat {
        Ok(essai) => essai.poussee.solution.as_ref().map_or(f64::NAN, |solution| {
            solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
        }),
        Err(_) => f64::NAN,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La pièce choisie, en natif.
// ---------------------------------------------------------------------------------------------------------------

/// La suite de l'étape 33 lue par `piece-wasm.mjs`, calculée en natif sans `vitrine_colonie3d`.
fn suite_native() -> String {
    let mut lignes: Vec<String> = vec!["choix=1,0,0".to_string()];

    let texte = lire_fichier("scenarios/colonie-piece-9850.txt");
    let variante = lire(&texte).unwrap_or_else(|erreur| panic!("scenarios/colonie-piece-9850.txt : {erreur:?}"));
    for graine in GRAINES {
        let mut c = colonie(&variante, graine).unwrap_or_else(|erreur| panic!("graine {graine} : {erreur:?}"));
        let plaques = Plaques { profondeur: c.scenario().profondeur, epaisseur: 1 };
        let mut contact = 0u32;
        let mut bas = false;
        let mut haut = false;
        for pas in 1..=100u32 {
            c.avancer();
            if contact == 0 {
                for segment in c.segments() {
                    for z in [segment.z0, segment.z1] {
                        match plaques.plaque(z) {
                            Plaque::Bas => bas = true,
                            Plaque::Haut => haut = true,
                            Plaque::Aucune => {}
                        }
                    }
                }
                if bas && haut {
                    contact = pas;
                }
            }
        }
        lignes.push(format!("contact_{graine}={contact}"));
        let densite = Cavite3d::de(&c).densite(c.segments()).unwrap_or(f64::NAN);
        lignes.push(format!("etat_{graine}={},{},{},{}", c.temps(), c.segments().len(), bits(densite), c.empreinte()));
        let resultat = ecraser(&c, HYPHE, 1, 1.0);
        let code = code_du_resultat(&resultat);
        let valeurs = [
            code.to_string(),
            code.to_string(),
            bits(raideur_du_resultat(&resultat)),
            noeuds_du_resultat(&resultat).to_string(),
            poutres_du_resultat(&resultat).to_string(),
            tenus_du_resultat(&resultat).to_string(),
            pousses_du_resultat(&resultat).to_string(),
            ponts_du_resultat(&resultat).to_string(),
            termes_du_resultat(&resultat).to_string(),
            bits(effort_max_du_resultat(&resultat)),
        ];
        lignes.push(format!("essai_{graine}={}", valeurs.join(",")));
    }

    lignes.join("\n") + "\n"
}

/// 2. Le module, chargé par Node (`tests/etape_33/piece-wasm.mjs`), écrit la suite de l'étape 33, égale, chaîne pour
///    chaîne, à celle que calcule le code natif sans passer par `vitrine_colonie3d`.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn node_donne_les_memes_lignes_que_le_calcul_natif() {
    let native = suite_native();

    // Figé avant Node : les premiers contacts, les raideurs et les nœuds des trois graines.
    for attendu in [
        "\ncontact_1=59\n".to_string(),
        "\ncontact_244=98\n".to_string(),
        "\ncontact_5032440=0\n".to_string(),
        format!("\nessai_1=1,1,{},38902,", bits(88.68455255478762)),
        format!("\nessai_244=1,1,{},12466,", bits(3.108037989029853)),
        format!("\nessai_5032440=2,2,{},5601,", bits(0.0)),
    ] {
        assert!(native.contains(&attendu), "la suite native ne contient pas « {} »", attendu.trim());
    }

    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let sortie = sortie_du_script("piece-wasm.mjs", &[&module]);
    comparer_les_suites(&sortie, &native, "piece-wasm.mjs");
}

// ---------------------------------------------------------------------------------------------------------------
// Le fil de l'essai sur les deux pièces.
// ---------------------------------------------------------------------------------------------------------------

/// Le fichier du scénario d'une scène : la 10, la pièce choisie ; la 9, la pièce ordinaire.
fn fichier_de_la_scene(scene: u32) -> &'static str {
    match scene {
        10 => "scenarios/colonie-piece-9850.txt",
        9 => "scenarios/colonie-piece.txt",
        _ => panic!("scène {scene} : aucune pièce pour le fil"),
    }
}

/// La suite du fil, calculée en natif sans passer par le pont.
fn suite_du_fil_native() -> String {
    let mut lignes: Vec<String> = Vec::new();
    for graine in GRAINES_DU_FIL {
        for scene in [10u32, 9] {
            let texte = lire_fichier(fichier_de_la_scene(scene));
            let variante =
                lire(&texte).unwrap_or_else(|erreur| panic!("scène {scene} : le fichier ne se lit pas : {erreur:?}"));
            let mut c = colonie(&variante, graine)
                .unwrap_or_else(|erreur| panic!("scène {scene}, graine {graine} : {erreur:?}"));
            c.avancer_n(100);
            let resultat = ecraser(&c, HYPHE, 1, 1.0);
            let essai = match &resultat {
                Ok(essai) => essai,
                Err(erreur) => panic!("scène {scene}, graine {graine} : ecraser rend {erreur:?}"),
            };
            let solution = essai.poussee.solution.as_ref();
            let issue = if solution.is_some() { 1u32 } else { 2 };
            let raideur = essai.poussee.raideur;
            let densite = Cavite3d::de(&c).densite(c.segments()).unwrap_or(f64::NAN);
            let termes = solution.map_or(0, |solution| en_u32(solution.statistiques.termes_de_l));
            let effort_max = solution.map_or(f64::NAN, |solution| {
                solution.efforts.iter().fold(0.0, |plus_grand: f64, efforts| plus_grand.max(efforts.normal.abs()))
            });
            let valeurs = [
                issue.to_string(),
                bits(raideur),
                bits(en_newtons_par_metre(raideur)),
                bits(densite),
                en_u32(essai.poussee.tenus).to_string(),
                en_u32(essai.poussee.pousses).to_string(),
                en_u32(essai.graphe.ponts()).to_string(),
                termes.to_string(),
                bits(effort_max),
                bits(1.0),
                en_u32(essai.graphe.noeuds.len()).to_string(),
                en_u32(essai.graphe.poutres.len()).to_string(),
            ];
            lignes.push(format!("fil_{scene}_{graine}={}", valeurs.join(",")));
        }
    }
    lignes.push("messages=4".to_string());
    lignes.join("\n") + "\n"
}

/// 3. Le fil de l'essai (`tests/etape_33/fil-wasm.mjs`, posé par Lydite), exécuté par Node sur le module et sur
///    `docs/ecrasement.js`, écrit pour les graines 244 et 5 014 372, la pièce choisie (scène 10) puis la pièce
///    ordinaire (scène 9), les nombres du calcul natif, puis les quatre messages.
#[test]
#[cfg_attr(not(feature = "etape-33"), ignore)]
fn le_fil_ecrase_les_deux_pieces_comme_le_calcul_natif() {
    let native = suite_du_fil_native();

    // Figé avant Node : les raideurs des quatre cas, au bit près.
    let attendu = format!("fil_10_244=1,{},", bits(3.108037989029853));
    assert!(native.contains(&attendu), "fil_10_244 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_9_244=1,{},", bits(18.275241483142647));
    assert!(native.contains(&attendu), "fil_9_244 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_10_5014372=1,{},", bits(66.33677395829886));
    assert!(native.contains(&attendu), "fil_10_5014372 : la suite native ne contient pas « {attendu} »");
    let attendu = format!("fil_9_5014372=2,{},", bits(0.0));
    assert!(native.contains(&attendu), "fil_9_5014372 : la suite native ne contient pas « {attendu} »");

    if !node_est_la() {
        return;
    }
    let module = chemin_module();
    let fil = racine().join("docs").join("ecrasement.js");
    let sortie = sortie_du_script("fil-wasm.mjs", &[&module, &fil]);
    comparer_les_suites(&sortie, &native, "fil-wasm.mjs");
}
