# Utility Mod 26.4.1 (Fabric, Minecraft Java 26.4.1)

Cette branche cible Minecraft Java 26.4.1. Elle conserve les fonctionnalités du mod : Fullbright, zoom, Fog, Entity HUD et Armor HUD.

Touches par défaut (changeables dans Options > Contrôles > Touches > « Utility HUD ») :
J Armor HUD · K Entity HUD · L Fullbright · N Fog · C Zoom (maintenir + molette)

## Compiler (Java 25 requis)

Méthode simple (recommandée) :
1. https://fabricmc.net/develop/template/ -> Minecraft 26.4.1, mod id `utilitymod`, package `fr.utilitymod`.
2. Remplace le dossier `src/main` du template par celui de ce dépôt.
3. `gradle clean build` -> jars dans `build/libs/` (le jar principal n'est pas celui en `-sources`).

Méthode directe : ce dépôt contient `build.gradle` et `gradle.properties` configurés avec Loom 1.20-SNAPSHOT, Fabric Loader 0.20.1 et Fabric API 0.170.0+26.4.1. Java 25 et Gradle 9.6.0 sont requis.

Installe le jar principal avec Fabric API 0.170.0+26.4.1 dans `.minecraft/mods`.
