# Contributing

Issues and pull requests are welcome, in English or Korean.

- Run `npm test` and `cargo test` (in `src-tauri/`) before sending a change.
- New fortune lines go in both `src/fortune/content/ko.json` and `en.json`. Keep them short and kind: nothing about layoffs, illness or money trouble, no promises.
- "Ask" must stay without tools. Changes that give the assistant file or command access will not be merged.
- Do not add pictures of Bori you generated yourself; see `ASSETS-LICENSE.md`.

## Releases

Start commit messages with `feat:` or `fix:` (add `!` for a breaking change). release-please keeps a release pull request up to date; merging it publishes the release.
