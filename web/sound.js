// Music and sounds. The warm and the cold island have a recorded song each, and
// the harbour has the one in quay.js. Until a recorded one is loaded, a tune is
// written here while it plays, from the time of day and the place where the pup
// stands. Everything else is made from oscillators and noise. Everybody at the
// lake hears the same at the same moment, because all of it follows the clock.

import { saved } from "./dom.js";
import * as harbour from "./quay.js";
import { tapes } from "./tapes.js";
import { mouth } from "./voice.js";

const BEAT = 60 / 66;
const BAR = BEAT * 4;
/** Four bars share a set of chords. */
const PHRASE = BAR * 4;

const hertz = (note) => 440 * 2 ** ((note - 69) / 12);

/** Notes of the F major scale around `degree` 0, which is the F at 65. */
const scale = (degree) => 65 + [0, 2, 4, 5, 7, 9, 11][((degree % 7) + 7) % 7] + 12 * Math.floor(degree / 7);

// Bass note and the notes above it, one chord to a bar.
const CHORDS = {
  warm: [
    [[41, 57, 60, 64, 67], [38, 57, 60, 64, 65], [46, 57, 60, 62, 65], [36, 55, 58, 62, 65]],
    [[46, 57, 60, 62, 65], [45, 55, 60, 64, 67], [43, 58, 62, 65, 69], [36, 58, 62, 64, 69]],
    [[38, 57, 60, 64, 65], [43, 58, 62, 65, 69], [41, 57, 60, 64, 67], [46, 57, 62, 65, 69]],
  ],
  cold: [
    [[38, 57, 62, 64, 69], [46, 57, 62, 64, 69], [43, 58, 62, 65, 69], [45, 57, 62, 64, 67]],
    [[46, 58, 64, 65, 69], [38, 57, 64, 65, 69], [41, 57, 60, 64, 71], [43, 58, 62, 69, 70]],
  ],
};

// Where the notes of a two-bar melody fall, in half beats, and how long they last.
const RHYTHMS = [
  [[0, 3], [3, 1], [4, 2], [6, 4], [11, 1], [12, 4]],
  [[1, 1], [2, 2], [4, 3], [7, 1], [8, 6]],
  [[0, 2], [2, 2], [5, 1], [6, 5], [12, 2], [14, 2]],
  [[2, 2], [4, 1], [5, 3], [8, 2], [10, 5]],
];
const SHAPES = [[0, 1, 2, 4, 3, 2], [4, 3, 2, 1, 2, 0], [0, 2, 4, 5, 4, 2], [2, 4, 1, 2, 0, 1]];

/** The same numbers for the same seed, so that everybody hears one tune. */
function dice(seed) {
  let s = Math.imul(seed ^ 0x9e3779b9, 0x85ebca6b) >>> 0;
  return () => {
    s = (Math.imul(s ^ (s >>> 15), 0x2c1b3c6d) + 0x6d2b79f5) >>> 0;
    return ((s ^ (s >>> 13)) >>> 0) / 2 ** 32;
  };
}

/** Everything that makes sound in one audio context. */
export function orchestra(ctx) {
  const gain = (value, to) => {
    const node = ctx.createGain();
    node.gain.value = value;
    if (to) node.connect(to);
    return node;
  };
  const filter = (type, frequency, to, q = 0.7) => {
    const node = ctx.createBiquadFilter();
    node.type = type;
    node.frequency.value = frequency;
    node.Q.value = q;
    node.connect(to);
    return node;
  };

  const limit = ctx.createDynamicsCompressor();
  limit.threshold.value = -14;
  limit.ratio.value = 4;
  limit.connect(ctx.destination);
  const master = gain(1, limit);
  // Inside a house the music and the weather come through its walls.
  const walls = filter("lowpass", 20_000, master);
  const music = gain(1, walls);
  const nature = gain(1, walls);
  const effects = gain(1, master);
  const voices = gain(1, master);
  const songs = { warm: gain(0, walls), cold: gain(0, walls) };
  // A boombox has small speakers: little bass and a nose. It gets quieter and
  // moves to one side when the pup walks away from it.
  const boombox = gain(0, master);
  const side = ctx.createStereoPanner();
  side.connect(boombox);
  const nose = filter("peaking", 1900, side, 0.8);
  nose.gain.value = 5;
  const box = filter("highpass", 95, nose);

  // A large soft room: noise that dies away.
  const room = ctx.createConvolver();
  const tail = ctx.createBuffer(2, ctx.sampleRate * 3.4, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const data = tail.getChannelData(c);
    let soft = 0;
    for (let n = 0; n < data.length; n++) {
      const t = n / data.length;
      soft += (Math.random() * 2 - 1 - soft) * (0.5 - 0.42 * t);
      data[n] = soft * (1 - t) ** 3.2;
    }
  }
  room.buffer = tail;
  room.connect(gain(0.5, music));
  const roomFx = gain(0.35, room);

  const hiss = ctx.createBuffer(1, ctx.sampleRate * 6, ctx.sampleRate);
  const white = hiss.getChannelData(0);
  for (let n = 0; n < white.length; n++) white[n] = Math.random() * 2 - 1;

  function noise(at, long, to) {
    const node = ctx.createBufferSource();
    node.buffer = hiss;
    node.connect(to);
    node.start(at, Math.random() * 4, long);
    return node;
  }

  /** One oscillator that rises in `attack` and falls silent in `decay`. */
  function tone(at, frequency, { type = "sine", level = 0.1, attack = 0.005, decay = 1, to, slide }) {
    const osc = ctx.createOscillator();
    if (typeof type === "string") osc.type = type; else osc.setPeriodicWave(type);
    osc.frequency.setValueAtTime(frequency, at);
    if (slide) osc.frequency.exponentialRampToValueAtTime(slide, at + attack + decay * 0.7);
    const env = gain(0, to);
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + attack);
    env.gain.exponentialRampToValueAtTime(0.0001, at + attack + decay);
    osc.connect(env);
    osc.start(at);
    osc.stop(at + attack + decay + 0.05);
    return osc;
  }

  const send = (dry, wet, [close, far] = [music, room]) => {
    const node = gain(dry, close);
    node.connect(gain(wet / Math.max(dry, 0.01), far));
    return node;
  };
  // What `writeBar` plays, which makes way for the songs.
  const tune = [gain(1, music), gain(1, room)];
  // The song of the harbour, which takes the place of both.
  const quay = [gain(0, music), gain(0, room)];
  const pads = filter("lowpass", 900, send(0.7, 0.6, tune));
  const kalimba = send(0.85, 0.3, tune);
  const bells = send(0.4, 0.85, tune);
  /** The ice, and the star whale from the side where it swims. */
  const calls = send(0.4, 0.85);
  const whale = ctx.createStereoPanner();
  whale.connect(calls);
  /** One note of the whale that slides to another. */
  const sing = (at, f, to, { level, attack, decay }) => {
    for (const [times, part] of [[1, 1], [2.01, 0.3], [3.02, 0.1]]) {
      tone(at, f * times, { level: level * part, attack, decay, slide: to * times, to: whale });
    }
  };
  const lead = filter("lowpass", 1500, send(0.6, 0.5, tune));
  const low = filter("lowpass", 420, send(0.9, 0.05, tune));
  const drums = send(0.8, 0.12, tune);

  // A quarter pulse, the voice of old handhelds.
  const pulse = (() => {
    const [real, imag] = [new Float32Array(18), new Float32Array(18)];
    for (let n = 1; n < 18; n++) real[n] = (2 / (n * Math.PI)) * Math.sin(n * Math.PI * 0.25);
    return ctx.createPeriodicWave(real, imag);
  })();

  const play = {
    pad(at, note, long, level) {
      for (const [type, off, part] of [["triangle", -5, 1], ["triangle", 6, 1], ["sawtooth", 2, 0.22]]) {
        const osc = ctx.createOscillator();
        osc.type = type;
        osc.frequency.value = hertz(note);
        osc.detune.value = off;
        const env = gain(0, pads);
        env.gain.setValueAtTime(0, at);
        env.gain.linearRampToValueAtTime(level * part, at + long * 0.35);
        env.gain.setValueAtTime(level * part, at + long * 0.75);
        env.gain.linearRampToValueAtTime(0, at + long * 1.35);
        osc.connect(env);
        osc.start(at);
        osc.stop(at + long * 1.4);
      }
    },
    kalimba(at, note, level) {
      const f = hertz(note);
      tone(at, f, { level, decay: 1.5, to: kalimba });
      tone(at, f * 2.01, { level: level * 0.22, decay: 0.6, to: kalimba });
      tone(at, f * 5.4, { level: level * 0.07, decay: 0.09, to: kalimba });
    },
    bell(at, note, level) {
      const f = hertz(note);
      tone(at, f, { level, attack: 0.008, decay: 3.6, to: bells });
      tone(at, f * 2.756, { level: level * 0.2, attack: 0.004, decay: 1.5, to: bells });
      tone(at, f * 5.404, { level: level * 0.05, decay: 0.5, to: bells });
    },
    lead(at, note, long, level) {
      const osc = tone(at, hertz(note), { type: pulse, level, attack: 0.03, decay: long + 0.5, to: lead });
      const sway = ctx.createOscillator();
      sway.frequency.value = 5;
      const depth = gain(0, osc.detune);
      depth.gain.setValueAtTime(0, at + 0.25);
      depth.gain.linearRampToValueAtTime(9, at + 0.7);
      sway.connect(depth);
      sway.start(at);
      sway.stop(at + long + 0.6);
    },
    bass(at, note, long, level) {
      tone(at, hertz(note), { level, attack: 0.03, decay: long, to: low });
      tone(at, hertz(note), { type: "triangle", level: level * 0.5, attack: 0.03, decay: long * 0.7, to: low });
    },
    kick(at, level) {
      tone(at, 105, { level, attack: 0.004, decay: 0.24, slide: 44, to: drums });
    },
    brush(at, level, long = 0.07) {
      const env = gain(0, drums);
      env.gain.setValueAtTime(0, at);
      env.gain.linearRampToValueAtTime(level, at + 0.012);
      env.gain.exponentialRampToValueAtTime(0.0001, at + long);
      noise(at, long + 0.02, filter("bandpass", long > 0.1 ? 2100 : 6800, env, 0.8));
    },
  };

  /** Writes one bar of music. `bar` counts from the beginning of time. */
  function writeBar(bar, at, mood) {
    const phrase = Math.floor(bar / 4);
    const [n, part] = [bar - phrase * 4, phrase % 8];
    const pick = dice(phrase);
    const { night, dusk, warm, raining } = mood;
    const cosy = warm > 0.5;
    const list = cosy ? CHORDS.warm : CHORDS.cold;
    const [root, ...notes] = list[Math.floor(pick() * list.length)][n];
    const calm = night || raining;

    for (const note of notes) play.pad(at, note, BAR, cosy ? 0.026 : 0.034);
    pads.frequency.setTargetAtTime(calm ? 650 : cosy ? 1000 : 780, at, 2);
    play.bass(at, root, BEAT * 2.6, 0.17);
    if (cosy && !calm) play.bass(at + BEAT * 2.5, n % 2 ? root + 7 : root, BEAT * 1.2, 0.1);

    // Broken chords, fewer of them at night and in the cold.
    const roll = dice(bar * 7 + 3);
    const steps = calm ? [0, 3, 6] : cosy ? [0, 1, 3, 4, 6, 7] : [0, 3, 5];
    for (const step of steps) {
      if (roll() < 0.22 && step) continue;
      const note = notes[Math.floor(roll() * notes.length)] + (cosy ? 12 : 24);
      // Every second half beat comes a little late.
      const when = at + step * BEAT / 2 + (step % 2) * BEAT * 0.09 + roll() * 0.012;
      if (cosy) play.kalimba(when, note, 0.05 + roll() * 0.025);
      else play.bell(when, note, 0.018 + roll() * 0.012);
    }

    if (cosy && !calm && part % 4 !== 0) {
      const soft = dusk ? 0.6 : 1;
      play.kick(at, 0.26 * soft);
      play.kick(at + BEAT * 2.55, 0.16 * soft);
      for (const beat of [1, 3]) play.brush(at + beat * BEAT, 0.05 * soft, 0.17);
      for (let k = 0; k < 8; k++) {
        play.brush(at + k * BEAT / 2 + (k % 2) * BEAT * 0.09, (k % 2 ? 0.012 : 0.02) * soft);
      }
    }

    // A melody over two bars, then an answer. Every fourth phrase rests.
    if (n % 2 || part % 4 === 0) return;
    const theme = dice(Math.floor(phrase / 4) * 13 + 5);
    const rhythm = RHYTHMS[Math.floor(theme() * RHYTHMS.length)];
    const shape = SHAPES[Math.floor(theme() * SHAPES.length)];
    const start = [0, 2, 4][Math.floor(theme() * 3)] - (n ? 2 : 0);
    rhythm.forEach(([when, long], k) => {
      if (calm && k % 2) return;
      let note = scale(start + shape[k % shape.length]);
      // Long notes settle on the chord below them.
      const chord = list[Math.floor(dice(phrase)() * list.length)][n + (when >= 8 ? 1 : 0)].slice(1);
      if (long > 2) {
        const all = chord.flatMap((c) => [c, c + 12]);
        note = all.reduce((a, b) => (Math.abs(b - note) < Math.abs(a - note) ? b : a));
      }
      const begin = at + when * BEAT / 2 + (when % 2) * BEAT * 0.09;
      if (!cosy) play.bell(begin, note + 12, 0.04);
      else if (calm) play.kalimba(begin, note + 12, 0.07);
      else play.lead(begin, note, long * BEAT / 2, 0.034);
    });
  }

  // --- the air ---------------------------------------------------------------

  /** Small sounds of the next second. */
  function scatter(at, mood) {
    const often = (times) => Math.random() < times;
    const later = () => at + Math.random();
    if (mood.raining) {
      // A quiet patter of round drops.
      for (let k = 0; k < 6; k++) {
        const f = 420 + Math.random() * 480;
        tone(later(), f, { level: 0.004 + Math.random() * 0.007, decay: 0.07, slide: f * 0.7, to: nature });
      }
    }
    if (mood.night && mood.warm > 0.4 && !mood.raining && often(0.4)) {
      const [t, f] = [later(), 3900 + Math.random() * 500];
      for (let k = 0; k < 5; k++) tone(t + k * 0.055, f, { level: 0.005, decay: 0.035, to: nature });
    }
    if (mood.warm < 0.4 && often(0.12)) {
      // Ice sings now and then.
      const f = hertz([74, 77, 81, 86][Math.floor(Math.random() * 4)]);
      tone(later(), f * 1.5, { level: 0.02, attack: 0.3, decay: 1.6, slide: f, to: calls });
    }
    if (mood.harbour > 0.5 && often(0.3)) {
      // Small waves against the stones of the quay.
      const [t, low] = [later(), 420 + Math.random() * 260];
      swish(t, 0.02 + Math.random() * 0.02, low, low * 1.7, 0.5 + Math.random() * 0.4, nature);
    }
    if (mood.whale > 0.05 && often(0.22)) {
      const f = 120 + Math.random() * 70;
      const up = Math.random() < 0.5;
      sing(later(), f, f * (up ? 1.55 : 0.68), { level: 0.13 * mood.whale, attack: 1.1, decay: 2.8 });
    }
  }

  /** The whale answers a catch: a short call, higher for a rarer fish. */
  function answer(at, rarity, near) {
    const f = hertz([53, 57, 60, 65, 69][rarity]);
    sing(at, f, f * 1.5, { level: 0.2 * near, attack: 0.16, decay: 1.1 });
    sing(at + 0.55, f * 1.5, f * 1.33, { level: 0.13 * near, attack: 0.2, decay: 1.5 });
  }

  // --- what the pup does -----------------------------------------------------

  const ring = gain(1, effects);
  ring.connect(roomFx);
  /** What other pups do sounds from their side and more quietly. */
  const across = ctx.createStereoPanner();
  across.connect(ring);
  const there = gain(1, across);
  const chime = (at, notes, gap, level, decay = 0.7, to = ring) => notes.forEach((note, k) => {
    tone(at + k * gap, hertz(note), { level, decay, to });
    tone(at + k * gap, hertz(note) * 3, { level: level * 0.12, decay: decay * 0.3, to });
  });
  const splash = (at, level, pitch) => {
    const env = gain(0, effects);
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + 0.01);
    env.gain.exponentialRampToValueAtTime(0.0001, at + 0.3);
    noise(at, 0.32, filter("bandpass", pitch, env, 0.9));
    tone(at, pitch * 0.32, { level: level * 0.9, decay: 0.14, slide: pitch * 0.75, to: effects });
  };
  /** Wood on wood. */
  const knock = (at, level, high = 1) => {
    tone(at, 620 * high, { type: "triangle", level, attack: 0.001, decay: 0.06, slide: 380 * high, to: ring });
    const env = gain(0, effects);
    env.gain.setValueAtTime(level * 0.6, at);
    env.gain.exponentialRampToValueAtTime(0.0001, at + 0.025);
    noise(at, 0.03, filter("bandpass", 2300 * high, env, 1.2));
  };
  /** Air that something moves through. */
  function swish(t, level, low, high, long, to = effects) {
    const env = gain(0, to);
    env.gain.setValueAtTime(0, t);
    env.gain.linearRampToValueAtTime(level, t + long * 0.4);
    env.gain.exponentialRampToValueAtTime(0.0001, t + long);
    const air = filter("bandpass", low, env, 1.2);
    air.frequency.setValueAtTime(low, t);
    air.frequency.exponentialRampToValueAtTime(high, t + long);
    noise(t, long, air);
  }

  /** Two paws that meet. */
  function clap(t, level) {
    for (const [late, part] of [[0, 1], [0.012, 0.6]]) {
      const env = gain(0, there);
      env.gain.setValueAtTime(level * part, t + late);
      env.gain.exponentialRampToValueAtTime(0.0001, t + late + 0.09);
      noise(t + late, 0.1, filter("bandpass", 1300, env, 0.8));
    }
  }

  /** A way for one sound from a place, which others do not turn louder. */
  function from({ pan, level } = { pan: 0, level: 1 }) {
    const aside = ctx.createStereoPanner();
    aside.pan.value = pan;
    aside.connect(ring);
    return gain(level, aside);
  }

  /** When the last stroke of a brush was heard. */
  let painted = 0;

  /** A roll that gets louder while the fish is only a shadow, see `.reveal` in
   *  style.css, then a run of notes and a long chord. */
  function fanfare(t, run, chord, long) {
    splash(t, 0.2, 1000);
    for (let k = 0; k < 14; k++) tone(t + 0.1 + k * 0.06, 150, { type: "triangle", level: 0.03 + k * 0.008, attack: 0.002, decay: 0.07, slide: 110, to: effects });
    const at = t + 1;
    chime(at, run, 0.075, 0.1, 0.9);
    for (const note of chord) chime(at + run.length * 0.075, [note], 0, 0.06, long);
  }

  const sounds = {
    cast(t) {
      const env = gain(0, effects);
      env.gain.setValueAtTime(0, t);
      env.gain.linearRampToValueAtTime(0.07, t + 0.09);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 0.3);
      const swish = filter("bandpass", 700, env, 1.6);
      swish.frequency.setValueAtTime(600, t);
      swish.frequency.exponentialRampToValueAtTime(2600, t + 0.25);
      noise(t, 0.32, swish);
      splash(t + 0.42, 0.13, 900);
    },
    pull: (t) => splash(t, 0.1, 1300),
    /** Into a boat or out of it, and an oar that dips into the water. */
    board(t) { knock(t, 0.1, 0.6); knock(t + 0.13, 0.06, 0.75); splash(t + 0.16, 0.07, 620); },
    oar(t) { knock(t, 0.012, 0.5); splash(t + 0.05, 0.028 + Math.random() * 0.012, 760 + Math.random() * 260); },
    bite(t) { splash(t, 0.18, 1000); chime(t + 0.03, [77, 84], 0.1, 0.13, 0.4); chime(t + 0.42, [77, 84], 0.1, 0.1, 0.4); },
    // A deeper splash, and a question that is not answered yet.
    rarebite(t) {
      splash(t, 0.26, 700);
      [65, 72, 77, 80, 84].forEach((note, k) => chime(t + 0.03 + k * 0.11, [note, note + 12], 0.04, 0.1, 0.6));
      chime(t + 0.75, [84, 89], 0.1, 0.11, 0.6);
    },
    reel(t) { for (let k = 0; k < 4; k++) chime(t + k * 0.05, [65 + k * 2], 0, 0.05, 0.08); },
    hit: (t) => chime(t, [81], 0, 0.12, 0.25),
    gold: (t) => chime(t, [81, 88], 0.05, 0.12, 0.45),
    // The line runs out, and the float with it.
    breaks(t) {
      swish(t, 0.1, 2400, 500, 0.7);
      for (let k = 0; k < 9; k++) knock(t + k * (0.03 + k * 0.005), 0.07, 1.9 - k * 0.12);
      splash(t + 0.12, 0.18, 900);
      chime(t + 0.5, [77, 72, 65], 0.13, 0.07, 0.6);
    },
    // The float goes under, and something asks from below.
    dive(t) {
      splash(t, 0.2, 800);
      tone(t, 300, { type: "triangle", level: 0.1, decay: 0.45, slide: 110, to: effects });
      chime(t + 0.34, [72, 77, 81], 0.09, 0.1, 0.5);
    },
    deepdive(t) {
      splash(t, 0.28, 500);
      tone(t, 220, { type: "triangle", level: 0.14, decay: 0.6, slide: 65, to: effects });
      [60, 65, 72, 77, 84].forEach((note, k) => chime(t + 0.3 + k * 0.08, [note, note + 12], 0.04, 0.1, 0.7));
    },
    miss: (t) => tone(t, 190, { type: "triangle", level: 0.14, decay: 0.22, slide: 120, to: effects }),
    catch(t) { splash(t, 0.16, 1100); chime(t + 0.08, [65, 69, 72, 77], 0.085, 0.11); },
    rare(t) { splash(t, 0.2, 1100); chime(t + 0.08, [65, 69, 72, 76, 79, 84, 89], 0.1, 0.11, 1.5); },
    epic: (t) => fanfare(t, [65, 69, 72, 77, 81, 84, 89], [65, 72, 77, 81], 1.8),
    legendary: (t) => fanfare(t, [60, 65, 69, 72, 77, 81, 84, 89, 93, 96], [53, 60, 65, 69, 72, 77], 3),
    chat: (t) => chime(t, [84], 0, 0.08, 0.12),
    tick: (t) => knock(t, 0.03, 2.1),
    press: (t) => knock(t, 0.12, 1.25),
    lower(t) { swish(t, 0.03, 300, 900, 0.22); knock(t + 0.2, 0.17, 0.55); knock(t + 0.27, 0.07, 0.7); },
    raise(t) { swish(t, 0.03, 800, 260, 0.2); knock(t, 0.08, 0.8); },
    page: (t) => swish(t, 0.06, 1800, 4200, 0.16),
    // A soft thump of wood. Never the same twice, because it is heard often.
    put(t) {
      const high = 0.9 + Math.random() * 0.25;
      tone(t, 150 * high, { type: "triangle", level: 0.17, decay: 0.13, slide: 85, to: effects });
      knock(t + 0.004, 0.07, 0.5 * high);
    },
    // A small pop.
    take(t) {
      tone(t, 330, { level: 0.16, attack: 0.002, decay: 0.07, slide: 780, to: effects });
      swish(t + 0.03, 0.02, 900, 2600, 0.12);
    },
    // One stroke of a brush. Whoever paints a meadow hears a few of them, not a hundred.
    paint(t) {
      if (t - painted < 0.085) return;
      painted = t;
      const low = 900 + Math.random() * 500;
      swish(t, 0.028, low, low * 1.9, 0.13);
    },
    key(t) { knock(t, 0.05, 2.6); chime(t + 0.04, [84, 88], 0.06, 0.05, 0.35); },
    // A pen that scratches a few words.
    titled(t) { for (let k = 0; k < 6; k++) swish(t + k * 0.13, 0.03, 1900 + (k % 2) * 700, 2600, 0.08); chime(t + 0.85, [81, 86], 0.1, 0.06, 0.6); },
    invited: (t) => chime(t, [72, 79, 84, 88], 0.1, 0.09, 0.8),
    // Up through the clouds.
    travel(t) {
      swish(t, 0.05, 260, 1500, 1.1);
      [65, 69, 72, 76, 79, 84, 88, 91, 96].forEach((note, k) => {
        tone(t + 0.05 + k * 0.085, hertz(note), { level: 0.045, attack: 0.03, decay: 0.9, to: ring });
        tone(t + 0.07 + k * 0.085, hertz(note) * 2.01, { level: 0.012, attack: 0.03, decay: 0.7, to: ring });
      });
    },
    piece: (t) => knock(t, 0.2),
    dice(t) { for (let k = 0; k < 7; k++) knock(t + 0.09 * k + Math.random() * 0.04, 0.16 - k * 0.012, 1.3 + Math.random() * 0.7); },
    kick(t) { tone(t, 230, { level: 0.2, decay: 0.16, slide: 95, to: effects }); knock(t, 0.06, 0.6); },
    // The stick through the air, and the lid of the jar with what comes out.
    throw: (t) => swish(t, 0.07, 500, 1700, 0.24),
    jar(t) { knock(t, 0.12, 1.5); chime(t + 0.1, [84, 89, 93, 96], 0.07, 0.05, 0.6); },
    spark: (t) => chime(t, [89, 96], 0.05, 0.1, 0.5),
    slips: (t) => chime(t, [96, 91, 88], 0.06, 0.045, 0.35),
    sleeps: (t) => chime(t, [77, 81, 84, 89, 93, 89], 0.13, 0.09, 1.4),
    bubble: (t) => tone(t, 520 + Math.random() * 360, { level: 0.05, attack: 0.002, decay: 0.06, slide: 1300, to: effects }),
    // The four mushrooms, from a chord that goes with the music of the lake.
    ...Object.fromEntries([65, 69, 72, 77].map((note, n) => [`note${n}`, (t) => {
      chime(t, [note], 0, 0.15, 0.55);
      tone(t, hertz(note - 12), { type: "triangle", level: 0.07, decay: 0.3, to: effects });
    }])),
    sour: (t) => chime(t, [64, 63, 58], 0.14, 0.09, 0.5),
    asked: (t) => chime(t, [76, 81, 84], 0.09, 0.1, 0.4),
    highfive(t) {
      clap(t, 0.42);
      chime(t + 0.05, [77, 84, 89], 0.06, 0.08, 0.5, there);
    },
    kiss(t) {
      // Lips that part: a squeak up and a small pop.
      tone(t, 620, { level: 0.1, attack: 0.05, decay: 0.12, slide: 1500, to: there });
      tone(t + 0.13, 420, { type: "triangle", level: 0.2, attack: 0.002, decay: 0.06, slide: 900, to: there });
      chime(t + 0.22, [81, 84, 88, 93], 0.09, 0.07, 1, there);
    },
    // The big sleeper: claws in thick fur,
    sleeper_scratch(t) {
      swish(t, 0.1, 900, 1700, 0.11, there);
      swish(t + 0.26, 0.08, 1500, 800, 0.11, there);
    },
    // a voice so low that it is felt more than heard, with a purr in it,
    sleeper_rumble(t) {
      const env = gain(0, there);
      env.gain.setValueAtTime(0, t);
      env.gain.linearRampToValueAtTime(0.3, t + 0.5);
      env.gain.setValueAtTime(0.3, t + 1.3);
      env.gain.exponentialRampToValueAtTime(0.0001, t + 2.3);
      const purr = gain(0.6, env);
      const beat = ctx.createOscillator();
      beat.frequency.value = 17;
      beat.connect(gain(0.4, purr.gain));
      beat.start(t);
      beat.stop(t + 2.4);
      const chest = filter("lowpass", 300, purr, 1.1);
      for (const [high, level] of [[65, 0.5], [87.3, 0.28], [130.8, 0.12]]) {
        tone(t, high * 0.94, { type: "triangle", level, attack: 0.3, decay: 3, slide: high * 1.04, to: chest });
      }
    },
    // a paw as heavy as a door on grass,
    sleeper_thump(t) {
      tone(t, 96, { level: 0.3, attack: 0.004, decay: 0.2, slide: 48, to: there });
      swish(t, 0.05, 420, 180, 0.16, there);
    },
    sleeper_jump(t) {
      splash(t + 0.18, 0.025, 1900);
      splash(t + 0.82, 0.035, 1400);
    },
    // and the moment when it looks.
    sleeper_eye(t) {
      chime(t + 0.3, [53, 60, 65, 69, 76], 0.16, 0.06, 2.8, there);
      chime(t + 1.5, [81, 84], 0.2, 0.025, 1.6, there);
    },
    sleeper_sigh(t) {
      swish(t, 0.07, 240, 620, 0.9, there);
      swish(t + 0.9, 0.1, 620, 170, 1.6, there);
      tone(t + 0.85, 174, { type: "triangle", level: 0.1, attack: 0.15, decay: 1.5, slide: 98, to: there });
    },
    sleeper_glad(t) {
      this.sleeper_sigh(t);
      chime(t + 0.8, [65, 69, 72], 0.2, 0.045, 2.2, there);
    },
    hug(t) {
      swish(t, 0.05, 300, 700, 0.35, there);
      chime(t + 0.1, [65, 69, 72, 76], 0.05, 0.08, 1.8, there);
    },
    boop(t) {
      tone(t, 700, { level: 0.24, attack: 0.002, decay: 0.12, slide: 1150, to: there });
      chime(t + 0.12, [89], 0, 0.05, 0.3, there);
    },
    pat(t) {
      for (let k = 0; k < 6; k++) {
        swish(t + k * 0.34, 0.08, 500, 1100, 0.14, there);
        tone(t + k * 0.34, 190, { level: 0.07, decay: 0.08, slide: 130, to: there });
      }
      chime(t + 0.5, [72, 76, 79], 0.34, 0.05, 0.6, there);
    },
    clip(t) {
      // A clasp that snaps shut, and the tag on the collar.
      tone(t, 1500, { type: "triangle", level: 0.16, attack: 0.001, decay: 0.04, slide: 900, to: there });
      tone(t + 0.07, 2300, { type: "triangle", level: 0.14, attack: 0.001, decay: 0.05, slide: 1700, to: there });
      chime(t + 0.12, [88, 93, 88], 0.07, 0.05, 0.5, there);
    },
    unclip(t) {
      tone(t, 1900, { type: "triangle", level: 0.14, attack: 0.001, decay: 0.05, slide: 1100, to: there });
      chime(t + 0.08, [81, 84], 0.09, 0.05, 0.4, there);
    },
    cage(t) {
      // Down it comes: a thud, and every bar rings.
      tone(t, 130, { type: "triangle", level: 0.34, attack: 0.002, decay: 0.2, slide: 62, to: there });
      for (const [n, f] of [523, 784, 1047, 1571, 2217].entries()) {
        tone(t + n * 0.012, f * 1.01, { type: "triangle", level: 0.05, attack: 0.002, decay: 0.9 - n * 0.12, to: there });
      }
      tone(t + 0.2, 150, { type: "triangle", level: 0.12, attack: 0.002, decay: 0.12, slide: 90, to: there });
    },
    opened(t) {
      swish(t, 0.06, 400, 2200, 0.6, there);
      chime(t, [72, 76, 79, 84, 88], 0.07, 0.06, 0.7, there);
    },
    rattle(t) {
      for (let k = 0; k < 5; k++) tone(t + k * 0.05, [784, 1047, 880, 1175, 932][k], { type: "triangle", level: 0.06, attack: 0.001, decay: 0.16, to: ring });
    },
    dance(t) {
      // Three bars of a jig in the steps of the pups.
      const tune = [77, 81, 84, 81, 82, 86, 89, 86, 84, 81, 77, 79, 77];
      tune.forEach((note, k) => chime(t + k * 0.35 - 0.02, [note, note - 5], 0.175, 0.075, 0.3, there));
      for (let k = 0; k < 13; k++) (k % 2 ? clap(t + k * 0.35, 0.12) : tone(t + k * 0.35, 110, { level: 0.2, decay: 0.16, slide: 55, to: there }));
    },
    // A little bell over the door of a shop, pushed by the door.
    shopbell(t, where) {
      const to = from(where);
      [[0, 88, 1], [0.11, 93, 0.75], [0.25, 88, 0.5], [0.42, 93, 0.25]].forEach(([late, note, part]) => {
        const f = hertz(note);
        for (const [times, loud, long] of [[1, 0.05, 1.1], [2.76, 0.016, 0.5], [5.4, 0.006, 0.18]]) {
          tone(t + late, f * times, { level: loud * part, attack: 0.002, decay: long, to });
        }
      });
    },
    // The large bell of the tower: three strokes, each softer than the last.
    bell(t, where) {
      const to = from(where);
      for (const [n, part] of [1, 0.62, 0.34].entries()) {
        const at = t + n * 1.15;
        for (const [times, loud, long] of [[0.5, 0.1, 5], [1, 0.12, 4], [1.25, 0.045, 3], [1.5, 0.05, 2.6], [2, 0.06, 2], [2.99, 0.02, 1.1], [4.1, 0.01, 0.5]]) {
          tone(at, hertz(53) * times * (1 + n * 0.0006), { level: loud * part, attack: 0.006 + 0.01 / times, decay: long, to });
        }
      }
    },
    tape(t) { knock(t, 0.14, 0.7); knock(t + 0.12, 0.1, 0.9); },
    gameover(t) { knock(t, 0.18); chime(t + 0.15, [72, 76, 79, 84], 0.11, 0.1, 0.9); },
  };

  const kit = { ctx, gain, filter, noise, tone, pulse };
  return {
    ctx, walls, music, nature, effects, voices, boombox, side, box, across, there, songs, tune, quay,
    writeWaltz: harbour.quay(kit, quay),
    writeBar, scatter, answer, whale, sounds, tapes: tapes(kit), say: mouth({ ...kit, out: voices }),
  };
}

// --- playing it ---------------------------------------------------------------

const levels = { on: true, music: 0.6, nature: 0.6, effects: 0.7, voices: 0.7, ...saved.get("sound") };
let band = null;
let mood = { night: false, dusk: false, raining: false, warm: 1, harbour: 0, isle: false, inside: false, whale: 0, side: 0 };
let nextBar = 0;
let nextWaltz = 0;
let nextSecond = 0;
/** The nearest boombox: its tape, how loud it is and on which side. */
let near = { tape: -1, loud: 0, pan: 0 };
let deck = null;

/** 1 while a song plays in the headphones, and the lake is heard only faintly. */
let deaf = 0;

/** The songs of the two sides. A new pass begins every so many seconds, under
 *  the last notes of the one before. */
const SONGS = [
  { side: "warm", url: "music/cozy_demo.mp3", every: 194, level: 0.85 },
  { side: "cold", url: "music/demoamb.mp3", every: 220, level: 1.4 },
].map((song) => ({
  ...song, buffer: null, busy: false,
  /** How loud it is where the pup stands, and when it was heard last. */
  part: 0, left: 0,
  /** What is playing or about to: { begin, node, out }. */
  passes: [],
}));
/** How loud the written tune is, which stands in for songs that are missing. */
let written = 1;
/** How loud the song of the harbour is. */
let waltz = 0;

async function fetchSong(song) {
  song.busy = true;
  try {
    const answer = await fetch(song.url);
    if (!answer.ok) throw new Error(answer.status);
    // A lower rate than usual, because minutes of music take a lot of memory.
    song.buffer = await new OfflineAudioContext(2, 1, 32_000).decodeAudioData(await answer.arrayBuffer());
    song.left = band.ctx.currentTime;
    setMood({});
    compose();
  } catch {
    // The written tune goes on, and the song is tried again later.
    await new Promise((done) => setTimeout(done, 20_000));
  }
  song.busy = false;
}

/** Whether the pup is so far on the other side that a song is not needed soon. */
const isFar = (song) => (song.side === "cold" ? leaning() >= 0.98 : leaning() <= 0.02);

/** At the lake one song turns into the other on the way. An isle is the same
 *  everywhere, so it has only one of them. */
const leaning = () => (mood.isle ? Math.round(mood.warm) : mood.warm);

function endPass({ node, out }, now) {
  out.gain.setTargetAtTime(0, now, 0.2);
  node.stop(now + 1.5);
}

function playSong(song, now, clock) {
  const wanted = song.part > 0 && levels.on && levels.music > 0;
  if (wanted) song.left = now;
  // Passes that lost the clock, as when a phone slept, or that nobody hears.
  const first = now - (clock % song.every);
  const kept = song.passes.filter((p) => now < p.begin + song.buffer.duration
    && (wanted || now - song.left < 6) && [-1, 0, 1].some((n) => Math.abs(p.begin - first - n * song.every) < 1));
  for (const pass of song.passes) if (!kept.includes(pass)) endPass(pass, now);
  song.passes = kept;
  if (!wanted) {
    if (isFar(song) && now - song.left > 180) song.buffer = null;
    return;
  }
  for (const begin of [first, first + song.every]) {
    if (begin > now + 30 || kept.some((p) => Math.abs(p.begin - begin) < 1)) continue;
    const { ctx } = band;
    const [node, out] = [ctx.createBufferSource(), ctx.createGain()];
    node.buffer = song.buffer;
    node.connect(out).connect(band.songs[song.side]);
    if (begin < now) {
      out.gain.setValueAtTime(0, now);
      out.gain.linearRampToValueAtTime(1, now + 0.4);
    }
    node.start(Math.max(begin, now), Math.max(0, now - begin));
    kept.push({ begin, node, out });
  }
}

const apply = () => {
  if (!band) return;
  const set = (node, name, part, slowly) => {
    // Ears hear steps of loudness, not of voltage.
    const level = levels.on ? levels[name] ** 2 * 2 * part : 0;
    node.gain.setTargetAtTime(level, band.ctx.currentTime, slowly);
  };
  band.walls.frequency.setTargetAtTime(mood.inside ? 900 : 20_000, band.ctx.currentTime, 0.15);
  // The music of the lake steps back for a boombox.
  const lake = (1 - deaf) * (1 - near.loud * 0.94) * (mood.inside ? 0.7 : 1);
  set(band.music, "music", lake, 0.3);
  set(band.boombox, "music", (1 - deaf) * near.loud ** 1.4, 0.15);
  for (const song of SONGS) set(band.songs[song.side], "music", lake * song.level * song.part, 0.8);
  for (const { gain } of band.tune) gain.setTargetAtTime(written, band.ctx.currentTime, 0.8);
  for (const { gain } of band.quay) gain.setTargetAtTime(waltz * 0.8, band.ctx.currentTime, 0.8);
  set(band.nature, "nature", (mood.inside ? 0.5 : 1) * (1 - deaf * 0.7), 0.15);
  set(band.effects, "effects", 1, 0.08);
  set(band.voices, "voices", 1, 0.08);
};

function playTape(now, clock) {
  const { ctx } = band;
  if (deck && deck.tape !== near.tape) {
    // What was written ahead must not be heard over the next tape.
    const old = deck.out;
    old.gain.setTargetAtTime(0, now, 0.03);
    setTimeout(() => old.disconnect(), 500);
    deck = null;
  }
  const tape = band.tapes[near.tape];
  if (!tape || !levels.on || levels.music === 0) return;
  if (!deck) {
    deck = { tape: near.tape, out: ctx.createGain(), next: 0 };
    deck.out.gain.value = tape.level;
    deck.out.connect(band.box);
  }
  const bar = tape.beat * tape.beats;
  deck.next = Math.max(deck.next, Math.ceil((clock + 0.05) / bar));
  while (deck.next * bar < clock + bar * 1.2) {
    tape.write(deck.next, now + deck.next * bar - clock, deck.out);
    deck.next++;
  }
}

export function setHeadphones(on) {
  if (deaf === Number(on)) return;
  deaf = Number(on);
  apply();
}

/** Says which boombox is near; `tape` is -1 when there is none. */
export function setBoombox(next) {
  const changed = next.tape !== near.tape;
  near = next;
  if (!band) return;
  band.side.pan.setTargetAtTime(near.pan, band.ctx.currentTime, 0.1);
  apply();
  if (changed) compose();
}

/** Writes ahead by more than a bar, because hidden pages wake up rarely. */
function compose() {
  if (!band || band.ctx.state !== "running") return;
  const { ctx } = band;
  const now = ctx.currentTime;
  const clock = Date.now() / 1000;
  if (levels.on && levels.music > 0) {
    nextBar = Math.max(nextBar, Math.ceil(clock / BAR));
    while (nextBar * BAR < clock + BAR * 1.2) {
      if (written > 0) band.writeBar(nextBar, now + nextBar * BAR - clock, mood);
      nextBar++;
    }
    nextWaltz = Math.max(nextWaltz, Math.ceil(clock / harbour.BAR));
    while (nextWaltz * harbour.BAR < clock + harbour.BAR * 1.2) {
      if (waltz > 0) band.writeWaltz(nextWaltz, now + nextWaltz * harbour.BAR - clock, mood);
      nextWaltz++;
    }
    // From the border on, so that it is there when the pup arrives.
    for (const song of SONGS) if (!isFar(song) && !song.buffer && !song.busy) fetchSong(song);
  }
  for (const song of SONGS) if (song.buffer) playSong(song, now, clock);
  playTape(now, clock);
  if (levels.on && levels.nature > 0) {
    nextSecond = Math.max(nextSecond, now);
    while (nextSecond < now + 2) band.scatter(nextSecond++, mood);
  }
}

export const isOn = () => levels.on;

export function toggle() {
  levels.on = !levels.on;
  saved.set("sound", levels);
  apply();
}

export const volume = (name) => levels[name];

export function setVolume(name, value) {
  levels[name] = value;
  // Whoever moves a slider wants to hear something.
  if (value > 0) levels.on = true;
  saved.set("sound", levels);
  apply();
}

export function setMood(next) {
  const moved = "inside" in next && next.inside !== mood.inside;
  mood = { ...mood, ...next };
  if (moved) apply();
  band?.whale.pan.setTargetAtTime(mood.side * 0.85, band.ctx.currentTime, 0.4);
  // One turns into the other without getting quieter on the way: all of one
  // where the land is blue, all of the other where it is gold.
  const cold = Math.max(0, Math.min(1, (0.6 - leaning()) / 0.35)) * Math.PI / 2;
  // Both make way for the harbour, as far as the pup is on its bridge.
  const quay = mood.harbour * Math.PI / 2;
  const rest = mood.harbour >= 1 ? 0 : Math.cos(quay);
  const share = { warm: cold === Math.PI / 2 ? 0 : Math.cos(cold) * rest, cold: Math.sin(cold) * rest };
  const parts = SONGS.map((song) => (song.buffer ? share[song.side] : 0));
  const missing = Math.hypot(...SONGS.map((song) => (song.buffer ? 0 : share[song.side])));
  const own = Math.sin(quay);
  if (missing === written && own === waltz && parts.every((part, n) => part === SONGS[n].part)) return;
  parts.forEach((part, n) => { SONGS[n].part = part; });
  written = missing;
  waltz = own;
  apply();
}

/** `where` is for what others do and for what rings somewhere: { pan, level }. */
export function play(name, where) {
  if (band?.ctx.state !== "running" || !levels.on) return;
  if (where) [band.across.pan.value, band.there.gain.value] = [where.pan, where.level];
  band.sounds[name]?.(band.ctx.currentTime + 0.01, where);
}

let sung = { until: 0, rarity: 0 };

/** The star whale answers somebody: { rarity, late in seconds, near, side }. */
export function answer({ rarity, late, near, side }) {
  if (band?.ctx.state !== "running" || !levels.on) return;
  setMood({ whale: near, side });
  const at = band.ctx.currentTime + late;
  // It has one voice, also when many land something at once.
  if (at < sung.until && rarity <= sung.rarity) return;
  sung = { until: at + 0.9, rarity };
  band.answer(at, rarity, near);
}

/** Speaks what `plan` of voice.js made of a message. Returns a function that
 * stops it, or nothing when voices cannot be heard now. */
export function say(spoken, voice, where) {
  if (band?.ctx.state === "running" && levels.on && levels.voices > 0) return band.say(spoken, voice, where);
}

/** Browsers allow sound only after a click or a key. */
export function unlock() {
  if (!band) {
    band = orchestra(new AudioContext({ latencyHint: 0.06 }));
    apply();
    setInterval(compose, 700);
  }
  if (band.ctx.state === "suspended") band.ctx.resume();
}
