# Owner activation

The repository contains an allowlisted native Rust CLI/SDK source candidate.
Source presence and the existing build/test commands do not establish product
acceptance or activation. The approval record below and current owner
instructions govern activation; repository existence or a passing check is not
permission to activate or release the product.

1. Record the owner's approval, its scope, and date in this document via a reviewed
   setup change. Never infer approval from elapsed time or completion of setup.
2. Confirm the exact source checkout and history to import. Review secrets, private
   data, licenses, third-party notices, and artifact sizes before uploading them.
3. Establish real product build, test, fuzzing, and reproducible benchmark commands.
   Require the applicable checks; a passing scaffold check is insufficient.
4. Confirm security scanning and branch rules from GitHub read-back evidence.
5. Only after the approval is recorded, an owner may set repository Actions variable
   `CIX_DEVELOPMENT_APPROVED=true` and update the paused notices.
6. Connect Codex to this repository with only the required repository access and
   select the intended development environment. Existing remotes remain unchanged
   until source migration is specifically approved.

The Gitflow policy check fails pull requests while the repository variable is
unset or false. Push checks still verify setup files. The variable is a workflow
guard, not a substitute for GitHub access control; authorized administrators can
change it. No CI job has permission to activate the repository.

## Approval record

Status: **bounded ordinary develop source intake commissioning authorized;
live intake, product activation and publication not established here**.

### 8 October 2026 — separate public Gitflow workflow input

The owner confirmed the saved CIX_DEVELOPMENT_APPROVED variable; the
verification recorded true at the public repository and Gitflow reruns passed
at the original heads of [public import PR #2](https://github.com/cix-project/cix/pull/2)
and [public correction PR #3](https://github.com/cix-project/cix/pull/3).
The correction PR passed the three required checks; the import PR still had
dependency and CodeQL failures. This established the bounded variable change
and its Gitflow result, not product release, main promotion, service admission,
review waivers or integrated acceptance. The exact historical broader approval
scope has not been established by this source review.

### Repository scope

The product and CIX Operations are separate public repositories. The earlier
references to a private destination describe the original commissioning
context. Visibility does not transfer authority between repositories. Keep
all existing release, benchmark and operational restrictions in force.

### 22–23 December 2026 — source intake commissioning

The owner authorized commissioning ordinary project source delivery across the
portfolio through one shared scheduler and the existing protected routes. For
this public repository, that means current develop, assigned public source
issues, independently reviewed exact changes, required checks and verified
publisher custody. It does not authorize private operations source, release,
distribution, benchmarks, service activation, credential expansion, bypasses
or main promotion. The public and private repositories remain separate
destinations; ambiguous issue scope is not an intake selector.

Read-back on 23 December 2026 confirmed CIX_DEVELOPMENT_APPROVED=true
(last updated 8 October 2026 11:20:15 UTC) and protected develop at
882480da5a734de0ac3650f394961397011221b7. The existing required-check,
pull-request, non-fast-forward and deletion rules remain applicable. This
record reconciles observed workflow state and current owner direction; it
does not change a setting or assert that unattended checkout, validation or
publication has been commissioned. Complete and verify the existing handoff
and applicable protected checks before any issue delivery; preserve any
unresolved security, release or custody obligations.
