#!/bin/bash
# Links the converter into ~/.local/bin and writes the Inkscape palette from palettes.json.
# The VectorCraft panel installs from VectorCraft itself: File › Open omarchy-icon-colors.wasm.
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
mkdir -p ~/.local/bin ~/.config/inkscape/palettes
ln -sfn "$PWD/bin/omarchy-icon-tpl" ~/.local/bin/omarchy-icon-tpl
ln -sfn "$PWD/bin/omarchy-icon-palettes" ~/.local/bin/omarchy-icon-palettes
python3 - > ~/.config/inkscape/palettes/omarchy-icon-roles.gpl <<'PY'
import json
d = json.load(open("palettes.json"))["palettes"][0]["roles"]
print("GIMP Palette\nName: Omarchy icon roles\nColumns: 11")
print("# Omarchy's Design colors: Tokyo Night's icon roles, no two alike, so omarchy-icon-tpl")
print("# can turn each back into its {{ role }} placeholder.")
for role, h in d.items():
    print("%3d %3d %3d\t%s" % (int(h[1:3], 16), int(h[3:5], 16), int(h[5:7], 16), role))
PY
echo "Installed omarchy-icon-tpl and the Inkscape palette \"Omarchy icon roles\"."
