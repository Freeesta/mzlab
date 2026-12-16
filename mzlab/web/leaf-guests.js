// @ts-check
// @ts-strict
// @ts-noany
// Guests share the home leaf's viewport, frame clock and pointer impulses.
/** @typedef {{x:number,y:number,vx:number,vy:number,angle:number,omega:number}} Body */

// Each guest is a stack of paths in the leaf's 72 × 48 frame. The outlines inherit the theme.
/** @type {Record<string, [string, string?][]>} */
const fruit = {
  cherry: [
    ["M23 26Q25 12 39 5Q39 15 47 23"],
    ["M39 6Q49 1 57 12Q46 14 39 6Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M23 25C10 19 9 42 23 43C37 44 38 20 23 25Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M47 22C34 17 34 39 47 40C61 41 61 17 47 22Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M19 32v1M27 32v1M21 36q2 3 4 0M41 30q2-3 4 0M49 29v1M45 33q2 3 4 0"],
  ],
  strawberry: [
    ["M36 13C10 5 17 32 32 42Q36 45 40 42C55 32 62 5 36 13Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M35 10Q30 5 24 6L30 12L24 15Q30 17 34 14L36 19L39 14Q44 17 49 14L43 11L48 6Q41 6 37 10L38 4", "color-mix(in srgb,var(--lv2a) 67%,transparent)"],
    ["M27 24v2M40 25q3-4 6 0M32 28q4 6 8 0"],
    ["M22 20l1 1M50 20l-1 1M24 29l1 1M48 29l-1 1M30 35l1 1M42 35l-1 1M36 39v1"],
  ],
  banana: [
    ["M9 29Q39 38 49 13L50 5L56 4L55 12C65 32 37 55 10 34Z", "color-mix(in srgb,var(--lv3) 67%,transparent)"],
    ["M49 13l6-1M11 30l-1 4M17 33Q29 36 38 31"],
    ["M43 27l1 1M50 20l1 1M47 30q5 0 6-6"],
    ["M25 9Q26 15 31 16Q26 17 25 23Q24 17 19 16Q24 15 25 9Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
  ],
  lemon: [
    ["M13 25C20 24 17 11 35 10C46 9 49 15 56 13Q62 12 60 18C54 24 59 34 41 39C28 42 22 33 16 34Q8 35 13 25Z", "color-mix(in srgb,var(--lv3) 65%,transparent)"],
    ["M20 24Q22 18 27 17M48 32l1-1M51 27v1"],
    ["M28 25l4-2-4-2M43 18l-3 3 4 1M36 26q6-2 2 2q4 2-1 3"],
    ["M58 6l2-2M64 10l3-1M63 16l3 2"],
  ],
  orange: [
    ["M35 11C12 8 11 44 35 44C58 44 59 8 35 11Z", "color-mix(in srgb,var(--lv3) 67%,transparent)"],
    ["M35 13Q40 2 53 5Q48 15 35 13Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M35 13Q35 7 31 4M22 23q1-4 5-6M44 35v.5M47 31v.5M40 38v.5"],
    ["M25 27q2-4 5 0M39 27q3-4 5 0M30 31h9q-4 9-9 0Z"],
  ],
  pineapple: [
    ["M29 17L20 7Q28 8 32 13L30 4Q36 6 38 13Q41 5 48 4L43 13L53 10L44 19Z", "color-mix(in srgb,var(--lv2a) 65%,transparent)"],
    ["M36 15Q22 15 22 33Q22 44 36 44Q50 44 50 33Q50 15 36 15Z", "color-mix(in srgb,var(--lv3) 67%,transparent)"],
    ["M23 31l12 12M31 33l10 10M41 33l7 7M49 31L37 43M41 33L31 43M31 33l-7 7"],
    ["M26 23h20M26 23q1 10 8 1M38 24q7 9 8-1", "color-mix(in srgb,var(--lv1) 53%,transparent)"],
    ["M34 29q2 3 4 0"],
  ],
  watermelon: [
    ["M7 22Q13 44 36 44Q59 44 65 22L36 5Z", "color-mix(in srgb,var(--lv2a) 67%,transparent)"],
    ["M11 20Q16 38 36 38Q56 38 61 20L36 5Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M23 19l1 2M29 14l1 2M36 11v2M43 14l-1 2M49 19l-1 2M19 24l2 2M53 24l-2 2"],
    ["M27 24v2M45 24v2M32 27q4 8 8 0"],
  ],
  grape: [
    ["M36 10Q38 6 42 4M39 10Q48 3 56 10Q49 15 39 10Z", "color-mix(in srgb,var(--lv2a) 67%,transparent)"],
    ["M23 25C19 35 33 39 36 29C39 39 53 35 49 25L44 24Q36 33 28 24ZM29 35C30 46 42 46 43 35", "color-mix(in srgb,var(--lv4) 60%,transparent)"],
    ["M28 14C14 2 9 33 28 24M44 14C58 2 63 33 44 24", "color-mix(in srgb,var(--lv4) 60%,transparent)"],
    ["M27 19a9 9 0 1 0 18 0a9 9 0 1 0-18 0", "color-mix(in srgb,var(--lv4) 80%,transparent)"],
    ["M32 17v1M40 17v1M34 21q2 3 4 0M19 16l2-2M49 17l-2 2"],
  ],
  peach: [
    ["M36 14C19 4 8 26 25 37L36 44L47 37C64 26 53 4 36 14Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M36 14Q24 16 20 4Q32 3 36 14Z", "color-mix(in srgb,var(--lv2a) 67%,transparent)"],
    ["M36 14Q35 8 42 5M36 14Q42 16 42 21"],
    ["M25 25q3 4 6 0M41 25q3 4 6 0M33 30q3 4 6 0"],
    ["M24 30l-1 2M27 30l-1 2M46 30l-1 2M49 30l-1 2"],
  ],
  kiwi: [
    ["M31 38C18 44 5 31 12 19Q20 3 36 12A17 17 0 0 0 31 38Z", "color-mix(in srgb,var(--lv3b) 60%,transparent)"],
    ["M15 23l2-3M20 17l3-2M16 29l1 2M24 25l2-2M29 13l2-1"],
    ["M27 27a17 17 0 1 0 34 0a17 17 0 1 0-34 0", "color-mix(in srgb,var(--lv2a) 77%,transparent)"],
    ["M36 27a8 7 0 1 0 16 0a8 7 0 1 0-16 0", "color-mix(in srgb,var(--lv3) 55%,transparent)"],
    ["M44 14v2M44 38v2M31 27h2M55 27h2M35 18l1 2M53 18l-1 2M35 36l1-2M53 36l-1-2M41 25v1M47 25v1M42 29q2 3 4 0"],
  ],
};

// Tiny visitors in the leaf's 72 × 48 frame. Each path inherits the outline, even in dark mode.
/** @type {Record<string, [string, string?][]>} */
const odd = {
  plane: [
    ["M10 15L66 7L40 40L30 29L21 36L24 25Z", "color-mix(in srgb,var(--lv2b) 30%,transparent)"],
    ["M21 36L32 23L66 7L24 25Z", "color-mix(in srgb,var(--lv1) 40%,transparent)"],
    ["M32 23L40 40L30 29M16 25H6M13 30H9M16 35H4"],
  ],
  feather: [
    ["M19 36Q17 26 24 20L25 25L28 16Q39 5 59 5Q58 16 53 22L45 23L50 26Q42 35 33 35L36 31L28 37Z", "color-mix(in srgb,var(--lv4) 40%,transparent)"],
    ["M10 43Q24 31 51 12M32 26L33 18M32 26L41 26M41 19L42 14"],
    ["M9 29Q3 25 10 23Q15 22 15 26M7 17Q11 14 16 16"],
  ],
  umbrella: [
    ["M36 4V36C36 46 23 46 23 38M8 7L5 12M18 4L15 9M65 6L62 11M64 31L61 36M11 30L8 35"],
    ["M7 24C12 1 60 1 65 24Q56 17 47 24Q36 17 25 24Q16 17 7 24Z", "color-mix(in srgb,var(--bad) 37%,transparent)"],
    ["M25 24Q27 8 36 7Q45 8 47 24Q36 17 25 24Z", "color-mix(in srgb,var(--lv3) 58%,transparent)"],
  ],
  ghost: [
    ["M13 38Q19 33 18 23C16 1 48 0 51 19Q54 30 60 27Q58 39 48 36Q43 46 35 37Q27 46 24 37Q18 42 13 38Z", "color-mix(in srgb,var(--lv1) 34%,transparent)"],
    ["M30 18V22M42 17V21M33 25Q36 29 39 25M23 27Q28 24 29 30M44 29Q45 23 50 25"],
    ["M58 6Q58 12 63 12Q58 12 58 18Q58 12 53 12Q58 12 58 6ZM10 18V24M7 21H13", "color-mix(in srgb,var(--lv3) 58%,transparent)"],
  ],
  ufo: [
    ["M26 30L19 43Q36 46 53 43L46 30", "color-mix(in srgb,var(--lv3) 36%,transparent)"],
    ["M19 21C20 0 52 0 53 21Z", "color-mix(in srgb,var(--lv2a) 40%,transparent)"],
    ["M29 13L31 16M43 13L41 16M34 17Q36 19 38 17M33 36V40M39 36V40"],
    ["M6 25C6 16 66 16 66 25C66 37 6 37 6 25Z", "color-mix(in srgb,var(--lv1) 50%,transparent)"],
    ["M16 25H18M25 27H27M35 28H37M45 27H47M54 25H56"],
  ],
  planet: [
    ["M19 24A17 17 0 1 1 53 24A17 17 0 1 1 19 24Z", "color-mix(in srgb,var(--lv3b) 44%,transparent)"],
    ["M18 24C-16 48 83 21 54 15C90 11 36 39 11 37Q-1 35 18 24Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
    ["M28 18V21M39 16V19M32 22Q35 25 37 21M53 4V10M50 7H56M60 33V41M56 37H64"],
  ],
  boot: [
    ["M18 12H40L39 23Q40 27 50 27Q59 27 59 37H17Z", "color-mix(in srgb,var(--lv3) 53%,transparent)"],
    ["M14 8Q14 6 17 6H41Q44 6 44 8V13H14ZM16 36H60V41H33L30 39H27V41H16Z", "color-mix(in srgb,var(--bad) 50%,transparent)"],
    ["M34 18H42M34 23H42M36 28L42 25M43 31L46 27M23 17V25M12 30L7 28M12 34H5M12 38L9 40"],
  ],
  toast: [
    ["M17 23C5 15 16 5 27 7Q36 3 45 7C56 5 67 15 55 23V38Q55 42 51 42H21Q17 42 17 38Z", "color-mix(in srgb,var(--lv3) 57%,transparent)"],
    ["M21 21Q11 12 27 11Q36 7 45 11Q61 12 51 21V38H21Z", "color-mix(in srgb,var(--lv3) 40%,transparent)"],
    ["M32 13L42 15L40 22L30 20Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
    ["M27 25V28M42 27Q45 23 48 27M32 30Q36 36 40 30M60 31L63 30M61 36L65 38M11 28L8 26"],
  ],
  flask: [
    ["M29 9V19L16 36Q12 43 21 43H51Q60 43 56 36L43 19V9Z", "color-mix(in srgb,var(--lv2b) 22%,transparent)"],
    ["M23 27Q29 23 36 27Q43 31 49 27L56 36Q60 43 51 43H21Q12 43 16 36Z", "color-mix(in srgb,var(--lv2a) 50%,transparent)"],
    ["M27 5H45V9H27ZM35 21a2 2 0 1 0 4 0a2 2 0 1 0-4 0M49 15a3 3 0 1 0 6 0a3 3 0 1 0-6 0M56 6a2 2 0 1 0 4 0a2 2 0 1 0-4 0", "color-mix(in srgb,var(--lv2a) 48%,transparent)"],
    ["M27 32V35M45 32V35M33 36Q36 40 39 36"],
  ],
  duck: [
    ["M40 23C29 8 53 0 56 15Q58 21 51 25C60 45 16 48 10 22Q19 28 24 24Q32 20 40 23Z", "color-mix(in srgb,var(--lv3) 55%,transparent)"],
    ["M55 16Q61 19 65 16Q64 23 54 22Z", "color-mix(in srgb,var(--lv3b) 58%,transparent)"],
    ["M23 29Q30 24 39 30Q37 39 23 29Z", "color-mix(in srgb,var(--lv3b) 50%,transparent)"],
    ["M49 15V17M11 40Q16 37 21 40M6 35H13M50 40Q55 37 60 40"],
  ],
};


/** @type {Record<string, [string, string?][]>} */
const lab = {
  vial: [
    ["M25 5H47V13H25Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M30 8v3M36 8v3M42 8v3M29 13v3l-5 4v20q0 3 3 3h18q3 0 3-3V20l-5-4v-3"],
    ["M30 22v2M42 22v2M34 25q2 3 4 0"],
    ["M24 30q6-3 12 0t12 0v10q0 3-3 3H27q-3 0-3-3Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
  ],
  drop: [
    ["M36 4C32 14 22 20 22 29a14 14 0 0 0 28 0C50 20 40 14 36 4Z", "color-mix(in srgb,var(--lv2b) 60%,transparent)"],
    ["M31 19q-4 4-4 8M32 29v1M42 29v1M34 34q3 4 6 0M16 19l-4-3M56 19l4-3M15 27h-5M57 27h5"],
  ],
  stirrer: [
    ["M16 33H56l4 9H12Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M22 33V10l-4-4h32v27M19 38h7M45 37h6"],
    ["M22 15q10 0 14 6 4-6 14-6v18H22Z", "color-mix(in srgb,var(--lv2b) 60%,transparent)"],
    ["M30 27l11-3q4 1 1 4l-11 3q-4-1-1-4Z"],
  ],
  peak: [
    ["M7 38h7c9 0 6-14 10-14s2 14 7 14C37 38 35 6 40 6S43 38 50 38h15Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M53 9q0 6 6 7-6 1-6 7-1-6-6-7 5-1 6-7Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
  ],
  water: [
    ["M26.5 24.4l-5.6 4.3M45.5 24.4l5.6 4.3"],
    ["M24 17a12 12 0 1 0 24 0a12 12 0 1 0-24 0", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M8.4 33a7 7 0 1 0 14 0a7 7 0 1 0-14 0M49.6 33a7 7 0 1 0 14 0a7 7 0 1 0-14 0", "color-mix(in srgb,var(--lv2b) 40%,transparent)"],
    ["M31 15v1M41 15v1M34 20q2 3 4 0"],
  ],
  glove: [
    ["M27 42v-6L15 23q-1-5 4-3l7 6-4-15q2-5 5-1l4 10-1-13q2-5 5-1l2 13 2-12q3-4 5 1l-1 13 4-8q4-3 5 1l-4 17-4 6v5Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M27 38h17M27 26q6 0 7 6M15 13l-4-2M55 8l3-3"],
  ],
  crystal: [
    ["M30 42L11 25l1-10 14 5ZM42 42l3-20 13-6 2 11-16 15Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M30 42L25 16 36 4l10 12-4 26Z", "color-mix(in srgb,var(--lv4) 60%,transparent)"],
    ["M25 16l11 6 10-6M36 4v38M12 15l16 16M58 16L44 33"],
  ],
  ion: [
    ["M20 24a16 16 0 1 0 32 0a16 16 0 1 0-32 0", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M29 24h14M36 17v14M14 24h-5M17 13l-4-3M17 35l-4 3M58 24h5M55 13l4-3M55 35l4 3"],
  ],
  centrifuge: [
    ["M17 19Q36-9 55 19Z", "color-mix(in srgb,var(--lv2b) 40%,transparent)"],
    ["M13 21l5 22h36l5-22Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M24 13l5 6M48 13l-5 6M36 11v8M13 21l4-2h38l4 2M21 27h19v10H21ZM45 32a3 3 0 1 0 6 0a3 3 0 1 0-6 0M25 32h3l2-2 2 4 2-2h2"],
  ],
  protein: [
    ["M8 28Q10 5 22 12T44 30Q54 40 63 17L61 30Q56 46 43 39L20 21Q14 15 8 28Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M12 33Q17 50 26 36L41 9Q51-3 55 16Q49 8 45 18L31 41Q17 50 12 33Z", "color-mix(in srgb,var(--lv4) 60%,transparent)"],
  ],
  tube: [
    ["M40 5l17 10-2 4L38 9ZM40 10L25 33a7 7 0 0 0 12 7L52 17"],
    ["M39 17v1M43 21v1M36 21v1"],
    ["M30 25q5-2 14 4l-7 11a7 7 0 0 1-12-7Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
  ],
  isotopes: [
    ["M10 41h52"],
    ["M17 41V6h8v35Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M32 41V19h8v22Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M47 41V30h8v11Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
  ],
  electron: [
    ["M13 36C7 22 53 1 59 12S19 49 13 36ZM13 12C7 26 53 47 59 36S19-1 13 12Z"],
    ["M25 24a11 11 0 1 0 22 0a11 11 0 1 0-22 0", "color-mix(in srgb,var(--lv1) 80%,transparent)"],
    ["M31 24h10"],
  ],
};
/** @type {Record<string, [string, string?][]>} */
const extra = {
  seed: [
    ["M36 29Q39 14 56 10Q54 26 36 25Q19 27 16 6Q35 7 36 25Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M36 25C12 28 24 48 40 41Q54 34 36 25Z", "color-mix(in srgb,var(--lv3b) 60%,transparent)"],
    ["M26 16L36 25L47 17M30 33v2M40 31v2M34 36q2 3 4 0"],
  ],
  acorn: [
    ["M21 20Q21 39 36 43Q51 39 51 20Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
    ["M18 21Q19 1 36 12Q53 1 54 21Z", "color-mix(in srgb,var(--lv3b) 60%,transparent)"],
    ["M36 12Q37 5 42 5M24 16l2-2M32 17l2-2M45 14l2 2M29 27v2M43 27v2M33 31q3 5 6 0"],
  ],
  pinecone: [
    ["M22 17Q20 9 29 10Q36 3 43 10Q52 9 50 17Q56 24 49 28Q49 36 43 36Q41 41 36 43Q31 41 29 36Q23 36 23 28Q16 24 22 17Z", "color-mix(in srgb,var(--lv3b) 60%,transparent)"],
    ["M22 17l7 6 7-6 7 6 7-6M23 28l5 2 8-6 8 6 5-2M29 36l7-5 7 5M29 10l7 5 7-5M36 7Q35 4 41 4"],
  ],
  petal: [
    ["M19 41Q10 1 36 12Q53-5 57 18Q55 39 19 41Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M14 43Q31 36 40 22M22 34V24M27 37L43 31"],
  ],
  mushroom: [
    ["M28 22Q14 46 36 43Q58 46 44 22Z", "color-mix(in srgb,var(--lv3) 40%,transparent)"],
    ["M14 25C5 23 23 5 36 5S67 23 58 25Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M21 19h2M28 13h3M37 18h4M47 13h1M52 20h2M30 31v2M42 31v2M33 35q3 5 6 0"],
  ],
  fig: [
    ["M36 5C36 17 17 14 17 31C17 48 55 48 55 31C55 14 40 19 40 5Z", "color-mix(in srgb,var(--lv1) 50%,transparent)"],
    ["M37 17C15 29 24 39 36 39S55 29 37 17Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M31 28v2M42 28v2M36 23v2M34 34h4"],
  ],
  berry: [
    ["M34 14Q16 15 19 5Q29 4 34 14Q42 1 54 7Q48 18 34 14Z", "color-mix(in srgb,var(--lv2a) 60%,transparent)"],
    ["M20 27a16 16 0 1 0 32 0a16 16 0 1 0-32 0Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M29 18l4 1 3-4 3 4 4-1-7 6ZM29 29v2M43 29v2M33 33q3 5 6 0"],
  ],
  crane: [
    ["M6 17L29 24L45 30L36 42L30 33ZM45 30L53 8L65 14H56L48 35L36 42Z", "color-mix(in srgb,var(--lv2b) 30%,transparent)"],
    ["M29 24L17 5L45 30L30 33Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M36 22L48 8L43 28M55 12h1"],
  ],
  bubble: [
    ["M18 24a18 18 0 1 0 36 0a18 18 0 1 0-36 0Z", "color-mix(in srgb,var(--lv2b) 30%,transparent)"],
    ["M23 20Q25 12 33 11M29 23v2M43 23v2M34 30a2 2 0 1 0 4 0a2 2 0 1 0-4 0M59 6v8M55 10h8M12 30v6M9 33h6"],
  ],
  parachute: [
    ["M10 22C13-1 59-1 62 22Q53 16 45 22Q36 16 27 22Q19 16 10 22Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M27 22Q36-10 45 22M10 22L30 35L27 22M62 22L42 35L45 22"],
    ["M28 35H44L42 43H30Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
  ],
  note: [
    ["M24 31V11L53 5V31C50 44 25 37 38 29Q43 26 48 28V14L29 18V35C25 49 2 41 14 33Q17 30 24 31Z", "color-mix(in srgb,var(--lv1) 50%,transparent)"],
    ["M12 11v9M8 16h8M61 21v6M58 24h6"],
  ],
  pinwheel: [
    ["M36 23L20 9L36 5ZM36 23L52 37L36 41Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M36 23L50 7L54 23ZM36 23L22 39L18 23Z", "color-mix(in srgb,var(--lv2b) 60%,transparent)"],
    ["M38 31L45 44M33 23a3 3 0 1 0 6 0a3 3 0 1 0-6 0Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
  ],
  anvil: [
    ["M6 11H25V7H59V22Q40 26 57 36V41H21V36Q38 25 24 23Q12 23 6 11Z", "color-mix(in srgb,var(--muted) 60%,transparent)"],
    ["M25 11V23M25 16H59M32 36H48M35 21v2M48 21v2M39 24q3 5 6 0"],
  ],
  cup: [
    ["M52 20C71 14 65 34 49 33L51 28Q63 27 52 24Z", "color-mix(in srgb,var(--lv2b) 60%,transparent)"],
    ["M15 17H53Q53 40 34 40Q15 40 15 17Z", "color-mix(in srgb,var(--lv2b) 30%,transparent)"],
    ["M12 40Q34 46 56 40M26 26v2M42 26v2M31 30q3 5 6 0M28 13C33 10 23 8 28 5M38 13C43 10 33 8 38 5"],
  ],
  dice: [
    ["M16 14L37 5L56 14V35L35 43L16 34Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M16 14L35 22L56 14V35L35 43V22", "color-mix(in srgb,var(--lv1) 50%,transparent)"],
    ["M35 13h2M21 21h1M25 27h1M29 33h1M40 34h1M50 21h1"],
  ],
  yarn: [
    ["M18 24a18 18 0 1 0 36 0a18 18 0 1 0-36 0Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M20 16Q36 20 41 41M24 11Q43 19 46 39M31 7Q48 13 51 33M19 30L28 21M22 35L32 25M27 39L35 30M49 10L45 15M53 16L49 21M49 36Q59 46 64 37"],
  ],
  cat: [
    ["M19 19L16 5L31 14H41L56 5L53 19C69 50 3 50 19 19Z", "color-mix(in srgb,var(--lv3) 60%,transparent)"],
    ["M27 23v2M45 23v2M33 27h6l-3 3ZM36 30q-3 6-7 2M36 30q3 6 7 2M22 29L9 26M22 32L9 34M50 29L63 26M50 32L63 34"],
  ],
  astronaut: [
    ["M17 25a19 19 0 1 0 38 0a19 19 0 1 0-38 0Z", "color-mix(in srgb,var(--lv2b) 30%,transparent)"],
    ["M24 25C24 10 48 10 48 25S24 40 24 25ZM13 20h5v11h-5ZM54 20h5v11h-5Z", "color-mix(in srgb,var(--lv1) 60%,transparent)"],
    ["M28 20Q30 17 34 17M29 23v2M43 23v2M33 28q3 5 6 0M32 40H40M9 6v8M5 10h8M62 34v8M58 38h8"],
  ],
  jellyfish: [
    ["M20 26Q14 36 24 40M30 26C35 34 22 37 30 43M40 26C35 34 48 37 40 43M50 26Q56 36 46 40"],
    ["M15 26C15-2 57-2 57 26Q52 32 47 26Q41 32 36 26Q31 32 25 26Q20 32 15 26Z", "color-mix(in srgb,var(--bad) 60%,transparent)"],
    ["M29 16v2M43 16v2M33 19q3 5 6 0"],
  ],
};
const sketches = { ...fruit, ...odd, ...lab, ...extra };
export const guests = ["apple", "pear", "ball", "sleeper", "acrobat", ...Object.keys(sketches)];

// Falling, bouncing, heavy, soft, gliding, spinning and floating.
// Terminal speed (0 means ballistic), bounce, ground friction, gust gain, squash.
const profiles = [
  [0,.23,7,1,.04], [0,.61,4,1.3,.16], [0,0,20,.38,0],
  [0,.08,12,1,.28], [80,0,9,1.7,0], [100,.1,10,1.6,0], [45,.06,8,2,.07]
];
const groups = [
  "", "ball lemon orange planet duck grape berry mushroom ion dice yarn",
  "sleeper boot pineapple anvil crystal centrifuge cup", "toast fig drop acrobat cat",
  "plane umbrella crane note petal", "pinwheel", "seed feather ghost ufo bubble parachute jellyfish astronaut glove electron"
].map(ids => ids.split(" "));

/** @param {string} id */
function profile(id) {
  return profiles[Math.max(0, groups.findIndex(g => g.includes(id)))];
}
/** @param {string} id */
export function windGain(id) { return profile(id)[3]; }

let age = 0, impact = 0;
/** @param {Body} b @param {string} kind @param {number} side @param {number} room */
export function launch(b, kind, side, room) {
  age = impact = 0;
  const dir = kind === "plane" ? 1 : side;
  const speed = kind === "ball" ? 126 : kind === "plane" ? 95 : 45 * windGain(kind);
  b.x = -dir * Math.min(room * .85, speed * .5);
  b.vx = speed * dir;
  b.omega = (kind === "toast" ? 9 : 2) * dir;
}

let deck = "";
/** @param {number} count @param {number} previous */
export function drawIndex(count, previous) {
  const key = "mzlab.home.deck64";
  if (!deck) {
    try { localStorage.removeItem(key); } catch {} // legacy copy: this order lives only for the tab session now
    try { deck = sessionStorage.getItem(key) || ""; } catch {}
  }
  // One character per index. Retain the last draw across reloads at a cycle boundary.
  const valid = deck.length <= count && [...deck].every(c => c.charCodeAt(0) >= 48 && c.charCodeAt(0) < 48 + count);
  if (!valid || new Set(deck).size !== deck.length) deck = "";
  if (deck.length < 2) {
    const last = deck ? deck.charCodeAt(0) - 48 : previous;
    const ids = Array.from({length:count}, (_,i) => i);
    for (let i = count - 1; i > 0; --i) {
      const j = Math.floor(Math.random() * (i + 1));
      [ids[i], ids[j]] = [ids[j], ids[i]];
    }
    if (ids[0] === last) {
      const j = 1 + Math.floor(Math.random() * (count - 1));
      [ids[0], ids[j]] = [ids[j], ids[0]];
    }
    deck = ids.map(i => String.fromCharCode(i + 48)).join("");
  } else deck = deck.slice(1);
  try { sessionStorage.setItem(key, deck); } catch {}
  return deck.charCodeAt(0) - 48;
}

/** @param {string} kind @param {(d:string,color?:string)=>SVGPathElement} path */
function drawSketch(kind, path) {
  const parts = sketches[kind].map(([d,c]) => path(d,c));
  const last = parts[parts.length-1];
  last.style.transformOrigin = "36px 26px";
  if (kind === "drop" || kind === "watermelon" || kind === "flask" || kind === "crystal" || kind === "lemon") {
    const fx = path(kind === "watermelon" ? "M30 32l-1-2M42 32l1-2" : "M31 22a2 2 0 1 1 0 .1M43 20a1 1 0 1 1 0 .1");
    fx.style.transformOrigin = "36px 32px";
    return (/** @type {number} */ t) => {
      fx.style.opacity = t < 0 ? "0" : String(1-t);
      fx.style.transform = `translateY(${-14*t}px) scaleX(${1+3*t})`;
    };
  }
  if (!["pinwheel","protein","jellyfish","electron","peak","isotopes","cherry","vial","tube","stirrer"].includes(kind)) return null;
  return (/** @type {number} */ t) => {
    const pulse = t < 0 ? Math.sin(age*10) : Math.sin(t*7)*(1-t);
    if (kind === "vial" || kind === "tube") last.style.transform = `skewY(${pulse*9}deg)`;
    if (kind === "stirrer") last.style.transform = `rotate(${Math.max(t,0)*720}deg)`;
    if (kind === "cherry") {
      parts[2].style.transform = `translateX(${pulse*3}px)`;
      parts[3].style.transform = `translateX(${-pulse*3}px)`;
    }
    if (kind === "pinwheel") {
      for (const p of [parts[0],parts[1]]) {
        p.style.transformOrigin = "36px 23px";
        p.style.transform = `rotate(${t < 0 ? age*480 : 360*t}deg)`;
      }
    }
    if (kind === "protein") last.style.transform = `scaleX(${1+.16*pulse})`;
    if (kind === "jellyfish") parts[0].style.transform = `translateX(${pulse*4}px)`;
    if (kind === "electron") {
      parts[0].style.transformOrigin = "36px 24px";
      parts[0].style.transform = `rotate(${t < 0 ? age*180 : 360*t}deg)`;
    }
    if (kind === "peak") parts[0].style.transform = `skewX(${pulse*5}deg)`;
    if (kind === "isotopes") parts.forEach((p,i) => { p.style.transform = `translateY(${-Math.abs(pulse)*i*2}px)`; });
  };
}

/** @param {SVGSVGElement} svg @param {string} kind */
export function drawGuest(svg, kind) {
  svg.replaceChildren();
  /** @param {string} d @param {string} [color] */
  function path(d, color = "none") {
    const p = document.createElementNS("http://www.w3.org/2000/svg", "path");
    p.setAttribute("d", d);
    p.style.fill = color;
    svg.appendChild(p);
    return p;
  }
  const tint = "color-mix(in srgb,var(--accent) 23%,transparent)";
  if (kind in sketches) return drawSketch(kind, path);
  if (kind === "apple" || kind === "pear") {
    const apple = kind === "apple";
    path(apple ?
      "M36 13C14 3 16 32 27 41Q30 44 36 41C47 50 58 22 50 14Q46 8 36 13Z" :
      "M35 10C29 10 31 18 24 25C12 46 55 51 51 31C50 25 44 23 43 16Q41 9 35 10Z",
      apple ? "color-mix(in srgb,var(--bad) 38%,transparent)" : "color-mix(in srgb,var(--lv2a) 42%,transparent)");
    path("M36 13Q36 6 31 3M36 10Q38 2 47 3Q44 10 36 10Z", "var(--lv2a)");
    path(apple ? "M25 23Q25 18 29 17" : "M26 33Q26 29 29 27", "none").style.stroke = "var(--panel)";
  } else if (kind === "ball") {
    path("M36 7a18 18 0 1 1 0 36a18 18 0 1 1 0-36Z", tint);
    path("M23 13Q39 20 48 38M18 26Q32 37 40 29T50 14M34 7Q29 19 39 27T46 40");
    path("M25 20Q26 16 30 14").style.stroke = "var(--panel)";
  } else if (kind === "sleeper") {
    // A sleepy little rain cloud.
    path("M22 39C5 39 6 19 19 21C17 12 26 9 31 13C40 1 56 10 54 21C68 21 66 40 51 39Q38 43 22 39Z", tint);
    path("M23 25q3 5 7 0M42 25q4 5 7 0M34 31a2 2 0 1 0 4 0a2 2 0 1 0-4 0M55 12h5l-5 5h5M62 3h7l-7 7h7");
    path("M19 30h4M49 30h4").style.stroke = "var(--bad)";
    const dust = path("M3 42l4 1M7 36l4 3M14 42h2M56 42h2M61 39l4-3M65 43l4-1");
    dust.style.transformOrigin = "36px 44px";
    return (/** @type {number} */ t) => {
      dust.style.opacity = t >= 0 && t < 1 ? String(1 - t) : "0";
      dust.style.transform = 'scale(' + (.62 + .38 * Math.min(1, Math.max(0, t))) + ')';
    };
  } else {
    path("M30 11a6 6 0 1 1 12 0a6 6 0 1 1-12 0M31 20Q36 17 41 20L40 34H32Z", tint);
    path("M34 12q2 2 4 0M31 21L23 17L18 9M41 21L49 17L54 9");
    const legs = [path("M34 34L22 38L9 40L7 36"), path("M38 34L50 38L63 40L65 36")];
    legs.forEach(p => { p.style.transformOrigin = "36px 34px"; p.style.strokeWidth = "2.5"; });
    return (/** @type {number} */ t) => {
      const a = 48 * Math.max(0, Math.min(1, -t));
      legs[0].style.transform = "rotate(" + a + "deg)";
      legs[1].style.transform = "rotate(" + -a + "deg)";
    };
  }
  return null;
}

/** @param {Body} b @param {string} kind @param {number} dt */
export function stepGuest(b, kind, dt) {
  const [terminal, bounce, friction] = profile(kind);
  age += dt;
  const airborne = b.y < 0 || b.vy < 0;
  if (airborne) {
    // Shared gravity. Integrate linear drag analytically even on a slow frame.
    const g = 1050;
    // Turn over at the top before the canopy catches the air on the way down.
    const drag = terminal && b.vy < 0 ? 140 : terminal;
    b.vy = drag ? drag + (b.vy - drag) * Math.exp(-g * dt / drag) : b.vy + g * dt;
    if (terminal) {
      const aim = kind === "plane" ? 86 : 75 * Math.cos(age * (kind === "feather" ? 4 : 6));
      b.vx += (aim - b.vx) * 4 * dt;
    } else b.vx *= Math.exp(-dt);
  } else b.vx *= Math.exp(-(kind === "banana" ? 3 : friction) * dt);
  b.x += b.vx * dt;
  b.y += b.vy * dt;
  if (kind === "toast" && airborne) b.angle += dt * 14;
  else {
    b.omega += (-42 * b.angle - 8 * b.omega + .09 * b.vx) * dt;
    b.angle += b.omega * dt;
  }
  if (b.y < 0 || !airborne) return false;
  b.y = 0;
  if (kind === "toast") b.angle -= Math.round(b.angle / (2*Math.PI)) * 2*Math.PI;
  impact = Math.min(1, b.vy / 400);
  if (kind === "banana" && impact > .2) b.vx *= 3;
  b.vy = b.vy > 65 ? -bounce * b.vy : 0;
  return impact > .09;
}

/** @param {string} id @param {number} t */
export function squash(id, t) {
  return t < 1 ? profile(id)[4] * impact * Math.sin(t * Math.PI) : 0;
}
