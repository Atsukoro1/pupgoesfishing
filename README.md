# Pup goes fishing

A pixel art fishing game for the browser. Everybody shares one floating lake,
and pups keep fishing on their own while their people work.

- Coins from fish buy clothes and toys. Only the pup itself and the first rod
  are free.
- Toys can be put down anywhere: chess, four in a row, a boombox, a ball, dice.
- Chat has voices: every pup speaks its messages in short notes that follow the
  vowels. Kind, pitch, speed and melody are set in the options.

## Play

```
sh build.sh
./target/release/pup-server
```

Then open http://localhost:8080 in a browser from 2023 or newer. Building needs Rust with the
`wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`).

## Settings of the server

| Variable   | Meaning                | Default          |
|------------|------------------------|------------------|
| `PUP_ADDR` | address to listen on   | `127.0.0.1:8080` |
| `PUP_DB`   | file with saved pups   | `data/pup.db`    |
| `PUP_WEB`  | folder with the client | `web`            |

With the default address only this computer can connect. For other people, set
`PUP_ADDR=0.0.0.0:8080`, and put a proxy with HTTPS in front of it when it is on
the internet: recovery codes travel over this connection.

## In a container

`docker build -t pup-goes-fishing .` makes an image that listens on port 8080
and keeps the saved pups in `/data`. Mount a volume there, or they are lost with
the container.

## Where things are

- `crates/shared`: rules both sides agree on, such as fish, prices, looks, the map,
  the messages and the lake's clock (Prague time)
- `crates/server`: the shared world and the saved pups
- `crates/client`: the game itself, compiled to WebAssembly. All art is drawn by
  this code: `art_props.rs`, `ground.rs`, `scene.rs`, and the pups and fish.
  `backdrop.rs` keeps ground, water and mist between frames, and `mood.rs` lays
  the atmosphere of a place over the picture
- `web`: the page and its windows
  - `skin.js` paints every frame, button and slot of the interface and hands them
    to `style.css` as images; `feel.js` adds sounds, tooltips and pointers
  - `creator.js`, `book.js`, `toys.js`, `options.js` are one window each, and
    `pieces.js` draws the chess pieces and discs
  - `sound.js` writes the music as it plays, `tapes.js` the songs of the boombox,
    and `voice.js` turns messages into voices

## Work on it

- `cargo test` runs all tests.
- `cargo run --release -p pup-client --example preview` draws the art into
  `previews/`. Add `-- fish`, `pups`, `props`, `scenes`, `map` or `toys`
  for one part.
- A new prop needs a line in `Prop` and in `PLACES` (`crates/shared/src/map.rs`)
  and a drawing in `art_props.rs`.
