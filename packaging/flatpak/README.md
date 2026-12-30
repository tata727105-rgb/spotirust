# Spotirust Linux packaging

Spotirust's Linux desktop metadata lives in `packaging/linux/`. The files here are
the Flathub/Flatpak-ready copies and must stay byte-identical to that directory
(`scripts/update-linux-packaging.py` keeps them in sync).

- App id: `io.github.tata727105.Spotirust`
- Runtime: `org.freedesktop.Platform` / `org.freedesktop.Sdk` 26.08
- Rust toolchain: `org.freedesktop.Sdk.Extension.rust-stable`
- Crates: `cargo-sources.json` (generated from `Cargo.lock`; the committed copy
  matches the lockfile of the pinned release tag, and `scripts/package-flatpak.sh`
  regenerates it for the current checkout)

## Build a local bundle

The manifest's git source is pinned to the current release tag for Flathub.
To build the current checkout instead, run:

```sh
bash scripts/package-flatpak.sh
# -> dist/linux/Spotirust-<version>-x86_64.flatpak
```

The script generates `cargo-sources.json` from the checkout's `Cargo.lock` and
builds a temporary manifest that points at the local source directory. It needs
`flatpak`, `flatpak-builder`, and the SDK:

```sh
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y flathub \
  org.freedesktop.Platform//26.08 \
  org.freedesktop.Sdk//26.08 \
  org.freedesktop.Sdk.Extension.rust-stable//26.08
bash scripts/package-flatpak.sh
flatpak install --user ./dist/linux/Spotirust-*-x86_64.flatpak
flatpak run io.github.tata727105.Spotirust
```

Install by bundle with `flatpak install --user ./Spotirust-<version>-x86_64.flatpak`.

## Flathub submission (one-time, manual)

Flathub builds from its own `flathub/io.github.tata727105.Spotirust` repository.
Submit the files in this directory once:

```sh
git clone --branch new-pr git@github.com:<your-github-user>/flathub.git
cd flathub
git checkout -b spotirust-submission new-pr
cp /path/to/spotirust/packaging/flatpak/* .
git add .
git commit -m "Add io.github.tata727105.Spotirust"
git push origin spotirust-submission
```

Open a pull request against `flathub/flathub` targeting the `new-pr` branch, with
the title `Add io.github.tata727105.Spotirust`. Explain the network, audio
(`pulseaudio`), MPRIS, and filesystem permissions in the PR. Before submitting:

```sh
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest \
  io.github.tata727105.Spotirust.yml
flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
```

`flathub.json` limits builds to `x86_64`, matching the project's release
artifacts. Update the runtime version in `io.github.tata727105.Spotirust.yml`
when moving to a newer freedesktop SDK.

## Updating the Flathub manifest

On each release run:

```sh
python3 scripts/update-linux-packaging.py --version <version> --date <YYYY-MM-DD>
python3 scripts/generate-flatpak-sources.py
```

Then copy the updated manifest, `cargo-sources.json`, desktop file, and
metainfo file to `flathub/io.github.tata727105.Spotirust` in a PR. The release
workflow does this automatically for the `.flatpak` bundle attached to GitHub
Releases, but it does not open Flathub PRs.
