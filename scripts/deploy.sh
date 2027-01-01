#!/usr/bin/env bash
# Deploy the pushed commit. The new build runs on a spare port of the server and every page of the sitemap must answer
# before it replaces the live one; if the live site then fails, the previous version comes back by itself.
#   npm run deploy              deploy
#   npm run deploy -- --check   every step except replacing the live site
# Needs Docker, `gh`, `saola` and .deploy.env (see .deploy.env.example).
set -euo pipefail
cd "$(dirname "$0")/.."
APP=saola-docs # binary, system user, and `$APP-web` is the systemd service

[[ -f .deploy.env ]] && source .deploy.env
: "${DEPLOY_HOST:?Create .deploy.env from .deploy.env.example}" "${DEPLOY_DEST:?Set DEPLOY_DEST in .deploy.env}" "${DEPLOY_ORIGIN:?Set DEPLOY_ORIGIN in .deploy.env}"
[[ "$DEPLOY_DEST" =~ ^/var/www/[A-Za-z0-9_-]+$ ]] || { echo 'DEPLOY_DEST must be a folder directly in /var/www' >&2; exit 1; }
[[ $# == 0 || "$*" == --check ]] || { echo "Unknown option: $*" >&2; exit 1; }

[[ -z "$(git status --porcelain)" ]] || { echo 'Commit all changes before deploying' >&2; exit 1; }
git fetch --quiet origin main
SHA="$(git rev-parse HEAD)"
REV="$(git rev-parse --short HEAD)"
[[ "$SHA" == "$(git rev-parse origin/main)" ]] || { echo 'HEAD is not origin/main: push or pull first' >&2; exit 1; }
CI="$(gh run list --workflow ci.yml --commit "$SHA" --limit 1 --json databaseId -q '.[].databaseId')"
[[ -n "$CI" ]] || { echo "GitHub has no CI run for $REV yet, try again in a moment" >&2; exit 1; }
echo "→ $REV: $(git log -1 --format=%s)"

# A clean clone: what is deployed is the commit, whatever happens in this folder meanwhile.
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
git clone --quiet . "$WORK/src"
mkdir "$WORK/out"
(cd "$WORK/src" && cp .env.example .env && npm ci --no-audit --no-fund --loglevel=error && npm run -s build)
perl -pi -e "s/\\?v=[0-9A-Za-z._-]+/?v=$REV/g" "$WORK/src/resources/views/_system/app.html"

# Cross-compiled in a container of this computer's own architecture: emulating x86_64 takes ten times longer.
docker run --rm -v "$WORK/src":/src:ro -v "$WORK/out":/out -v "$APP-rel-target":/target \
    -v "$APP-cargo-registry":/usr/local/cargo/registry -w /src rust:bookworm bash -ec "
        apt-get update -qq
        apt-get install -y -qq gcc-x86-64-linux-gnu g++-x86-64-linux-gnu libc6-dev-amd64-cross cmake >/dev/null 2>&1
        rustup --quiet target add x86_64-unknown-linux-gnu
        export CARGO_TARGET_DIR=/target CARGO_BUILD_BUILD_DIR=/target CARGO_INCREMENTAL=0
        export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc
        export CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc CXX_x86_64_unknown_linux_gnu=x86_64-linux-gnu-g++
        cargo build --release --locked --quiet --target x86_64-unknown-linux-gnu
        cp /target/x86_64-unknown-linux-gnu/release/$APP /out/"

# The tests run in CI, on this same commit.
gh run watch "$CI" --exit-status >/dev/null || { echo "CI failed for $REV: gh run view $CI" >&2; exit 1; }

remote() { ssh -o BatchMode=yes -o ConnectTimeout=15 "$DEPLOY_HOST" "APP='$APP' DEST='$DEPLOY_DEST' ORIGIN='$DEPLOY_ORIGIN' REV='$REV' bash -s"; }

ssh -o BatchMode=yes -o ConnectTimeout=15 "$DEPLOY_HOST" "mkdir -p '$DEPLOY_DEST.new'"
rsync -az --delete --exclude .DS_Store "$WORK/out/$APP" "$WORK"/src/{lang,public,resources} "$DEPLOY_HOST:$DEPLOY_DEST.new/"

remote <<'TRY'
set -euo pipefail
PORT=8031
cd "$DEST.new"
! ss -ltn | grep ":$PORT " >/dev/null || { echo "Port $PORT is taken on the server" >&2; exit 1; }
cp -p "$DEST/.env" .env
mkdir -p storage/app storage/logs
# A copy of the live database, so migrations are tried too.
python3 -c "import sqlite3; sqlite3.connect('$DEST/storage/app/docs.sqlite').backup(sqlite3.connect('storage/app/docs.sqlite'))"
chown -R "$APP:$APP" .
chmod 755 . "$APP"
# An array, not a function: `$!` must be the app itself for the trap to stop it.
as_app=(setpriv --reuid="$APP" --regid="$APP" --init-groups)
"${as_app[@]}" "./$APP" migrate --force </dev/null
"${as_app[@]}" "./$APP" serve --host 127.0.0.1 --port "$PORT" >storage/logs/try.log 2>&1 &
trap 'kill $! 2>/dev/null || true; wait' EXIT
# In production the server only answers to the host of APP_URL.
get() { curl -s --max-time 20 -H "Host: ${ORIGIN#*://}" -H 'X-Forwarded-Proto: https' "$@"; }
for _ in {1..40}; do get -f -o /dev/null "http://127.0.0.1:$PORT/up" && break; sleep 0.5; done

pages=0 bad=0
for url in $(get "http://127.0.0.1:$PORT/sitemap.xml" | grep -o '<loc>[^<]*' | sed 's/<loc>//'); do
    pages=$((pages + 1))
    get -f "http://127.0.0.1:$PORT${url#"$ORIGIN"}" | grep -F "rel=\"canonical\" href=\"$url\"" >/dev/null || { bad=$((bad + 1)); echo "WRONG PAGE $url" >&2; }
done
for file in /saola/web/web.css /saola/web/web.js; do get -f -o /dev/null "http://127.0.0.1:$PORT$file" || { bad=$((bad + 1)); echo "MISSING $file" >&2; }; done
echo "→ Tried on the server: $pages pages, $bad problems"
((pages > 0 && bad == 0)) || { tail -20 storage/logs/try.log >&2; exit 1; }
TRY

if [[ "${1:-}" == --check ]]; then
    ssh -o BatchMode=yes "$DEPLOY_HOST" "rm -rf '$DEPLOY_DEST.new'"
    echo "✓ $REV is ready, the live site was not touched"
    exit 0
fi

remote <<'SWAP'
set -euo pipefail
trap '' HUP # a lost connection must not stop this half way
backups="/var/backups/$APP"
backup="$backups/$(date -u +%Y%m%dT%H%M%SZ)-before-$REV"
db="$DEST/storage/app/docs.sqlite"
(
    umask 077
    mkdir -p "$backup"
    python3 -c "import sqlite3; sqlite3.connect('$db').backup(sqlite3.connect('$backup/docs.sqlite'))"
    tar -C "$DEST" -czf "$backup/app.tar.gz" "$APP" lang public resources .env
    tar -tzf "$backup/app.tar.gz" >/dev/null
)
echo "→ Backup on the server: $backup"

# `.env` and `storage` of the live site are never replaced.
put() {
    for folder in lang public resources; do rsync -a --delete "$1/$folder/" "$DEST/$folder/" || return 1; done
    install -o "$APP" -g "$APP" -m 755 "$1/$APP" "$DEST/$APP.tmp" && mv "$DEST/$APP.tmp" "$DEST/$APP"
}
migrate() { (cd "$DEST" && setpriv --reuid="$APP" --regid="$APP" --init-groups "./$APP" migrate --force </dev/null); }
healthy() {
    for _ in {1..40}; do
        curl -skf --max-time 10 -o /dev/null --resolve "${ORIGIN#*://}:443:127.0.0.1" "$ORIGIN/docs/introduction" && return 0
        sleep 0.5
    done
    return 1
}

if systemctl stop "$APP-web" && put "$DEST.new" && migrate && systemctl start "$APP-web" && healthy; then
    echo "$REV" >"$DEST/.deployed-revision"
    rm -rf "$DEST.new"
    ls -1d "$backups"/20* | sort | head -n -5 | xargs -r rm -rf
    exit 0
fi
echo '✗ The new version does not work, going back to the previous one' >&2
journalctl -u "$APP-web" -n 20 --no-pager >&2 || true
systemctl stop "$APP-web" || true
mkdir "$backup/app"
tar -C "$backup/app" -xzf "$backup/app.tar.gz"
put "$backup/app" || true # start it whatever happened
rm -rf "$backup/app" "$db-wal" "$db-shm"
install -o "$APP" -g "$APP" -m 644 "$backup/docs.sqlite" "$db"
systemctl start "$APP-web"
healthy && echo 'The previous version is running again' >&2 || echo 'THE SITE IS DOWN' >&2
exit 1
SWAP

curl -fsS --max-time 20 -o /dev/null "$DEPLOY_ORIGIN/"
echo "✓ $DEPLOY_ORIGIN is running $REV"
