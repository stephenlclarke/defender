# Defender

<!-- markdownlint-disable MD033 -->
<p>
  <img align="left" hspace="20" src="assets/icons/defender.png" width="200" height="200" alt="Defender icon: the actual green and yellow lander sprite from the game" />
  <a href="#platform-support"><img alt="Platform: macOS 11+ ARM64" src="https://img.shields.io/badge/apple-macOS%2011%2B%20ARM64-lightgrey?logo=apple&amp;logoColor=white" /></a>
  <a href="#platform-support"><img alt="Platform: Windows 10+ x86-64" src="https://img.shields.io/badge/windows-10%2B%20x86--64-lightgrey?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxOSAxOSI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoOXY5SDB6bTEwIDBoOXY5aC05ek0wIDEwaDl2OUgwem0xMCAwaDl2OWgtOXoiLz48L3N2Zz4%3D" /></a>
  <a href="#platform-support"><img alt="Platform: Linux development · CI" src="https://img.shields.io/badge/linux-development%20%C2%B7%20CI-lightgrey?logo=linux" /></a>
  <a href="https://github.com/stephenlclarke/defender/actions/workflows/ci.yml?query=branch%3Amain"><img alt="CI" src="https://github.com/stephenlclarke/defender/actions/workflows/ci.yml/badge.svg?branch=main" /></a>
  <a href="https://github.com/stephenlclarke/defender/actions/workflows/release.yml"><img alt="Desktop binaries" src="https://github.com/stephenlclarke/defender/actions/workflows/release.yml/badge.svg" /></a>
  <a href="https://github.com/stephenlclarke/defender/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/stephenlclarke/defender" /></a>
</p>

<p>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Quality Gate Status" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=alert_status" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Coverage" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=coverage" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Bugs" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=bugs" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Code Smells" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=code_smells" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Security Rating" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=security_rating" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Maintainability Rating" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=sqale_rating" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Duplicated Lines" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=duplicated_lines_density" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Lines of Code" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=ncloc" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Reliability Rating" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=reliability_rating" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Vulnerabilities" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=vulnerabilities" /></a>
  <a href="https://sonarcloud.io/summary/new_code?id=stephenlclarke_defender"><img alt="Technical Debt" src="https://sonarcloud.io/api/project_badges/measure?project=stephenlclarke_defender&amp;metric=sqale_index" /></a>
</p>

<p>
  <img alt="Repo Visitors" src="https://visitor-badge.laobi.icu/badge?page_id=stephenlclarke.defender" />
</p>
<br clear="left" />
<!-- markdownlint-enable MD033 -->

---

This repository is a native Rust reimplementation of Williams' `Defender`
arcade game.

The live game uses a clean actor runtime, `wgpu` rendering, `winit` windowing,
and synthesized audio driven by Williams sound-command families. Runtime
tables, sprites, attract scripts, wave scripts, glyphs, and sound metadata are
embedded in the binary, so normal play does not require external asset files or
an asset directory.

The goal is faithful arcade behaviour: visuals, audio, sprite
behaviour, lasers, explosions, reverse direction, attract mode, side scrolling,
waves, humans, and playability should match accepted arcade reference behavior
as closely as practical while remaining a clean actor implementation.

![Defender gameplay scene](docs/defender.png)

<!-- markdownlint-disable MD033 -->
<p align="center">
  <img
    src="docs/start-sequence.gif"
    alt="
      Defender attract sequence with Williams logo page, hall of fame, and
      instruction page
    "
  />
</p>
<!-- markdownlint-enable MD033 -->

## Install

Download a prebuilt binary from [GitHub Releases](https://github.com/stephenlclarke/defender/releases):

| Platform | Download v0.1.0 |
| --- | --- |
| Apple Silicon macOS (ARM64) | [macOS ARM64 archive](https://github.com/stephenlclarke/defender/releases/download/v0.1.0/defender-v0.1.0-aarch64-apple-darwin.tar.gz) |
| Intel/AMD Windows (64-bit) | [Windows x86-64 archive](https://github.com/stephenlclarke/defender/releases/download/v0.1.0/defender-v0.1.0-x86_64-pc-windows-msvc.zip) |

Extract the archive and run `./defender` in Terminal on macOS, or
`defender.exe` on Windows. No Rust installation, ROMs or external assets are
required. Each download has a SHA-256 checksum. See the
[player guide](docs/PLAYING.md) for requirements, controls, checksum verification
and unsigned-download prompts.

The [Desktop binaries workflow](https://github.com/stephenlclarke/defender/actions/workflows/release.yml)
also provides development build artifacts. See [release instructions](docs/RELEASING.md)
for publishing and local packaging.

Alternatively, install directly from git with Cargo:

```sh
cargo install --git https://github.com/stephenlclarke/defender defender
```

After installation, run the game with:

```sh
defender
```

Useful launch options:

- `defender --input-profile cabinet`
- `defender --input-profile planetoid`
- `defender --mute`
- `defender --cmos-path ~/.local/state/defender/arcade-cmos.bin`
- `defender --actor-script /path/to/driver.script`

## Build

Build and validate the current runtime with:

```sh
cargo build
cargo test --all-targets
cargo fmt --check
cargo clippy --all-targets -- -D warnings
make release-gate
```

Important Makefile targets:

- `make` or `make help`: print the supported target list.
- `make run`: launch the playable `wgpu` game.
- `make fmt`: check Rust formatting.
- `make test`: run all Rust tests.
- `make clippy`: run clippy with warnings denied.
- `make smoke`: run the local actor and `wgpu` smoke suite.
- `make live-smoke`: run the headless live runtime smoke path.
- `make actor-smoke`: run the accepted actor gameplay smoke path.
- `make actor-attract-smoke`: run the accepted attract sequence smoke path.
- `make actor-post-game-smoke`: run the game-over return smoke path.
- `make actor-wgpu-smoke`: run actor-to-`wgpu` renderer smoke validation.
- `make readme-gameplay-image`: regenerate `docs/defender.png`.
- `make readme-attract-sequence`: regenerate `docs/start-sequence.gif`.
- `make readme-media`: regenerate both committed README media files.
- `make readme-media-check`: verify committed README media is current.
- `make app-icon`: regenerate the app and README icons from the actual lander sprite.
- `make ci`: run non-graphical CI checks and coverage.
- `make ci-smoke`: run CI smoke checks; Linux CI wraps this with `xvfb-run`.
- `make ci-doctor`: check CI coverage and smoke prerequisites.
- `make coverage`: generate lcov and Cobertura coverage reports.
- `make docs-lint`: lint maintained player and contributor documentation.
- `make diff-check`: run whitespace hygiene over the working tree diff.
- `make clean`: remove Cargo build outputs and local scanner artifacts.
- `make release-gate`: run the local release checks and verify README media.
- `make release-build`: build the locked release executable for `RELEASE_TARGET`.
- `make release-package`: build and archive `RELEASE_TARGET` with a checksum.
- `make release-tools-test`: test packaging and lint GitHub Actions workflows.

The README media targets render the accepted actor runtime through the same
sprite atlas path used by the native renderer. They do not depend on the
conversion tooling.

## Play

Launch the game:

```sh
cargo run
```

The default keyboard profile is `planetoid`.

Planetoid controls:

- `1`: start one-player game
- `2`: start two-player game
- `5`: insert coin
- `A`: move up
- `Z`: move down
- `SHIFT`: reverse ship direction
- `SPACE`: thrust in the current facing direction
- `ENTER`: fire
- `TAB`: smart bomb
- `H`: hyperspace
- `BACKSPACE`: delete the previous high-score initial
- `ESC`: quit

Cabinet-style controls are available with:

```sh
cargo run -- --input-profile cabinet
```

Cabinet controls:

- `1`: start one-player game
- `2`: start two-player game
- `5`: insert coin
- `UP`: move up
- `DOWN`: move down
- `R`: reverse ship direction
- `T`: thrust
- `F`: fire
- `B`: smart bomb
- `H`: hyperspace
- `BACKSPACE`: delete the previous high-score initial
- `ESC`: quit

Normal interactive live play enables free-play admission, so `1` and `2` can
start a fresh run without pressing `5` first. Coin input remains available for
credit-gated test and evidence flows.

## XYZZY Mode

During a live session, type `X`, `Y`, `Z`, `Z`, `Y` to toggle hidden `XYZZY`
mode on or off.

Extra keys and behaviour while `XYZZY` mode is active:

- the normal four-shot arcade laser cap is removed.
- smart bombs become unlimited and also clear bullets and mines.
- `F`: toggle fully automatic firing.
- `G`: toggle god mode.
- `H`: hyperspace becomes safe where possible.
- falling humanoids always survive the landing.

`XYZZY` is a deliberate compatibility/extra mode outside the standard cabinet
rules.

## Runtime Notes

- Live CMOS persistence is opt-in. Without `--cmos-path`, each run starts from
  embedded arcade CMOS defaults.
- Actor scripts can be supplied with
  `cargo run -- --actor-script /path/to/driver.script`.
- The checked custom-driver starting point is
  `examples/actor-custom-attract.script`.
- The retained actor scripts and tables live under `assets/actor-scripts/`.
- The retained sprite source image is `assets/sprites/font-sheet.png`; object
  and terrain sprites are generated from embedded typed asset tables.
- Committed README media lives at `docs/defender.png` and
  `docs/start-sequence.gif`.

## SonarQube

- `make sq-ci` generates the Cobertura coverage report used by the SonarCloud
  workflow in CI.
- `make sq` runs the same coverage step locally and then invokes
  `sonar-scanner`.
- Coverage runs under the `stable` Rust toolchain by default; override with
  `COVERAGE_TOOLCHAIN=<toolchain>` when needed.
- Local SonarQube scans require `cargo-llvm-cov`, `llvm-tools-preview` for the
  coverage toolchain, `sonar-scanner`, and a `SONAR_TOKEN` environment
  variable.

## Platform Support

The live runtime uses `wgpu`, `winit`, and `cpal`. Its window creates a WGPU
surface and presents GPU-rendered sprites. macOS uses Metal; Windows normally
uses Direct3D 12, with Vulkan available where supported.

Release targets are Apple Silicon macOS (ARM64, macOS 11+) and Intel/AMD Windows
(x86-64, Windows 10+). Both targets build and run actor checks in GitHub Actions;
macOS and Linux also run offscreen WGPU readback. Hosted Windows builds do not
replace a graphics/audio playtest on Windows hardware. Binaries are unsigned;
macOS notarization is not configured.

Linux remains a development/CI platform. Headless validation requires
Mesa/Vulkan, `xvfb-run`, and the packages checked by the Makefile doctor targets.
See [desktop release details](docs/RELEASING.md).

## Source Materials

These references were used for rules verification, media comparison, attract
reconstruction, graphics reconstruction, and audio validation while keeping the
normal runtime self-contained:

- <https://seanriddle.com/ripper.html>: Williams graphics-ripper notes.
- <https://www.mamechannel.it/files_free/arcade_manuals_unpacked/defenderw.pdf>:
  Williams Defender operations manual.
- <https://williamsarcades.com/Defender>: cabinet and control-panel reference.
- <https://mdk.cab/game/defender>: artwork, screenshots, and cabinet material.
- <https://www.andysarcade.net/personal/defcolours/index.htm>: cabinet colour
  and palette reference.
- <https://thekingofgrabs.com/2018/02/15/defender-arcade/>: gameplay, laser,
  explosion, sprite, and attract-screen image reference.
- <https://www.youtube.com/watch?v=uOI7x1zWuLA>: Defender sound reference.
- <https://www.youtube.com/watch?v=kOAidQcQcNI>: Defender sound reference.
- <https://www.youtube.com/watch?v=6w2cKBWx2Uc>: arcade attract-mode capture.
- <https://www.dougmahugh.com/defender-chapter01/>: bomber timing, radar,
  wave, humanoid, and scoring rules.
- <https://www.dougmahugh.com/defender-chapter02/>: controls, hyperspace,
  reverse inertia, shot limit, and smart-bomb behaviour.
- <https://www.dougmahugh.com/defender-chapter03/>: lander fire behaviour.
- <https://www.dougmahugh.com/defender-chapter04/>: mutant behaviour.
- <https://www.dougmahugh.com/defender-chapter05/>: swarmer and pod behaviour.
- <https://www.dougmahugh.com/defender-chapter06/>: bomber behaviour.
- <https://www.dougmahugh.com/defender-chapter07/>: baiter behaviour.
- <https://www.arcade-history.com/?id=614&n=defender&page=detail>: scoring and
  gameplay reference.
- <https://strategywiki.org/wiki/Defender/Gameplay>: gameplay, wave, enemy,
  and humanoid behaviour cross-check.
- <https://strategywiki.org/wiki/Defender/Walkthrough>: rescue strategy and
  scoring cross-check.
- <https://en.wikipedia.org/wiki/Defender_%281981_video_game%29>: general
  rules and historical reference.
- <https://www.digitpress.com/reviews/defender.htm>: reverse-with-inertia
  gameplay reference.
- <https://bbcmicro.co.uk/game.php?id=11>: BBC Micro `Planetoid` archive entry
  used to anchor the default keyboard profile.
