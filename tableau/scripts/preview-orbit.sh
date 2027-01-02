#!/bin/zsh
# Native previews only. Supply comma-separated view names and dark, light or both.
set -euo pipefail
cd "$(dirname "$0")/../.."
output=target/tableau/orbit-preview
if [[ "${1:-}" == live ]]; then output=target/tableau/orbit-live; fi
mkdir -p "$output"
TABLEAU_ORBIT_OUTPUT="$(mktemp -d "$PWD/$output/.render.XXXXXX")"
export TABLEAU_ORBIT_OUTPUT
trap 'rmdir "$TABLEAU_ORBIT_OUTPUT" 2>/dev/null || true' EXIT
export TABLEAU_PREVIEW_PAGES=OrbitStudy
export TABLEAU_ORBIT_VIEWS=${1:-all}
export TABLEAU_ORBIT_THEME=${2:-both}
if [[ ! -s "$output/worlds.png" || ! -s "$output/worlds-map.png" || ! -s "$output/weather.png" ]]; then
    export TABLEAU_ORBIT_NEED_ATLAS=1
fi
cargo test -p tableau --lib --quiet ui::tests::render_editor -- --ignored --exact --nocapture
if [[ "$TABLEAU_ORBIT_VIEWS" == catalog ]]; then
    mv "$TABLEAU_ORBIT_OUTPUT/planet-catalog.csv" "$output/"
    echo "Open $PWD/$output/planet-catalog.csv"
    exit 0
fi

# Encode each short native camera move in one pass. Preserve lossless stills.
for first in "$TABLEAU_ORBIT_OUTPUT"/solo-*-01.ppm(N); do
    base=${first%-01.ppm}
    ffmpeg -v error -y -start_number 1 -i "$base-%02d.ppm" -q:v 2 -pix_fmt yuvj444p -threads 1 "$base-%02d.jpg"
    for ppm in "$base"-??.ppm; do
        [[ -s "${ppm:r}.jpg" && -f "$ppm" && ! -L "$ppm" ]]
        mv "${ppm:r}.jpg" "$output/"
        unlink "$ppm"
    done
done
for ppm in "$TABLEAU_ORBIT_OUTPUT"/*.ppm "$TABLEAU_ORBIT_OUTPUT"/*.pgm(N); do
    png="${ppm:r}.png"
    ffmpeg -v error -y -i "$ppm" -frames:v 1 -threads 1 "$png"
    [[ -s "$png" && -f "$ppm" && ! -L "$ppm" ]]
    mv "$png" "$output/"
    unlink "$ppm"
done
if [[ "$TABLEAU_ORBIT_VIEWS" == live ]]; then
    echo "Open $PWD/$output/orbit.png"
    exit 0
fi
mv "$TABLEAU_ORBIT_OUTPUT/planets.js" "$output/"
cp tableau/scripts/orbit-review.html "$output/index.html"
echo "Open $PWD/$output/index.html"
