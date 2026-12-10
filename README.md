# camr

A puzzle about shapes that turn on an axle. As a shape turns, a follower
riding on it traces a wave; the puzzle is to build the shape that traces
a given wave. Mechanically, it is a cam.

- A circle turning on its centre traces a flat line.
- Move the axle off-centre and it traces a pure sine.
- An ellipse traces two bumps a turn, close to a sine but not one.
- A square traces four arches; a rectangle, equal peaks with uneven dips.
- A stepped disc read by a pointer traces a true square wave. A flat
  plate can only roll over the steps, so it traces ramps instead.

**Play it:** https://kyclark.github.io/camr/

The page has two modes. **Explore** lets you pick shapes, move the axle,
compare with a target wave, and listen to the wave as a tone (one turn is
one cycle). **Puzzles** has twelve levels, each a target wave drawn by a
hidden solution, with hints and stars.

Besides the ready-made shapes there is **Your own**: a polygon you shape
by dragging its corners, with 3 to 16 corners. It works in every level.

## Running it

The rules and geometry are a Rust library, compiled to WebAssembly for
the page in `web/`.

```
$ rustup target add wasm32-unknown-unknown
$ cargo install wasm-bindgen-cli --version 0.2.130 --locked
$ ./web/build.sh
$ python3 -m http.server 8080 -d web
```

Then open http://localhost:8080 (any free port works). The `wasm-bindgen-cli` version must
match the `wasm-bindgen` version in `Cargo.toml`.

## Two ways to read the wave

- **Flat plate:** a plate rests on the highest point, like a cam follower.
  The reading is the height of the shape's top; dents are skipped over,
  and the plate can never jump.
- **Pointer:** a pointer reads the edge straight above the axle. Dents
  show, steps make it jump, and it reads nothing if the axle is outside
  the shape.

## Development

```
$ cargo test
$ cargo clippy --all-targets -- -D warnings
$ cargo clippy --target wasm32-unknown-unknown -- -D warnings
```

## License

BSD 3-Clause (`LICENSE`).

## Author

Ken Youens-Clark <kyclark@gmail.com>
