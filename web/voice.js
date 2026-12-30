// How pups talk. Nobody says real words: every vowel of a message becomes a
// short tone with the colour and the height of that vowel, consonants click,
// hiss and hum, and the letters appear in the bubble at the same pace.

/** Steps above the pup's own pitch, and the two resonances that make a vowel. */
const VOWELS = {
  a: [0, 850, 1350],
  e: [2, 560, 1950],
  i: [5, 330, 2500],
  o: [-2, 520, 900],
  u: [-4, 350, 760],
};
/** Vowels of other alphabets; accents are taken off before. */
const ALSO = { y: "i", а: "a", я: "a", е: "e", э: "e", ё: "o", о: "o", у: "u", ю: "u", ы: "i", и: "i", α: "a", ε: "e", η: "i", ι: "i", ο: "o", υ: "i", ω: "o" };
const CLICKS = "ptkbdgqcпткбдг";
const HISSES = "szfhxcšžчшщсзфх";
/** They carry a tone themselves, as in "brr" and "hmm". */
const HUMS = "rlmnвлмнр";
const LONGEST = 7;

const plain = (letter) => letter.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

function vowelOf(letter) {
  const c = plain(letter);
  if (VOWELS[c]) return c;
  if (ALSO[c]) return ALSO[c];
  // Digits and signs of scripts without letters are syllables of their own.
  if (/\p{N}|\p{Lo}/u.test(letter)) return "aeiou"[letter.codePointAt(0) % 5];
  return /\p{Extended_Pictographic}/u.test(letter) ? "i" : "";
}

function onsetOf(letter) {
  const c = plain(letter);
  if (CLICKS.includes(c)) return "click";
  if (HISSES.includes(c)) return "hiss";
  return /\p{L}/u.test(c) ? "hum" : "";
}

/**
 * Plans how a message is spoken, in seconds: `times` says when each letter
 * appears, `notes` what is heard, `long` how long it takes.
 */
export function plan(text, [, , speed]) {
  const letters = [...text];
  let step = 0.105 - speed * 0.00075;
  step = Math.min(step, LONGEST / letters.length);
  const [times, notes] = [[], []];
  let at = 0;
  let from = 0;
  // Consonants since the last vowel, and whether the word has had a vowel.
  let onset = "";
  let sounded = false;
  let lastHum = null;

  const add = (vowel, note = {}) => {
    notes.push({ at, vowel, onset, up: 0, loud: 1, long: step * 1.7, ...note });
    onset = "";
    sounded = true;
  };
  const endWord = () => {
    if (!sounded && lastHum) notes.push({ ...lastHum, at: lastHum.at });
    [onset, sounded, lastHum] = ["", false, null];
  };
  const endSentence = (mark) => {
    const mine = notes.slice(from);
    from = notes.length;
    if (!mine.length) return;
    if (mark === "?") mine.slice(-3).forEach((n, k, all) => { n.up += (k + 1) * (6 / all.length); });
    else if (mark === "!") mine.forEach((n) => { n.up += 2; n.loud *= 1.3; });
    else mine.slice(-2).forEach((n, k) => { n.up -= k + 1; });
    mine.at(-1).long *= 1.7;
  };

  letters.forEach((letter, k) => {
    times.push(at);
    const vowel = vowelOf(letter);
    if (vowel) {
      const same = notes.at(-1);
      if (same && same.vowel === vowel && k && plain(letters[k - 1]) === plain(letter)) {
        // "sooo" is one long tone.
        same.long = Math.min(same.long + step, 1.2);
      } else {
        // Accents that lengthen, as in Czech.
        const drawn = /[áéíóúůý]/i.test(letter) ? step * 2.6 : step * 1.7;
        const shout = letter !== letter.toLowerCase() && /\p{Lu}{2}/u.test(letters.slice(Math.max(0, k - 1), k + 2).join(""));
        add(vowel, shout ? { long: drawn, up: 3, loud: 1.4 } : { long: drawn });
      }
    } else if (onsetOf(letter)) {
      onset = onsetOf(letter);
      if (HUMS.includes(plain(letter)) && !sounded) {
        lastHum ??= { at, vowel: "u", onset: "", up: 0, loud: 0.8, long: 0 };
        lastHum.long += step * 2;
      }
    } else {
      endWord();
      if (".!?…".includes(letter)) {
        if (!".!?…".includes(letters[k + 1] ?? "")) {
          endSentence(letter);
          at += step * 4;
        }
      } else if (",;:-".includes(letter)) at += step * 2;
    }
    at += step;
  });
  endWord();
  endSentence("");
  notes.sort((a, b) => a.at - b.at);
  return { times, notes, long: at };
}

/**
 * What sings and how it is shaped, in the order of `KINDS` in voice.rs. The
 * levels were measured, so that all kinds are equally loud.
 */
const KINDS = [
  { name: "soft", waves: [["triangle", 1, 0.8], ["sine", 0.5, 0.5]], formants: 0.8, body: 0.6, attack: 0.014, level: 0.38 },
  { name: "chirpy", waves: [["pulse", 1, 0.5]], formants: 0.55, body: 0.45, attack: 0.004, level: 1.1, short: 0.75 },
  { name: "airy", waves: [["sine", 1, 0.9], ["sine", 2, 0.12]], formants: 0.3, body: 0.8, breath: 0.5, attack: 0.03, level: 0.33 },
  { name: "gruff", waves: [["sawtooth", 0.5, 0.6], ["square", 0.25, 0.3]], formants: 1, body: 0.25, growl: 27, attack: 0.012, level: 0.95, lower: 3 },
  { name: "kazoo", waves: [["sawtooth", 1, 0.5], ["sawtooth", 1.006, 0.4]], formants: 1.3, body: 0.12, attack: 0.01, level: 0.6, sway: 0.25 },
  { name: "squeaky", waves: [["sine", 1, 0.8], ["triangle", 2, 0.16]], formants: 0.25, body: 0.8, attack: 0.008, level: 0.35, squeak: 1.32, lower: -5 },
];

/** Notes of the lake's music, so that talking pups are in tune with it. */
function tuned(note) {
  const low = Math.floor(note);
  const inKey = (n) => [0, 2, 4, 5, 7, 9, 10].includes((((n - 5) % 12) + 12) % 12);
  return [low, low + 1, low - 1, low + 2].find(inKey);
}

/** A mouth for one audio context: returns `say`, which returns `stop`. */
export function mouth({ ctx, gain, filter, noise, pulse, out }) {
  const hertz = (note) => 440 * 2 ** ((note - 69) / 12);

  function syllable(note, kind, [, pitch, , melody], start, to) {
    const { vowel, onset, up, loud } = note;
    // High voices are heard better, so they speak more quietly.
    const level = loud * kind.level * 1.45 ** ((50 - pitch) / 50);
    const [steps, first, second] = VOWELS[vowel];
    const base = 48 + pitch * 0.34 - (kind.lower ?? 0);
    const f = hertz(tuned(base + (steps + up) * (melody / 50)));
    // Small pups have small mouths.
    const size = 0.95 + pitch / 260;
    const long = Math.max(0.05, note.long * (kind.short ?? 1));
    const at = start + (onset ? 0.012 : 0);
    const end = at + long;

    const env = gain(0);
    env.gain.setValueAtTime(0, at);
    env.gain.linearRampToValueAtTime(level, at + kind.attack);
    env.gain.setTargetAtTime(level * 0.6, at + kind.attack, long * 0.4);
    env.gain.setTargetAtTime(0, end - 0.02, 0.014);
    for (const [frequency, part] of [[first * size, 1], [second * size, 0.6]]) {
      env.connect(filter("bandpass", frequency, gain(kind.formants * part * 1.6, to), 4));
    }
    env.connect(filter("lowpass", 1700, gain(kind.body, to)));

    const sources = kind.waves.map(([type, times, level]) => {
      const osc = ctx.createOscillator();
      if (type === "pulse") osc.setPeriodicWave(pulse); else osc.type = type;
      const tune = f * times;
      osc.frequency.setValueAtTime(tune * (kind.squeak ? 0.86 : 0.94), at);
      osc.frequency.exponentialRampToValueAtTime(tune * (kind.squeak ?? 1), at + Math.min(0.05, long * 0.5));
      if (kind.squeak) osc.frequency.exponentialRampToValueAtTime(tune * 0.96, end);
      osc.connect(gain(level, env));
      return osc;
    });
    if (kind.growl || kind.sway) {
      const shake = ctx.createOscillator();
      shake.frequency.value = kind.growl ?? 6.5;
      if (kind.growl) {
        const depth = gain(level * 0.35, env.gain);
        // It must not go on when the note is over.
        depth.gain.setTargetAtTime(0, end - 0.03, 0.01);
        shake.connect(depth);
      }
      for (const osc of kind.sway ? sources : []) shake.connect(gain(f * 0.012, osc.frequency));
      sources.push(shake);
    }
    for (const osc of sources) {
      osc.start(at);
      osc.stop(end + 0.1);
    }
    if (kind.breath) noise(at, long, filter("bandpass", f * 3, gain(kind.breath * loud, env), 1.4));

    // The consonant before it.
    if (onset === "click" || onset === "hiss") {
      const burst = gain(0, to);
      const lasts = onset === "click" ? 0.014 : 0.045;
      burst.gain.setValueAtTime((onset === "click" ? 0.3 : 0.12) * loud, start);
      burst.gain.exponentialRampToValueAtTime(0.0001, start + lasts);
      noise(start, lasts, filter(onset === "click" ? "bandpass" : "highpass", onset === "click" ? 1500 * size : 4200, burst, 0.8));
    }
  }

  return function say({ notes, long }, voice, { level = 1, pan = 0 } = {}) {
    const kind = KINDS[voice[0]] ?? KINDS[0];
    const mine = gain(level * 0.5, out);
    const side = ctx.createStereoPanner();
    side.pan.value = pan;
    side.connect(mine);
    const start = ctx.currentTime + 0.03;
    for (const note of notes) syllable(note, kind, voice, start + note.at, side);
    setTimeout(() => mine.disconnect(), (long + 1) * 1000);
    return () => mine.gain.setTargetAtTime(0, ctx.currentTime, 0.02);
  };
}
