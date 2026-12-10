#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Runs each site lint on site/public, and fails on any warning: prettier
on CSS and JSON, html-validate, markuplint, stylelint, vnu and a wrangler
dry run. With --browser it runs the site, then pa11y-ci and lhci in a
browser. Run npm ci in site/ first.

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

mkdir -p public/img
cp ../assets/icon.svg public/icon.svg
cp ../assets/img/{go,rust,js,ts}.svg public/img/

npx prettier --check .htmlvalidate.json .markuplintrc.json .pa11yci.json .prettierrc.json .stylelintrc.json lighthouserc.json package.json wrangler.jsonc 'public/**/*.css'
npx html-validate --max-warnings 0 'public/**/*.html'
npx markuplint --no-allow-warnings --max-warnings 0 'public/**/*.html'
npx stylelint --max-warnings 0 'public/**/*.css'
java -jar node_modules/vnu-jar/build/dist/vnu.jar --Werror --also-check-css --also-check-svg public/*.html public/docs/*.html public/style.css public/icon.svg public/img/*.svg
WRANGLER_SEND_METRICS=false npx wrangler deploy --dry-run

((browser == 1)) || exit 0
WRANGLER_SEND_METRICS=false npx wrangler dev --port 8787 &
server=$!
trap 'kill "${server}"' EXIT
for _ in {1..60}; do
  curl -sf -o /dev/null http://localhost:8787/ && break
  sleep 1
done
npx pa11y-ci --config .pa11yci.json \
  --sitemap http://localhost:8787/sitemap.xml \
  --sitemap-find https://jargonlint.com \
  --sitemap-replace http://localhost:8787
npx lhci autorun
