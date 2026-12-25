# Building and releasing RE Arrange

```
cargo build --release -p re-arrange
cargo test
```

## Layout

- `core/`: the scanner and the right-click entry.
- `glass/`: the numbers above the file manager, drawn with Direct2D and DirectComposition. Row positions come from UI Automation, the interface screen readers use, so no code goes into the file manager.
- `update/`: asking for a new version, checking its signature, swapping the program.
- `app/`: the window, written with [iced](https://github.com/iced-rs/iced).
- `site/`: the website. `page.py` writes both pages and `licences.py` the library licences. `live.js` draws the coals; `try.js` runs the sections a visitor can try.
- `brand/`: logo and icon.
- `packaging/`: the macOS disk image (`RE-Arrange.dmg`) and the Linux packages (`RE-Arrange.deb`, `RE-Arrange-linux.tar.gz`). `packaging/try-update.sh` really tries an update on GitHub's macOS and Linux machines: an old copy replaces itself, a tampered file is refused, a broken copy gives way to the previous one.
- `.github/workflows/build.yml`: builds for Windows, macOS and Linux and starts them on real machines there. It publishes nothing; the macOS and Linux copies are saved in the `ready` branch.
- `github.txt`: the code's address shown on the website. `support.txt`: the address of the support button. Empty either file to hide it. The Ko-fi logo comes unchanged from `more.ko-fi.com/brand-assets`.

## Updates

Once a day the program asks for a new version. On Windows it asks even if you never open the window, and waits until you have been away for a minute. On macOS it asks when you open it, and it must be in Applications. On Linux it asks when you open it; the `.deb` copy never touches system files and needs no password, the new version lives in `~/.local/share/RE Arrange`.

Each system has its own signed letter (`update.txt`, `update-macos.txt`, `update-linux.txt`) and does not accept another system's.

## Releasing a new version

1. Raise `version` in `Cargo.toml`, the only place the number lives.
2. Write what is new in `update/news.txt`: first line Arabic, second English.
3. `git push` and wait for the build on the Actions page (about 8 minutes).
4. Run `bash release.sh`; it makes `dist/re-arrange.zip` with all three systems. `WITHOUT macOS and Linux` means the build has not finished, or the code changed after it.
5. On the Pixlorm project page choose "upload a new version", then approve it. Never delete the project: the old version stays online until the new one is approved.
6. Once it is live, commit and push the new letters and `site/SHA256SUMS`, then on GitHub open Actions → release → Run workflow. It puts the very same files on the Releases page.

Notes:

- `update/home.txt` holds the website's address, starting with `https://` and ending with `/`. Published copies keep asking that address.
- The signing key lives outside the project, in `~/.re-arrange/update.key`. Never commit or send it, and keep a backup: without it no existing copy can be updated. Its public half is in `update/key.txt`.
- To make a first key: `cargo run -p re-arrange-update --example stamp -- --new-key ~/.re-arrange/update.key`, then put the printed line in `update/key.txt`.
