//! What the player has built: edits that wait for the server's answer, and
//! the steps that can be taken back.

use pup_shared::isle::{Edit, Isle, No, Rules, Thing};
use std::collections::VecDeque;

/// So many steps can be taken back.
const STEPS: usize = 120;
/// The server allows a few more edits at once and in a second.
const BURST: f64 = 30.0;
const PER_SEC: f64 = 12.0;

/// An edit that was carried out, and the one that takes it back.
struct Change {
    number: u32,
    done: Edit,
    undo: Edit,
}

/// Everything that one stroke or one press did.
type Step = Vec<Change>;

/// An edit that has no answer yet.
struct Waiting {
    number: u32,
    edit: Edit,
    sent: bool,
}

#[derive(Default)]
pub struct History {
    /// From the oldest to the newest. What was sent comes first.
    waiting: VecDeque<Waiting>,
    past: Vec<Step>,
    future: Vec<Step>,
    /// Numbers the edits.
    count: u32,
    /// How many edits may be sent now, and when that was worked out.
    budget: f64,
    counted: f64,
}

/// Things that have another number than planned. Some may be missing.
fn renamed(planned: &Edit, done: &Edit) -> Vec<(u16, u16)> {
    fn put(edit: &Edit) -> Vec<Thing> {
        match edit {
            Edit::Put(thing) => vec![*thing],
            Edit::Many(edits) => edits.iter().flat_map(put).collect(),
            _ => Vec::new(),
        }
    }
    let mut done = put(done);
    let mut pairs = Vec::new();
    for a in put(planned) {
        let same = |b: &Thing| Thing { id: a.id, ..*b } == a;
        let found = done.iter().position(|b| *b == a).or_else(|| done.iter().position(same));
        if let Some(n) = found {
            pairs.push((a.id, done.remove(n).id));
        }
    }
    pairs.retain(|(old, new)| old != new);
    pairs
}

fn rename_in(edit: &mut Edit, old: u16, new: u16) {
    match edit {
        Edit::Put(t) | Edit::Change(t) if t.id == old => t.id = new,
        Edit::Take(id) if *id == old => *id = new,
        Edit::Many(edits) => edits.iter_mut().for_each(|edit| rename_in(edit, old, new)),
        _ => {}
    }
}

impl History {
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Carries edits out on `isle` as far as that is possible, and keeps them
    /// for the server.
    fn carry_out(&mut self, isle: &mut Isle, edits: impl IntoIterator<Item = Edit>, rules: &Rules) -> Result<Step, No> {
        let mut step = Vec::new();
        let mut refused = None;
        for edit in edits {
            let mut next = isle.clone();
            match next.apply(&edit, rules) {
                Ok(done) => {
                    self.count += 1;
                    let number = self.count;
                    self.waiting.push_back(Waiting { number, edit: done.clone(), sent: false });
                    step.extend(isle.undo_of(&done).map(|undo| Change { number, done, undo }));
                    *isle = next;
                }
                Err(why) => refused = refused.or(Some(why)),
            }
        }
        if step.is_empty() { Err(refused.unwrap_or("")) } else { Ok(step) }
    }

    /// A new step of the player.
    pub fn make(&mut self, isle: &mut Isle, edits: Vec<Edit>, rules: &Rules) -> Result<(), No> {
        let step = self.carry_out(isle, edits, rules)?;
        self.future.clear();
        self.past.push(step);
        if self.past.len() > STEPS {
            self.past.remove(0);
        }
        Ok(())
    }

    /// Takes the last step back, or makes one again that was taken back.
    /// Returns the first edit that this took, `None` if there is no such step.
    pub fn turn(&mut self, isle: &mut Isle, again: bool, rules: &Rules) -> Option<Result<Edit, No>> {
        let step = if again { self.future.pop() } else { self.past.pop() }?;
        let step = match self.carry_out(isle, step.into_iter().rev().map(|c| c.undo), rules) {
            Ok(step) => step,
            Err(why) => return Some(Err(why)),
        };
        let first = step[0].done.clone();
        if again { &mut self.past } else { &mut self.future }.push(step);
        Some(Ok(first))
    }

    /// The next edit for the server, unless it had very many just now.
    pub fn next_to_send(&mut self, now: f64) -> Option<Edit> {
        self.budget = (self.budget + (now - self.counted).max(0.0) / 1000.0 * PER_SEC).min(BURST);
        self.counted = now;
        let next = self.waiting.iter_mut().find(|w| !w.sent)?;
        if self.budget < 1.0 {
            return None;
        }
        self.budget -= 1.0;
        next.sent = true;
        Some(next.edit.clone())
    }

    /// All that was not sent yet.
    pub fn rest(&mut self) -> Vec<Edit> {
        let rest = self.waiting.iter_mut().filter(|w| !w.sent);
        rest.map(|w| {
            w.sent = true;
            w.edit.clone()
        })
        .collect()
    }

    /// The server has answered the oldest edit: it was done like this, or not
    /// at all. `isle` is what the server had before. Returns the old and the
    /// new numbers of things that were put down with others than planned.
    pub fn answered(&mut self, isle: &Isle, done: Option<&Edit>) -> Vec<(u16, u16)> {
        let Some(old) = self.waiting.pop_front_if(|w| w.sent) else { return Vec::new() };
        let of_it = |step: &Step| step.iter().any(|c| c.number == old.number);
        let step = self.past.iter_mut().chain(&mut self.future).find(|s| of_it(s));
        if let Some(step) = step {
            match done.and_then(|d| Some((d, isle.undo_of(d)?))) {
                Some((done, undo)) => {
                    if let Some(change) = step.iter_mut().find(|c| c.number == old.number) {
                        (change.done, change.undo) = (done.clone(), undo);
                    }
                }
                None => step.retain(|c| c.number != old.number),
            }
        }
        self.drop_empty_steps();
        let renamed = done.map_or_else(Vec::new, |done| renamed(&old.edit, done));
        renamed.iter().for_each(|(old, new)| self.rename(*old, *new));
        renamed
    }

    fn rename(&mut self, old: u16, new: u16) {
        let steps = self.past.iter_mut().chain(&mut self.future).flatten();
        let edits = steps.flat_map(|c| [&mut c.done, &mut c.undo]);
        // What was sent already means another thing to the server.
        for edit in edits.chain(self.waiting.iter_mut().filter(|w| !w.sent).map(|w| &mut w.edit)) {
            rename_in(edit, old, new);
        }
    }

    /// How many edits the server has not been sent yet.
    pub fn unsent(&self) -> usize {
        self.waiting.iter().filter(|w| !w.sent).count()
    }

    fn drop_empty_steps(&mut self) {
        self.past.retain(|s| !s.is_empty());
        self.future.retain(|s| !s.is_empty());
    }

    /// The isle as it will be once the server has heard everything.
    pub fn plan(&self, real: &Isle) -> Isle {
        let mut isle = real.clone();
        self.waiting.iter().for_each(|w| isle.follow(&w.edit));
        isle
    }

    /// The connection was lost, and with it what had no answer.
    pub fn lose_waiting(&mut self) {
        let lost: Vec<u32> = self.waiting.drain(..).map(|w| w.number).collect();
        for step in self.past.iter_mut().chain(&mut self.future) {
            step.retain(|c| !lost.contains(&c.number));
        }
        self.drop_empty_steps();
    }

    /// How many edits there were so far.
    pub fn count(&self) -> u32 {
        self.count
    }
}
