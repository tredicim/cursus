# Branch protection

`main` is protected by a repository ruleset called `main protection`. It targets
the default branch and applies to every push and merge. Organization admins can
bypass it for emergencies; everyone else goes through a pull request.

This page is the source of truth for the settings. If the repository and this
page disagree, the repository is wrong: fix the ruleset or open a pull request
to update this file.

## Rules

| Rule | Setting |
| --- | --- |
| Deletion | Blocked |
| Force push | Blocked (`non_fast_forward`) |
| Pull request before merging | Required |
| Approving reviews | 1 |
| Dismiss stale reviews on new commits | Yes |
| Review conversations | All resolved |
| Required status checks | See below |
| Branch up to date before merging | Required |
| Merge methods | Merge commit, squash, rebase |

Bypass: the `OrganizationAdmin` role, with `bypass_mode: always`. This exists so
a solo maintainer is not locked out by the approval requirement, which GitHub
does not let an author satisfy on their own pull request. Use it only to unblock
the repository, not to skip review on a normal change.

## Required checks

Every check below must pass before a pull request can merge. They come from the
workflows in `.github/workflows/`:

| Check | Workflow | Job |
| --- | --- | --- |
| `check (ubuntu-latest)` | `ci.yml` | `check` |
| `check (macos-latest)` | `ci.yml` | `check` |
| `check (windows-latest)` | `ci.yml` | `check` |
| `cargo deny` | `ci.yml` | `deny` |
| `conventional commit` | `pr-title.yml` | `lint` |

`ci.yml` runs `cargo fmt --all --check`, `cargo clippy --all-targets -- -D
warnings` and `cargo test --workspace` on all three operating systems, then
`cargo deny check` on Linux. `pr-title.yml` checks the pull request title
against the Conventional Commits types listed in [CONTRIBUTING.md](../CONTRIBUTING.md#commits).

Because the branch must be up to date, rebase or merge `main` into your branch
after someone else lands a change.

## First-time contributors

Workflows triggered by a pull request from a first-time contributor wait in the
`action_required` state until a maintainer approves the run. Approve it from the
pull request's **Checks** tab, or with:

```sh
gh api -X POST repos/tredicim/cursus/actions/runs/<run-id>/approve
```

Until then the required checks do not report and the pull request stays
unmergeable. This is expected, not a failing build.

## Applying the settings

The ruleset is repository-level, so it needs a token with **Administration:
write** for `tredicim/cursus`. The current fine-grained token does not have that
permission, so changes go through the web UI:

1. Open **Settings → Rules → Rulesets → `main protection`**.
2. Update the rules to match the tables above.
3. Confirm the bypass list still contains only `OrganizationAdmin`.

To create the ruleset from scratch with a suitably scoped token:

```sh
gh api -X POST repos/tredicim/cursus/rulesets --input ruleset.json
```

with `ruleset.json` containing the settings above, for example:

```json
{
  "name": "main protection",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["~DEFAULT_BRANCH"], "exclude": [] } },
  "bypass_actors": [
    { "actor_id": 1, "actor_type": "OrganizationAdmin", "bypass_mode": "always" }
  ],
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "required_status_checks": [
          { "context": "check (ubuntu-latest)" },
          { "context": "check (macos-latest)" },
          { "context": "check (windows-latest)" },
          { "context": "cargo deny" },
          { "context": "conventional commit" }
        ]
      }
    }
  ]
}
```

Verify the result with:

```sh
gh api repos/tredicim/cursus/rulesets
```
