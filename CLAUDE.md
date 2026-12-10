# camr

The user's puzzle idea: a waveform is shown, and the player builds a shape
that, turned on an axle, traces it (a cam and follower). It began as a
JavaScript prototype page (a claude.ai artifact, "Cam waveform
explorer"); this repository is the Rust version.

## Layout

- `src/geometry.rs`: shapes (`Shape`), how they are mounted (`Mount`),
  `Part`, the two readings (`plate`, `pointer`), waves sampled once per
  degree (`SAMPLES` = 360, so 361 values), `match_percent`, `stars`, and
  the explorer's named targets.
- `src/levels.rs`: the twelve puzzle levels. Each target is the wave of a
  hidden solution; tests check every solution scores 100%, sits on the
  page's slider steps, and that no starting shape already passes.
- `src/geometry.rs` also has the player's own shapes: `polygon_outline`
  (corners to outline), `mount_points`, `wave_of`, `CUSTOM_START`.
- `src/wasm.rs`: the functions the page calls (wasm-bindgen), compiled
  only for wasm32. Shapes travel as a kind ("circle", "ellipse", "rect",
  "polygon", "reuleaux", "step") and sizes in slider order; missing
  pointer readings travel as NaN.
- `web/index.html`: the page (one file: CSS, HTML, a JS module). All
  geometry and scoring come from Rust; the JS draws, animates, plays
  sound (Web Audio), and keeps progress in localStorage
  (`camr-explorer`, `camr-puzzles`). The "Your own" shape (kind
  `custom`) is page-side: corners in `S.corners`, dragged on the part;
  the page adds it to every level's shapes. `window.camrDebug` exposes
  state for tests and the console.
- `web/build.sh` builds `web/pkg/` (git-ignored).

## Facts settled (with the user)

- Plate reading = the support function of the shape's convex hull: always
  continuous, so no true square wave; its fastest rise from low to high
  takes at least arccos(low / high) of a turn.
- Pointer reading = the polar radius; a stepped disc gives a true square
  wave.
- An off-centre circle gives an exact sine; an ellipse only approximates
  a sine at twice the frequency (92% in the explorer's scoring).

## Development

- `cargo fmt` (80 columns), `cargo test`, clippy for the host and for
  `--target wasm32-unknown-unknown`, all with `-D warnings`.
- `wasm-bindgen` is pinned (`=0.2.130`); the CLI must match. Bump both
  together.
- To check the page: `./web/build.sh`, serve `web/` (port 8080; 8000 is
  taken by Docker on the user's Mac), open it. Headless Chrome
  (`--headless=new`, scratch `--user-data-dir`) works for screenshots;
  with `--remote-debugging-port` a small Node script over the DevTools
  protocol can click, drag (Input.dispatchMouseEvent), and read
  `camrDebug`.
- CI (`.github/workflows/ci.yml`): Linux only.
- The repository is public (the user's choice, 2026-12-10). Every push
  to main publishes the page to GitHub Pages
  (`.github/workflows/pages.yml`): https://kyclark.github.io/camr/
- `publish = false`: not for crates.io.

## Next steps discussed

Done: players' own shapes (polygon corners). Still open: curved edges or
combining pieces; more levels; an iOS app reusing the core through
UniFFI, as in wordr.
