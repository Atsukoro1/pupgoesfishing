# Pup goes fishing

A pixel art fishing game for the browser. Everybody shares three islands that
float in one sky, and pups keep fishing on their own while their people work.

- The warm island has autumn trees, a giant pup asleep and the big dock, where
  everybody arrives. The magic one is blue, with ice, crystals and a tree that
  carries the moon. In the harbour of lanterns it is always early evening: a street
  of crooked shops, a bell tower and a quay on a wide lake. Its
  dark heart is too far for any line from land. Each has its own water, light and
  music, and swaying bridges make one round walk of them.
- A thousand kinds of real fish in ten chapters, from the common minnow to the
  great white shark. The rarer one is, the more it pays, and the first of a kind
  pays three times as much. Each chapter is at home in one part
  of the waters, and many fish only bite at some hours or in the rain.
- Nothing lies over the lake but a paw in the corner. It (or Tab) brings up a small
  plank with everything there is to open, the clock and the coins, and next to them
  the rarest fish that is missing and bites where the line is. What you write stands
  in a bubble over your pup. Something rare shows itself when it bites, and everybody
  near sees its light in the water.
- With the line out a pup can still take a step or two beside where it cast, so a
  key that is only touched does not end the fishing. Farther away the line comes in.
- A common fish takes one hit to reel in, a legendary one five. Hits in the gold mend
  a snapped line, and after a good reel something rarer may take the line from the
  fish: the float goes under, and it takes one more.
- Something rare that wins swims off with the float of the pup and drags it around
  the warm lake for days. Whoever casts beside it gets the same fish again, a little
  easier each time. Both get its page in the book, and the one who lands it the
  coins.
- In the harbour a pelican lends rowing boats, the first trip for nothing. Two pups fit
  into one, both can fish from it, and the farther out a line is, the more often
  something rare bites.
- Every nine minutes a whale of stars swims over the islands, to the lake of another
  one each time, and drags a pool of night through the water. Fish that should be
  asleep bite there, and soon; after dark it is starlight that wakes the fish of the
  day. Run along the shore to stay under it: a fish landed there sets off the floats
  of the others.
- Click a pup to offer a high five, a kiss, a hug, a boop, a head pat or a
  dance. It happens when the other one agrees, also while both are fishing.
- Small deeds bring titles that stand under the name of a pup. Milestones
  bring more: rare fish, shiny ones, kinds in the book, hugs, sticks and songs. The
  tab "Me" shows how far the next ones are. Whoever clicks a
  pup also sees a line it says and three of its fish. All of it is chosen in
  "My pup", under "Me".
- By the path south of the lake sleeps a giant pup with a garden on its back. It
  feels a scratch behind the ear, and two friends, one at each ear, may see more.
- A pup can put another one on a leash or in a birdcage, if that one says yes.
  Whoever is on a leash is led along, and both can end it at any time.
- Every pup has an isle of its own in the sky to build on: ground, walls,
  furniture, plants, lights and wonders. It can be open to everybody or only to
  guests with a key or a link, and friends with the building key build along.
  Whoever the owner sends away stays away until invited again.
- Coins from fish buy clothes, toys, things for the isle and more land. Only the pup itself and the first rod
  are free.
- The shops for all of that are at the harbour of lanterns: a click on a house leads
  the pup through its door, into a room that everybody shares. Its trader greets
  whoever comes in by name, shows what there is, and has something to tell for every
  hour, for rain, for a new hat and for the rarest fish in the book. In the tea house
  the cushions come with a cup of tea, and everybody on the islands hears whoever
  rings the bell of the tower.
- Toys can be put down anywhere: chess, four in a row, a boombox, a ball, dice, and
  games for everybody around: a stick to fetch, a firefly to chase, mushrooms that
  sing a longer song with every round, and a tub that blows bubbles.
- A jukebox plays songs from YouTube. Its owner shares headphones, and whoever
  wears them hears the same song at the same moment, anywhere in the world, and
  can add links. The server only keeps the list and the time
  (`crates/server/src/game/jukebox.rs`); every browser gets the song from YouTube
  itself, and only while its player wears headphones.
- Three dots over a pup show that it is writing, and up to three of its messages
  stand above each other over its head.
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

- `crates/shared`: rules both sides agree on, such as fish, prices, looks, the map
  (`map.rs`, with a file for every island in `map/`), the messages and the lake's clock (Prague time). `isle.rs` has everything that
  can be built and what is allowed, for the server and the browser alike
- `crates/server`: the shared world, the isles and the saved pups
- `crates/client`: the game itself, compiled to WebAssembly. All art is drawn by
  this code: `art_props.rs`, `ground.rs`, `scene.rs`, and the pups and fish.
  `ground/` also has the rock below the islands and the bridges, and `theme.rs`
  the colours of the harbour. `backdrop.rs` keeps ground, water and mist between frames, and `mood.rs` lays
  the atmosphere of a place over the picture. `fish_shapes.rs` has the
  model of every family of fish, `art_fish.rs` paints it after its row in the
  table, and `deeds.rs`
  moves two pups who do something together. `app/build.rs` is the building mode, `app/harbour.rs`
  opens doors and serves tea, `app/rooms.rs` and `scene/room.rs` are the insides of
  the shops, with their plans in `shared/src/room/`, their pictures in `art_room/`
  and the traders in `art_trader/`,
  `ground/isle.rs` and `art_walls.rs` paint what isles are made of, and
  `art_decor.rs` draws furniture, garden things and wonders
- `web`: the page and its windows
  - `traders.js` has every word that the traders say, easy to change, and `rooms.js`
    decides when they say it
  - `skin.js` paints every frame, button and slot of the interface and hands them
    to `style.css` as images; `feel.js` adds sounds, tooltips and pointers
  - `start.js` lays out the title and the dock where a new pup is made, on top of
    the real lake (`app/lobby.rs`), and `letters.js` paints the title, the lily
    pads and the sign
  - `creator.js`, `book.js`, `toys.js`, `options.js` are one window each, and
    `pieces.js` draws the chess pieces and discs
  - `plank.js` paints the small plank behind the paw and the things on it
  - `isles.js` is the window of the isles, and `build.js` the workbench
  - `together.js` asks and answers when two pups want to do something, and
    `dom.js` holds what all windows share
  - `sound.js` plays the songs of the warm and the magic island from `music/`, and
    writes a tune of its own until they are loaded. `quay.js` has the waltz of the
    harbour, `tapes.js` the songs of
    the boombox, and `voice.js` turns messages into voices

## Work on it

- `cargo test` runs all tests.
- `cargo run --release -p pup-client --example preview` draws the art into
  `previews/`. Add `-- fish`, `shapes`, `pups`, `props`, `scenes`, `map`,
  `toys`, `play`, `deeds`, `holds`, `whales`, `sleeper`, `bridges`, `depth`, `shops`, `harbour`,
  `boats`, `lake` or `lakes` for one part. The examples `isle`, `home` and `garden`
  do the same for what is built on isles.
- A fish is one row in `crates/shared/src/fish/` and needs no drawing if its
  family has a model. It has to be a real one. Saved pups keep the numbers of the
  rows, so they stay in their place. The tests there check names, looks, and that
  something bites everywhere at any time.
- A new prop needs a line in `Prop` and in `PLACES` of its island
  (`crates/shared/src/map/`) and a drawing in `art_props.rs`.
- Whoever moves the islands moves everything with them: saved places, the way of
  the runaway floats (`drift.rs`), and the waters in `homes`. The tests tell what
  does not fit any more.
- Something new for the isles needs a line at the end of `ITEMS`
  (`crates/shared/src/isle.rs`) and a drawing in `art_decor/`. Lines that exist
  keep their place, because saved isles count on it.
