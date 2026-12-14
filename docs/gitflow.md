# Gitflow

| Branch | Starts from | Pull request target | Purpose |
| --- | --- | --- | --- |
| `main` | Repository default branch | — | Public release history; default branch |
| `develop` | `main` | — | Integration for the next release |
| `feature/<topic>` | `develop` | `develop` | New behavior |
| `fix/<topic>` and other task prefixes | `develop` | `develop` | Routine changes |
| `release/<version>` | `develop` | `main`, then `main` to `develop` | Stabilization and release |
| `hotfix/<topic>` | `main` | `main`, then `main` to `develop` | Urgent released-version fix |

Release and hotfix promotions must originate in this repository. External
contributors use forks for ordinary task branches. Maintainers may target a
`release/*` branch with a `fix/*`, `hotfix/*`, `docs/*`, `chore/*`, or Dependabot
branch. Dependabot security updates may target `main`; back-merge them into
`develop` afterward. This exception is restricted to GitHub's Dependabot identity.

`main` and `develop` are permanent branches. Create short-lived branches only
for approved work. Nested task names are supported. Rules target both
`release/**/*` and `hotfix/**/*`.

Use merge commits for promotions and back-merges. Squash-only merging and linear
history enforcement are incompatible with this chosen Gitflow topology. Automatic
branch deletion is disabled so merging a back-merge cannot delete `main`. Delete
finished task branches deliberately after checking their work was integrated.

Protected integration and release branches require pull requests, resolved
conversations, stale-approval dismissal, and current required checks. Use the
shared project standard of independent review with exact source and validation
evidence. Do not add a separate owner sign-off or formal GitHub approval when
the applicable live branch rules require none. Check those rules at integration
time and satisfy any approvals they actually require. No force pushes are
allowed, and permanent branches cannot be deleted.

Read the live branch rules before requesting or performing an integration.
Routine independently reviewed work follows the normal merge path that those
rules permit. This document grants no permission to weaken protections or invoke
a bypass. Required checks, release controls and project-specific restrictions
remain in effect.

After release approval, tag the tested `main` commit as `vX.Y.Z`, then create a
GitHub Release with compatibility notes, checksums and provenance for any
assets. Verify tag and release protections at that time. This workflow does not
start release automation or deployment.
