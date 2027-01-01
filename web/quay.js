// The song of the harbour: a slow waltz for the hour when the lanterns are lit.
// It is written while it plays, like the tapes, and follows the clock, so that
// everybody on the quay hears the same bar.

const hertz = (note) => 440 * 2 ** ((note - 69) / 12);

export const BEAT = 60 / 78;
export const BAR = BEAT * 3;

// Bass and the three notes above it, one chord to a bar. All of it is in the key
// of the other songs, in which pups talk.
const FIRST = [
  [38, 57, 60, 65], [46, 58, 62, 65], [41, 57, 60, 65], [36, 55, 60, 64],
  [38, 57, 60, 65], [46, 58, 62, 69], [43, 58, 62, 65], [36, 58, 60, 64],
];
const HOME = [...FIRST.slice(0, 6), [36, 58, 62, 67], [41, 57, 60, 65]];
const AWAY = [
  [46, 58, 62, 65], [48, 55, 60, 64], [45, 55, 60, 64], [38, 57, 60, 65],
  [43, 58, 62, 65], [36, 58, 60, 64], [41, 57, 60, 64], [45, 57, 61, 64],
];

// The melody of every bar: beat, length and note.
const FIRST_SONG = [
  [[0, 2, 69], [2, 1, 72]], [[0, 2, 74], [2, 1, 72]], [[0, 2, 69], [2, 1, 67]], [[0, 3, 67]],
  [[0, 1, 65], [1, 1, 67], [2, 1, 69]], [[0, 2, 74], [2, 1, 77]], [[0, 1.5, 74], [1.5, 0.5, 72], [2, 1, 70]], [[0, 3, 72]],
];
const HOME_SONG = [
  ...FIRST_SONG.slice(0, 6),
  [[0, 1.5, 74], [1.5, 0.5, 72], [2, 1, 67]], [[0, 3, 65]],
];
const AWAY_SONG = [
  [[0, 1.5, 74], [1.5, 0.5, 77], [2, 1, 74]], [[0, 2, 76], [2, 1, 72]],
  [[0, 1.5, 72], [1.5, 0.5, 76], [2, 1, 72]], [[0, 2, 74], [2, 1, 69]],
  [[0, 1, 70], [1, 1, 74], [2, 1, 77]], [[0, 1.5, 76], [1.5, 0.5, 74], [2, 1, 72]],
  [[0, 2, 72], [2, 1, 69]], [[0, 3, 69]],
];
/** Eight bars each. In the last two nobody sings, and a music box goes on. */
const PARTS = [
  [FIRST, FIRST_SONG], [HOME, HOME_SONG], [AWAY, AWAY_SONG], [HOME, HOME_SONG], [FIRST, null], [HOME, null],
];

/** The same numbers for the same bar. */
function dice(seed) {
  let s = Math.imul(seed ^ 0x2f6e2b1, 0x85ebca6b) >>> 0;
  return () => {
    s = (Math.imul(s ^ (s >>> 15), 0x2c1b3c6d) + 0x6d2b79f5) >>> 0;
    return ((s ^ (s >>> 13)) >>> 0) / 2 ** 32;
  };
}

/** `ways` are the dry and the wet way out. */
export function quay({ ctx, gain, filter, tone }, ways) {
  const send = (dry, wet) => {
    const node = gain(1);
    node.connect(gain(dry, ways[0]));
    node.connect(gain(wet, ways[1]));
    return node;
  };
  const reeds = filter("lowpass", 1150, send(0.7, 0.5));
  const strings = send(0.8, 0.4);
  const box = send(0.45, 0.8);
  const voice = filter("lowpass", 2200, send(0.7, 0.7));
  const low = filter("lowpass", 380, send(0.9, 0.08));

  /** Two reeds that are a little apart, and breathe. */
  function breathe(at, note, long, level) {
    const env = gain(0, reeds);
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + long * 0.4);
    env.gain.linearRampToValueAtTime(level * 0.55, at + long * 0.85);
    env.gain.linearRampToValueAtTime(0, at + long * 1.2);
    for (const [type, off, part] of [["triangle", -6, 1], ["triangle", 7, 1], ["sawtooth", 1, 0.2]]) {
      const osc = ctx.createOscillator();
      osc.type = type;
      osc.frequency.value = hertz(note);
      osc.detune.value = off;
      osc.connect(gain(part, env));
      osc.start(at);
      osc.stop(at + long * 1.25);
    }
  }

  /** A small flute of clay. */
  function sing(at, note, long, level) {
    const env = gain(0, voice);
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + 0.07);
    env.gain.setTargetAtTime(level * 0.7, at + 0.1, long * 0.5);
    env.gain.setTargetAtTime(0, at + long * 0.92, 0.09);
    const sway = ctx.createOscillator();
    sway.frequency.value = 4.6;
    const depth = gain(0);
    depth.gain.setValueAtTime(0, at + 0.3);
    depth.gain.linearRampToValueAtTime(11, at + 1);
    sway.connect(depth);
    for (const [times, part] of [[1, 1], [2, 0.16], [3, 0.07]]) {
      const osc = ctx.createOscillator();
      osc.frequency.value = hertz(note) * times;
      depth.connect(osc.detune);
      osc.connect(gain(part, env));
      osc.start(at);
      osc.stop(at + long + 0.7);
    }
    sway.start(at);
    sway.stop(at + long + 0.7);
  }

  function pluck(at, note, level) {
    const f = hertz(note);
    tone(at, f, { level, decay: 1.1, to: strings });
    tone(at, f * 2.01, { level: level * 0.25, decay: 0.45, to: strings });
  }

  function chime(at, note, level) {
    const f = hertz(note);
    tone(at, f, { level, attack: 0.003, decay: 2.4, to: box });
    tone(at, f * 3.01, { level: level * 0.16, attack: 0.002, decay: 0.8, to: box });
    tone(at, f * 5.4, { level: level * 0.05, attack: 0.002, decay: 0.2, to: box });
  }

  /** Writes one bar. `bar` counts from the beginning of time. */
  return function write(bar, at, { night, raining }) {
    const [chords, song] = PARTS[Math.floor(bar / 8) % PARTS.length];
    const [root, ...notes] = chords[bar % 8];
    const calm = night || raining;
    const roll = dice(bar);
    const late = () => roll() * 0.014;

    tone(at, hertz(root), { level: 0.17, attack: 0.02, decay: BEAT * 2.4, to: low });
    tone(at, hertz(root), { type: "triangle", level: 0.07, attack: 0.02, decay: BEAT * 1.6, to: low });
    for (const note of notes) breathe(at, note, BAR, 0.03);
    // One, and a soft two and three.
    for (const beat of calm ? [1] : [1, 2]) {
      notes.forEach((note, k) => pluck(at + beat * BEAT + k * 0.018 + late(), note + (beat === 2 && k === 0 ? 12 : 0), beat === 1 ? 0.03 : 0.022));
    }
    if (song) {
      for (const [beat, long, note] of song[bar % 8]) {
        const when = at + beat * BEAT + late();
        // At night only the music box is awake.
        if (calm) chime(when, note + 12, 0.055);
        else sing(when, note, long * BEAT, 0.075);
      }
      return;
    }
    const steps = calm ? [0, 2, 4] : [0, 1, 2, 3, 4];
    const rising = [...notes, notes[0] + 12, notes[1] + 12];
    for (const step of steps) {
      if (step && roll() < 0.3) continue;
      chime(at + step * BEAT / 2 + late(), rising[step] + 12, 0.034 + roll() * 0.014);
    }
  };
}
