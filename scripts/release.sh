#!/bin/sh
# Release steps for `cargo rake release`. Usage: scripts/release.sh <step>
#
#   check    refuse to go on unless this is a clean, up-to-date master
#   publish  publish every crate to crates.io
#   tag      create the signed vX.Y.Z tag
#   push     push master and the tag to every remote
#   github   create the GitHub release (generated notes, or the file named by
#            RELEASE_NOTES)
#
# Each step skips work that is already done, so a release that fails part way
# can be resumed by running `cargo rake release` again.
set -eu
cd "$(dirname "$0")/.."

GH_REPO=rustyhorde/vergen
export GH_REPO
CRATES="vergen-lib vergen vergen-git2 vergen-gitcl vergen-gix vergen-pretty"

die() {
    echo "release: $*" >&2
    exit 1
}

crate_version() {
    sed -n 's/^version = "\(.*\)"$/\1/p' "$1/Cargo.toml" | head -n 1
}

VERSION=$(crate_version vergen)
[ -n "$VERSION" ] || die "could not read the version from vergen/Cargo.toml"
TAG="v$VERSION"

check() {
    [ "$(git symbolic-ref --short -q HEAD)" = master ] || die "not on master"
    [ -z "$(git status --porcelain)" ] || die "the working tree is not clean"
    for crate in $CRATES; do
        [ "$(crate_version "$crate")" = "$VERSION" ] || die "$crate is not at $VERSION"
    done
    [ -z "${RELEASE_NOTES:-}" ] || [ -r "$RELEASE_NOTES" ] || die "cannot read $RELEASE_NOTES"
    gh auth status >/dev/null || die "gh is not logged in"

    # Find an unreachable or diverged remote now, not after publishing
    for remote in $(git remote); do
        git fetch --quiet --no-tags "$remote" master || die "cannot fetch master from $remote"
        git merge-base --is-ancestor FETCH_HEAD HEAD || die "$remote has commits that are not in master"
        if [ "$remote" = gh ] && [ "$(git rev-parse FETCH_HEAD)" != "$(git rev-parse HEAD)" ]; then
            die "master has commits that are not on gh"
        fi
    done

    if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
        [ "$(git rev-parse "$TAG^{commit}")" = "$(git rev-parse HEAD)" ] ||
            die "$TAG already exists on another commit; was the version bumped?"
    fi
    echo "Ready to release $VERSION"
}

publish() {
    set --
    for crate in $CRATES; do
        index=$(curl -fsS "https://index.crates.io/ve/rg/$crate") || die "cannot query crates.io for $crate"
        if printf '%s\n' "$index" | grep -qF "\"vers\":\"$VERSION\""; then
            echo "$crate $VERSION is already published"
        else
            set -- "$@" -p "$crate"
        fi
    done
    # cargo works out the order and waits for each crate to reach the index
    [ $# -eq 0 ] || cargo publish "$@"
}

tag() {
    if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
        echo "$TAG already exists"
    else
        git tag -s "$TAG" -m "$TAG"
    fi
}

push() {
    for remote in $(git remote); do
        git push "$remote" master "refs/tags/$TAG"
    done
}

github() {
    if gh release view "$TAG" >/dev/null 2>&1; then
        echo "GitHub release $TAG already exists"
    elif [ -n "${RELEASE_NOTES:-}" ]; then
        gh release create "$TAG" --verify-tag --title "vergen $VERSION" --notes-file "$RELEASE_NOTES"
    else
        gh release create "$TAG" --verify-tag --title "vergen $VERSION" --generate-notes
    fi
}

case "${1:-}" in
check | publish | tag | push | github) "$1" ;;
*) die "usage: scripts/release.sh check|publish|tag|push|github" ;;
esac
