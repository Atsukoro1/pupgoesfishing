use super::*;
use crate::app::OutMsg;
use crate::mood::Mood;
use crate::scene::Scene;
use pup_shared::isle::MAX_TILES;
use pup_shared::look::Look;
use pup_shared::map::Tile;
use pup_shared::proto::{Dir, Goal, Motion, Player, Pose, ServerMsg};
use pup_shared::rng::Rng;
use pup_shared::voice::Voice;

const ME: u32 = 7;
const ALL: Rules = Rules { owns: &|_| true, caught: &|_| true };

/// The game with a server that takes its time.
struct Game {
    app: App,
    now: f64,
    delay: f64,
    /// What the server knows, and what it has said but nobody heard yet.
    isle: Isle,
    owner: u32,
    refuses: bool,
    answers: Vec<(f64, ServerMsg)>,
    sent: Vec<ClientMsg>,
    events: Vec<String>,
}

fn player(id: u32, (x, y): (i32, i32)) -> ServerMsg {
    let voice = Voice { kind: 1, pitch: 50, speed: 60, melody: 70 };
    let motion = Motion { x: x as u16, y: y as u16, dir: Dir::Down, pose: Pose::Stand };
    ServerMsg::Player(Player { id, who: id, name: "Rex".into(), look: Look::default(), voice, profile: Default::default(), motion, bobber: None })
}

fn bare(level: u8) -> Isle {
    let mut isle = Isle::new(2);
    isle.follow(&Edit::Grow(level));
    for thing in isle.things.clone() {
        isle.apply(&Edit::Take(thing.id), &ALL).unwrap();
    }
    let (x, y, w, h) = isle.area();
    for ty in y..y + h {
        let _ = isle.apply(&Edit::Ground((x..x + w).map(|tx| (tx as u8, ty as u8, Tile::Moss.code())).collect()), &ALL);
    }
    isle
}

fn row(name: &str) -> u32 {
    ITEMS.iter().position(|i| i.name == name).unwrap() as u32
}

impl Game {
    /// Everybody is at the lake.
    fn new() -> Self {
        let mut app = App::new(320, 200, 0);
        let owned = (0..ITEMS.len() as u8).map(|row| (ISLE_SLOT, row)).collect();
        let welcome = ServerMsg::Welcome {
            id: ME, code: String::new(), server_ms: 1_000_000, raining: false, coins: 0, owned, log: vec![],
            bynames: vec![],
        };
        app.on_server(&welcome.encode(), 0.0);
        let spawn = app.scene.place.map.spawn;
        app.on_server(&player(ME, spawn).encode(), 0.0);
        app.on_server(&player(8, spawn).encode(), 0.0);
        let (isle, delay) = (bare(1), 300.0);
        Game { app, now: 0.0, delay, isle, owner: 0, refuses: false, answers: vec![], sent: vec![], events: vec![] }
    }

    /// On an isle, and building.
    fn building(isle: Isle) -> Self {
        let mut game = Game::new();
        game.isle = isle;
        game.arrive(ME);
        game.app.build(true);
        game.run(32.0);
        game.events.clear();
        game
    }

    fn hear(&mut self, msg: &ServerMsg) {
        self.app.on_server(&msg.encode(), self.now);
    }

    fn place(&self) -> ServerMsg {
        let isle = if self.owner == 0 { Vec::new() } else { self.isle.to_bytes() };
        ServerMsg::Place { owner: self.owner, name: "Rex".into(), title: "Home".into(), build: self.owner != 0, isle }
    }

    fn arrive(&mut self, owner: u32) {
        self.owner = owner;
        self.hear(&self.place());
        let spawn = if owner == 0 { self.app.scene.place.map.spawn } else { self.isle.spawn() };
        self.hear(&player(9, spawn));
        self.hear(&player(ME, spawn));
        self.run(1600.0);
    }

    fn run(&mut self, ms: f64) {
        let end = self.now + ms;
        while self.now < end {
            self.now += 16.0;
            self.step();
        }
    }

    fn step(&mut self) {
        while self.answers.first().is_some_and(|a| a.0 <= self.now) {
            let (_, answer) = self.answers.remove(0);
            self.hear(&answer);
        }
        self.app.frame(self.now);
        self.drain();
    }

    fn drain(&mut self) {
        while let Some(out) = self.app.next_out() {
            match out {
                OutMsg::Event(event) => self.events.push(event),
                OutMsg::Server(bytes) => {
                    let msg = ClientMsg::decode(&bytes).unwrap();
                    if let ClientMsg::Build(edit) = &msg {
                        let answer = if self.refuses { Err("No.") } else { self.isle.apply(edit, &ALL) };
                        self.say(match answer {
                            Ok(edit) => ServerMsg::Built { by: ME, edit },
                            Err(why) => ServerMsg::NotBuilt(why.into()),
                        });
                    }
                    self.sent.push(msg);
                }
            }
        }
    }

    fn say(&mut self, msg: ServerMsg) {
        self.answers.push((self.now + self.delay, msg));
    }

    /// Somebody else builds, too.
    fn other_builds(&mut self, edit: &Edit) {
        if let Ok(edit) = self.isle.apply(edit, &ALL) {
            self.say(ServerMsg::Built { by: 9, edit });
        }
    }

    fn on_screen(&self, (x, y): (i32, i32)) -> (f32, f32) {
        let corner = self.app.corner();
        (x as f32 - corner.0 + 0.5, y as f32 - corner.1 + 0.5)
    }

    /// Presses, draws through all points of the world, and lets go.
    fn stroke(&mut self, points: &[(i32, i32)]) {
        let at = self.on_screen(points[0]);
        self.app.build_press(at.0, at.1);
        for p in &points[1..] {
            let at = self.on_screen(*p);
            self.app.build_drag(at.0, at.1);
        }
        self.app.build_release();
    }

    fn hold(&mut self, name: &str, look: u32) {
        self.app.build_tool(1);
        self.app.build_item(row(name), look, false, NO_FISH as u32);
    }

    fn shown(&self) -> &Isle {
        &self.app.visit.as_ref().unwrap().shown
    }

    fn count(&self, kind: &str) -> usize {
        self.events.iter().filter(|e| e.starts_with(&format!("{{\"t\":\"{kind}\""))).count()
    }

    fn last(&self, kind: &str) -> &str {
        self.events.iter().rev().find(|e| e.starts_with(&format!("{{\"t\":\"{kind}\""))).map_or("", String::as_str)
    }

    /// Everything has an answer, and everybody knows the same isle.
    fn settle(&mut self) {
        self.run(200.0);
        while !self.answers.is_empty() || self.app.building.history.next_to_send(self.now + 1.0e6).is_some() {
            self.run(200.0);
        }
        self.run(100.0);
        let visit = self.app.visit.as_ref().unwrap();
        assert_eq!(visit.real, self.isle, "the player knows another isle than the server");
        assert_eq!(visit.planned.to_bytes(), self.isle.to_bytes());
        assert_eq!(visit.shown.to_bytes(), self.isle.to_bytes());
    }
}

/// Everything there is on an isle, without the order in which it came.
fn all_of(isle: &Isle) -> (Vec<Thing>, Vec<(Tile, Option<u8>)>, (u16, u16), u8) {
    let mut things = isle.things.clone();
    things.sort_by_key(|t| t.id);
    let tiles = (0..72).flat_map(|ty| (0..96).map(move |tx| (tx, ty)));
    (things, tiles.map(|t| (isle.tile(t.0, t.1), isle.wall(t.0, t.1))).collect(), isle.door, isle.climate)
}

fn middle((tx, ty): (i32, i32)) -> (i32, i32) {
    (tx * TILE + TILE / 2, ty * TILE + TILE / 2)
}

/// Some dry tile of the isle, away from the door.
const CORNER: (i32, i32) = (36, 40);

#[test]
fn travelling_changes_everything_at_once() {
    let mut game = Game::new();
    game.run(100.0);
    assert_eq!(game.app.actors.len(), 2);
    let lake = game.app.scene.place.standing.len();
    game.app.travel(Goal::Isle(ME));
    game.arrive(ME);
    assert!(game.sent.iter().any(|m| matches!(m, ClientMsg::Travel(Goal::Isle(ME)))));
    assert!(!game.app.scene.place.map.is_lake());
    let mut here: Vec<u32> = game.app.actors.keys().copied().collect();
    here.sort();
    assert_eq!(here, [ME, 9], "whoever stayed at the lake is gone");
    assert_eq!(
        game.last("place"),
        "{\"t\":\"place\",\"owner\":7,\"name\":\"Rex\",\"title\":\"Home\",\"mine\":true,\"build\":true,\"level\":1,\"climate\":0,\"room\":-1}"
    );
    let me = game.app.mine().unwrap();
    let far = (game.app.camera.0 - me.x).hypot(game.app.camera.1 - me.y);
    assert!(far < 60.0, "the view is {far} pixels away from the pup");
    // After a lost connection to the same place there are no clouds.
    let before = game.app.scene.frame.px.clone();
    game.hear(&game.place());
    game.app.frame(game.now);
    assert!(game.app.clouds == 0.0 && game.app.mine().is_some());
    assert_eq!(before.len(), game.app.scene.frame.px.len());
    game.hear(&player(ME, game.isle.spawn()));
    assert!(game.app.passage.is_none());
    game.arrive(0);
    assert!(game.app.scene.place.map.is_lake() && game.app.visit.is_none());
    assert_eq!(game.app.scene.place.standing.len(), lake);
}

#[test]
fn a_door_is_walked_to() {
    for owner in [0, ME] {
        let mut game = Game::new();
        game.arrive(owner);
        game.events.clear();
        let door = game.app.scene.place.map.objects.iter().find(|o| o.kind == Prop::Door).map(|o| (o.x, o.y)).unwrap();
        game.app.camera = (door.0 as f32, door.1 as f32);
        let at = game.on_screen((door.0, door.1 - 20));
        game.app.click(at.0, at.1);
        while game.count("door") == 0 && game.now < 60_000.0 {
            game.run(200.0);
        }
        assert_eq!(game.count("door"), 1, "at the place of {owner}");
        let me = game.app.mine().unwrap();
        assert!((me.x - door.0 as f32).hypot(me.y - door.1 as f32) < 40.0);
    }
}

#[test]
fn only_with_a_key() {
    let mut game = Game::new();
    game.app.build(true);
    game.drain();
    assert!(!game.app.building.is_on() && game.count("notice") == 1);
    game.arrive(ME);
    game.app.build(true);
    game.drain();
    assert_eq!(game.last("building"), "{\"t\":\"building\",\"on\":true}");
    assert_eq!(game.last("built"), "{\"t\":\"built\",\"things\":0,\"undo\":false,\"redo\":false,\"level\":1,\"climate\":0}");
    game.hear(&ServerMsg::MayBuild(false));
    game.drain();
    assert_eq!(game.last("building"), "{\"t\":\"building\",\"on\":false}");
    assert_eq!(game.last("maybuild"), "{\"t\":\"maybuild\",\"build\":false}");
    game.app.build(true);
    assert!(!game.app.building.is_on());
}

#[test]
fn nothing_waits_for_the_server() {
    let mut game = Game::building(bare(1));
    game.hold("Rock", 0);
    let at = middle(CORNER);
    game.stroke(&[at]);
    game.step();
    assert_eq!(game.shown().things.len(), 1, "it is there before the server knows");
    let frame = |g: &Game| g.app.scene.place.standing.clone();
    let before = frame(&game);
    for _ in 0..40 {
        game.now += 16.0;
        game.step();
        assert_eq!(frame(&game), before, "it flickers when the answer comes");
    }
    game.settle();
    // Something that is turned, moved and taken before the first answer.
    game.stroke(&[(at.0 + 60, at.1)]);
    game.app.build_tool(0);
    game.step();
    let beside = (at.0 + 60, at.1 - 6);
    game.stroke(&[beside]);
    game.app.build_turn();
    game.stroke(&[beside, (beside.0, beside.1 + 30)]);
    game.settle();
    assert_eq!(game.isle.things.len(), 2);
    let moved = game.isle.things[1];
    assert!(moved.flip && moved.y as i32 == at.1 + 30, "{moved:?}");
    game.app.build_take();
    game.settle();
    assert_eq!(game.isle.things.len(), 1);
}

#[test]
fn what_is_refused_goes_away_again() {
    let mut game = Game::building(bare(1));
    game.hold("Rock", 0);
    game.refuses = true;
    game.stroke(&[middle(CORNER)]);
    game.stroke(&[middle((CORNER.0 + 4, CORNER.1))]);
    game.step();
    assert_eq!(game.shown().things.len(), 2);
    game.run(500.0);
    assert_eq!(game.shown().things.len(), 0);
    assert_eq!(game.count("notice"), 1, "the same reason is told once");
    assert_eq!(game.last("built"), "{\"t\":\"built\",\"things\":0,\"undo\":false,\"redo\":false,\"level\":1,\"climate\":0}");
}

#[test]
fn a_stroke_has_no_gaps_and_is_one_step() {
    let mut game = Game::building(bare(1));
    let start = game.isle.clone();
    game.hold("Stone path", 0);
    let (tx, ty) = CORNER;
    game.stroke(&[middle((tx, ty)), middle((tx + 9, ty + 4))]);
    game.settle();
    let path = |g: &Game, x: i32, y: i32| g.isle.tile(x, y) == Tile::Path;
    for x in tx..=tx + 9 {
        assert!((ty..=ty + 4).any(|y| path(&game, x, y)), "a gap at {x}");
    }
    // Walls stay straight although the hand trembles.
    game.hold("Timber wall", 0);
    let shaky: Vec<_> = (0..12).map(|n| (tx * TILE + 8 + n * 16, (ty - 6) * TILE + 8 + [0, 7, -6, 9][n as usize % 4])).collect();
    game.stroke(&shaky);
    game.settle();
    let Make::Wall(wall) = ITEMS[row("Timber wall") as usize].make else { panic!("no wall") };
    for x in tx..tx + 12 {
        assert_eq!(game.isle.wall(x, ty - 6), Some(wall), "at {x}");
        assert!(game.isle.wall(x, ty - 7).is_none() && game.isle.wall(x, ty - 5).is_none());
    }
    // A stroke that takes away takes all of them, and nothing of the ground.
    game.app.build_tool(2);
    game.stroke(&[middle((tx - 1, ty - 6)), middle((tx + 12, ty - 6))]);
    game.settle();
    assert!((tx..tx + 12).all(|x| game.isle.wall(x, ty - 6).is_none()));
    for _ in 0..3 {
        game.app.build_undo();
    }
    game.settle();
    assert!(all_of(&game.isle) == all_of(&start));
    assert!(game.last("built").contains("\"undo\":false,\"redo\":true"));
}

#[test]
fn long_strokes_are_sent_in_parts() {
    let mut game = Game::building(bare(2));
    game.hold("Sand", 0);
    game.app.build_brush(3);
    let all: Vec<_> = (0..12).flat_map(|n| [(25, 20 + n * 3), (70, 20 + n * 3)]).map(middle).collect();
    game.stroke(&all);
    game.settle();
    let sizes: Vec<usize> = game.sent.iter().filter_map(|m| match m {
        ClientMsg::Build(Edit::Ground(tiles)) => Some(tiles.len()),
        _ => None,
    }).collect();
    assert!(sizes.len() > 3 && sizes.iter().all(|n| *n <= MAX_TILES), "{sizes:?}");
    assert_eq!(game.isle.tile(60, 40), Tile::Sand);
    game.app.build_undo();
    game.settle();
    assert_ne!(game.isle.tile(60, 40), Tile::Sand, "all of it was one step");
}

#[test]
fn the_front_thing_is_picked() {
    let mut isle = bare(1);
    let (x, y) = middle(CORNER);
    let thing = |id: u16, name: &str, x: i32, y: i32| {
        Thing { id, item: row(name) as u8, look: 0, flip: false, x: x as u16, y: y as u16, fish: NO_FISH }
    };
    for t in [thing(1, "Rug", x, y + 4), thing(2, "Rock", x, y - 6), thing(3, "Rock", x + 4, y)] {
        isle.apply(&Edit::Put(t), &ALL).unwrap();
    }
    let mut game = Game::building(isle);
    game.app.build_tool(0);
    game.app.camera = (x as f32, y as f32);
    game.run(32.0);
    let click = |game: &mut Game, x: i32, y: i32| {
        game.stroke(&[(x, y)]);
        game.drain();
        game.app.building.picked
    };
    assert_eq!(click(&mut game, x + 4, y - 4), Some(3), "the rock in front");
    assert!(game.last("picked").starts_with(&format!("{{\"t\":\"picked\",\"id\":3,\"item\":{}", row("Rock"))));
    assert_eq!(click(&mut game, x + 120, y + 40), None);
    assert_eq!(game.last("picked"), "{\"t\":\"picked\",\"id\":0,\"item\":-1,\"look\":0,\"flip\":false,\"fish\":65535}");
    game.app.build_tool(2);
    game.stroke(&[(x + 4, y - 4)]);
    game.settle();
    let left: Vec<u16> = game.isle.things.iter().map(|t| t.id).collect();
    assert_eq!(left, [1, 2], "only the front one is taken");
    game.app.build_tool(0);
    game.stroke(&[(x, y - 10)]);
    game.app.build_copy();
    game.drain();
    assert_eq!(game.last("tool"), "{\"t\":\"tool\",\"n\":1}");
    assert!(game.last("held").contains(&format!("\"item\":{}", row("Rock"))));
}

#[test]
fn steps_go_back_and_forth() {
    let mut rng = Rng::new(31);
    let mut game = Game::building(bare(1));
    let start = game.isle.clone();
    let mut steps = 0;
    while steps < 70 {
        let before = game.app.visit.as_ref().unwrap().planned.clone();
        random_deed(&mut game, &mut rng, false);
        steps += (game.app.visit.as_ref().unwrap().planned != before) as i32;
        game.run(48.0);
    }
    game.settle();
    let end = game.isle.clone();
    for _ in 0..steps {
        game.app.build_undo();
        game.run(32.0);
    }
    game.settle();
    assert!(all_of(&game.isle) == all_of(&start));
    for _ in 0..steps {
        game.app.build_redo();
    }
    game.settle();
    assert!(all_of(&game.isle) == all_of(&end));
}

/// A number that may also be a little below 0.
fn around(rng: &mut Rng, most: u32) -> f32 {
    rng.below(most + 90) as f32 - 90.0
}

/// Something that a player could do.
fn random_deed(game: &mut Game, rng: &mut Rng, wild: bool) {
    let app = &mut game.app;
    let point = |rng: &mut Rng| (rng.range(33 * 16, 63 * 16) as i32, rng.range(24 * 16, 48 * 16) as i32);
    match rng.below(if wild { 26 } else { 9 }) {
        0..=4 => {
            let row = rng.below(ITEMS.len() as u32);
            app.build_tool(1);
            app.build_brush(rng.range(1, 3));
            app.build_item(row, rng.below(ITEMS[row as usize].looks as u32), rng.one_in(2), NO_FISH as u32);
            let points: Vec<_> = (0..rng.range(1, 4)).map(|_| point(rng)).collect();
            game.stroke(&points);
        }
        5 => {
            app.build_tool(2);
            let points = [point(rng), point(rng)];
            game.stroke(&points);
        }
        6 | 7 => {
            app.build_tool(0);
            let any = app.visit.as_ref().and_then(|v| v.planned.things.last().map(|t| (t.x as i32, t.y as i32 - 3)));
            let points = [any.unwrap_or((0, 0)), point(rng)];
            game.stroke(&points);
        }
        8 => {
            app.build_tool(3);
            let points = [point(rng), point(rng)];
            game.stroke(&points);
        }
        9 => app.build_undo(),
        10 => app.build_redo(),
        11 => app.build_turn(),
        12 => app.build_look(rng.below(5)),
        13 => app.build_fish(rng.below(5)),
        14 => app.build_take(),
        15 => app.build_copy(),
        16 => app.build_climate(rng.below(4)),
        17 => app.build_pan(around(rng, 90), around(rng, 90)),
        18 => app.build_press(around(rng, 340), around(rng, 220)),
        19 => app.build_drag(around(rng, 340), around(rng, 220)),
        20 => app.build_release(),
        21 => app.build_cancel(),
        22 => app.build_point(Some((around(rng, 340), around(rng, 220)))),
        23 => app.set_keys(rng.below(16) as u8),
        24 => app.build_tool(rng.below(6)),
        _ => {
            let id = rng.below(65_000) as u16;
            let (x, y) = point(rng);
            let item = row("Rock") as u8;
            let thing = Thing { id, item, look: 0, flip: false, x: x as u16, y: y as u16, fish: NO_FISH };
            let last = game.isle.things.last().map_or(1, |t| t.id);
            let edits = [Edit::Put(thing), Edit::Take(last), Edit::Ground(vec![((x / TILE) as u8, (y / TILE) as u8, 2)])];
            game.other_builds(&edits[rng.below(3) as usize]);
        }
    }
}

/// Compares a picture where many parts were painted anew with that of somebody
/// who has just come. Meanwhile the time stands still, or water and clouds of
/// different ages would be in it.
fn assert_same_picture(game: &mut Game, rng: &mut Rng) {
    game.app.scene.backdrop.forget_all();
    for _ in 0..25 {
        let (x, y) = (rng.range(33, 62) as u8, rng.range(24, 46) as u8);
        let tiles = |code: u8| (x..x + 3).flat_map(|x| (y..y + 2).map(move |y| (x, y, code))).collect();
        let edit = match rng.below(3) {
            0 => Edit::Walls(tiles(rng.below(17) as u8)),
            _ => Edit::Ground(tiles(rng.below(24) as u8)),
        };
        if let Ok(edit) = game.isle.apply(&edit, &ALL) {
            game.hear(&ServerMsg::Built { by: 9, edit });
        }
        game.app.camera = ((x as i32 * TILE) as f32, (y as i32 * TILE) as f32);
        game.step();
    }
    let mut fresh = Game::building(game.isle.clone());
    fresh.now = game.now;
    fresh.app.camera = game.app.camera;
    for g in [&mut *game, &mut fresh] {
        g.app.build_tool(0);
        g.app.building.point = None;
        g.app.building.speed = (0.0, 0.0);
        g.app.actors.clear();
        // The gleam around bright things is a little older, too.
        g.app.scene.mood = Mood::new(320, 200);
        g.step();
    }
    let differ = game.app.scene.frame.px.iter().zip(&fresh.app.scene.frame.px).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "pixels are different");
}

/// Two pups build at the same time, and one of them has a slow connection. In
/// the end the picture is the one that somebody sees who has just come.
#[test]
fn any_mess_ends_in_the_same_picture() {
    for seed in 0..3 {
        let mut rng = Rng::new(400 + seed);
        let mut game = Game::building(Isle::new(seed as u32));
        game.isle.follow(&Edit::Grow(1));
        game.hear(&ServerMsg::Built { by: 9, edit: Edit::Grow(1) });
        for n in 0..260 {
            random_deed(&mut game, &mut rng, true);
            if rng.one_in(3) {
                game.run(rng.range(1, 90) as f64);
            }
            if n == 150 {
                // The connection is lost with everything that is on its way.
                game.answers.clear();
                game.hear(&game.place());
                game.hear(&player(9, game.isle.spawn()));
                game.hear(&player(ME, game.isle.spawn()));
            }
        }
        game.app.build_cancel();
        game.app.set_keys(0);
        game.settle();
        let place = &game.app.scene.place;
        let mut fresh = Scene::new(320, 200);
        fresh.show_isle(Map::of_isle(&game.isle, ME));
        let new = &fresh.place;
        assert!(place.standing == new.standing && place.flat == new.flat, "other things");
        assert!(place.ways == new.ways, "other ways");
        assert!(place.gaps == new.gaps, "other sky");
        assert!(place.floating == new.floating, "other lilies");
        assert!(place.ground.land == new.ground.land && place.ground.depth == new.ground.depth, "other ground");
        assert_same_picture(&mut game, &mut rng);
    }
}

/// Many small things in rows, all with their own number.
fn crowded(count: i32) -> Isle {
    let mut isle = bare(3);
    let (x, y, w, _) = isle.area();
    for n in 0..count {
        let at = ((x + 2 + n % (w - 4)) * TILE + 8, (y + 2 + n / (w - 4)) * TILE + 8);
        let thing = Thing { id: 0, item: row("Rock") as u8, look: 0, flip: false, x: at.0 as u16, y: at.1 as u16, fish: NO_FISH };
        isle.apply(&Edit::Put(thing), &ALL).unwrap();
    }
    isle
}

#[test]
fn nothing_is_lost_when_leaving() {
    let mut game = Game::building(crowded(0));
    game.app.building.history.next_to_send(game.now);
    let mut wanted = game.isle.clone();
    let edits: Vec<Edit> = crowded(90).things.into_iter().map(Edit::Put).collect();
    edits.iter().for_each(|e| wanted.follow(e));
    game.sent.clear();
    assert!(game.app.commit(edits));
    game.app.travel(Goal::Lake);
    game.drain();
    let gone = |game: &Game| game.sent.iter().position(|m| matches!(m, ClientMsg::Travel(_)));
    assert!(game.sent.len() <= 40, "{} at once are too many", game.sent.len());
    assert!(gone(&game).is_none(), "it left too early");
    while gone(&game).is_none() && game.now < 20_000.0 {
        let before = game.sent.len();
        game.now += 16.0;
        game.step();
        assert!(game.sent.len() - before <= 10);
    }
    assert_eq!(gone(&game), Some(90), "the last thing it says is that it leaves");
    assert_eq!(game.isle.things, wanted.things);
    // With nothing left to tell, it goes at once.
    game.sent.clear();
    game.app.travel(Goal::Lake);
    game.drain();
    assert_eq!(gone(&game), Some(0));
}

#[test]
fn a_large_sweep_is_one_step_and_few_messages() {
    let full = crowded(160);
    let mut game = Game::building(full.clone());
    let ids: Vec<u16> = full.things.iter().map(|t| t.id).collect();
    game.sent.clear();
    assert!(game.app.commit(strokes::take_all(&ids).collect()));
    game.app.travel(Goal::Lake);
    game.drain();
    assert_eq!(game.sent.len(), 4, "three edits, and then it leaves");
    assert!(game.isle.things.is_empty());
    game.run(400.0);
    game.app.build(true);
    // Somebody else takes a number that comes back with the next step.
    let theirs = Thing { id: ids[3], x: 60 * 16, y: 45 * 16, ..full.things[3] };
    game.other_builds(&Edit::Put(theirs));
    game.app.build_undo();
    game.settle();
    let mut things = all_of(&game.isle).0;
    assert_eq!(things.len(), 161);
    things.retain(|t| (t.x, t.y) != (theirs.x, theirs.y));
    let spots = |things: &[Thing]| {
        let mut spots: Vec<_> = things.iter().map(|t| (t.y, t.x)).collect();
        spots.sort();
        spots
    };
    assert_eq!(spots(&things), spots(&full.things));
    // It is still one step, and only the player's own things go again.
    game.app.build_redo();
    game.settle();
    assert_eq!(game.isle.things.iter().map(|t| (t.x, t.y)).collect::<Vec<_>>(), [(theirs.x, theirs.y)]);
}
