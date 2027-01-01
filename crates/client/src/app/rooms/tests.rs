use super::*;
use crate::app::harbour::tests::{aim, click, goes_in, has, put, until, wait};
use crate::app::key;
use crate::app::tests::{drain, joined};
use pup_shared::proto::{Motion, Player, ServerMsg};
use pup_shared::room::{place_of, px};

fn place(owner: u32) -> Vec<u8> {
    ServerMsg::Place { owner, name: String::new(), title: String::new(), build: false, isle: Vec::new() }.encode()
}

/// The server lets the player's pup into a place, where others may be.
fn comes_to(app: &mut App, now: &mut f64, to: u32, at: (i32, i32), others: &[(u32, (i32, i32))]) {
    let player = |id: u32, (x, y): (i32, i32), dir: Dir| {
        let motion = Motion { x: x as u16, y: y as u16, dir, pose: Pose::Stand };
        let p = Player { id, who: id, name: format!("Pup {id}"), look: Default::default(), voice: pup_shared::voice::Voice { kind: 1, pitch: 50, speed: 60, melody: 70 }, profile: Default::default(), motion, bobber: None };
        ServerMsg::Player(p).encode()
    };
    let mut news = vec![place(to)];
    news.extend(others.iter().map(|o| player(o.0, o.1, Dir::Down)));
    news.push(player(7, at, if to == 0 { Dir::Down } else { Dir::Up }));
    for msg in news {
        app.on_server(&msg, *now);
    }
}

fn inside(shop: u8, others: &[(u32, (i32, i32))]) -> (App, f64) {
    let (mut app, mut now) = (joined(), 0.0);
    wait(&mut app, &mut now, 100.0);
    comes_to(&mut app, &mut now, place_of(shop), px(ROOMS[shop as usize].door), others);
    until(&mut app, &mut now, |app, _, _| app.inside.is_some() && app.clouds == 0.0);
    (app, now)
}

fn asks_out(sent: &[ClientMsg]) -> bool {
    sent.contains(&ClientMsg::Travel(Goal::Lake))
}

#[test]
fn clouds_close_and_open_at_a_door() {
    let (mut app, mut now) = (joined(), 0.0);
    wait(&mut app, &mut now, 100.0);
    let harbour = app.scene.place.map.spawn;
    comes_to(&mut app, &mut now, place_of(1), px(ROOMS[1].door), &[]);
    assert!(app.at_lake(), "first clouds close");
    let from = now;
    let (_, events) = until(&mut app, &mut now, |app, _, _| app.inside.is_some() && app.clouds == 0.0);
    assert!((1_000.0..1_300.0).contains(&(now - from)), "it took {}", now - from);
    assert!(events.iter().any(|e| e.contains("\"t\":\"place\"") && e.contains("\"room\":1")), "{events:?}");
    assert_eq!(app.place_id(), place_of(1));
    assert!(!app.at_lake() && app.door_views().is_empty());
    comes_to(&mut app, &mut now, 0, harbour, &[]);
    let (_, events) = until(&mut app, &mut now, |app, _, _| app.at_lake() && app.clouds == 0.0);
    assert!(events.iter().any(|e| e.contains("\"t\":\"place\"") && e.contains("\"room\":-1")));
    assert!(app.scene.place.map.is_lake());
}

#[test]
fn the_trader_says_hello_to_everybody_who_comes_in() {
    let (mut app, mut now) = inside(0, &[(8, (100, 150))]);
    let (_, events) = wait(&mut app, &mut now, 2_000.0);
    assert!(has(&events, "{\"t\":\"trader\",\"what\":\"hello\",\"id\":7}"), "{events:?}");
    assert!(!has(&events, "\"id\":8}"), "that one was there before");
    assert!(!has(&events, "shopbell"));
    let msg = ServerMsg::Player(Player { id: 9, who: 9, ..app.actors[&8].player.clone() });
    app.on_server(&msg.encode(), now);
    let (_, events) = wait(&mut app, &mut now, 2_000.0);
    assert!(has(&events, "shopbell") && has(&events, "\"what\":\"hello\",\"id\":9}"), "{events:?}");
    assert_eq!(events.iter().filter(|e| e.contains("hello")).count(), 1);
}

#[test]
fn a_click_on_the_trader_begins_a_talk() {
    for shop in 0..5 {
        let (mut app, mut now) = inside(shop, &[]);
        wait(&mut app, &mut now, 100.0);
        let room = ROOMS[shop as usize];
        let (x, y) = px(room.trader);
        assert_eq!(aim(&mut app, (x, y - 14)), 5, "shop {shop}");
        click(&mut app, (x, y - 14));
        until(&mut app, &mut now, |_, _, events| has(events, "\"what\":\"ask\""));
        let (talk, me) = (px(room.talk), app.mine().unwrap());
        assert!((me.x as i32 - talk.0).abs() < 3 && (me.y as i32 - talk.1).abs() < 3, "shop {shop}");
        assert_eq!((me.player.motion.dir, me.player.motion.pose), (Dir::Up, Pose::Stand));
        // Its mouth moves while it talks, and then it listens.
        app.talk(TRADER, 400.0);
        assert!(matches!(app.trader_view().unwrap().pose, Mien::TalkA | Mien::TalkB));
        wait(&mut app, &mut now, 600.0);
        assert!(matches!(app.trader_view().unwrap().pose, Mien::Idle | Mien::Blink));
        // Whoever walks away has said goodbye.
        app.set_keys(key::DOWN);
        let (_, events) = wait(&mut app, &mut now, 900.0);
        app.set_keys(0);
        assert!(has(&events, "\"what\":\"away\""), "{events:?}");
    }
}

#[test]
fn two_pups_talk_beside_each_other() {
    let talk = px(ROOMS[1].talk);
    let (mut app, mut now) = inside(1, &[(8, talk)]);
    assert!(app.go_in());
    until(&mut app, &mut now, |_, _, events| has(events, "\"what\":\"ask\""));
    assert!((app.position().0 as i32 - talk.0).abs() >= 12);
}

#[test]
fn what_is_on_show_can_be_looked_at() {
    for shop in 0..5 {
        for (n, ware) in ROOMS[shop as usize].wares.iter().enumerate() {
            let (mut app, mut now) = inside(shop, &[]);
            wait(&mut app, &mut now, 100.0);
            let (at, size) = (px(ware.at), px(ware.size));
            let middle = (at.0, at.1 - size.1 / 2);
            assert_eq!(aim(&mut app, middle), 4, "ware {n} of shop {shop}");
            click(&mut app, middle);
            let (_, events) = until(&mut app, &mut now, |_, _, events| has(events, "\"t\":\"ware\""));
            assert!(has(&events, &format!("\"n\":{shop},\"part\":{}", ware.part)), "{events:?}");
        }
    }
}

#[test]
fn there_are_three_ways_out() {
    for shop in 0..5 {
        let door = px(ROOMS[shop as usize].door);
        // A click on the mat,
        let (mut app, mut now) = inside(shop, &[]);
        put(&mut app, 7, px(ROOMS[shop as usize].talk), Dir::Up, Pose::Stand);
        wait(&mut app, &mut now, 100.0);
        assert_eq!(aim(&mut app, (door.0 + 6, door.1 + 2)), 4);
        click(&mut app, (door.0 + 6, door.1 + 2));
        until(&mut app, &mut now, |_, sent, _| asks_out(sent));
        // a walk over it,
        let (mut app, mut now) = inside(shop, &[]);
        assert!(!asks_out(&wait(&mut app, &mut now, 1_000.0).0), "nobody goes out by standing there");
        app.set_keys(key::DOWN);
        let (sent, _) = wait(&mut app, &mut now, 1_000.0);
        assert!(asks_out(&sent), "shop {shop}: {:?}", app.position());
        assert_eq!(sent.iter().filter(|m| matches!(m, ClientMsg::Travel(_))).count(), 1);
        // and the key that closes everything.
        let (mut app, _) = inside(shop, &[]);
        drain(&mut app);
        app.leave_room();
        assert!(asks_out(&drain(&mut app).0));
    }
}

#[test]
fn nobody_fishes_or_plays_ball_in_a_shop() {
    let (mut app, mut now) = inside(2, &[]);
    wait(&mut app, &mut now, 100.0);
    app.act();
    app.put_toy(0);
    let (sent, events) = wait(&mut app, &mut now, 3_000.0);
    assert!(sent.iter().all(|m| matches!(m, ClientMsg::Move(_))), "{sent:?}");
    assert!(!has(&events, "notice"), "nothing is said about it: {events:?}");
}

#[test]
fn there_is_tea_for_whoever_sits_down() {
    let (mut app, mut now) = inside(TEA, &[]);
    wait(&mut app, &mut now, 100.0);
    assert!(app.have_tea());
    let (_, events) = until(&mut app, &mut now, |_, _, events| has(events, "\"what\":\"tea\""));
    assert!(has(&events, "\"what\":\"tea\",\"id\":7"));
    assert!(app.cup_of(7, app.mine().unwrap()).is_none(), "it is poured first");
    assert!(matches!(app.trader_view().unwrap().pose, Mien::Busy0 | Mien::Busy1));
    wait(&mut app, &mut now, CUP_MS + 50.0);
    assert!(app.cup_of(7, app.mine().unwrap()).is_some_and(|cup| cup.dir != Dir::Up));
    // Somebody is on every cushion now.
    let seats: Vec<_> = ROOMS[TEA as usize].seats.iter().enumerate().map(|(n, s)| (20 + n as u32, px(*s))).collect();
    let (mut app, mut now) = inside(TEA, &seats);
    wait(&mut app, &mut now, 100.0);
    assert!(!app.have_tea());
    // In the other shops one sits without.
    let (mut app, mut now) = inside(0, &[]);
    put(&mut app, 7, px(ROOMS[0].seats[0]), Dir::Down, Pose::Sit);
    wait(&mut app, &mut now, 3_000.0);
    assert!(app.cup_of(7, app.mine().unwrap()).is_none());
}

#[test]
fn the_room_is_in_the_middle_or_follows_the_pup() {
    let (mut app, mut now) = inside(0, &[]);
    for (w, h) in [(640, 360), (426, 266), (200, 420), (150, 120)] {
        app.scene.resize(w, h);
        for at in [ROOMS[0].door, ROOMS[0].talk] {
            put(&mut app, 7, px(at), Dir::Up, Pose::Stand);
            wait(&mut app, &mut now, 1_500.0);
            let (x, y) = app.corner();
            let map = &app.scene.place.map;
            let middle = ((map.w * TILE - w) as f32 / 2.0, (map.h * TILE - h) as f32 / 2.0);
            assert!(w < map.w * TILE + 20 || (x - middle.0).abs() < 1.0);
            assert!(h < map.h * TILE + 26 || (y - middle.1).abs() < 1.0);
            let me = app.position();
            assert!((x + 20.0..x + w as f32 - 20.0).contains(&me.0) && (y + 20.0..y + h as f32 - 8.0).contains(&me.1), "{w} x {h}");
        }
    }
    // The wares cover the lower part of the screen, and the pup is above them.
    let before = app.corner().1;
    app.look_over_wares(40.0);
    wait(&mut app, &mut now, 3_000.0);
    assert!((app.corner().1 - before - 40.0).abs() < 3.0);
    app.leave_shop();
    wait(&mut app, &mut now, 3_000.0);
    assert!((app.corner().1 - before).abs() < 3.0);
}

#[test]
fn a_friend_can_be_followed_from_an_isle() {
    let (mut app, mut now) = (joined(), 0.0);
    let isle = pup_shared::isle::Isle::new(7);
    let at = isle.spawn();
    app.on_server(&ServerMsg::Place { owner: 7, name: "Rex".into(), title: "Home".into(), build: true, isle: isle.to_bytes() }.encode(), now);
    app.on_server(&ServerMsg::Player(Player { motion: Motion { x: at.0 as u16, y: at.1 as u16, ..Motion::default() }, ..app.actors[&7].player.clone() }).encode(), now);
    until(&mut app, &mut now, |app, _, _| app.visit.is_some() && app.clouds == 0.0);
    comes_to(&mut app, &mut now, place_of(4), px(ROOMS[4].door), &[(8, (100, 150))]);
    until(&mut app, &mut now, |app, _, _| app.inside.is_some() && app.clouds == 0.0);
    assert!(app.visit.is_none());
    let spawn = pup_shared::map::Map::lake().spawn;
    comes_to(&mut app, &mut now, 0, spawn, &[]);
    until(&mut app, &mut now, |app, _, _| app.at_lake() && app.clouds == 0.0);
    assert!(app.scene.place.map.is_lake() && !goes_in(&[], 0));
}
