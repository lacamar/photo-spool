# photo-spool

Automatic raw to lossless DNG photo import from cameras and iPhones.

## Install

    sudo dnf copr enable lacamar/arm64-misc && sudo dnf install photo-spool

## Usage

    photo-spool

## Development

    just test
    just lint
    packaging/build-rpm.sh -S --copr lacamar/arm64-misc --copr-wait

## License

- Copyright (C) 2026 lacamar
- GNU Affero General Public License version 3 only (`AGPL-3.0-only`), no warranty, see `LICENSE`
- Versions up to and including 0.6.28 were released under MIT
