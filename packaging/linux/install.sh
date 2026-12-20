#!/bin/sh
# Ajoute Coffre au menu des applications (pour l'utilisateur courant uniquement).
# IMPORTANT : le binaire doit rester dans un dossier où VOUS pouvez écrire (ex. ~/Applications/coffre),
# car le coffre est enregistré à l'intérieur du fichier. Ne l'installez pas dans /usr/bin.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$APPS"
cat > "$APPS/coffre.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Coffre
Comment=Gestionnaire de mots de passe portable
Exec=$DIR/coffre
Icon=$DIR/coffre.png
Terminal=false
Categories=Utility;Security;
DESKTOP
echo "Coffre ajouté au menu des applications ($APPS/coffre.desktop)."
