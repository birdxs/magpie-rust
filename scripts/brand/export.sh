#!/bin/sh
# Exports PNG and favicon files from the hand-written SVGs in assets/.
# Needs Google Chrome (headless, no window) and python3. Run from the repo root:
#   sh scripts/brand/export.sh
set -eu
chrome=${CHROME:-"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"}
root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

# shot SVG WIDTH HEIGHT OUT.png: render SVG scaled to WIDTHxHEIGHT, transparent.
shot() {
    cat > "$work/page.html" <<HTML
<!doctype html><html><head><style>html,body{margin:0;background:transparent}img{display:block}</style></head>
<body><img src="file://$root/$1" width="$2" height="$3"></body></html>
HTML
    "$chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
        --default-background-color=00000000 --window-size="$2,$3" \
        --screenshot="$work/out.png" "file://$work/page.html" >/dev/null 2>&1
    mv "$work/out.png" "$root/$4"
    echo "wrote $4"
}

for size in 16 32 48 180 192 512; do
    shot assets/logo-mark.svg "$size" "$size" "assets/logo-mark-$size.png"
done
shot assets/logo.svg 600 160 assets/logo.png
python3 -I scripts/brand/ico.py assets/favicon.ico assets/logo-mark-16.png assets/logo-mark-32.png assets/logo-mark-48.png
rm -f assets/logo-mark-48.png
