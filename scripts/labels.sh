#!/usr/bin/env bash
# Creates or updates the repository's labels from the one list below, which
# CONTRIBUTING.md ("Issues and labels", "Findings and root causes") says how
# to use. It is the one place a label's meaning is written: the docs and the
# skills point here. Safe to run again: a label that exists takes the list's
# colour and description. `bug` and `enhancement` are renamed to type:bug and
# type:feature, so their issues keep them. A label the list doesn't name is
# left alone: retire one by hand.
#
#   scripts/labels.sh
#
# Needs gh, logged in as someone who can edit the repository's labels.
set -euo pipefail

list=$(cat <<'LABELS'
# The type: one per issue.
type:bug|d73a4a|Doesn't do what the docs or the code say|bug
type:feature|a2eeef|Something new it should do|enhancement
type:finding|fbca04|Noticed by a review or an agent, not a must-fix: one finding per issue
type:root|5319e7|A root cause from a five-whys pass, with the findings it explains

# Where a finding or a root cause stands.
needs-5whys|e99695|A finding waiting for the next five-whys pass
rooted|c5def5|A finding a type:root issue explains, closed as a duplicate of it
scheduled|0e8a16|A root cause ranked in the roadmap

# The area: findings, root causes, PRs, and the scope of commits and branches
# (CONTRIBUTING.md, "Areas and scopes"). One line each, as
# area:<name>|bfd4f2|<what it covers>||<the paths it lives in>: the paths are
# patterns, space-separated, matched as bash's [[ == ]] does (* matches any
# characters, / too). An area is a concern, not always a directory, so two
# areas' paths can overlap. scripts/areas.sh names the areas a change's paths
# fall in. Every tracked file is in an area or on the unmapped list below.
# The issue forms' dropdowns copy the names, since GitHub can't read this file;
# scripts/check-labels.sh checks them, that each pattern matches a file, and
# that no file is left out unlisted.
area:setup|bfd4f2|The manual and its layers, the church's setup history and votes, charges and terms||crates/domain/src/catalog.rs crates/domain/src/setup.rs crates/domain/src/lib.rs crates/domain/data/* examples/* crates/server/src/access/setup.rs crates/server/migrations/0002_*
area:board|bfd4f2|Board meetings, the agenda, actas and point slips, activities and the annual plan||crates/domain/src/agenda.rs crates/domain/src/acta.rs crates/domain/src/activity.rs crates/server/src/access/board.rs crates/server/migrations/0001_* crates/server/migrations/0004_*
area:roster|bfd4f2|The church's places, regular services (horario), programs and their turns||crates/domain/src/roster.rs crates/domain/src/schedule.rs
area:access|bfd4f2|Signing in through WorkOS, sessions, and who may do what||crates/domain/src/access.rs crates/server/src/access/mod.rs crates/server/src/access/sign_in.rs crates/server/src/access/workos.rs crates/server/migrations/0003_*
area:server|bfd4f2|The HTTP API, the SQLite store, startup and the test harness||crates/server/src/api.rs crates/server/src/store.rs crates/server/src/main.rs crates/server/src/testing.rs crates/server/migrations/*
area:web|bfd4f2|The SvelteKit front end, and the window the developer tries it in||window/* web/package.json web/bun.lock web/tsconfig.json web/vite.config.ts web/src/app.html web/src/style.css web/src/lib/* web/src/routes/*
area:docs|bfd4f2|The README and the contributor docs||README.md CONTRIBUTING.md AGENTS.md CLAUDE.md docs/*
area:release|bfd4f2|CI, the Docker image, the workspace and dependency manifests, the repo's scripts||.github/* scripts/* Dockerfile .dockerignore Cargo.toml Cargo.lock .cargo/* crates/*/Cargo.toml

# Left out of every area on purpose, as "# unmapped: <pattern>: <why>". The
# pattern matches as an area's does; scripts/check-labels.sh reads these lines.
# unmapped: web/src/generated/*: exported from crates/domain by cargo test, so it changes with the domain change behind it
# unmapped: LICENSE: the licence, no code
# unmapped: .gitignore: the ignore list, touched by any area

# The severity: findings, who is hurt. Worst first, which is how they score
# (CONTRIBUTING.md, "Findings and root causes", step 3). The finding form's
# dropdown copies these lines, checked by scripts/check-labels.sh.
sev:church|b60205|Records a wrong vote, loses the setup or an acta, or lets someone do what their charge doesn't allow
sev:officer|d93f0b|Misleads an officer, or blocks what their charge lets them do
sev:dev|fef2c0|Code shape, docs, tests: only a developer notices

# The reach: findings, how what hurts is reached in use. Each has a weight in
# CONTRIBUTING.md ("Findings and root causes", step 3). The finding form's
# dropdown copies these lines but reach:contrived (CONTRIBUTING.md, "Findings
# and root causes", step 1); checked by scripts/check-labels.sh.
reach:normal|0052cc|Whoever the severity names (an officer, or a developer) hits it doing their job
reach:unusual|5ebeff|Real but uncommon: an odd vote, two officers editing at once, a mid-year church year, a typo
reach:contrived|ededed|Only constructed inputs reach it, like year 99999 or two votes in the same millisecond

# The kind of cause: root causes, one each.
cause:no-owner|d4c5f9|No single owner for a state or a decision
cause:rule-duplicated|d4c5f9|One rule written in several places
cause:unstated-assumption|d4c5f9|An assumption never written down
cause:unbounded-dependency|d4c5f9|A dependency whose time or cost has no bound
cause:harness-blind|d4c5f9|The checks can't see it
cause:process|d4c5f9|How the work is done, not the code

# How issues and PRs are closed or merged.
wontfix|ffffff|Decided against: closed with a one-line reason
no-changelog|cfd3d7|No changelog entry needed: nobody would notice this change (a refactor, tests)
LABELS
)

if grep -q '{{' <<<"$list"; then
    echo "labels.sh still has a {{...}} slot: fill it in first" >&2
    exit 2
fi

existing=$(gh label list --limit 1000 --json name --jq '.[].name')
has() { grep -qxF -- "$1" <<<"$existing"; }

# Each line: name|colour|description|the old name it is renamed from|paths.
# Only area: lines have paths (scripts/areas.sh reads them).
while IFS='|' read -r name color description old _paths; do
    [[ -z $name || $name == '#'* ]] && continue
    if [[ -n $old ]] && has "$old" && ! has "$name"; then
        gh label edit "$old" --name "$name" --color "$color" --description "$description"
        echo "renamed $old to $name"
        continue
    fi
    if [[ -n $old ]] && has "$old"; then
        echo "both $old and $name exist: move $old's issues to $name by hand" >&2
    fi
    gh label create "$name" --color "$color" --description "$description" --force
done <<<"$list"
