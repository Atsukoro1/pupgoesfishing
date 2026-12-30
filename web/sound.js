// Music and sounds, all made here from oscillators and noise. Nothing is
// recorded and nothing loops: the tune is written while it plays, from the
// time of day and the place where the pup stands. Everybody at the lake hears
// the same phrase at the same moment, because it follows the clock.

import { saved } from "./dom.js";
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
  const music = gain(1, master);
  const nature = gain(1, master);
  const effects = gain(1, master);
  const voices = gain(1, master);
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

  const send = (dry, wet) => {
    const node = gain(dry, music);
    node.connect(gain(wet / Math.max(dry, 0.01), room));
    return node;
  };
  const pads = filter("lowpass", 900, send(0.7, 0.6));
  const kalimba = send(0.85, 0.3);
  const bells = send(0.4, 0.85);
  const lead = filter("lowpass", 1500, send(0.6, 0.5));
  const low = filter("lowpass", 420, send(0.9, 0.05));
  const drums = send(0.8, 0.12);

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

  /** Endless noise through a filter whose strength wanders. */
  function air(type, frequency, q, swing, every) {
    const level = gain(0, nature);
    const wave = gain(0.7, level);
    const shape = filter(type, frequency, wave, q);
    const node = ctx.createBufferSource();
    node.buffer = hiss;
    node.loop = true;
    node.connect(shape);
    node.start();
    const slow = ctx.createOscillator();
    slow.frequency.value = 1 / every;
    slow.connect(gain(0.3, wave.gain));
    slow.connect(gain(swing, shape.frequency));
    slow.start();
    return level;
  }
  const waves = air("lowpass", 420, 0.4, 130, 7.3);
  const wind = air("bandpass", 520, 2.2, 210, 11.7);
  const rain = air("bandpass", 3400, 0.35, 300, 5.1);

  /** Small sounds of the next second. */
  function scatter(at, mood) {
    const often = (times) => Math.random() < times;
    const later = () => at + Math.random();
    if (mood.raining) {
      // The rain rises, and so does its sound.
      for (let k = 0; k < 7; k++) {
        const f = 700 + Math.random() * 1300;
        tone(later(), f, { level: 0.008 + Math.random() * 0.012, decay: 0.09, slide: f * 1.7, to: nature });
      }
    }
    for (let k = 0; k < mood.fire * 9; k++) {
      const env = gain(0.07 + Math.random() * 0.24 * mood.fire, filter("bandpass", 900 + Math.random() * 2600, nature, 1.4));
      noise(later(), 0.004 + Math.random() * 0.016, env);
    }
    if (mood.night && mood.warm > 0.4 && !mood.raining && often(0.4)) {
      const [t, f] = [later(), 3900 + Math.random() * 500];
      for (let k = 0; k < 5; k++) tone(t + k * 0.055, f, { level: 0.005, decay: 0.035, to: nature });
    }
    if (mood.warm < 0.4 && often(0.12)) {
      // Ice sings now and then.
      const f = hertz([74, 77, 81, 86][Math.floor(Math.random() * 4)]);
      tone(later(), f * 1.5, { level: 0.02, attack: 0.3, decay: 1.6, slide: f, to: bells });
    }
    if (mood.whale > 0.05 && often(0.22)) {
      const f = 120 + Math.random() * 70;
      const up = Math.random() < 0.5;
      const t = later();
      for (const [times, part] of [[1, 1], [2.01, 0.3], [3.02, 0.1]]) {
        tone(t, f * times, { level: 0.13 * part * mood.whale, attack: 1.1, decay: 2.8, slide: f * times * (up ? 1.55 : 0.68), to: bells });
      }
    }
  }

  function setAir(mood) {
    const now = ctx.currentTime;
    waves.gain.setTargetAtTime(0.22, now, 1.5);
    wind.gain.setTargetAtTime(0.02 + (1 - mood.warm) * 0.16, now, 2);
    rain.gain.setTargetAtTime(mood.raining ? 0.11 : 0, now, 2.5);
  }

  // --- what the pup does -----------------------------------------------------

  const ring = gain(1, effects);
  ring.connect(roomFx);
  const chime = (at, notes, gap, level, decay = 0.7) => notes.forEach((note, k) => {
    tone(at + k * gap, hertz(note), { level, decay, to: ring });
    tone(at + k * gap, hertz(note) * 3, { level: level * 0.12, decay: decay * 0.3, to: ring });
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
  function swish(t, level, low, high, long) {
    const env = gain(0, effects);
    env.gain.setValueAtTime(0, t);
    env.gain.linearRampToValueAtTime(level, t + long * 0.4);
    env.gain.exponentialRampToValueAtTime(0.0001, t + long);
    const air = filter("bandpass", low, env, 1.2);
    air.frequency.setValueAtTime(low, t);
    air.frequency.exponentialRampToValueAtTime(high, t + long);
    noise(t, long, air);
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
    bite(t) { splash(t, 0.18, 1000); chime(t + 0.03, [77, 84], 0.1, 0.13, 0.4); chime(t + 0.42, [77, 84], 0.1, 0.1, 0.4); },
    reel(t) { for (let k = 0; k < 4; k++) chime(t + k * 0.05, [65 + k * 2], 0, 0.05, 0.08); },
    hit: (t) => chime(t, [81], 0, 0.12, 0.25),
    miss: (t) => tone(t, 190, { type: "triangle", level: 0.14, decay: 0.22, slide: 120, to: effects }),
    catch(t) { splash(t, 0.16, 1100); chime(t + 0.08, [65, 69, 72, 77], 0.085, 0.11); },
    rare(t) { splash(t, 0.2, 1100); chime(t + 0.08, [65, 69, 72, 76, 79, 84, 89], 0.1, 0.11, 1.5); },
    chat: (t) => chime(t, [84], 0, 0.08, 0.12),
    tick: (t) => knock(t, 0.03, 2.1),
    press: (t) => knock(t, 0.12, 1.25),
    lower(t) { swish(t, 0.03, 300, 900, 0.22); knock(t + 0.2, 0.17, 0.55); knock(t + 0.27, 0.07, 0.7); },
    raise(t) { swish(t, 0.03, 800, 260, 0.2); knock(t, 0.08, 0.8); },
    page: (t) => swish(t, 0.06, 1800, 4200, 0.16),
    put(t) { tone(t, 150, { type: "triangle", level: 0.16, decay: 0.12, slide: 90, to: effects }); chime(t + 0.05, [72, 79], 0.07, 0.06, 0.3); },
    piece: (t) => knock(t, 0.2),
    dice(t) { for (let k = 0; k < 7; k++) knock(t + 0.09 * k + Math.random() * 0.04, 0.16 - k * 0.012, 1.3 + Math.random() * 0.7); },
    kick(t) { tone(t, 230, { level: 0.2, decay: 0.16, slide: 95, to: effects }); knock(t, 0.06, 0.6); },
    tape(t) { knock(t, 0.14, 0.7); knock(t + 0.12, 0.1, 0.9); },
    gameover(t) { knock(t, 0.18); chime(t + 0.15, [72, 76, 79, 84], 0.11, 0.1, 0.9); },
  };

  const kit = { ctx, gain, filter, noise, tone, pulse };
  return {
    ctx, music, nature, effects, voices, boombox, side, box,
    writeBar, scatter, setAir, sounds, tapes: tapes(kit), say: mouth({ ...kit, out: voices }),
  };
}

// --- playing it ---------------------------------------------------------------

const levels = { on: true, music: 0.6, nature: 0.6, effects: 0.7, voices: 0.7, ...saved.get("sound") };
let band = null;
let mood = { night: false, dusk: false, raining: false, warm: 1, fire: 0, whale: 0 };
let nextBar = 0;
let nextSecond = 0;
/** The nearest boombox: its tape, how loud it is and on which side. */
let near = { tape: -1, loud: 0, pan: 0 };
let deck = null;

const apply = () => {
  if (!band) return;
  const set = (node, name, part, slowly) => {
    // Ears hear steps of loudness, not of voltage.
    const level = levels.on ? levels[name] ** 2 * 2 * part : 0;
    band[node].gain.setTargetAtTime(level, band.ctx.currentTime, slowly);
  };
  // The music of the lake steps back for a boombox.
  set("music", "music", 1 - near.loud * 0.94, 0.3);
  set("boombox", "music", near.loud ** 1.4, 0.15);
  set("nature", "nature", 1, 0.08);
  set("effects", "effects", 1, 0.08);
  set("voices", "voices", 1, 0.08);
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
      band.writeBar(nextBar, now + nextBar * BAR - clock, mood);
      nextBar++;
    }
  }
  playTape(now, clock);
  if (levels.on && levels.nature > 0) {
    nextSecond = Math.max(nextSecond, now);
    while (nextSecond < now + 2) band.scatter(nextSecond++, mood);
  }
  band.setAir(mood);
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

export function setMood(next) { mood = { ...mood, ...next }; }

export function play(name) {
  if (band?.ctx.state === "running" && levels.on) band.sounds[name]?.(band.ctx.currentTime + 0.01);
}

/** Speaks what `plan` of voice.js made of a message. Returns a function that
 * stops it, or nothing when voices cannot be heard now. */
export function say(spoken, voice, where) {
  if (band?.ctx.state === "running" && levels.on && levels.voices > 0) return band.say(spoken, voice, where);
}

/** Browsers allow sound only after a click or a key. */
export function unlock() {
  if (!band) {
    band = orchestra(new AudioContext({ latencyHint: "balanced" }));
    apply();
    setInterval(compose, 700);
  }
  if (band.ctx.state === "suspended") band.ctx.resume();
}
