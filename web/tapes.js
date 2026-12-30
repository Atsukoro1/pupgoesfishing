// The four tapes of the boombox. Like the music of the lake they are written
// while they play and follow the clock, so everybody near a boombox hears the
// same bar at the same moment.

const hertz = (note) => 440 * 2 ** ((note - 69) / 12);

/** The same numbers for the same seed. */
function dice(seed) {
  let s = Math.imul(seed ^ 0x51ed270b, 0x85ebca6b) >>> 0;
  return () => {
    s = (Math.imul(s ^ (s >>> 15), 0x2c1b3c6d) + 0x6d2b79f5) >>> 0;
    return ((s ^ (s >>> 13)) >>> 0) / 2 ** 32;
  };
}

const MAJOR = [0, 2, 4, 5, 7, 9, 11];
const MINOR = [0, 2, 3, 5, 7, 8, 10];
const degree = (scale, root, n) => root + scale[((n % 7) + 7) % 7] + 12 * Math.floor(n / 7);

/** The nearest note of a chord, for the notes a tune rests on. */
function settle(note, chord) {
  const all = chord.flatMap((c) => [c - 12, c, c + 12, c + 24]);
  return all.reduce((a, b) => (Math.abs(b - note) < Math.abs(a - note) ? b : a));
}

/**
 * A tune of eight bars in the form A A' B A. `rhythms` are the places of its
 * notes in a bar with their lengths, `chordAt` the chord of a bar.
 */
function tune({ seed, bar, rhythms, scale, root, chordAt, start = 2 }) {
  const part = [0, 0, 1, 0][Math.floor(bar / 2) % 4];
  const half = bar % 2;
  const roll = dice(seed * 31 + part * 7 + half);
  const rhythm = rhythms[Math.floor(roll() * rhythms.length)];
  let at = start + (part ? 3 : 0) + Math.floor(roll() * 3) - half;
  // The second A ends differently, to lead on.
  const turn = bar % 8 === 3 ? 1 : 0;
  return rhythm.map(([when, long], k) => {
    at += [-1, 1, 1, 2, -2, -1][Math.floor(roll() * 6)] + (k === rhythm.length - 1 ? turn : 0);
    at = Math.max(-2, Math.min(9, at));
    const note = degree(scale, root, at);
    return [when, long, k === 0 || long >= 2 ? settle(note, chordAt) : note];
  });
}

export function tapes({ ctx, gain, filter, noise, tone, pulse }) {
  const hat = (to, at, level, long = 0.04, high = 7000) => {
    const env = gain(0, to);
    env.gain.setValueAtTime(level, at);
    env.gain.exponentialRampToValueAtTime(0.0001, at + long);
    noise(at, long + 0.01, filter("highpass", high, env));
  };
  const kick = (to, at, level) => tone(at, 125, { level, attack: 0.003, decay: 0.2, slide: 46, to });
  const snare = (to, at, level, long = 0.13) => {
    hat(to, at, level, long, 1700);
    tone(at, 210, { type: "triangle", level: level * 0.8, decay: 0.09, slide: 150, to });
  };
  /** Two reeds a little apart, held for as long as the note. */
  const reed = (to, at, note, long, level, type = "sawtooth", spread = 7, soft = 1800) => {
    const env = gain(0, filter("lowpass", soft, to));
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + 0.03);
    env.gain.setValueAtTime(level, at + Math.max(0.04, long - 0.05));
    env.gain.linearRampToValueAtTime(0, at + long + 0.05);
    for (const cents of [-spread, spread]) {
      const osc = ctx.createOscillator();
      osc.type = type;
      osc.frequency.value = hertz(note);
      osc.detune.value = cents;
      osc.connect(env);
      osc.start(at);
      osc.stop(at + long + 0.08);
    }
  };
  /** An electric piano: a sine with a short bright strike. */
  const keys = (to, at, note, long, level) => {
    tone(at, hertz(note), { level, attack: 0.006, decay: long, to });
    tone(at, hertz(note) * 2, { level: level * 0.25, attack: 0.004, decay: long * 0.5, to });
    tone(at, hertz(note) * 7, { level: level * 0.06, attack: 0.002, decay: 0.12, to });
  };

  return [
    // Puddle jumper: a small game console on a sunny day, in C.
    {
      beat: 60 / 140, beats: 4, level: 1.3,
      write(bar, at, to) {
        const { beat } = this;
        const seed = Math.floor(bar / 8);
        const songs = [[[48, 52, 55], [45, 48, 52], [41, 45, 48], [43, 47, 50]], [[41, 45, 48], [43, 47, 50], [40, 43, 47], [45, 48, 52]]];
        const chord = songs[Math.floor(dice(Math.floor(bar / 16))() * 2)][bar % 4].map((n) => n + 12);
        const lead = tune({
          seed, bar: bar % 8, scale: MAJOR, root: 72, chordAt: chord,
          rhythms: [[[0, 1], [1, 1], [2, 2], [4, 1], [5, 1], [6, 2]], [[0, 2], [2, 1], [3, 2], [5, 1], [6, 2]], [[0, 1], [1, 2], [3, 1], [4, 3]]],
        });
        for (const [when, long, note] of lead) {
          tone(at + when * beat / 2, hertz(note), { type: pulse, level: 0.075, attack: 0.004, decay: long * beat / 2 + 0.06, to });
          tone(at + when * beat / 2 + beat * 0.75, hertz(note), { type: pulse, level: 0.018, attack: 0.004, decay: long * beat / 2, to });
        }
        for (let k = 0; k < 8; k++) {
          const when = at + k * beat / 2;
          tone(when, hertz(chord[0] - 12 + (k % 2 ? 12 : 0)), { type: "triangle", level: 0.16, attack: 0.003, decay: beat * 0.42, to });
          tone(when + beat / 4, hertz(chord[k % 3] + 12), { type: pulse, level: 0.02, attack: 0.002, decay: 0.09, to });
          hat(to, when, k % 2 ? 0.035 : 0.018, 0.03);
        }
        kick(to, at, 0.3);
        kick(to, at + beat * 2.5, 0.22);
        snare(to, at + beat, 0.09, 0.09);
        snare(to, at + beat * 3, 0.09, 0.09);
        if (bar % 8 === 7) for (let k = 0; k < 4; k++) snare(to, at + beat * (3 + k / 4), 0.04 + k * 0.02, 0.05);
      },
    },
    // Night drive: long roads and neon, in A minor.
    {
      beat: 60 / 96, beats: 4, level: 1.6,
      write(bar, at, to) {
        const { beat } = this;
        const roots = [[45, 41, 48, 43], [45, 48, 43, 41]][Math.floor(bar / 16) % 2];
        const root = roots[Math.floor(bar / 2) % 4];
        const minor = root === 45;
        const chord = [root + 12, root + (minor ? 15 : 16), root + 19, root + 24];
        for (let k = 0; k < 8; k++) {
          tone(at + k * beat / 2 + 0.012, hertz(root - (k % 4 === 3 ? 0 : 12)), { type: "sawtooth", level: 0.075, attack: 0.006, decay: beat * 0.4, to: filter("lowpass", 520, to) });
        }
        if (bar % 2 === 0) for (const n of chord.slice(0, 3)) reed(to, at, n + 12, beat * 7.6, 0.014, "sawtooth", 11, 1100);
        for (let k = 0; k < 16; k++) {
          const n = chord[[0, 1, 2, 3, 2, 1, 3, 2][k % 8]] + 12;
          tone(at + k * beat / 4, hertz(n), { type: pulse, level: k % 4 ? 0.016 : 0.026, attack: 0.003, decay: beat * 0.24, to });
        }
        if (Math.floor(bar / 8) % 2) {
          const lead = tune({
            seed: Math.floor(bar / 8) + 90, bar: bar % 8, scale: MINOR, root: 69, chordAt: chord,
            rhythms: [[[0, 3], [3, 1], [4, 4]], [[0, 2], [2, 2], [4, 1], [5, 3]], [[2, 2], [4, 4]]],
          });
          for (const [when, long, note] of lead) reed(to, at + when * beat / 2, note, long * beat / 2, 0.028, "square", 5, 2400);
        }
        for (const b of [0, 1, 2, 3]) kick(to, at + b * beat, 0.27);
        for (const b of [1, 3]) snare(to, at + b * beat, 0.1, 0.24);
        for (let k = 0; k < 8; k++) hat(to, at + k * beat / 2, k % 2 ? 0.03 : 0.012, k % 2 ? 0.08 : 0.03);
      },
    },
    // Porch waltz: an accordion that has seen better days, in G.
    {
      beat: 60 / 126, beats: 3, level: 1.8,
      write(bar, at, to) {
        const { beat } = this;
        const chords = [[43, 47, 50], [43, 47, 50], [48, 52, 55], [50, 54, 57], [43, 47, 50], [40, 43, 47], [45, 48, 52], [50, 54, 57]];
        const chord = chords[bar % 8].map((n) => n + 12);
        tone(at, hertz(chord[bar % 2 ? 2 : 0] - 12), { type: "triangle", level: 0.2, attack: 0.008, decay: beat * 1.1, to });
        for (const b of [1, 2]) {
          for (const n of chord) reed(to, at + b * beat, n, beat * 0.34, 0.017, "sawtooth", 6, 1300);
          hat(to, at + b * beat, 0.012, 0.05, 5000);
        }
        const lead = tune({
          seed: Math.floor(bar / 16) + 40, bar: bar % 8, scale: MAJOR, root: 67, chordAt: chord, start: 3,
          rhythms: [[[0, 2], [2, 1], [3, 1], [4, 2]], [[0, 3], [3, 1], [4, 1], [5, 1]], [[0, 4], [4, 2]], [[0, 1], [1, 1], [2, 2], [4, 2]]],
        });
        const rests = Math.floor(bar / 8) % 3 === 2;
        for (const [when, long, note] of lead) {
          if (rests) keys(to, at + when * beat / 2, note + 12, beat * 0.8, 0.05);
          else reed(to, at + when * beat / 2, note, long * beat / 2 * 0.94, 0.034, "sawtooth", 9, 2600);
        }
      },
    },
    // Rainy window: slow keys, dust on the record, in E flat.
    {
      beat: 60 / 76, beats: 4, level: 1.6,
      write(bar, at, to) {
        const { beat } = this;
        const chords = [[44, 56, 60, 63, 67], [43, 58, 62, 65, 67], [41, 56, 60, 63, 67], [46, 56, 60, 62, 65]];
        const [low, ...chord] = chords[bar % 4];
        // Every second eighth comes late.
        const late = (k) => at + k * beat / 2 + (k % 2) * beat * 0.12;
        chord.forEach((n, k) => {
          keys(to, late(0) + k * 0.014, n, beat * 2.6, 0.045);
          if (bar % 2) keys(to, late(5) + k * 0.01, n, beat * 1.2, 0.028);
        });
        tone(late(0), hertz(low - 12), { level: 0.2, attack: 0.012, decay: beat * 1.5, to });
        tone(late(5), hertz(low - 12 + (bar % 2 ? 7 : 0)), { level: 0.14, attack: 0.012, decay: beat, to });
        const roll = dice(Math.floor(bar / 8) * 3 + 1);
        if (roll() < 0.75) {
          const lead = tune({
            seed: Math.floor(bar / 8) + 7, bar: bar % 8, scale: MAJOR, root: 75, chordAt: chord,
            rhythms: [[[1, 1], [2, 1], [3, 3]], [[0, 2], [3, 1], [4, 3]], [[5, 1], [6, 2]]],
          });
          for (const [when, long, note] of lead) keys(to, late(when), note, beat * (0.5 + long * 0.3), 0.04);
        }
        kick(to, late(0), 0.26);
        kick(to, late(bar % 2 ? 3 : 5), 0.18);
        for (const b of [2, 6]) snare(to, late(b) + 0.012, 0.06, 0.1);
        for (let k = 0; k < 8; k++) hat(to, late(k), k % 2 ? 0.011 : 0.018, 0.03);
        for (let k = 0; k < 14; k++) hat(to, at + Math.random() * beat * 4, 0.008 + Math.random() * 0.022, 0.004, 2500);
      },
    },
  ];
}
