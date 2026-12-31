#!/bin/sh
# D223: a package shows the modules that are published and hides the others.
#
#   check-published.sh <the package's plugin.json>
#
# Not published: a module with a file named for its slug in rack/unpublished/, which holds its
# changelog lines until it is. Probe is a test module and is always hidden (D175). Every other module
# must be shown. check-dist.sh runs this on each package; after `make -C rack dist` it runs
# anywhere on rack/dist/pocket-instruments/plugin.json. Needs jq, as the build does.
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "D223: $1"; exit 1; }
# tr: a jq on Windows may end its lines with \r.
slugs() { jq -r ".modules[] | select($1) | .slug" "$2" | tr -d '\r' | xargs; }
hidden=$(slugs '.hidden == true' "$1")
shown=$(slugs '.hidden != true' "$1")
[ -n "$hidden$shown" ] || fail "no module in $1, or it could not be read"
want=Probe
for f in "$here"/unpublished/*.md; do
    [ -e "$f" ] || continue # none left: the pattern itself
    want="$want $(basename "$f" .md)"
done
for m in $want; do
    case " $hidden " in
    *" $m "*) ;;
    *) fail "$m is not published and the package does not hide it: \"hidden\": true in its plugin.json entry (to publish it: docs/RELEASING.md)" ;;
    esac
done
for m in $hidden; do
    case " $want " in
    *" $m "*) ;;
    *) fail "$m is hidden and has no file in rack/unpublished/: a published module must be shown (docs/RELEASING.md)" ;;
    esac
done
echo "D223: shown in Rack's module browser: $shown; hidden: $hidden"
