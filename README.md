# Utility Mod 26.4 (Fabric, Minecraft Java 26.4)

Cette branche correspond à la version Minecraft Java 26.4. Les correctifs de cette même version suivront la numérotation `26.4.1`, `26.4.2`, etc.

Touches par défaut (changeables dans Options > Contrôles > Touches > "Utility HUD") :
J Armor HUD · K Entity HUD · L Fullbright · N Fog · C Zoom (maintenir + molette)

## Compiler (Java 25 requis)
Méthode simple (recommandée) :
1. https://fabricmc.net/develop/template/ -> Minecraft 26.4, mod id `utilitymod`, package `fr.utilitymod`.
2. Remplace le dossier `src/main` du template par celui de ce dépôt.
3. `./gradlew build` -> jar dans `build/libs/` (pas celui en -sources).

Méthode directe : ce dépôt contient aussi `build.gradle` / `gradle.properties`.
Dépendances configurées : Fabric Loom 1.19.7, Fabric API 0.169.2+26.4 et Fabric Loader 0.20.1.
Si le wrapper Gradle est absent, ajoute-le avec `gradle wrapper --gradle-version 9.9.0`, puis lance `./gradlew build`.

Mets le jar compilé et Fabric API 0.169.2+26.4 dans `.minecraft/mods`.
