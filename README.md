# Utility — Horizon Rust Edition (port en cours)

Cette branche est le port **général Horizon Rust Edition**, pas le port Starling.

## Implémentation commencée

Le dossier `horizon-rust/src/lib.rs` utilise l'API modulaire officielle Horizon :

- **C** : zoom 3× fluide, avec réduction du mouvement de souris pendant le zoom.
- **N** : bascule du brouillard désactivé en modifiant les distances finales de brouillard.

## Ce qui n'est pas encore terminé

- HUD armure (J)
- HUD entité ciblée (K)
- Fullbright (L)
- réglage du zoom à la molette, paramètres persistants et traductions
- génération du package et validation dans le launcher

Le code source actuellement ajouté n'est pas encore un fichier installable `.hmod`. Il faut générer le projet Horizon avec `cargo horizon-mod new` pour obtenir le SDK et le pin exact du build, puis compiler et tester contre l'instance Horizon. Je ne présente donc pas cette branche comme un mod complet ou validé.
