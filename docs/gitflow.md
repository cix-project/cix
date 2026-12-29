# Gitflow

Use this guide for pull requests to the public CIX product repository. Confirm
the work is within the [approval record](activation.md) and current owner
instructions before starting. The public CIX Operations repository has its
own integration path. Keep operations changes there and credentials and
restricted evidence in their approved stores.

| Branch | Starts from | Pull request target | Purpose |
| --- | --- | --- | --- |
| `main` | — | — | Default branch and public release history |
| `develop` | `main` | — | Integration for the next release |
| `feature/<topic>` | `develop` | `develop` | Feature or scoped improvement |
| `fix/*`, `docs/*`, `chore/*`, `refactor/*`, `test/*`, `build/*`, `ci/*` | `develop` | `develop` | Routine changes |
| `release/<version>` | `develop` | `main`, then `main` to `develop` | Stabilization and release |
| `hotfix/<topic>` | `main` | `main`, then `main` to `develop` | Urgent released-version fix |

External contributors use forks for ordinary task branches. Promotions,
back-merges and stabilization pull requests originate in this repository.
Maintainers can target `release/*` from `fix/*`, `hotfix/*`, `docs/*` or
`chore/*`, and can target `hotfix/*` from `fix/*`, `docs/*`, `chore/*` or
`test/*`. The route check also permits `hotfix/*` from this repository into
`develop`. Dependabot branches from this repository can target `main`,
`develop` or `release/*` when authored by GitHub's Dependabot identity.
Back-merge Dependabot changes to `main` into `develop`.

`main` and `develop` are permanent branches. Create short-lived branches only
for approved work. Nested task names are supported. Rules target both
`release/**/*` and `hotfix/**/*`.

Use merge commits for promotions and back-merges. Squash-only merging and linear
history enforcement are incompatible with this chosen Gitflow topology. Automatic
branch deletion is disabled so merging a back-merge cannot delete `main`. Delete
finished task branches deliberately after checking their work was integrated.

Protected integration and release branches require pull requests, resolved
conversations, stale-approval dismissal and current required checks. Verify the
live rules for the target branch, including any formal approvals, before
integration. Obtain independent review of the exact candidate against its
current base and record the applicable validation. The authorized writer uses
the normal protected merge path. Preserve the workflow guard described in the
[approval record](activation.md) and follow all publication and release controls.
Force pushes and deletion of permanent branches are prohibited.

After release approval, tag the tested `main` commit as `vX.Y.Z`, then create a
GitHub Release with compatibility notes, checksums and provenance for any assets.
Verify the live tag protections and tag-creation authority before tagging.
The intended rule reserves tag creation for organization owners and protects
tags against updates and deletion. Keep release automation and deployment
inactive during preparation.
