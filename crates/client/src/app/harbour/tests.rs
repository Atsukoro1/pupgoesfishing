use super::*;
use crate::app::tests::{drain, joined};
use crate::app::key;
use pup_shared::proto::{Motion, ServerMsg};

/// Runs on until something holds, for a minute of the game at most.
pub(in crate::app) fn until(app: &mut App, now: &mut f64, done: impl Fn(&App, &[ClientMsg], &[String]) -> bool) -> (Vec<ClientMsg>, Vec<String>) {
    let (mut sent, mut events) = (Vec::new(), Vec::new());
    for _ in 0..3_600 {
        *now += 16.0;
        app.frame(*now);
        let (s, e) = drain(app);
        sent.extend(s);
        events.extend(e);
        if done(app, &sent, &events) {
            return (sent, events);
        }
    }
    panic!("it never came to that, the pup is at {:?}: {events:?}", app.position());
}

pub(in crate::app) fn wait(app: &mut App, now: &mut f64, ms: f64) -> (Vec<ClientMsg>, Vec<String>) {
    let end = *now + ms;
    let mut all = (Vec::new(), Vec::new());
    while *now < end {
        *now += 16.0;
        app.frame(*now);
        let (s, e) = drain(app);
        all.0.extend(s);
        all.1.extend(e);
    }
    all
}

pub(in crate::app) fn has(events: &[String], what: &str) -> bool {
    events.iter().any(|e| e.contains(what))
}

/// Puts a pup somewhere. The server knows about it.
pub(in crate::app) fn put(app: &mut App, id: u32, (x, y): (i32, i32), dir: Dir, pose: Pose) {
    let motion = Motion { x: x as u16, y: y as u16, dir, pose };
    let msg = if app.me == Some(id) { ServerMsg::MoveBack(motion) } else { ServerMsg::Moved(vec![(id, motion)]) };
    app.on_server(&msg.encode(), app.now);
}

/// Looks at a place. What was never drawn cannot be pressed.
pub(in crate::app) fn look(app: &mut App, (x, y): (i32, i32)) {
    app.look_at(x as f32, y as f32);
    app.frame(app.drawn);
}

pub(in crate::app) fn click(app: &mut App, (x, y): (i32, i32)) {
    look(app, (x, y));
    let corner = app.corner();
    app.click(x as f32 - corner.0, y as f32 - corner.1);
}

pub(in crate::app) fn aim(app: &mut App, (x, y): (i32, i32)) -> u32 {
    look(app, (x, y));
    let corner = app.corner();
    app.pointing(x as f32 - corner.0, y as f32 - corner.1)
}

pub(in crate::app) fn threshold(app: &App, number: usize) -> (i32, i32) {
    app.harbour.leaves.iter().find(|l| l.number == number).unwrap().at
}

/// The middle of the harbour, from where one sees every door.
pub(in crate::app) const SQUARE: (i32, i32) = (87 * 16 + 24 * 16, 58 * 16 + 20 * 16);

#[test]
fn one_can_stand_right_before_every_door() {
    let app = joined();
    assert_eq!(app.harbour.leaves.len(), DOORS.len());
    for l in &app.harbour.leaves {
        let before = (l.at.0, l.at.1 + 10);
        assert!(app.clear_way(before, before), "door {} at {:?}", l.number, l.at);
        // And go away again to both sides and to the front.
        assert!([(-14, 4), (14, 4), (0, 16)].iter().all(|d| app.clear_way(before, (before.0 + d.0, before.1 + d.1))), "door {}", l.number);
    }
}

/// Whether the pup asked to go into a shop.
pub(in crate::app) fn goes_in(sent: &[ClientMsg], shop: u8) -> bool {
    sent.contains(&ClientMsg::Travel(Goal::Isle(place_of(shop))))
}

#[test]
fn a_click_on_a_shop_leads_through_its_door() {
    let mut app = joined();
    let mut now = 0.0;
    for (shop, number) in [0, 1, 2, 3, TEA_HOUSE].into_iter().enumerate() {
        put(&mut app, 7, SQUARE, Dir::Down, Pose::Stand);
        let door = threshold(&app, number);
        // Anywhere on the house.
        let wall = if number == TEA_HOUSE { (door.0 + 36, door.1 - 60) } else { (door.0 - 22, door.1 - 30) };
        assert_eq!(aim(&mut app, wall), 4, "shop {shop}");
        click(&mut app, wall);
        let (sent, events) = until(&mut app, &mut now, |_, _, events| has(events, "\"t\":\"heard\""));
        assert!(has(&events, &format!("\"name\":\"shopbell\",\"x\":{},\"y\":{}", door.0, door.1)), "{events:?}");
        assert!(!goes_in(&sent, shop as u8), "the door opens first");
        let (sent, _) = until(&mut app, &mut now, |_, sent, _| goes_in(sent, shop as u8));
        assert!(app.door_views().iter().any(|d| d.number == number && d.open > 0.99));
        let me = app.mine().unwrap();
        assert!((me.x - door.0 as f32).abs() < 3.0 && (me.y - door.1 as f32 - 10.0).abs() < 3.0);
        // The others know that the pup looks at the door, and the server where
        // it is before it goes in.
        assert!(app.sent.dir == Dir::Up && app.sent.pose == Pose::Stand);
        assert!(matches!(sent.last(), Some(ClientMsg::Travel(_))));
        // It asks only once.
        assert!(!goes_in(&wait(&mut app, &mut now, 2_000.0).0, shop as u8));
    }
}

#[test]
fn the_key_goes_in_as_well() {
    let mut app = joined();
    let mut now = 0.0;
    let door = threshold(&app, 1);
    put(&mut app, 7, (door.0 - 7, door.1 + 6), Dir::Left, Pose::Stand);
    wait(&mut app, &mut now, 100.0);
    app.act();
    let (sent, _) = until(&mut app, &mut now, |_, sent, _| goes_in(sent, 1));
    assert!(!sent.iter().any(|m| matches!(m, ClientMsg::Cast { .. })));
    // Away from the door the same key goes fishing.
    put(&mut app, 7, SQUARE, Dir::Down, Pose::Stand);
    assert!(!app.go_in());
    app.act();
    assert!(!app.path.is_empty() || !drain(&mut app).0.is_empty());
}

#[test]
fn who_walks_on_does_not_go_in() {
    let mut app = joined();
    let mut now = 0.0;
    let door = threshold(&app, 0);
    put(&mut app, 7, (door.0, door.1 + 10), Dir::Up, Pose::Stand);
    wait(&mut app, &mut now, 50.0);
    assert!(app.go_in());
    wait(&mut app, &mut now, 200.0);
    app.set_keys(key::DOWN);
    wait(&mut app, &mut now, 300.0);
    app.set_keys(0);
    assert!(!goes_in(&wait(&mut app, &mut now, 1_500.0).0, 0));
    // Whoever looks at the lake from there, or only passes by, opens nothing.
    assert!(app.door_views().is_empty());
}

#[test]
fn everybody_sees_the_open_door_of_another_pup() {
    let mut app = joined();
    let mut now = 0.0;
    let door = threshold(&app, 2);
    put(&mut app, 8, (door.0, door.1 + 10), Dir::Up, Pose::Stand);
    // Whoever comes to the lake finds it open and hears nothing.
    let (_, events) = wait(&mut app, &mut now, 100.0);
    assert!(!has(&events, "shopbell") && app.door_views().len() == 1);
    put(&mut app, 8, (door.0, door.1 + 10), Dir::Down, Pose::Stand);
    wait(&mut app, &mut now, 1_000.0);
    assert!(app.door_views().is_empty());
    put(&mut app, 8, (door.0, door.1 + 10), Dir::Up, Pose::Stand);
    let (sent, events) = wait(&mut app, &mut now, 1_000.0);
    assert!(has(&events, "shopbell") && !goes_in(&sent, 2), "{events:?}");
}

#[test]
fn a_click_on_the_tower_rings_the_bell() {
    let mut app = joined();
    let mut now = 0.0;
    put(&mut app, 7, SQUARE, Dir::Down, Pose::Stand);
    let door = threshold(&app, TOWER);
    assert_eq!(aim(&mut app, (door.0, door.1 - 90)), 4);
    click(&mut app, (door.0, door.1 - 90));
    until(&mut app, &mut now, |_, sent, _| sent.contains(&ClientMsg::Ring));
    assert!(app.bell_view().is_none(), "the server has not said so yet");
    app.on_server(&ServerMsg::Bell.encode(), now);
    let (_, events) = wait(&mut app, &mut now, 500.0);
    assert!(has(&events, "{\"t\":\"heard\",\"name\":\"bell\""), "{events:?}");
    assert!(app.bell_view().is_some_and(|age| (400..700).contains(&age)));
    wait(&mut app, &mut now, RINGS_MS as f64);
    assert!(app.bell_view().is_none());
}

#[test]
fn there_is_tea_on_the_cushions_of_the_tea_house() {
    let mut app = joined();
    let mut now = 0.0;
    put(&mut app, 7, SQUARE, Dir::Down, Pose::Stand);
    let all = &app.scene.place.map.objects;
    let at_table = |x: i32, y: i32| all.iter().any(|t| t.kind == Prop::TeaTable && (t.x - x).abs() < TABLE && (t.y - y).abs() < TABLE);
    let cushions: Vec<_> = all.iter().filter(|o| o.kind == Prop::Cushion && at_table(o.x, o.y)).map(|o| (o.x, o.y)).collect();
    assert!(cushions.len() > 2);
    let first = cushions[0];
    put(&mut app, 8, (first.0, first.1 - 2), Dir::Right, Pose::Sit);
    wait(&mut app, &mut now, 300.0);
    // Every cushion by itself, with a look at the table.
    for &seat in &cushions {
        if app.is_taken(seat) {
            continue;
        }
        click(&mut app, (seat.0, seat.1 - 3));
        until(&mut app, &mut now, |app, _, _| app.path.is_empty() && app.mine().unwrap().player.motion.pose == Pose::Sit);
        wait(&mut app, &mut now, 300.0);
        let a = app.mine().unwrap();
        assert!((a.x - seat.0 as f32).abs() < 4.0);
        assert!(app.cup_of(7, a).is_some_and(|cup| matches!(cup.dir, Dir::Left | Dir::Right)), "{seat:?}");
    }
    // Whoever fishes has no paw free, and elsewhere there is no tea.
    let other = app.scene.place.map.objects.iter().find(|o| o.kind == Prop::Cushion && !cushions.contains(&(o.x, o.y))).map(|o| (o.x, o.y)).unwrap();
    put(&mut app, 7, (other.0, other.1 - 2), Dir::Left, Pose::Sit);
    assert!(app.cup_of(7, app.mine().unwrap()).is_none());
}
