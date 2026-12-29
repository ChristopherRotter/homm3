#!/usr/bin/env bash
# The three steps of a release that write to GitHub (E22 M3). Only the workflow runs them
# (.github/workflows/release.yml), never a person by hand: the first two its job `publish`, the third
# its job `image-version`, each job after a person approved it:
#
#   packaging/release/publish.sh image <image.tar> <name>
#       pushes the OCI archive to <name>, bit for bit as it was tried, under its digest alone, and
#       prints the digest. That replaces nothing, whatever is there, and gives nobody a version to
#       pull: a draft that is dropped has not used its version up.
#   packaging/release/publish.sh draft <version> <commit> <directory of files> <notes.md>
#       makes the draft release v<version> with the files. A draft creates no tag and is visible
#       to the repository's writers only: a person publishes it, which creates the tag at <commit>.
#   packaging/release/publish.sh version <name> <version> <digest> <commit> <directory of files>
#       once the release is published, from <commit> and with these very files: gives the image at
#       <digest> its version. A version that is there with another digest is refused, never
#       replaced; with the same one it is left.
#
# `image` and `version` need skopeo and `docker login` for the registry; `draft` and `version` need
# gh, GH_TOKEN and GITHUB_REPOSITORY.
set -euo pipefail

fail() {
    echo "publish: $*" >&2
    exit 1
}
usage="usage: packaging/release/publish.sh image <image.tar> <name>
       packaging/release/publish.sh draft <version> <commit> <directory> <notes.md>
       packaging/release/publish.sh version <name> <version> <digest> <commit> <directory>"
# For a trial against a registry of this machine: `--tls-verify=false`.
read -ra tls <<< "${SKOPEO_TLS:-}"

digest_of() {
    local manifest
    manifest=$(mktemp)
    skopeo inspect "${tls[@]}" --raw "$1" > "$manifest" || { rm -f "$manifest"; return 1; }
    echo "sha256:$(sha256sum < "$manifest" | cut -d' ' -f1)"
    rm -f "$manifest"
}
copy() {
    skopeo copy "${tls[@]/#--/--dest-}" "${@:3}" --all --preserve-digests "$1" "$2" >&2
}

case "${1:-}" in
    image)
        [ $# -eq 3 ] || fail "$usage"
        archive=oci-archive:$2
        digest=$(skopeo inspect --raw "$archive" | sha256sum | cut -d' ' -f1)
        digest=sha256:$digest
        # Nothing is asked before: what a registry says of a package that nobody has pushed to yet
        # differs, and under its own digest an image can only meet itself.
        copy "$archive" "docker://$3@$digest"
        pushed=$(digest_of "docker://$3@$digest") || fail "$3@$digest is not there after the push"
        [ "$pushed" = "$digest" ] || fail "$3@$digest is $pushed"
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
        [ -z "$there" ] || fail "there is a release or a draft v$version already: $there. A draft that is not wanted: delete it and run this job again"
        # plan.sh looked an hour or more ago. A release takes a tag that is there, whatever its commit.
        tags=$(gh api --paginate "repos/$repository/git/matching-refs/tags/v" --jq '.[].ref')
        ! grep -qxF "refs/tags/v$version" <<< "$tags" ||
            fail "there is a tag v$version already, which this release did not make: find out whose it is"
        gh release create "v$version" --repo "$repository" --draft --target "$commit" \
            --title "HoMMage $version, an unofficial rules engine for Heroes III" --notes-file "$notes" "$files"/* ||
            fail "the draft v$version is not complete: if one is there (https://github.com/$repository/releases), delete it and run this job again"
        ;;
    version)
        [ $# -eq 6 ] || fail "$usage"
        name=$2
        version=$3
        digest=$4
        commit=$5
        files=$6
        repository=${GITHUB_REPOSITORY:?the repository, as owner/name}
        [[ $digest =~ ^sha256:[0-9a-f]{64}$ ]] || fail "not an image's digest: $digest"
        # By its tag GitHub finds a published release only, no draft.
        published=$(gh api "repos/$repository/releases/tags/v$version" --jq '.draft | not') || published=
        [ "$published" = true ] ||
            fail "v$version is not published (or cannot be read): publish the draft, then run this job again"
        tagged=$(gh api "repos/$repository/git/ref/tags/v$version" --jq .object.sha)
        [ "$tagged" = "$commit" ] || fail "the tag v$version is at $tagged, the release was built from $commit"
        work=$(mktemp -d)
        trap 'rm -rf "$work"' EXIT
        gh release download "v$version" --repo "$repository" --dir "$work/files"
        diff <(cd "$files" && sha256sum -- *) <(cd "$work/files" && sha256sum -- *) >&2 ||
            fail "the files of v$version are not those this run made: take the release back, somebody changed it"
        target=docker://$name:$version
        if there=$(digest_of "$target" 2> "$work/problem"); then
            [ "$there" = "$digest" ] || fail "$name:$version is there already, as $there: a version is never replaced"
            echo "publish: $name:$version is there already, the same" >&2
        elif grep -q 'manifest unknown' "$work/problem"; then
            copy "docker://$name@$digest" "$target" "${tls[@]/#--/--src-}"
        else
            # Not known to be free: a registry that does not answer could hold another image there.
            fail "cannot tell whether $name:$version is there: $(cat "$work/problem")"
        fi
        now=$(digest_of "$target") || fail "$name:$version is not there after the push"
        [ "$now" = "$digest" ] || fail "$name:$version is $now, not $digest"
        echo "$name:$version is $digest"
        ;;
    *) fail "$usage" ;;
esac
