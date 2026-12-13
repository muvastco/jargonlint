#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Writes site/dist and site/dev, then runs each site lint and fails on any
warning: prettier on CSS and JSON, html-validate, markuplint and stylelint
on site/public, then vnu and a wrangler dry run on site/dist. With
--browser the script runs site/dist, then pa11y and lhci in a browser.
Run npm ci in site/ first.

Run: just site-lint
EOF2
}
set -euo pipefail
top="$(git rev-parse --show-toplevel)"
cd "${top}/site"

browser=0
case "${1:-}" in
  -h | --help)
    help_text
    exit 0
    ;;
  --browser) browser=1 ;;
  "") ;;
  *)
    echo "site: bad arg: $1" >&2
    exit 2
    ;;
esac

cargo run -q --release --example site -- dist
cargo run -q --release --example site -- dev

npx prettier --check .htmlvalidate.json .markuplintrc.json .pa11y.json .prettierrc.json .stylelintrc.json lighthouserc.json package.json wrangler.jsonc 'public/**/*.css'
npx html-validate --max-warnings 0 'public/**/*.html'
npx markuplint --no-allow-warnings --max-warnings 0 'public/**/*.html'
npx stylelint --max-warnings 0 'public/**/*.css'
java -jar node_modules/vnu-jar/build/dist/vnu.jar --Werror --also-check-css --also-check-svg dist/*.html dist/docs/*.html dist/assets/*.css dist/assets/*.svg
WRANGLER_SEND_METRICS=false npx wrangler deploy --dry-run

((browser == 1)) || exit 0
WRANGLER_SEND_METRICS=false npx wrangler dev --port 8787 &
server=$!
trap 'kill "${server}"' EXIT
for _ in {1..60}; do
  curl -sf -o /dev/null http://localhost:8787/ && break
  sleep 1
done
curl -sf http://localhost:8787/sitemap.xml |
  grep -o '<loc>[^<]*' |
  sed 's|<loc>https://jargonlint.com|http://localhost:8787|' |
  xargs -n1 npx pa11y --config .pa11y.json
npx lhci autorun
