# Contributing to ESP Cat

A board and a production Home Assistant instance are optional for development. You can render the cat, run the integration against a test instance and check the protocol on your computer.

## Set up a fork

Fork [StasonJatham/esp-cat](https://github.com/StasonJatham/esp-cat) on GitHub. Replace `YOUR_ACCOUNT` with your GitHub username.

```sh
git clone https://github.com/YOUR_ACCOUNT/esp-cat.git
cd esp-cat
git remote add upstream https://github.com/StasonJatham/esp-cat.git
git switch -c fix/meeting-timing
```

Keep both components in one checkout. The integration tests check the display's animation definitions. Run commands below at the repository root.

On macOS or Linux, install Git, Make, Bash, a C compiler, JPEG and zlib development headers (`sudo apt-get install libjpeg-dev zlib1g-dev` on Ubuntu), [rustup](https://rustup.rs/) and [uv](https://docs.astral.sh/uv/getting-started/installation/) 0.9.28 or newer. The checkout selects Rust 1.96.0 with Clippy and rustfmt, and CPython 3.14.11. Install that interpreter yourself if uv cannot fetch it.

```sh
make setup
make preview matrix
```

Setup installs the locked Python groups and fetches the Rust host dependencies. Open `esp-cat-display/preview.ppm` to see both themes and `esp-cat-display/target/matrix_sheet.ppm` to compare poses.

## Choose a check

| Change | Run | Evidence to include |
| --- | --- | --- |
| Display firmware or artwork | `make fw-test` and `make preview matrix` | A regression test and, for visuals, the affected frames in both themes |
| Home Assistant plugin | `make ha-check` | A test covering setup, a service call or the changed mapping |
| Browser card | `make dashboard` | A dashboard screenshot or a test of the affected state |
| Protocol or capabilities | Both component checks | Matching valid and invalid payload tests on both sides |

The card build needs Node.js 22+, OpenSSL and ImageMagick 7. It produces `.tools/releases/esp-cat-card.js`. For a specific animation, try `esp-cat-display/scripts/preview.sh target/meeting.ppm meeting 0` after the host build.

Run `make check` before submitting. Install the [scanner prerequisites](docs/quality.md) first. Dependency audits need network access. Firmware changes also require `make ci` with the [Xtensa toolchain](esp-cat-display/README.md#building-firmware). CI uses dummy credentials. Never flash its output.

For releases, `make release-check` adds interpreter startup checks and the browser card to CI. The optional `make hooks` installs that full check as a pre-commit gate. It needs all the tools above and a fully staged change.

## Keep the project portable

- Keep the display in Rust. Bake assets at build time and use bounded, allocation-free animation code. Keep Home Assistant entity mapping and AI inference in the integration.
- Use configurable entities and synthetic examples. Leave installation-specific calculations in Home Assistant helpers or automations. Preserve meeting priority.
- Follow the [quality policy](docs/quality.md). Keep source files below 800 lines. Put explanations in documentation. The checks reject code comments, docstrings, lint suppressions and new warnings.
- Include updated lockfiles with dependency changes. Keep local build paths in ignored `.local.mk`. Never commit credentials, flash images, household data, private camera frames or unredacted logs.

## Open a pull request

Add a test that reproduces the issue, make a focused change and run the relevant checks. Review the exact files before committing.

```sh
git status --short
git add -p
git diff --cached --check
git diff --cached
git commit -m "Preserve meeting timing when an input is unavailable"
git push -u origin HEAD
```

Stage new files explicitly with `git add <path>`. Open a pull request against `StasonJatham/esp-cat` on `main`. Describe the observed behavior, expected result and checks run. Distinguish host previews from physical tests. For device tests, include the board revision and software versions. For performance claims, include before and after measurements using the same workload.

If you found a security issue, keep exploit details, keys and private data out of public issues and pull requests. Use private vulnerability reporting on GitHub when available.
