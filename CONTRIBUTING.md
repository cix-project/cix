# Contributing

Product contributions require owner-approved scope. Consult the
[approval record](docs/activation.md) for the bounded `develop` commissioning
scope and the controls on activation and release. Prepare repository maintenance
only when it is within the current owner-authorized scope.

Discuss substantial changes with the owner before implementation. Use the
existing issue for work admitted through the delivery process.
Use bug reports for reproducible defects, feature requests for proposed behavior,
and Discussions for questions. Report vulnerabilities privately via `SECURITY.md`.

Branch from `develop`, use a descriptive `feature/`, `fix/`, `docs/`, `chore/`,
`refactor/`, `test/`, `build/`, or `ci/` name, and open a pull request to `develop`.
See `docs/gitflow.md` for release and hotfix exceptions. Maintainers use merge
commits to preserve Gitflow ancestry. Rebase or merge the current target into your
task branch when required; never rewrite a protected branch.

Every pull request should explain the problem, behavior change, validation, and
compatibility or security impact. Keep generated files and private data out of the
patch. All required checks and review conversations must pass before merging.
Changes to ownership, workflows, dependencies, and security need particular care.

Run the commands in `AGENTS.md`. The Python checks validate repository governance;
they do not establish native product readiness. Native build and test commands
are defined by the root `Makefile` and `rust/cix-native/Makefile`; consult
`rust/cix-native/README.md` for the declared Rust/C++ toolchain and codec
dependencies. Report the selected source revision and actual validation rather
than inferring product acceptance or activation from source presence or a
governance check.

Communicate respectfully, discuss the work rather than the person, and do not
publish private information. Maintainers may moderate abusive contributions.
