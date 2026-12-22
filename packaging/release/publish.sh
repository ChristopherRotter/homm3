#!/usr/bin/env bash
# The two steps of a release that write to GitHub (E22 M3). Only the workflow's job `publish` runs
# them, after a person approved it (.github/workflows/release.yml); never by hand:
#
#   packaging/release/publish.sh image <image.tar> <name> <version>
#       pushes the OCI archive to <name>:<version>, bit for bit as it was tried, and prints its
#       digest. A version that is there already with another digest is refused, never replaced;
#       with the same one it is left (a run repeated after it failed later on).
#   packaging/release/publish.sh draft <version> <commit> <directory of files> <notes.md>
#       makes the draft release v<version> with the files. A draft creates no tag and is visible
#       to the repository's writers only: a person publishes it, which creates the tag at <commit>.
#
# `image` needs skopeo and `docker login` for the registry; `draft` needs gh, GH_TOKEN and
# GITHUB_REPOSITORY.
set -euo pipefail

fail() {
    echo "publish: $*" >&2
    exit 1
}
usage="usage: packaging/release/publish.sh image <image.tar> <name> <version>
       packaging/release/publish.sh draft <version> <commit> <directory> <notes.md>"

case "${1:-}" in
    image)
        [ $# -eq 4 ] || fail "$usage"
        archive=$2
        target=$3:$4
        # For a trial against a registry of this machine: `--tls-verify=false`.
        read -ra tls <<< "${SKOPEO_TLS:-}"
        digest=sha256:$(skopeo inspect --raw "oci-archive:$archive" | sha256sum | cut -d' ' -f1)
        problem=$(mktemp)
        trap 'rm -f "$problem"' EXIT
        if there=$(skopeo inspect "${tls[@]}" --raw "docker://$target" 2> "$problem" | sha256sum | cut -d' ' -f1); then
            [ "sha256:$there" = "$digest" ] || fail "$target is there already, as sha256:$there: a version is never replaced"
            echo "publish: $target is there already, the same" >&2
        elif grep -qE 'manifest unknown|name unknown' "$problem"; then
            skopeo copy "${tls[@]}" --all --preserve-digests "oci-archive:$archive" "docker://$target" >&2
        else
            # Not known to be free: a registry that does not answer could hold another image there.
            fail "cannot tell whether $target is there: $(cat "$problem")"
        fi
        pushed=sha256:$(skopeo inspect "${tls[@]}" --raw "docker://$target" | sha256sum | cut -d' ' -f1)
        [ "$pushed" = "$digest" ] || fail "$target is $pushed, not $digest"
        echo "$digest"
        ;;
    draft)
        [ $# -eq 5 ] || fail "$usage"
        version=$2
        commit=$3
        files=$4
        notes=$5
        repository=${GITHUB_REPOSITORY:?the repository, as owner/name}
        [[ $commit =~ ^[0-9a-f]{40}$ ]] || fail "not a commit: $commit"
        (cd "$files" && sha256sum --check --strict --quiet SHA256SUMS) || fail "$files: not what SHA256SUMS says"
        # Drafts too: this token sees them.
        there=$(gh api --paginate "repos/$repository/releases?per_page=100" \
            --jq ".[] | select(.tag_name == \"v$version\") | .html_url")
        [ -z "$there" ] || fail "there is a release or a draft v$version already: $there"
        gh release create "v$version" --repo "$repository" --draft --target "$commit" \
            --title "homm3 $version (unofficial)" --notes-file "$notes" "$files"/*
        ;;
    *) fail "$usage" ;;
esac
