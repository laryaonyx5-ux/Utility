# Utility — Horizon Rust Edition (port en cours)

Cette branche est le port **général Horizon Rust Edition**, indépendant de Starling.

## Fonctions actuellement codées dans `horizon-rust/src/lib.rs`

- **C** : zoom maintenu, fluide, réglable de 1× à 30× (3× par défaut), avec sensibilité de souris réglable.
- **N** : bascule Sans brouillard.
- Les paramètres du zoom et l'état Sans brouillard sont enregistrés via les paramètres natifs du mod.
- Les commandes et paramètres ont des traductions françaises et anglaises.

## Reste à implémenter

- **J** : HUD armure (équipement, durabilité, quantité, alerte de durabilité faible).
- **K** : HUD de cible (nom, santé, absorption, visibilité et portée).
- **L** : Fullbright réel.
- Réglage du zoom à la molette.
- Génération et validation du package `.hmod`, puis test en jeu.

Le fichier source est bien commité, mais ce n'est pas encore un mod complet prêt à installer. Le workflow de vérification tente de récupérer l'outil Horizon et son SDK afin de compiler le code contre l'API exacte; je ne déclarerai le port validé qu'après réussite de cette vérification.
