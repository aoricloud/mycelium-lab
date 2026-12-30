//! La preuve du dépôt (`AGENTS.md`), les programmes de tests joués quatre à la fois (étape 37).
//!
//! `cargo run --example preuve_par_lots`
//!
//! Elle fait ce que fait `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check`, dans cet ordre :
//!
//! 1. `cargo test --no-run` compile les tests, et nomme chaque programme de tests ;
//! 2. ces programmes sont joués, quatre à la fois ; leurs sorties sont dans `target/lots/<numéro de la preuve>/`, une par
//!    programme ;
//! 3. `cargo test --doc`, `cargo clippy --all-targets -- -D warnings`, puis `cargo fmt --check`.
//!
//! Elle s'arrête en rouge (code 1) à la première étape qui échoue ; à l'étape 2, tous les programmes sont joués, et la
//! sortie de chacun de ceux qui échouent est écrite. Un programme qui manquerait se voit : il en faut un par fichier de
//! `tests/`, plus celui de la bibliothèque et celui du binaire. Après les programmes, une ligne compte les tests
//! passés, échoués et ignorés.
//!
//! Quatre files se partagent les programmes. Chacune est ce même exemple, relancé avec `file <dossier>` : elle prend le
//! premier programme que personne n'a pris, en créant le fichier de sa prise, et recommence jusqu'au dernier.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// Le nombre de programmes joués à la fois.
const FILES: usize = 4;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let resultat = match arguments.as_slice() {
        [] => prouver(),
        [mot, dossier] if mot == "file" => jouer_une_file(Path::new(dossier)),
        _ => Err("usage : cargo run --example preuve_par_lots".to_string()),
    };
    match resultat {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("preuve ROUGE : {message}");
            ExitCode::FAILURE
        }
    }
}

/// La preuve entière.
fn prouver() -> Result<(), String> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    cargo(racine, &["test", "--no-run"])?;
    let programmes = programmes_de_tests(racine)?;
    let dossier = dossier_de_la_preuve(racine, std::process::id());
    // Les dossiers des preuves d'avant, avec leurs prises et leurs sorties. Une preuve encore en vie y perd les siennes, et
    // finit rouge.
    if let Some(lots) = dossier.parent().filter(|lots| lots.exists()) {
        fs::remove_dir_all(lots).map_err(|e| format!("{} : {e}", lots.display()))?;
    }
    fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    let liste: String = programmes.iter().map(|p| format!("{}\n", p.display())).collect();
    fs::write(dossier.join("liste.txt"), liste).map_err(|e| format!("liste.txt : {e}"))?;

    let moi = std::env::current_exe().map_err(|e| format!("cet exemple : {e}"))?;
    let mut files = Vec::new();
    for _ in 0..FILES {
        let file = Command::new(&moi).arg("file").arg(&dossier).current_dir(racine).spawn();
        files.push(file.map_err(|e| format!("une file ne part pas : {e}"))?);
    }
    let mut finies = true;
    for mut file in files {
        finies &= file.wait().map_err(|e| format!("une file : {e}"))?.success();
    }
    let (compte, rouges) = lire_les_sorties(&dossier, &programmes)?;
    println!("{} programmes : {} passés, {} échoués, {} ignorés", programmes.len(), compte[0], compte[1], compte[2]);
    if !rouges.is_empty() {
        return Err(format!("{} programmes de tests échouent : {}", rouges.len(), rouges.join(", ")));
    }
    if !finies {
        return Err("une file s'est arrêtée avant la fin".to_string());
    }
    cargo(racine, &["test", "--doc"])?;
    cargo(racine, &["clippy", "--all-targets", "--", "-D", "warnings"])?;
    cargo(racine, &["fmt", "--check"])?;
    println!(
        "preuve verte : {} passés, {} ignorés (sans les tests de la documentation), clippy et fmt",
        compte[0], compte[2]
    );
    Ok(())
}

/// Le dossier des prises et des sorties d'une preuve, à elle seule : `target/lots/<numéro>`, où le numéro est celui de son
/// processus. La file d'une preuve interrompue, encore en vie, garde le dossier de sa preuve : elle n'écrit pas dans celui
/// de la suivante, dont la liste de programmes peut être une autre.
pub fn dossier_de_la_preuve(racine: &Path, numero: u32) -> PathBuf {
    racine.join("target").join("lots").join(numero.to_string())
}

/// Lance cargo, sa sortie à l'écran.
fn cargo(racine: &Path, arguments: &[&str]) -> Result<(), String> {
    let nom = format!("cargo {}", arguments.join(" "));
    let fin = Command::new("cargo").args(arguments).current_dir(racine).status().map_err(|e| format!("{nom} : {e}"))?;
    if fin.success() { Ok(()) } else { Err(format!("{nom} : {fin}")) }
}

/// Les programmes que `cargo test --no-run` nomme (`Executable … (chemin)`), tous déjà compilés.
fn programmes_de_tests(racine: &Path) -> Result<Vec<PathBuf>, String> {
    let dit = Command::new("cargo")
        .args(["test", "--no-run", "--color", "never"])
        .current_dir(racine)
        .output()
        .map_err(|e| format!("cargo test --no-run : {e}"))?;
    let texte = String::from_utf8_lossy(&dit.stderr);
    let programmes: Vec<PathBuf> = texte
        .lines()
        .filter_map(|ligne| ligne.trim().strip_prefix("Executable ")?.strip_suffix(')')?.rsplit_once('('))
        .map(|(_, chemin)| racine.join(chemin))
        .collect();
    let fichiers = fs::read_dir(racine.join("tests")).map_err(|e| format!("tests/ : {e}"))?;
    let tests = fichiers.flatten().filter(|f| f.path().extension().is_some_and(|x| x == "rs")).count();
    if programmes.len() != tests + 2 {
        return Err(format!("{} programmes de tests, {} attendus", programmes.len(), tests + 2));
    }
    Ok(programmes)
}

/// Une file : joue, l'un après l'autre, les programmes que personne n'a encore pris.
pub fn jouer_une_file(dossier: &Path) -> Result<(), String> {
    let liste = fs::read_to_string(dossier.join("liste.txt")).map_err(|e| format!("liste.txt : {e}"))?;
    for (rang, programme) in liste.lines().enumerate() {
        // `create_new` échoue si le fichier existe : une seule file peut prendre un programme.
        if OpenOptions::new().write(true).create_new(true).open(dossier.join(format!("{rang}.prise"))).is_err() {
            continue;
        }
        let sortie = File::create(dossier.join(format!("{rang}.txt"))).map_err(|e| format!("{rang}.txt : {e}"))?;
        let erreurs = sortie.try_clone().map_err(|e| format!("{rang}.txt : {e}"))?;
        let fin = Command::new(programme)
            .args(["--color", "never"])
            .stdin(Stdio::null())
            .stdout(sortie)
            .stderr(erreurs)
            .status()
            .map_err(|e| format!("{programme} : {e}"))?;
        if fin.success() {
            fs::write(dossier.join(format!("{rang}.vert")), "").map_err(|e| format!("{rang}.vert : {e}"))?;
        }
    }
    Ok(())
}

/// Le compte des tests passés, échoués et ignorés, et le nom des programmes rouges, dont la sortie est écrite. Un programme
/// est vert s'il a laissé sa marque verte, et si sa sortie porte un bilan sans aucun test échoué. La marque seule ne suffit
/// pas : la file d'une preuve interrompue, encore en vie, peut en poser une dans le dossier de la preuve suivante.
pub fn lire_les_sorties(dossier: &Path, programmes: &[PathBuf]) -> Result<([u64; 3], Vec<String>), String> {
    let mut compte = [0; 3];
    let mut rouges = Vec::new();
    for (rang, programme) in programmes.iter().enumerate() {
        let sortie = fs::read(dossier.join(format!("{rang}.txt"))).unwrap_or_default();
        let sortie = String::from_utf8_lossy(&sortie);
        // Les tests de ce programme, passés, échoués et ignorés, et le nombre de ses bilans.
        let (mut siens, mut bilans) = ([0u64; 3], 0);
        for bilan in sortie.lines().filter(|ligne| ligne.starts_with("test result: ")) {
            let mots: Vec<&str> = bilan.split_whitespace().collect();
            for (total, mot) in siens.iter_mut().zip([3, 5, 7]) {
                let nombre = mots.get(mot).and_then(|n| n.parse::<u64>().ok());
                *total += nombre.ok_or_else(|| format!("un bilan illisible : {bilan}"))?;
            }
            bilans += 1;
        }
        for (total, sien) in compte.iter_mut().zip(siens) {
            *total += sien;
        }
        let vert = dossier.join(format!("{rang}.vert")).exists() && bilans > 0 && siens[1] == 0;
        if !vert {
            let nom = programme.file_name().map_or_else(String::new, |nom| nom.to_string_lossy().into_owned());
            println!("---- {nom}\n{sortie}");
            rouges.push(nom);
        }
    }
    Ok((compte, rouges))
}
