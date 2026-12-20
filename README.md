<p align="center">
  <img src="assets/banner.png" alt="Coffre : vos mots de passe, dans un seul fichier" width="100%">
</p>

<p align="center">
  <img alt="Licence" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-f5b43c">
  <img alt="Langage" src="https://img.shields.io/badge/Rust-2021-7a88ff">
  <img alt="Plateformes" src="https://img.shields.io/badge/Windows%20·%20Linux-38c9b3">
  <img alt="Réseau" src="https://img.shields.io/badge/connexions%20réseau-aucune-38c9b3">
</p>

# Coffre

**Un gestionnaire de mots de passe portable, dans un seul fichier.**
Vous copiez l'exécutable, vous l'ouvrez, vos données sont dedans : pas de base de données,
pas de dossier caché, pas de compte, pas de cloud.

> ⚠️ **Projet personnel, non audité par un tiers.** Il est testé et écrit avec soin, mais sans garantie.
> Pour des secrets critiques, un outil largement audité (KeePassXC, Bitwarden) reste le choix prudent.
> Lisez la section [Modèle de sécurité](#-modèle-de-sécurité) avant de l'adopter.

## Fonctionnalités

- **Tout dans l'exécutable** : le coffre chiffré est écrit à la fin du programme lui-même. Copier l'exe = copier le coffre.
- **Double facteur** : *identifiant + mot de passe* **et** un *fichier clé* (à ranger sur une clé USB). Voler l'exe ne suffit pas.
- **Mémorisation intelligente de la clé** sur votre ordinateur : le meilleur stockage disponible est détecté et affiché, jamais de repli silencieux.
- **Registre éditable** façon tableur : site, identifiant, mot de passe, notes, recherche instantanée.
- **Générateur** de mots de passe (aléatoire du système, longueur et jeux de caractères réglables).
- **Verrouillage automatique** après 5 minutes d'inactivité, enregistrement sécurisé avant de verrouiller.
- **Windows et Linux** (Debian, Ubuntu, Arch, CachyOS, Manjaro… toute distribution avec X11 ou Wayland).
- **Petit et vérifiable** : quelques milliers de lignes de Rust, des tests sur la partie cryptographique, aucune télémétrie.

## Comment ça marche

```mermaid
flowchart LR
    A["Identifiant<br/>+ mot de passe"] --> K
    F["Fichier clé<br/>(32 octets aléatoires)"] -->|secret| K
    S["Sel aléatoire<br/>(dans l'en-tête)"] --> K
    K{{"Argon2id<br/>64 Mio · 3 passes"}} --> C["Clé 256 bits<br/>(en mémoire seulement)"]
    C --> E["ChaCha20-Poly1305<br/>chiffrement + intégrité"]
    D["Vos mots de passe"] --> E
    E --> X["Coffre chiffré<br/>écrit à la fin de l'exécutable"]
```

| Élément | Choix |
|---|---|
| Dérivation de clé | **Argon2id**, 64 Mio, 3 passes, avec le fichier clé comme *secret* |
| Chiffrement | **ChaCha20-Poly1305** (authentifié : toute modification du fichier est détectée) |
| En-tête | Version, paramètres Argon2 et sel, **authentifiés** avec les données |
| Aléa | Générateur du système d'exploitation (`OsRng`) |
| Mémoire | Clés et mots de passe effacés à la fermeture (`zeroize`) |
| Écriture | Fichier temporaire + `fsync` + renommage : pas de coffre à moitié écrit |

### Où est mémorisée la clé sur votre ordinateur ?

La clé n'est jamais mémorisée **dans** l'exécutable (sinon, voler l'exe donnerait aussi la clé).
Coffre choisit au lancement le meilleur stockage réellement disponible, et vous l'indique :

| Priorité | Système | Stockage | Niveau |
|:-:|---|---|---|
| 1 | Windows | **DPAPI** (intégré à Windows, lié à votre compte) | 🟢 fort |
| 2 | Linux avec trousseau | **Secret Service** : GNOME Keyring, KWallet, KeePassXC… | 🟢 fort |
| 3 | Linux sans trousseau | Fichier privé `~/.config/coffre/` (droits `0600`) | 🟠 simple : un disque chiffré est recommandé |
| ➖ | partout | « Ne pas mémoriser » : le fichier clé est demandé à chaque ouverture | 🟢 le plus sûr |

Sur un **nouvel ordinateur**, Coffre demande le fichier `.key`, puis propose de le mémoriser.

## 📦 Installation

Téléchargez la dernière version dans l'onglet **Releases**, et vérifiez la somme SHA-256 fournie.

### Windows 11
Placez `coffre-windows-x64.exe` où vous voulez (dossier utilisateur, clé USB…) et lancez-le.
Windows peut afficher un avertissement SmartScreen : l'exécutable n'est pas signé.

### Linux
```bash
mkdir -p ~/Applications && tar -xzf coffre-linux-x64.tar.gz -C ~/Applications
~/Applications/coffre/coffre          # lancer
~/Applications/coffre/install.sh      # (facultatif) ajouter au menu des applications
```
> **Important** : gardez le programme dans un dossier où *vous* pouvez écrire, car le coffre est enregistré
> à l'intérieur du fichier. Il n'est donc pas adapté à `/usr/bin`, à un paquet système, à Flatpak ou à un AppImage.
> Les fenêtres de sélection de fichier utilisent `xdg-desktop-portal` (présent sur la plupart des bureaux) ;
> à défaut, saisissez le chemin à la main dans « Avancé ».

## 🛠️ Compilation

```bash
git clone https://github.com/VOTRE-COMPTE/coffre && cd coffre
cargo build --release -p coffre        # binaire : target/release/coffre(.exe)
cargo test --workspace                 # tests
```
- **Windows** : Rust (rustup.rs) + « Build Tools pour Visual Studio » (composant C++).
- **Linux (Debian/Ubuntu)** : `sudo apt install build-essential libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`
- **Linux (Arch/CachyOS/Manjaro)** : `sudo pacman -S base-devel libxkbcommon wayland libx11 libxcursor libxrandr libxi mesa`

## Utilisation

1. **Première fois** : choisissez identifiant et mot de passe (12 caractères minimum), puis enregistrez le fichier clé sur votre clé USB.
2. **Faites deux copies du fichier `.key`**, sur deux supports différents. Sans lui : aucune récupération possible.
3. Ajoutez vos lignes, **Enregistrer** (ou verrouillez : l'enregistrement est automatique).
4. **Sauvegarde** : copiez simplement l'exécutable. Il contient le coffre à jour.

## Modèle de sécurité

**Protège contre**
- le vol ou la perte de l'exécutable (inutilisable sans identifiants **et** fichier clé) ;
- la lecture du disque, d'une sauvegarde ou d'une copie du fichier ;
- les attaques par essais de mots de passe hors ligne (Argon2id + secret de 256 bits) ;
- la modification du fichier à votre insu (intégrité authentifiée).

**Ne protège pas contre**
- un ordinateur déjà compromis (logiciel espion, enregistreur de frappe) ;
- quelqu'un qui utilise votre session ouverte et déverrouillée ;
- un mot de passe faible, ou la perte de vos identifiants / fichier clé (aucune récupération par conception) ;
- le presse-papiers : un mot de passe copié y reste jusqu'à ce que vous le remplaciez.

**Limites connues** : pas d'import/export, pas de synchronisation, un seul coffre par exécutable,
exécutable non signé, antivirus parfois méfiants (le programme se réécrit lui-même pour enregistrer).

### Vérifier l'absence de traceur
Coffre n'ouvre aucune connexion réseau et n'envoie rien : c'est une règle du projet
(voir [SECURITY.md](SECURITY.md)). Ne me croyez pas sur parole :
```bash
cargo tree -p coffre | grep -iE "reqwest|hyper|ureq|curl|http|tokio"   # ne doit rien révéler d'inquiétant
cargo audit                                                            # vulnérabilités connues
```
Vous pouvez aussi lancer l'application avec le pare-feu bloquant sa sortie : elle fonctionne à l'identique.
Les seules communications sont locales (D-Bus pour le trousseau et le sélecteur de fichiers sous Linux).

## 🗂️ Structure du projet

```
coffre/
├── core/            Bibliothèque sans interface : tout ce qui est sensible, testé
│   └── src/         crypto · keyfile · session · container · keystore/ · generator · model
├── app/             Interface graphique (egui) : theme · icons · widgets · login_view · vault_view
├── assets/          Icône et bannière (générées par tools/make_assets.py)
├── packaging/linux/ Intégration au menu des applications
└── .github/         CI (tests, clippy, audit) et publication des versions
```
La séparation `core` / `app` garde le code sensible petit, relisible et testable sans interface.

## 📄 Licence

**[GNU GPL v3 ou ultérieure](LICENSE)** : vous pouvez utiliser, étudier et modifier Coffre librement ;
toute version modifiée et distribuée doit rester libre et publier son code source, ce qui permet à chacun
de vérifier qu'aucun traceur n'y a été ajouté.

---
<sub>**English summary** — Coffre is a portable password manager written in Rust: the encrypted vault is stored inside
the executable itself (no database, no hidden files). Unlock needs a username + password **and** a key file
(Argon2id + ChaCha20-Poly1305). The key can be remembered via Windows DPAPI, the Linux Secret Service keyring, or a
private 0600 file. Personal project, not independently audited. GPL-3.0-or-later.</sub>
