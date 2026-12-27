#!/usr/bin/env bash
# Writes crates/wish-app/licenses/THIRD-PARTY-LICENSES.txt: the licence of every
# crate in the app (cargo-about, see about.toml), then what the app embeds that
# cargo-about doesn't list: HeroGPUI's NOTICE (Apache-2.0 asks to pass it on: it
# credits HeroUI and the Lucide icons HeroGPUI ships), the Lucide icons the app
# keeps in wish-ui/icons, and the Inter font.
#
# Run it after changing Cargo.lock, and commit the file: the app shows it on its
# Credits page and every release archive holds it. The CI fails when it is stale.
#
#   nix shell nixpkgs#cargo-about -c tools/third-party-licenses.sh
#
# It fails when a crate's licence is not one about.toml accepts.
set -euo pipefail
cd "$(dirname "$0")/.."

out=crates/wish-app/licenses/THIRD-PARTY-LICENSES.txt
crates=$(mktemp)
trap 'rm -f "$crates"' EXIT

cargo-about generate --locked --offline about.hbs -o "$crates"

herogpui=$(cargo metadata --format-version 1 --locked --offline \
  | jq -r '.packages[] | select(.name == "herogpui-components") | .manifest_path')
herogpui=$(dirname "$herogpui")

section() {
  printf '\n%s\n%s\n\n' "--------------------------------------------------------------------------------" "$1"
  cat "$2"
}

{
  cat "$crates"
  section "HeroGPUI's NOTICE (HeroGPUI is Apache-2.0, listed above)" \
    "$herogpui/NOTICE"
  section "Lucide icons, in HeroGPUI and in wish-ui/icons (ISC; some icons from Feather, MIT)" \
    crates/wish-ui/icons/LICENSE
  section "Inter font (SIL Open Font License 1.1)" \
    crates/wish-ui/fonts/Inter-OFL.txt
} > "$out"
echo "$out: $(wc -c < "$out") bytes"
