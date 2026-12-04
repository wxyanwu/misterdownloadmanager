# macOS fork releases

The macOS app checks GitHub Releases in `wxyanwu/misterdownloadmanager`. Both the GitHub API and the release-page fallback use the same repository. The app verifies the checksum manifest with `crates/tools/keys/mdm-fork-macos-release.asc` before downloading the installer. The macOS app updater accepts releases signed by this fork key. Existing helper downloads such as FFmpeg keep their own upstream verification.

Install the first fork release manually to switch older installations to the fork channel. The application bundle retains the existing bundle identifier and uses the same user profile.

## Prepare a release

1. Bump the workspace version in `Cargo.toml`, refresh `Cargo.lock`, and add the version's notes to `CHANGELOG.md`.
2. Build with `tools/installer/build-macos.sh`. Add `MDM_MACOS_ARCH=arm64` when publishing only for Apple Silicon. The script builds both architectures by default.
3. Produce `SHA256SUMS.txt` with `shasum -a 256`, using the final DMG filenames. Sign that manifest with the fork OpenPGP key using a binary detached signature and SHA-256. Use the pinned public key to verify it.
4. Verify the DMG with `hdiutil verify` and check the bundled app using `codesign --verify --deep --strict`. With an isolated `MDM_DATA_DIR`, test updating from the preceding fork version and check that the updated process starts from the same location and reads its prior profile.
5. Publish the installer, `SHA256SUMS.txt`, and `SHA256SUMS.txt.sig` together. Use a numeric GitHub tag such as `0.5.3` so the upstream `v*` tag workflows stay separate from the fork's macOS release. Point the tag at the commit used to build the installer.

The encrypted signing key on the publication Mac is in `~/.mdm-release-signing` and its passphrase is stored in the login keychain under the service `io.github.wxyanwu.misterdownloadmanager.release-signing`. Keep the private key and passphrase in the owner's protected backup. A replacement private key requires a new public key in the app and a manual installation of that first build.

## Review and sync upstream fixes

Upstream is `anefzaoui/misterdownloadmanager`. Read the upstream PR and its changed files, then pick only the commits needed for the bug. Use the existing fork branch as the starting point.

```sh
# First time only. If the checkout is shallow, fetch its history first.
git remote add upstream https://github.com/anefzaoui/misterdownloadmanager.git
git rev-parse --is-shallow-repository
# Run the next command when the preceding command printed true.
git fetch --unshallow origin

git fetch upstream main --no-tags
git log --left-right --cherry-pick --oneline main...upstream/main
git log --oneline main..upstream/main -- crates/engine crates/app
gh pr view 2431 --repo anefzaoui/misterdownloadmanager --json title,url,mergeCommit,files
```

The example PR moves a slow file operation off the UI thread. Substitute the PR that fixes your issue. Inspect the commit and any prerequisites it calls out. For an ordinary or squash commit, run:

```sh
git switch -c fix/upstream-2431 main
git show <upstream-commit>
git cherry-pick -x <upstream-commit>
```

If the fix touches fork UI or update files, carry across the behavior change within the fork layout and keep the fork's repository and pinned key. Inspect the diff against `main`, run the affected tests, then reproduce the reported case in an isolated macOS profile before merging and releasing. Keep the upstream PR number in the commit or changelog.
