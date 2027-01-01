// Everything the traders of the harbour say. Change, add and take away as you
// like: nothing else has to know.
//
// `voice` is [kind, pitch, speed, melody] as in the options: the kinds are Soft,
// Chirpy, Airy, Gruff, Kazoo and Squeaky from 0 to 5, the others go to 100.
//
// `wares` is what the player answers to see what there is, and `chat` what
// makes the trader talk. What it says then stands under the moment it is for:
//
//   any      always
//   first    only on the first visit
//   dawn, day, dusk, night, rain
//   hat, glasses, scarf, clothes      while the pup wears one, called {hat} ...
//   bare     while it wears no clothes
//   rod      while it has a rod that was paid for, called {rod}
//   last     {last} is the fish it caught last
//   rare     {rare} is the rarest fish in its book, if that is a rare one
//   early    while its book is still empty
//   many     with four or more pups in the shop
//
// {pup} is its name. A line should fit into about 70 letters, so that the bubble
// stays small, and it never talks anybody into buying something.
//
// `hello` greets whoever comes in, `asked` is for a pup that steps up to the
// counter, and `bought` for one that has found something. In the tea house it is
// `poured`, or `full` while there is no cushion left.

/** By the number of the shop in the world. */
export const TRADERS = [
  {
    // A hedgehog who sews with her own needles.
    name: "Mrs Thistle", place: "the tailor's", voice: [0, 66, 46, 62],
    wares: "Show me your hats", chat: ["How are you?", "Any news?", "What are you sewing?"],
    hello: {
      any: ["Oh, {pup}! Come in, and mind the pins.", "{pup}! Let me look at you. Lovely.", "Hello, {pup}. I just put the kettle on."],
      first: ["You must be {pup}! I am Mrs Thistle. Come in."],
      night: ["Still awake, {pup}? So am I."],
      rain: ["In out of the rain, {pup}! Shake yourself by the door."],
    },
    asked: ["Yes, dear?", "What is it, dear?", "I am all ears. And needles."],
    says: {
      any: [
        "I sew with my own needles. They always grow back.",
        "I knitted a sock for the Sleeper once. It took nine winters.",
        "Old Reed has worn one jumper for thirty years. I mend it in secret.",
        "I love a hug. A slow one, please. From the front.",
        "The whale of stars has a loose seam near its tail. I have seen it.",
        "Tinker borrowed my buttons. Now all his robots have buttons.",
        "Every good pocket has a crumb in it. I put the first one in myself.",
      ],
      first: ["Stay as long as you like. The warm spot is by the lamp."],
      dawn: ["Morning light is the best light for matching blues."],
      dusk: ["At dusk every colour turns a little purple. I allow it."],
      night: ["Night is for hems. So quiet, one can hear the thread."],
      rain: ["Rain on the roof, thread in the needle. What more is there?"],
      hat: ["Ah, the {hat}. It sits just as I dreamt it."],
      glasses: ["With the {glasses} you look as if you knew a secret."],
      scarf: ["The {scarf}! Now nothing can happen to your neck."],
      clothes: ["Oh, the {clothes}. I sang all the time while I sewed."],
      bare: ["Only fur today? It is the best coat there is. No seams!"],
      last: ["You smell a little of {last}. In a nice way."],
      rare: ["A {rare}! Tell me its colours again, slowly."],
      many: ["So many of you! Mind your tails, dears, and my pins."],
    },
    bought: ["Oh, it suits you! Turn around once for me.", "There. As if it had always been yours.", "I shall miss it. But look at you!"],
  },
  {
    // An old otter who has been everywhere and is glad to be back.
    name: "Old Reed", place: "the rod maker's", voice: [3, 20, 34, 38],
    wares: "Show me your rods", chat: ["How are you?", "Tell me a story", "What bites today?"],
    hello: {
      any: ["Ahoy, {pup}. Wipe your paws. Or don't.", "Well, well. {pup}! The fish were asking for you.", "{pup}. Good. I was talking to the lamp again."],
      first: ["A new face! Old Reed, at your service. And you are {pup}."],
      night: ["Night shift, {pup}? The big ones are up as well."],
      rain: ["Good fishing weather, {pup}. Nobody believes me."],
    },
    asked: ["Hm?", "Aye?", "I am listening. So is the lamp."],
    says: {
      any: [
        "I once waited four days for one fish. We are friends now.",
        "The whale of stars? I cast a line at it once. It waved.",
        "Never wake the Sleeper. I did. He said good night. That was all.",
        "A rod is a stick that listens. That is the whole trade.",
        "Moss told me a joke last spring. He is nearly at the end.",
        "My jumper mends itself. Thirty years! I have no explanation.",
        "Lost my hat at sea in my youth. A cod wears it now. Suits him.",
      ],
      first: ["Lean on anything you like. If it falls, it was old."],
      dawn: ["Dawn. The lake is still yawning. Best hour there is."],
      day: ["Midday fish are lazy. So am I. We respect each other."],
      dusk: ["When the lanterns go on, the shy ones come up to look."],
      night: ["At night I hear the lake breathe. Or it is the Sleeper."],
      rain: ["Rain is only the lake coming to visit."],
      hat: ["The {hat}, eh? Keep a paw on it when the wind turns."],
      rod: ["The {rod}! Oil it with patience. Or with oil."],
      last: ["A {last}, I hear? Nice fish. Good manners."],
      rare: ["You had the {rare}? Sit down. No. I have to sit down."],
      early: ["No fish yet? The first one is only being polite. Wait."],
      many: ["Quite a crew in here. Who steers?"],
    },
    bought: ["Good choice. It likes you already, I can tell.", "Take care of it, and it will tell you things.", "Ha! Go and show it some water."],
  },
  {
    // A raccoon with too many ideas and a drawer for each.
    name: "Tinker", place: "the toy shop", voice: [5, 62, 74, 72],
    wares: "Show me your toys", chat: ["How are you?", "What are you making?", "Is that ticking?"],
    hello: {
      any: ["{pup}! Perfect! Hold this. No, that. Thank you!", "Hi {pup}! Do not step on the small one!", "{pup}! You came on the best day. They all are."],
      first: ["A new friend! I am Tinker! You are {pup}! This is great!"],
      night: ["{pup}! Shh. The bears are asleep. Hi!"],
      rain: ["{pup}! You are wet! I have a machine for that! Somewhere!"],
    },
    asked: ["Yes yes yes?", "What? What is it?", "Ask me! Ask me anything!"],
    says: {
      any: [
        "I built a clock that only shows teatime. Maple has three.",
        "One of these toys is not a toy. I forgot which. Good luck!",
        "I wash everything before I use it. Twice. I am a raccoon.",
        "Mrs Thistle wants her buttons back. My robots say no.",
        "I wound up a mouse in spring. It is still somewhere in here.",
        "I asked the Sleeper to test a pillow. Best test ever. Still going!",
        "If the whale of stars had a key on its back, I would wind it.",
      ],
      first: ["You may touch everything! That is what it is for!"],
      dawn: ["Did I sleep? I had an idea instead. It is round!"],
      day: ["Lunch! I knew I forgot something. Yesterday's, too."],
      dusk: ["Now the lights come on! I love this bit. Every day!"],
      night: ["At night the trains run by themselves. I only watch."],
      rain: ["Listen! The roof plays drums. I want to join in."],
      hat: ["The {hat}! Does it do anything? Would you like it to?"],
      glasses: ["Ooh, the {glasses}! Do I look taller through those?"],
      last: ["A {last}! Does it squeak? Did you try?"],
      rare: ["You caught the {rare}?! I must build one. Bigger. With wheels."],
      many: ["So many players! Somebody be red, somebody be blue!"],
    },
    bought: ["Yes! That one! It has waited for you all week!", "Play it loudly! Or quietly! Just play it!", "It laughed when you picked it up. I heard it!"],
  },
  {
    // A tortoise who grows things and is in no hurry.
    name: "Mr Moss", place: "home and garden", voice: [3, 36, 12, 24],
    wares: "Show me around", chat: ["How are you?", "What is growing?", "Any advice?"],
    hello: {
      any: ["Ah... {pup}. I saw you coming. Since Tuesday.", "{pup}... good. Come in. Slowly.", "Hello... {pup}. The ferns say hello as well."],
      first: ["New... and called {pup}. I am Moss. There is no hurry here."],
      night: ["{pup}... so late. The moonflowers will be pleased."],
      rain: ["{pup}... you are well watered. Good. Good."],
    },
    asked: ["Mm... yes?", "Take your time... I do.", "I am listening... slowly."],
    says: {
      any: [
        "I planted a tree once. It is now older than my patience.",
        "Talk to your plants. Listen as well. That is the harder part.",
        "Reed wants the end of my joke. He must wait for the summer.",
        "I walked around the Sleeper once. It took me two birthdays.",
        "I also carry my house with me. Very little room for guests.",
        "The whale of stars passes... and my pumpkins all look up.",
        "Everything grows. Even Tinker. I have measured.",
      ],
      first: ["Sit by the ferns. They like new voices."],
      dawn: ["Dew on the leaves... I shall be up by noon."],
      day: ["A sunny spot... and I am in it. A full day's work."],
      dusk: ["The daisies are closing. I always wish each one good night."],
      night: ["At night one can hear the moss grow. It hums a little."],
      rain: ["Rain... the whole garden is having soup."],
      hat: ["The {hat}... if you water it, something may come of it."],
      clothes: ["The {clothes}... I have worn the same shell since I was small."],
      bare: ["Nothing but fur... very good. Lets the sun in."],
      last: ["A {last}... they swim so fast. What for, I wonder."],
      rare: ["The {rare}... my grandfather spoke of it. He is still speaking."],
      many: ["Such a crowd... like tulips. Only louder."],
    },
    bought: ["A good home for it... I can feel it.", "Give it light... and a name.", "It will look fine there. Even finer in ten years."],
  },
  {
    // A red panda who keeps the kettle warm for everybody.
    name: "Maple", place: "the tea house", voice: [2, 74, 40, 68],
    wares: "A cup of tea, please", chat: ["How are you?", "What smells so good?", "Who was here today?"],
    hello: {
      any: ["{pup}, there you are. The kettle heard you first.", "Come in, {pup}. Choose a cushion, any cushion.", "Oh, {pup}. I kept the warm corner free."],
      first: ["Welcome, {pup}. I am Maple. Here, tea is free, and so is time."],
      night: ["{pup}... the night is long. Sit down for a while."],
      rain: ["{pup}, dear, you are dripping. Come near the stove."],
    },
    asked: ["Yes, love?", "What would be nice now?", "I am listening."],
    says: {
      any: [
        "The secret of good tea is that somebody made it for you.",
        "My tail is warmer than any blanket. I checked them all.",
        "Tinker drinks his tea cold. He forgets it in a drawer.",
        "Mrs Thistle reads the tea leaves. They mostly say: more tea.",
        "I take a cup to the Sleeper every evening. In the morning it is empty.",
        "When the whale of stars passes, all my cups ring very softly.",
        "Mr Moss ordered a cup in March. I shall bring it when he is ready.",
      ],
      first: ["Nobody has to do anything in here. That is the idea."],
      dawn: ["The first cup of the day belongs to the birds. Then me."],
      day: ["Steam, sun, and nobody in a hurry. I am very well."],
      dusk: ["I light the lanterns now. Then the evening knows where to go."],
      night: ["Night tea has chamomile, honey, and one small star."],
      rain: ["I collect the rain from the roof. It tastes of clouds."],
      hat: ["Ah, the {hat}. Steam will make it softer. Most things, really."],
      glasses: ["Your {glasses}... Oh. Steam. Give it a moment."],
      scarf: ["The {scarf}, and tea. Now you are warm on both sides."],
      last: ["A {last} today? Then you have earned a quiet hour."],
      rare: ["You met the {rare}? Sit. Tell it from the beginning."],
      many: ["A full house. I like it when the cups talk to each other."],
    },
    poured: ["Careful, it is still hot.", "Here you are. Blow first, then wish.", "For you. It has a little honey in it."],
    full: ["Every cushion is taken. Somebody will stretch soon."],
  },
];
