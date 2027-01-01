# Pup goes fishing

A pixel art fishing game for the browser. Everybody shares one floating lake,
and pups keep fishing on their own while their people work.

- A thousand kinds of real fish in ten chapters, from the common minnow to the
  great white shark. The rarer one is, the more it pays, and the first of a kind
  pays three times as much. Each chapter is at home in one part
  of the lake, and many fish only bite at some hours or in the rain.
- A round sign over the big button shows how many missing fish bite where the line
  is, and the shadow of the rarest of them. Something rare shows itself when it bites,
  and a good reel can still make a fish rarer than it seemed.
- Click a pup to offer a high five, a kiss, a hug, a boop, a head pat or a
  dance. It happens when the other one agrees, also while both are fishing.
- A pup can put another one on a leash or in a birdcage, if that one says yes.
  Whoever is on a leash is led along, and both can end it at any time.
- Every pup has an isle of its own in the sky to build on: ground, walls,
  furniture, plants, lights and wonders. It can be open to everybody or only to
  guests with a key or a link, and friends with the building key build along.
  Whoever the owner sends away stays away until invited again.
- Coins from fish buy clothes, toys, things for the isle and more land. Only the pup itself and the first rod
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
  the messages and the lake's clock (Prague time). `isle.rs` has everything that
  can be built and what is allowed, for the server and the browser alike
- `crates/server`: the shared world, the isles and the saved pups
- `crates/client`: the game itself, compiled to WebAssembly. All art is drawn by
  this code: `art_props.rs`, `ground.rs`, `scene.rs`, and the pups and fish.
  `backdrop.rs` keeps ground, water and mist between frames, and `mood.rs` lays
  the atmosphere of a place over the picture. `fish_shapes.rs` has the
  model of every family of fish, `art_fish.rs` paints it after its row in the
  table, and `deeds.rs`
  moves two pups who do something together. `app/build.rs` is the building mode,
  `ground/isle.rs` and `art_walls.rs` paint what isles are made of, and
  `art_decor.rs` draws furniture, garden things and wonders
- `web`: the page and its windows
  - `skin.js` paints every frame, button and slot of the interface and hands them
    to `style.css` as images; `feel.js` adds sounds, tooltips and pointers
  - `start.js` lays out the title and the dock where a new pup is made, on top of
    the real lake (`app/lobby.rs`), and `letters.js` paints the title, the lily
    pads and the sign
  - `creator.js`, `book.js`, `toys.js`, `options.js` are one window each, and
    `pieces.js` draws the chess pieces and discs
  - `isles.js` is the window of the isles, and `build.js` the workbench
  - `together.js` asks and answers when two pups want to do something, and
    `dom.js` holds what all windows share
  - `sound.js` plays the songs of the warm and the cold side from `music/`, and
    writes a tune of its own until they are loaded. `tapes.js` has the songs of
    the boombox, and `voice.js` turns messages into voices

## Work on it

- `cargo test` runs all tests.
- `cargo run --release -p pup-client --example preview` draws the art into
  `previews/`. Add `-- fish`, `shapes`, `pups`, `props`, `scenes`, `map`,
  `toys`, `deeds` or `holds` for one part. The examples `isle`, `home` and `garden`
  do the same for what is built on isles.
- A fish is one row in `crates/shared/src/fish/` and needs no drawing if its
  family has a model. It has to be a real one. Saved pups keep the numbers of the
  rows, so they stay in their place. The tests there check names, looks, and that
  something bites everywhere at any time.
- A new prop needs a line in `Prop` and in `PLACES` (`crates/shared/src/map.rs`)
  and a drawing in `art_props.rs`.
- Something new for the isles needs a line at the end of `ITEMS`
  (`crates/shared/src/isle.rs`) and a drawing in `art_decor/`. Lines that exist
  keep their place, because saved isles count on it.
