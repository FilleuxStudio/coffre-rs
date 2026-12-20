# Politique de sécurité

**Coffre est un projet personnel, non audité par un tiers.** Il est écrit avec soin et testé
(`cargo test --workspace`), mais aucune garantie n'est donnée. Pour des secrets critiques,
préférez un gestionnaire largement audité (KeePassXC, Bitwarden…).

## Signaler une vulnérabilité

Merci de **ne pas** ouvrir d'issue publique pour une faille de sécurité.
Utilisez l'onglet **Security → Report a vulnerability** du dépôt GitHub (signalement privé).
Décrivez le problème, les étapes pour le reproduire et la version concernée.

## Ce qui est considéré comme une faille

- Récupération de données du coffre sans identifiant, mot de passe et fichier clé.
- Fuite de secrets en clair (disque, journaux, presse-papiers, réseau).
- Contournement de l'authentification du format (modification non détectée du fichier).
- Toute connexion réseau, télémétrie ou traceur (il ne doit y en avoir aucun).

## Hors périmètre

Un ordinateur déjà compromis (logiciel espion, enregistreur de frappe), l'accès physique
à une session déverrouillée, ou un mot de passe faible choisi par l'utilisateur.
