import { useMemo } from 'react';

export type PixelIconKind =
  | 'sword'
  | 'katana'
  | 'dagger'
  | 'axe'
  | 'mace'
  | 'spear'
  | 'bow'
  | 'quiver'
  | 'staff'
  | 'helmet'
  | 'hood'
  | 'crown'
  | 'chest'
  | 'robe'
  | 'legs'
  | 'shield'
  | 'boots'
  | 'gloves'
  | 'ring'
  | 'amulet'
  | 'relic'
  | 'potion_red'
  | 'potion_blue'
  | 'potion_gold'
  | 'potion_purple'
  | 'food_meat'
  | 'food_bread'
  | 'food_fish'
  | 'food_fruit'
  | 'ore'
  | 'ingot'
  | 'wood'
  | 'herb'
  | 'pickaxe'
  | 'shovel'
  | 'book'
  | 'scroll'
  | 'skill_melee'
  | 'skill_ranged'
  | 'skill_ether'
  | 'skill_heal'
  | 'defend'
  | 'swap'
  | 'flee'
  | 'skull'
  | 'campfire'
  | 'hourglass'
  | 'cog'
  | 'orb'
  | 'chest_box'
  | 'key_crystal';

interface SpriteDef {
  rows: string[];
  palette: Record<string, string>;
}

// 16x16 pixel grids; '.' is transparent.
const SPRITES: Record<PixelIconKind, SpriteDef> = {
  sword: {
    rows: [
      '.............oo.',
      '............oLh.',
      '...........oLMh.',
      '..........oLMho.',
      '.........oLMho..',
      '........oLMho...',
      '.......oLMho....',
      '..oo..oLMho.....',
      '..oGooLMho......',
      '...oGGMho.......',
      '....oGGo........',
      '...oWoGGo.......',
      '..oWDo.oo.......',
      '.oWDo...........',
      '.ooo............',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#e8effa',
      M: '#9fb2cc',
      h: '#6c7e99',
      G: '#d4a64a',
      W: '#85532a',
      D: '#573215',
    },
  },
  katana: {
    rows: [
      '..............oo',
      '.............oLh',
      '............oLMo',
      '...........oLMo.',
      '..........oLMo..',
      '.........oLMo...',
      '........oLMo....',
      '.......oLMo.....',
      '......oLMo......',
      '....ooLMo.......',
      '....oGGo........',
      '...oWDo.........',
      '..oWDo..........',
      '.oWDo...........',
      '.ooo............',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f0f6ff',
      M: '#89a7c7',
      h: '#c7e3ff',
      G: '#e0b354',
      W: '#7d2633',
      D: '#4a121a',
    },
  },
  dagger: {
    rows: [
      '................',
      '...........oo...',
      '..........oLh...',
      '.........oLMh...',
      '........oLMho...',
      '.......oLMho....',
      '....oo.oMho.....',
      '....oGoGho......',
      '.....oGGo.......',
      '....oWoGo.......',
      '...oWDo.........',
      '..oWDo..........',
      '..ooo...........',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#dce6f5',
      M: '#91a4bf',
      h: '#5f708a',
      G: '#c9933b',
      W: '#6e4526',
      D: '#402511',
    },
  },
  axe: {
    rows: [
      '........oooo....',
      '......ooLLLLo...',
      '.....oLLMLLMMo..',
      '....oLMMLooWDo..',
      '....oLMoo.oWDo..',
      '....oMho.oWDo...',
      '.....oo..oWDo...',
      '........oWDo....',
      '.......oWDo.....',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oWDo..........',
      '..ooo...........',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#e5edf7',
      M: '#90a3bd',
      h: '#62738c',
      W: '#8c5a30',
      D: '#543218',
    },
  },
  mace: {
    rows: [
      '.........oo.....',
      '.......ooMMoo...',
      '......oMLLLLMo..',
      '.....oMLMMMMhMo.',
      '.....oMMLMMhhMo.',
      '......oMMhhMho..',
      '.......ooMoo....',
      '.......oWDo.....',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oWDo..........',
      '..oGo...........',
      '..oo............',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#dce4f0',
      M: '#899bb5',
      h: '#55647a',
      W: '#80522b',
      D: '#4c2e14',
      G: '#d4a64a',
    },
  },
  spear: {
    rows: [
      '.............oo.',
      '............oLh.',
      '...........oLMh.',
      '..........oLMho.',
      '.........oGho...',
      '........oWDo....',
      '.......oWDo.....',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oWDo..........',
      '.oWDo...........',
      '.ooo............',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#eef5ff',
      M: '#97abc7',
      h: '#61748f',
      G: '#d4a64a',
      W: '#87562c',
      D: '#4f3014',
    },
  },
  bow: {
    rows: [
      '.....oooo.......',
      '....oWDDWo......',
      '...oWDo..So.....',
      '..oWDo...So.....',
      '.oWDo....So.....',
      '.oWDo....So.....',
      '.oGGo....So.....',
      '.oGGo....So.....',
      '.oWDo....So.....',
      '.oWDo....So.....',
      '..oWDo...So.....',
      '...oWDo..So.....',
      '....oWDDWo......',
      '.....oooo.......',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#a86c36',
      D: '#693f1a',
      G: '#e0b354',
      S: '#d8cfb8',
    },
  },
  quiver: {
    rows: [
      '...oo..oo..oo...',
      '..oRRo.oRRooRRo.',
      '..oSSo.oSSo.SSo.',
      '...ooWDDWWDDWo..',
      '...oWWDDWWDDWo..',
      '...oWWGGGGDDWo..',
      '...oWWDDWWDDWo..',
      '....oWWDDWWDo...',
      '....oWWDDWWDo...',
      '.....oWWDDWo....',
      '.....oWWDDWo....',
      '......oWWDo.....',
      '......oooo......',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      R: '#d94c4c',
      S: '#e2d9c5',
      W: '#8c562c',
      D: '#573216',
      G: '#d4a64a',
    },
  },
  staff: {
    rows: [
      '..........oooo..',
      '.........oCCCCo.',
      '........oCLLCLCo',
      '........oCLCCCLo',
      '.........oCCGGoo',
      '........oGGo....',
      '.......oWDo.....',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oWDo..........',
      '.oWDo...........',
      '.ooo............',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      C: '#49a8e8',
      L: '#bce8ff',
      G: '#e0b354',
      W: '#7a4f2b',
      D: '#4a2d15',
    },
  },
  helmet: {
    rows: [
      '.....oooooo.....',
      '...ooLLLLLLoo...',
      '..oLLMMMMMMhho..',
      '..oLMGGGGGGMho..',
      '.oLMGGGGGGGGMho.',
      '.oLMhoooooomhMo.',
      '.oLMho.oo.ohMMo.',
      '.oLMho.oo.ohMMo.',
      '.oLMhoooooohMMo.',
      '.oLMMhoooohMMho.',
      '..oLMh....hMho..',
      '..ooo......ooo..',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#e1eaf7',
      M: '#91a4bf',
      h: '#5c6e87',
      G: '#d4a64a',
    },
  },
  hood: {
    rows: [
      '.....oooooo.....',
      '...ooLLLLLLoo...',
      '..oLLMMMMMMhho..',
      '.oLMGGGGGGGGMho.',
      '.oLMooooooooMho.',
      '.oLMooooooooMho.',
      '.oLMoo....ooMho.',
      '.oLMoo....ooMho.',
      '.oLMMooooooMMho.',
      '..oLMMMMMMMMho..',
      '..oLLMMMMMMhho..',
      '...oooooooooo...',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#99643a',
      M: '#6e4321',
      h: '#452710',
      G: '#d4a64a',
    },
  },
  crown: {
    rows: [
      '................',
      '..oo...oo...oo..',
      '.oGGoo.oGoo.oGGo',
      '.oGLGo.oGLo.oGGo',
      '.oGGGGGGGGGGGGGo',
      '.oGGRGGGGGRGGGGo',
      '.oGGGGGGGGGGGGGo',
      '.oGGDDDDDDDDDGGo',
      '.ooooooooooooooo',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#e0b354',
      L: '#fff3b8',
      D: '#946b1d',
      R: '#e03e59',
    },
  },
  chest: {
    rows: [
      '..oooo....oooo..',
      '.oLLLLooooLLLLo.',
      '.oLMMMGGGGMMMLo.',
      '.oLMMMMMMMMMMLo.',
      '..oLMMGGGGMMLo..',
      '..oLMMMMMMMMho..',
      '..oLMhMMMMhhMo..',
      '..oLMhMMMMhhMo..',
      '..oLMMGGGGMMho..',
      '..oLMMMMMMMMho..',
      '..oLMMhhhhMMho..',
      '...oMMMMMMMMo...',
      '...oooooooooo...',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#dce5f2',
      M: '#889bb5',
      h: '#54647a',
      G: '#d4a64a',
    },
  },
  robe: {
    rows: [
      '...oooo..oooo...',
      '..oLLLLooLLLLo..',
      '.oLMMMGGGGMMMLo.',
      '.oLMMGGGGGGMMLo.',
      '.oLMMGMMMMGMMLo.',
      '..oLMGMMMMGMho..',
      '..oLMGMMMMGMho..',
      '..oLMGMMMMGMho..',
      '.oLLMGMMMMGMhho.',
      '.oLMMGGGGGGMMho.',
      '.oLMMhhhhhhMMho.',
      '.oLMMhhhhhhMMho.',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#6380d9',
      M: '#3b529c',
      h: '#233266',
      G: '#e0b354',
    },
  },
  legs: {
    rows: [
      '..oooooooooooo..',
      '..oGGGGGGGGGGho.',
      '..oLLMMMMMMhhMo.',
      '..oLMMMMMMMMhMo.',
      '..oLMMhoohMMhMo.',
      '..oLMho..ohMhMo.',
      '..oLMho..ohMhMo.',
      '..oLMho..ohMhMo.',
      '..oLMho..ohMhMo.',
      '..oLMho..ohMhMo.',
      '..oMMho..ohMMho.',
      '..oooo....oooo..',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#d4dfed',
      M: '#8295b0',
      h: '#516075',
      G: '#d4a64a',
    },
  },
  shield: {
    rows: [
      '..oooooooooooo..',
      '.oGGGGGGGGGGGGo.',
      '.oGLLLLMMMMMMGo.',
      '.oGLMMMGGGGMMGo.',
      '.oGLMMGGLLGGMGo.',
      '.oGLMMGGLLGGMGo.',
      '.oGLMMMGGGGMMGo.',
      '..oGMMMhhhhMGo..',
      '..oGMMMhhhhMGo..',
      '...oGMMhhhMGo...',
      '....oGMhhMGo....',
      '.....oGMMGo.....',
      '......oGGo......',
      '.......oo.......',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#e5edf7',
      M: '#6e84a3',
      h: '#43556e',
      G: '#d4a64a',
    },
  },
  boots: {
    rows: [
      '................',
      '..oooo....oooo..',
      '..oLLo....oLLo..',
      '..oMMo....oMMo..',
      '..oMMo....oMMo..',
      '..oMho....oMho..',
      '..oMho....oMho..',
      '..oMMoo...oMMoo.',
      '..oMMMo...oMMMo.',
      '.oLLLLo..oLLLLo.',
      '.oDDDDooooDDDDo.',
      '.oooooo..oooooo.',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#b07843',
      M: '#7c4d24',
      h: '#523012',
      D: '#38200b',
    },
  },
  gloves: {
    rows: [
      '................',
      '...oo..oo..oo...',
      '..oLLooLLooLLo..',
      '..oLMMMMMMMMMo..',
      '..oLMMMMMMMMMo..',
      '..oLMMGGGGMMho..',
      '..oLMMMMMMMMho..',
      '...oLMMMMMMho...',
      '...oGGGGGGGGho..',
      '...oDDDDDDDDho..',
      '...ooooooooooo..',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#c28b52',
      M: '#8c5a2c',
      h: '#593617',
      G: '#d4a64a',
      D: '#40250e',
    },
  },
  ring: {
    rows: [
      '................',
      '......oooo......',
      '.....oCLLCo.....',
      '....oCCLLCCo....',
      '...ooGCCCCGoo...',
      '..oGLGGGGGGMGo..',
      '..oGGo....oMGo..',
      '..oGGo....oMGo..',
      '..oGGo....oMGo..',
      '...oGMo..oMMo...',
      '....oGGGGMMo....',
      '.....oooooo.....',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#e0b354',
      L: '#fff5b8',
      M: '#9c711c',
      C: '#49b6ff',
    },
  },
  amulet: {
    rows: [
      '....oo....oo....',
      '...oGGo..oGGo...',
      '....oGo..oGo....',
      '.....oGooGo.....',
      '......oGGo......',
      '.....oGGGGoo....',
      '....oGRLLRRGo...',
      '...oGRRLLRRRGo..',
      '...oGRRRRRRRGo..',
      '....oGRRDRRGo...',
      '.....oGGGGGo....',
      '......ooooo.....',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#e0b354',
      R: '#e03e59',
      L: '#ffa8b7',
      D: '#8a172a',
    },
  },
  relic: {
    rows: [
      '.......oo.......',
      '......oLLo......',
      '.....oLPPPo.....',
      '....oLPPPPPo....',
      '...oLPPWWPPPo...',
      '..oLPPWWWWPPPo..',
      '..oPPPWWWWPPPo..',
      '...oPPWWWWPPo...',
      '....oPPPPPPo....',
      '.....oPDDPo.....',
      '......oGGo......',
      '.....oGGGGoo....',
      '....oooooooo....',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f2d4ff',
      P: '#a855f7',
      D: '#6b21a8',
      W: '#fff4d6',
      G: '#e0b354',
    },
  },
  potion_red: {
    rows: [
      '......oooo......',
      '......oWDo......',
      '......oGGo......',
      '.....ooLLoo.....',
      '.....oLMMho.....',
      '....oLMMMMho....',
      '...oLRRRRRRRo...',
      '..oRRLRRRRRRRo..',
      '..oRRLLRRRRRRo..',
      '..oRRRRRRRRRRo..',
      '..oRRDRRRRRDDo..',
      '...oRRDDDDDDo...',
      '....oooooooo....',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#a67444',
      D: '#8f1d2c',
      G: '#c29340',
      L: '#e8f1ff',
      M: '#9bb5cf',
      h: '#667f99',
      R: '#e03549',
    },
  },
  potion_blue: {
    rows: [
      '......oooo......',
      '......oWDo......',
      '......oGGo......',
      '.....ooLLoo.....',
      '.....oLMMho.....',
      '....oLMMMMho....',
      '...oLBBBBBBBo...',
      '..oBBLBBBBBBBo..',
      '..oBBLLBBBBBBo..',
      '..oBBBBBBBBBBo..',
      '..oBBDBBBBBDBo..',
      '...oBBDDDDDDo...',
      '....oooooooo....',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#a67444',
      D: '#1b4785',
      G: '#c29340',
      L: '#e8f1ff',
      M: '#9bb5cf',
      h: '#667f99',
      B: '#3b82f6',
    },
  },
  potion_gold: {
    rows: [
      '......oooo......',
      '......oWDo......',
      '......oGGo......',
      '.....ooLLoo.....',
      '.....oLMMho.....',
      '....oLMMMMho....',
      '...oLEEEEEEEo...',
      '..oEELEEEEEEoo..',
      '..oEELLEEEEEGo..',
      '..oEEEEEEEEEGo..',
      '..oEEDEEEEEDGo..',
      '...oEEDDDDDDo...',
      '....oooooooo....',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#a67444',
      D: '#1d6b43',
      G: '#c29340',
      L: '#e8f1ff',
      M: '#9bb5cf',
      h: '#667f99',
      E: '#34d399',
    },
  },
  potion_purple: {
    rows: [
      '......oooo......',
      '......oWDo......',
      '......oGGo......',
      '.....ooLLoo.....',
      '.....oLMMho.....',
      '....oLMMMMho....',
      '...oLPPPPPPPo...',
      '..oPPLPPPPPPPo..',
      '..oPPLLPPPPPoo..',
      '..oPPPPPPPPPPo..',
      '..oPPDPPPPPDDo..',
      '...oPPDDDDDDo...',
      '....oooooooo....',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#a67444',
      D: '#5b21b6',
      G: '#c29340',
      L: '#e8f1ff',
      M: '#9bb5cf',
      h: '#667f99',
      P: '#a855f7',
    },
  },
  food_meat: {
    rows: [
      '................',
      '.........ooo....',
      '.......ooLLLo...',
      '......oLMMMMMo..',
      '.....oLMMRRMMMo.',
      '....oLMRRRRRRMo.',
      '...oMMRRRRRRRMo.',
      '...oMMRRDDDRRo..',
      '..oSSoMMRRDDo...',
      '.oSSSo.ooooo....',
      '.oSSo...........',
      '..oo............',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f2b89b',
      M: '#c96f4b',
      R: '#9e382b',
      D: '#661d14',
      S: '#efe4cc',
    },
  },
  food_bread: {
    rows: [
      '................',
      '....oooooooo....',
      '..ooLLLLLLLLoo..',
      '.oLLGGGGGGGGGLo.',
      '.oLGGDDGGGDDGGo.',
      '.oGGGGGGGGGGGGo.',
      '.oGDDDDDDDDDDGo.',
      '.oGDDDDDDDDDDGo.',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f7d58b',
      G: '#d49a42',
      D: '#8f591b',
    },
  },
  food_fish: {
    rows: [
      '................',
      '......oooooo....',
      '....ooLLLLLLoo..',
      '..ooLLMMMMMMhLo.',
      '.oBBoLMMhMMoMho.',
      'oBBoLMMMMMMMhho.',
      'oBBoLMMMMMMhho..',
      '.oBBoLLMMMMho...',
      '..ooo..ooooo....',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#8ecae6',
      M: '#468faf',
      h: '#2a5a73',
      B: '#5da9c9',
    },
  },
  food_fruit: {
    rows: [
      '.......oo.......',
      '......oGGo......',
      '....oooWoooo....',
      '...oRRRRRRRRo...',
      '..oRLLRRRRRRRo..',
      '..oRLLRRRRRRRo..',
      '..oRRRRRRRRRRo..',
      '..oRRRRRRRDRRo..',
      '...oRRRRRDDRo...',
      '....oRRRDDDo....',
      '.....oooooo.....',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#4ade80',
      W: '#7c4d24',
      R: '#e03e3e',
      L: '#ffa6a6',
      D: '#941b1b',
    },
  },
  ore: {
    rows: [
      '................',
      '.....oooooo.....',
      '...ooMMMMMMoo...',
      '..oMMGGMMGGMMo..',
      '.oMMMGGMMGGMMMo.',
      '.oMMhhMMMMhhMMo.',
      '.oMhhGGMMGGhhMo.',
      '.oMhhGGMMGGhhMo.',
      '..oMhhhhhhhMMo..',
      '...oooooooooo...',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      M: '#6e7687',
      h: '#434957',
      G: '#e0b354',
    },
  },
  ingot: {
    rows: [
      '................',
      '....oooooooo....',
      '...oLLLLLLLLo...',
      '..oLMMMMMMMMMo..',
      '.oLMMMMMMMMMMho.',
      '.oLMMGGGGGGMMho.',
      '.oLMMMMMMMMMMho.',
      '.oLMMMMMMMMhhho.',
      '..oMMhhhhhhhho..',
      '...oooooooooo...',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#eef4ff',
      M: '#9fb2cc',
      h: '#5d6e87',
      G: '#ffffff',
    },
  },
  wood: {
    rows: [
      '................',
      '....oooooooooo..',
      '..ooWLLLLLLWWDo.',
      '.oWLLDDDDWWDDDo.',
      '.oWLDDDDDWWDDDo.',
      '.oWLLDDDDWWDDDo.',
      '..ooWWWWWWWDDDo.',
      '....oooooooooo..',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#9c6231',
      D: '#5e3717',
      L: '#d6a46e',
    },
  },
  herb: {
    rows: [
      '.......oo.......',
      '......oLLo......',
      '....ooLGGGLoo...',
      '...oLLGGGGGGGo..',
      '..oLGGooGooGGo..',
      '...oo.oGGo.oo...',
      '.....oGGGo......',
      '....oGDoGGo.....',
      '...oGDo.oGDo....',
      '....oo...oo.....',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#a7f3d0',
      G: '#34d399',
      D: '#15803d',
    },
  },
  pickaxe: {
    rows: [
      '....oooooooo....',
      '..ooLLLLLLLLoo..',
      '.oLLMMMMMMMMLLo.',
      '.oMho..oWDo.ohMo',
      '..o....oWDo...o.',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oWDo..........',
      '.oWDo...........',
      '.ooo............',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#e5edf7',
      M: '#899bb5',
      h: '#576780',
      W: '#8c562c',
      D: '#543216',
    },
  },
  shovel: {
    rows: [
      '...........oooo.',
      '..........oLLLLo',
      '.........oLMMMho',
      '.........oLMhho.',
      '........oWDo....',
      '.......oWDo.....',
      '......oWDo......',
      '.....oWDo.......',
      '....oWDo........',
      '...oWDo.........',
      '..oGGoo.........',
      '..oGGo..........',
      '...oo...........',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#dce5f2',
      M: '#889bb5',
      h: '#56667d',
      W: '#8c562c',
      D: '#543216',
      G: '#d4a64a',
    },
  },
  book: {
    rows: [
      '...oooooooooo...',
      '..oRRRRRRRRRRo..',
      '.oRGGGGGGGGGGoo.',
      '.oRGLLLLLLLLRRo.',
      '.oRGLDDDDDDLRRo.',
      '.oRGLLLLLLLLRRo.',
      '.oRGGGGGGGGGRRo.',
      '.oRRRRRRRRRRRRo.',
      '.oRPPPPPPPPPPRo.',
      '.oRPPPPPPPPPPRo.',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      R: '#7c2d12',
      G: '#e0b354',
      L: '#f5e8cc',
      D: '#7a684a',
      P: '#ede0c8',
    },
  },
  scroll: {
    rows: [
      '...oooooooooo...',
      '..oLLLLLLLLLLo..',
      '..oLLGGGGGGLLo..',
      '...oLDDDDDDLo...',
      '...oLLLLLLLLo...',
      '...oLDDDDDDLo...',
      '...oLLLLLLLLo...',
      '...oLDDDDDDLo...',
      '..oLLLLLLLLLLo..',
      '..oLLGGGGGGLLo..',
      '...oooooooooo...',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f0dec0',
      G: '#b38b4d',
      D: '#634926',
    },
  },
  skill_melee: {
    rows: [
      '..oo........oo..',
      '.oLho......ohLo.',
      '..oLho....ohLo..',
      '...oLho..ohLo...',
      '....oLhoohLo....',
      '.....oLMMho.....',
      '....ohLMMhLo....',
      '...ohLo..oLho...',
      '..oGGo....oGGo..',
      '.oWDo......oDWo.',
      '.ooo........ooo.',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#fff0d6',
      M: '#f59e0b',
      h: '#b45309',
      G: '#e0b354',
      W: '#7c4d24',
      D: '#4a2b10',
    },
  },
  skill_ranged: {
    rows: [
      '..........oooo..',
      '.........oLCCo..',
      '........oLCLo...',
      '...oo..oLCLo....',
      '..oGGoLCLo......',
      '...oGLCLo.......',
      '....oLCo........',
      '...oGooGo.......',
      '..oGo..oGo......',
      '.oGo............',
      '.oo.............',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#dcfce7',
      C: '#34d399',
      G: '#e0b354',
    },
  },
  skill_ether: {
    rows: [
      '......oooo......',
      '....ooPPPPoo....',
      '...oPPLLLLPPo...',
      '..oPLLLWWLLLPo..',
      '..oPLLWWWWLLPo..',
      '..oPPLWWWWLPPo..',
      '...oPPLLLLPPo...',
      '....ooPPPPoo....',
      '..oo..oooo..oo..',
      '.oCCo......oCCo.',
      '..oo........oo..',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      P: '#8b5cf6',
      L: '#ddd6fe',
      W: '#ffffff',
      C: '#38bdf8',
    },
  },
  skill_heal: {
    rows: [
      '.....oooooo.....',
      '.....oGGGGoo....',
      '.....oGLLGGo....',
      '..ooooGLLGoooo..',
      '.oGGGGGGGGGGGGo.',
      '.oGLLLLLLLLLLGo.',
      '.oGGGGGGGGGGGGo.',
      '..ooooGLLGoooo..',
      '.....oGLLGo.....',
      '.....oGDDGo.....',
      '.....oooooo.....',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#22c55e',
      L: '#bbf7d0',
      D: '#15803d',
    },
  },
  defend: {
    rows: [
      '..oooooooooooo..',
      '.oLLLLLLLLLLLLo.',
      '.oLMMMMMMMMMMho.',
      '.oLMGGGGGGGGMho.',
      '.oLMGGLLLLGGMho.',
      '.oLMGGLLLLGGMho.',
      '.oLMGGGGGGGGMho.',
      '..oLMhhhhhhMho..',
      '..oLMhhhhhhMho..',
      '...oLMhhhhMho...',
      '....oLMhhMho....',
      '.....oLMMho.....',
      '......oooo......',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#cbd5e1',
      M: '#64748b',
      h: '#334155',
      G: '#38bdf8',
    },
  },
  swap: {
    rows: [
      '......oo........',
      '.....oGGo.......',
      '....oGGGGGo.....',
      '...oGGGGGGGGo...',
      '....oooooooGGo..',
      '................',
      '..oo........oo..',
      '..oCCoooooooCCo.',
      '...oCCCCCCCCCo..',
      '....oCCCCCCCo...',
      '.....oCCCCo.....',
      '......oooo......',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#fbbf24',
      C: '#38bdf8',
    },
  },
  flee: {
    rows: [
      '......oooo......',
      '....ooLLLLoo....',
      '...oLLMMMMLLo...',
      '..oLLoo..ooLLo..',
      '......ooWDo.....',
      '.....oWWDo......',
      '....oWWWDo......',
      '...oWWLLWWoo....',
      '..oLLLLLLLLLo...',
      '..oDDDDDDDDDo...',
      '..ooooooooooo...',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f8fafc',
      M: '#94a3b8',
      W: '#a86c36',
      D: '#5e3717',
    },
  },
  skull: {
    rows: [
      '....oooooooo....',
      '...oLLLLLLLLo...',
      '..oLLMMMMMMLLo..',
      '..oLMooooooMLo..',
      '..oLMoRRooRMoLo.',
      '..oLMooooooMMLo.',
      '...oLMMooMMMLo..',
      '...oLMMMMMMMLo..',
      '....oLoLoLoLo...',
      '....ooooooooo...',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#f1f5f9',
      M: '#cbd5e1',
      R: '#ef4444',
    },
  },
  campfire: {
    rows: [
      '.......oo.......',
      '......oYYo......',
      '.....oOYYOo.....',
      '....oROYYORo....',
      '....oRROYYRo....',
      '...oRRROOORRo...',
      '...oRRROOORRo...',
      '....oRRRRRRo....',
      '..oooWWDDWWooo..',
      '.oWWDDWWWWDDWWo.',
      '.oDDDWWWWWWDDDo.',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      Y: '#fef08a',
      O: '#f97316',
      R: '#dc2626',
      W: '#8c562c',
      D: '#4a2b10',
    },
  },
  hourglass: {
    rows: [
      '..oooooooooooo..',
      '..oGGGGGGGGGGo..',
      '...oLCCCCCCLo...',
      '...oLCCCCCCLo...',
      '....oLCCCCLo....',
      '.....oGCCGo.....',
      '......oGGo......',
      '.....oGYYGo.....',
      '....oLYYYYLoo...',
      '...oLYYYYYYLo...',
      '...oLYYYYYYLo...',
      '..oGGGGGGGGGGo..',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      G: '#d4a64a',
      L: '#cbd5e1',
      C: '#64748b',
      Y: '#facc15',
    },
  },
  cog: {
    rows: [
      '......oooo......',
      '..oo..oMMo..oo..',
      '.oMMooMMMMooMMo.',
      '..oMMMMMMMMMMo..',
      '..oMMMo..oMMMo..',
      '.oMMMo....oMMMo.',
      '.oMMMo....oMMMo.',
      '..oMMMo..oMMMo..',
      '..oMMMMMMMMMMo..',
      '.oMMooMMMMooMMo.',
      '..oo..oMMo..oo..',
      '......oooo......',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      M: '#94a3b8',
    },
  },
  orb: {
    rows: [
      '....oooooooo....',
      '..ooLLLLLLLLoo..',
      '.oLLGGGGGGGGGLo.',
      '.oLGGWWWWGGGGGo.',
      '.oGGWWGGGGGGGGGo',
      '.oGGGGGGGGGGGDo.',
      '.oGGGGGGGGGGDDo.',
      '..oGGGGGGGGDDo..',
      '...ooDDDDDDoo...',
      '.....oooooo.....',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      L: '#fef08a',
      G: '#eab308',
      D: '#a16207',
      W: '#ffffff',
    },
  },
  chest_box: {
    rows: [
      '..oooooooooooo..',
      '.oWWWWGGGGWWWWo.',
      '.oWDDDDGGDDDDWo.',
      '.oWWWWGGGGWWWWo.',
      '.oooooooooooooo.',
      '.oWWWWGGGGWWWWo.',
      '.oWWWWGLLGWWWWo.',
      '.oWDDDWGGWDDDDWo',
      '.oWDDDDDDDDDDWo.',
      '..oooooooooooo..',
      '................',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      W: '#9c6231',
      D: '#593314',
      G: '#e0b354',
      L: '#fef08a',
    },
  },
  key_crystal: {
    rows: [
      '.......oo.......',
      '......oCCo......',
      '.....oCLLCo.....',
      '....oCLCCCLo....',
      '....oCCCCCCo....',
      '...oCCLLLLCCo...',
      '...oCCCCCCCCo...',
      '....oCCCCCCo....',
      '.....oCDDCoo....',
      '......oDDo......',
      '.......oo.......',
      '................',
      '................',
      '................',
      '................',
      '................',
    ],
    palette: {
      o: '#0b0e14',
      C: '#38bdf8',
      L: '#e0f2fe',
      D: '#0284c7',
    },
  },
};

export function resolvePixelIconKind(
  id: string,
  category?: string,
  slotKey?: string | null,
): PixelIconKind {
  const k = id.toLowerCase();

  if (k === 'melee' || k.includes('punch') || k.includes('suplex') || k.includes('charge')) {
    return 'skill_melee';
  }
  if (k === 'ranged' || k.includes('shot') || k.includes('tornado') || k.includes('cyclone')) {
    return 'skill_ranged';
  }
  if (k === 'ether' || k.includes('ether_flow') || k.includes('hollow') || k.includes('shadow')) {
    return 'skill_ether';
  }
  if (k.includes('heal') || k.includes('refresh') || k.includes('blessing')) {
    return 'skill_heal';
  }

  if (k.includes('katana')) return 'katana';
  if (k.includes('knife') || k.includes('dagger')) return 'dagger';
  if (k.includes('sword') || k.includes('blade')) return 'sword';
  if (k.includes('axe')) return 'axe';
  if (k.includes('hammer') || k.includes('bat') || k.includes('mace')) return 'mace';
  if (k.includes('spear')) return 'spear';
  if (k.includes('bow')) return 'bow';
  if (k.includes('quiver')) return 'quiver';
  if (k.includes('staff') || k.includes('wand') || k.includes('focus') || k.includes('lantern')) {
    return 'staff';
  }

  if (k.includes('crown') || k.includes('circlet')) return 'crown';
  if (k.includes('hood') || k.includes('mask') || k.includes('veil')) return 'hood';
  if (k.includes('helmet') || slotKey === 'head') return 'helmet';
  if (k.includes('robe') || k.includes('cloak')) return 'robe';
  if (k.includes('chest') || k.includes('jerkin') || slotKey === 'chest') return 'chest';
  if (k.includes('greaves') || k.includes('trousers') || k.includes('leggings') || slotKey === 'legs') {
    return 'legs';
  }
  if (k.includes('buckler') || k.includes('shield') || k.includes('aegis') || slotKey === 'off_hand') {
    return 'shield';
  }
  if (k.includes('boots') || slotKey === 'boots') return 'boots';
  if (k.includes('glove') || k.includes('gauntlet')) return 'gloves';
  if (k.includes('ring') || k.includes('signet') || k.includes('band') || slotKey === 'ring') {
    return 'ring';
  }
  if (
    k.includes('amulet') ||
    k.includes('talisman') ||
    k.includes('pendant') ||
    slotKey === 'amulet'
  ) {
    return 'amulet';
  }

  if (k.includes('crystal')) return 'key_crystal';
  if (k.includes('relic') || k.includes('rift_essence') || k.includes('shard')) return 'relic';
  if (k.includes('party_elixir')) return 'potion_purple';
  if (k.includes('ether_elixir') || k.includes('water') || k.includes('milk')) return 'potion_blue';
  if (k.includes('vital_tonic') || k.includes('cure_tonic') || k.includes('juice') || k.includes('lemonade')) {
    return 'potion_gold';
  }
  if (k.includes('potion') || k.includes('elixir') || k.includes('tonic')) return 'potion_red';

  if (k.includes('fish') || k.includes('salmon') || k.includes('eel') || k.includes('stew')) {
    return 'food_fish';
  }
  if (k.includes('bread') || k.includes('popcorn') || k.includes('wheat') || k.includes('cheese')) {
    return 'food_bread';
  }
  if (
    k.includes('apple') ||
    k.includes('orange') ||
    k.includes('lemon') ||
    k.includes('watermelon') ||
    k.includes('tomato') ||
    k.includes('corn')
  ) {
    return 'food_fruit';
  }
  if (
    k.includes('beef') ||
    k.includes('steak') ||
    k.includes('meat') ||
    k.includes('bacon') ||
    k.includes('ration') ||
    k.includes('feast') ||
    k.includes('egg')
  ) {
    return 'food_meat';
  }

  if (k.includes('ore') || k === 'coal' || k === 'stone') return 'ore';
  if (k.includes('bar') || k.includes('ingot') || k.includes('dust')) return 'ingot';
  if (k.includes('plank') || k.includes('log') || k.includes('trunk') || k.includes('stick') || k.includes('handle')) {
    return 'wood';
  }
  if (k.includes('herb') || k.includes('moss') || k.includes('lotus') || k.includes('blossom')) {
    return 'herb';
  }
  if (k.includes('pickaxe')) return 'pickaxe';
  if (k.includes('shovel')) return 'shovel';
  if (k.includes('book') || k.includes('diary') || k.includes('report') || k.includes('legend') || k.includes('poem') || k.includes('law')) {
    return 'book';
  }

  if (category === 'weapons') return 'sword';
  if (category === 'armor') return 'chest';
  if (category === 'apparel') return 'amulet';
  if (category === 'potions') return 'potion_red';

  return 'relic';
}

function getMaterialTintOverride(id: string): Record<string, string> | null {
  const k = id.toLowerCase();
  if (k.includes('copper') || k.includes('bronze')) {
    return { L: '#f4b57d', M: '#c9783e', h: '#7d441b' };
  }
  if (k.includes('gold')) {
    return { L: '#fef08a', M: '#eab308', h: '#a16207' };
  }
  if (k.includes('ethereal') || k.includes('astral') || k.includes('rift')) {
    return { L: '#e0d4ff', M: '#8b5cf6', h: '#4c1d95', C: '#a78bfa' };
  }
  if (k.includes('frost') || k.includes('icy') || k.includes('ice')) {
    return { L: '#e0f7ff', M: '#38bdf8', h: '#0369a1' };
  }
  if (k.includes('leather') || k.includes('oak') || k.includes('willow')) {
    return { L: '#d6a46e', M: '#8f592a', h: '#523012' };
  }
  return null;
}

interface PixelIconProps {
  kind?: PixelIconKind;
  itemId?: string;
  category?: string;
  slotKey?: string | null;
  size?: number;
  className?: string;
  title?: string;
}

export function PixelIcon({
  kind,
  itemId,
  category,
  slotKey,
  size = 28,
  className = '',
  title,
}: PixelIconProps) {
  const resolvedKind = kind ?? resolvePixelIconKind(itemId ?? '', category, slotKey);
  const sprite = SPRITES[resolvedKind] ?? SPRITES.relic;

  const rects = useMemo(() => {
    const tint = itemId ? getMaterialTintOverride(itemId) : null;
    const palette = tint ? { ...sprite.palette, ...tint } : sprite.palette;
    const output: { x: number; y: number; w: number; fill: string }[] = [];

    sprite.rows.forEach((row, y) => {
      let x = 0;
      while (x < row.length) {
        const ch = row[x];
        if (ch === '.' || !palette[ch]) {
          x += 1;
          continue;
        }
        let w = 1;
        while (x + w < row.length && row[x + w] === ch) {
          w += 1;
        }
        output.push({ x, y, w, fill: palette[ch] });
        x += w;
      }
    });
    return output;
  }, [sprite, itemId]);

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 16 16"
      shapeRendering="crispEdges"
      className={`pixelated shrink-0 select-none ${className}`}
      role={title ? 'img' : undefined}
      aria-label={title}
    >
      {title ? <title>{title}</title> : null}
      {rects.map((r, idx) => (
        <rect key={idx} x={r.x} y={r.y} width={r.w} height={1} fill={r.fill} />
      ))}
    </svg>
  );
}
