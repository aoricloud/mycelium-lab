//! Mycelium Lab : la simulation, ses mesures et son rendu. Le binaire `mycelium` les lance ; l'étape 0 de
//! `FEUILLE-DE-ROUTE.md` pose les premiers modules.
//!
//! # Le binaire
//!
//! `mycelium lancer <scénario> --graine <n> --sortie <dossier>` lit le scénario, construit l'état avec la
//! graine, puis écrit dans le dossier de sortie un fichier `empreinte.txt`. Ce fichier contient l'empreinte
//! hexadécimale de l'état (64 caractères minuscules) suivie d'un saut de ligne.
//!
//! # Modules
//!
//! - [`alea`] : générateur pseudo-aléatoire déterministe ;
//! - [`grille`] : l'état simulé, son écriture canonique et son empreinte ;
//! - [`scenario`] : la boîte de Petri et sa lecture depuis un texte ;
//! - [`empreinte`] : SHA-256 ;
//! - [`image`] : écrivain PNG et sommes de contrôle ;
//! - [`colonie3d`] : la colonie en volume, des apex qui marchent, se nourrissent et se ramifient dans un cube de
//!   substrat — l'étape 20 : une couche à part, elle ne change rien au plan 2D ;
//! - [`contact3d`] : le contact d'un segment avec un obstacle en volume (parcours des cases d'Amanatides et Woo en
//!   3D, première case bloquée touchée et face franchie) — l'étape 23 ;
//! - [`anastomose`] : l'anastomose du plan (la fusion de deux hyphes qui se rencontrent : l'index des segments et la
//!   recherche du segment d'un autre apex le plus proche) ;
//! - [`anastomose3d`] : l'anastomose en volume (la distance d'un point à un segment, l'index des segments en cases de
//!   côté 1 et la recherche du segment d'un autre apex le plus proche) — l'étape 24 ;
//! - [`creux`] : le solveur linéaire creux du calcul de raideur en volume (Cholesky d'une matrice creuse renumérotée
//!   par le degré minimal, factorisation symbolique et plafond, la mise à l'échelle et le mécanisme de [`systeme`]) —
//!   l'étape 29 (M4) ;
//! - [`croissance`] : apex, marche persistante, ramification ;
//! - [`cube`] : le scénario du cube et sa simulation, l'étape 18 : une couche à part, elle ne change rien au plan
//!   2D ;
//! - [`direction3d`] : la direction en volume, un vecteur unitaire qu'on fait tourner d'angles entiers par les tables
//!   de [`croissance`] — l'étape 19, la première de la colonie en 3D ;
//! - [`substrat`] : diffusion explicite du substrat ;
//! - [`substrat3d`] : le substrat en volume, schéma à sept points ;
//! - [`mesures`] : biomasse et dimension fractale ;
//! - [`calage`] : mesurer la colonie en unités qu'une publication donne (longueur d'hyphe par pointe, taux de croissance,
//!   fenêtre de croissance) — l'étape 12 (M2) : elle mesure, elle ne change rien au noyau de la simulation ;
//! - [`moule`] : donner une forme à l'espace libre (brique, L, disque, anneau, labyrinthe), la développer en lignes
//!   `obstacle` d'un scénario, et mesurer comment la colonie remplit ce moule et en sort — l'étape M1 : elle ne change rien au
//!   noyau de la simulation ;
//! - [`moule3d`] : le moule en volume (pavé, coquille, boule, tore, labyrinthe), développé en lignes `obstacle` d'un
//!   scénario de colonie, et la part de la cavité que la colonie atteint — l'étape 26, la troisième marche de la 3D :
//!   elle ne change rien au noyau de la colonie ;
//! - [`objet3d`] : l'objet déposé, un fichier STL lu et découpé en cases par un calcul en entiers, et le scénario de la colonie
//!   qui y pousse — l'étape 37, la sixième marche de la 3D : une couche à part, elle ne change rien au noyau de la colonie ;
//! - [`piece`] : mesurer la pièce que la colonie remplit (carte de densité, bilan de nourriture, plus grand morceau
//!   connecté, traversée d'un bord à l'autre) — l'étape M0 : elle mesure, elle ne change rien à la simulation ;
//! - [`systeme`] : le solveur linéaire du calcul de raideur (Cholesky d'une matrice pleine, mise à l'échelle par la
//!   diagonale, détection d'un mécanisme) — l'étape 13 (M3) ;
//! - [`raideur`] : le calcul de raideur d'un réseau de barres articulées, vérifié sur des cas d'école à réponse exacte —
//!   l'étape 13 (M3) : une couche à part, elle ne change rien au noyau de la simulation ;
//! - [`poutres`] : le calcul de raideur d'un réseau de poutres à nœuds rigides (étirement et flexion, trois degrés de
//!   liberté par nœud) — l'étape 14 (M3) : une couche à part aussi ;
//! - [`poutres3d`] : le calcul de raideur d'un réseau de poutres à nœuds rigides en volume (étirement, flexion et
//!   torsion, six degrés de liberté par nœud), résolu par [`creux`] — l'étape 29 (M4) : une couche à part ;
//! - [`reseau`] : le réseau de poutres d'une colonie (ses segments, plus un pont par anastomose) et l'essai de poussée qui
//!   en donne la raideur entre deux bords — l'étape 15 (M3) : une couche à part, elle ne change rien au noyau de la
//!   simulation ;
//! - [`nuage`] : la raideur selon la densité : la densité d'une colonie, le nuage de beaucoup de colonies et l'ajustement
//!   en échelle logarithmique — l'étape 17 (M4) : une couche à part, elle ne change rien au noyau de la simulation ;
//! - [`ecrasement`] : le réseau de poutres d'une colonie en volume (ses segments, un pont par anastomose, la fonte des
//!   poutres trop courtes, l'élagage des branches pendantes) et l'essai entre deux plaques qui en donne la raideur —
//!   l'étape 30 (M4) : une couche à part, elle ne change rien au noyau de la colonie ;
//! - [`fichier3d`] : des filaments en volume, enchaînés en tubes fermés et écrits en STL — l'étape 40 (marche 6) : une couche
//!   à part, elle ne lit que des traits ;
//! - [`nuage3d`] : la raideur selon la densité en volume : la densité d'une colonie dans sa cavité, le nuage de beaucoup
//!   de colonies et ses comptes ; la droite est celle de [`nuage`] — l'étape 30 (M4) : une couche à part aussi ;
//! - [`recherche`] : la recherche de variantes de la pièce écrasée (la spore, la nourriture, le moule) : une variante
//!   écrite en scénario, tirée au hasard, mesurée (premier contact, mi-remplissage, raideur, raideur pour son poids),
//!   et des variantes classées par la médiane d'un critère — l'étape 32 (marche 5) : une couche à part, elle ne change
//!   rien au noyau de la colonie ;
//! - [`tropisme`] : le chimiotropisme (un virage de la pointe vers le côté où il y a plus de nutriments) et le
//!   thigmotropisme (ce qu'une pointe fait à son contact avec un obstacle) ;
//! - [`vitrine_colonie3d`] : la colonie en volume pilotée par des nombres seulement (choix de la scène parmi douze,
//!   démarrage, pas, segments, nourriture, obstacles, soudures, part remplie, densité, plaques touchées, empreinte,
//!   essai d'écrasement entre deux plaques avec son réseau élagué, et nuage de la pièce), pour la page des étapes 21,
//!   25, 28, 31, 33, 36 et 38 — une couche à part, elle ne change rien au plan 2D ;
//! - [`vitrine_cube`] : le cube de l'étape 18 piloté par des nombres seulement (choix de la scène, démarrage, pas,
//!   cases, masse et empreinte), pour la page — une couche à part, elle ne change rien au plan 2D ;
//! - [`vitrine_fichier3d`] : les filaments montrés, donnés trait par trait et rendus en fichier STL, pour la page de
//!   l'étape 40 — une couche à part aussi ;
//! - [`vitrine_objet3d`] : l'objet déposé, piloté par des nombres seulement (les octets d'un fichier donnés quatre par quatre,
//!   la découpe, ses comptes, les cases rangée par rangée), pour la page de l'étape 38 — une couche à part aussi.

pub mod alea;
pub mod anastomose;
pub mod anastomose3d;
pub mod calage;
pub mod colonie3d;
pub mod contact3d;
pub mod creux;
pub mod croissance;
pub mod cube;
pub mod direction3d;
pub mod ecrasement;
pub mod empreinte;
pub mod fichier3d;
pub mod grille;
pub mod image;
pub mod mesures;
pub mod moule;
pub mod moule3d;
pub mod nuage;
pub mod nuage3d;
pub mod objet3d;
pub mod piece;
pub mod poutres;
pub mod poutres3d;
pub mod raideur;
pub mod recherche;
pub mod releves;
pub mod reseau;
pub mod scenario;
pub mod simulation;
pub mod substrat;
pub mod substrat3d;
pub mod systeme;
pub mod tropisme;
pub mod vitrine;
pub mod vitrine_colonie3d;
pub mod vitrine_cube;
pub mod vitrine_fichier3d;
pub mod vitrine_objet3d;
pub mod voisinage;
