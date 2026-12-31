/** Every picture in CopyLoot, drawn as rows of palette letters. `.` is empty, `c` takes the colour asked for. */

export const PALETTE: Record<string, string> = {
  k: '#14142b', // ink
  n: '#262955',
  s: '#8b96d6',
  f: '#d5def8', // fog
  w: '#f4f7ff',
  b: '#7fa2ff',
  p: '#8d6be0',
  g: '#74e3bc', // mint
  G: '#2f9c7e',
  r: '#ff8577', // coral
  R: '#b8434a',
  y: '#ffd36b', // butter
  o: '#d98b3a',
  O: '#9c5a2c',
};

const chestBody = `
kkkkkkkkkkkkkkkk
kooooykkkkyooook
kooooykyykyooook
kooooyokkoyooook
kOOOOyOOOOyOOOOk
kOOOOyOOOOyOOOOk
kkkkkkkkkkkkkkkk`;

export const SPRITES = {
  text: `
.kkkkkkkk...
.kwwwwwwkk..
.kwwwwwwkfk.
.kwssswwkkkk
.kwwwwwwwwwk
.kwsssssswwk
.kwwwwwwwwwk
.kwsssssswwk
.kwwwwwwwwwk
.kwssssswwwk
.kwwwwwwwwwk
.kkkkkkkkkkk`,
  link: `
......kkkkk.
.....kbbbbbk
.....kbkkkbk
..kkkkkk.kbk
.kbbbbbkkkbk
.kbkkkbkbbbk
.kbk.kkkkkk.
.kbkkkbk....
.kbbbbbk....
..kkkkk.....`,
  code: `
kkkkkkkkkkkk
kppppppppppk
kpypgppppppk
kkkkkkkkkkkk
knnnnnnnnnnk
kngnnnnnnnnk
knngnnnnnnnk
knnngnnnnnnk
knngnnnnnnnk
kngnngggnnnk
knnnnnnnnnnk
kkkkkkkkkkkk`,
  image: `
kkkkkkkkkkkk
kwwwwwwwwwwk
kwbbbbbbbbwk
kwbbbbbyybwk
kwbbbbbyybwk
kwbbgbbbbbwk
kwbgggbbgbwk
kwggggggggwk
kwGGGGGGGGwk
kwwwwwwwwwwk
kwwwwwwwwwwk
kkkkkkkkkkkk`,
  color: `
.....kk.....
....kcck....
....kcck....
...kcccck...
..kcccccck..
..kcwcccck..
.kccwccccck.
.kccwccccck.
.kcccwcccck.
..kcccccck..
..kkcccckk..
....kkkk....`,
  pin: `
..kkkk..
.kcccck.
..kcck..
..kcck..
.kcccck.
kkkkkkkk
...kk...
...kk...`,
  trash: `
..cccc..
cccccccc
........
.cccccc.
.c.cc.c.
.c.cc.c.
.c.cc.c.
.cccccc.`,
  glass: `
..cccc....
.c....c...
c......c..
c......c..
c......c..
.c....c...
..cccc.c..
.......cc.
........cc`,
  close: `
cc....cc
ccc..ccc
.cccccc.
..cccc..
..cccc..
.cccccc.
ccc..ccc
cc....cc`,
  pause: `
cc..cc
cc..cc
cc..cc
cc..cc
cc..cc
cc..cc`,
  chest: `
...kkkkkkkkkk...
..kooyooooyook..
.koooyooooyoook.
kooooyooooyooook
kOOOOyOOOOyOOOOk${chestBody}`,
  chestOpen: `
...kkkkkkkkkk...
..kooyooooyook..
.koooyooooyoook.
.kOOOyOOOOyOOOk.
.kkkkkkkkkkkkkk.
.knnynnyynnynnk.
.kyywyygyywyryk.${chestBody}`,
} as const;

export type SpriteName = keyof typeof SPRITES;

export function rowsOf(name: SpriteName): string[] {
  return SPRITES[name].trim().split('\n');
}
