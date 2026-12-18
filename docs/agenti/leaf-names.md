# Opening specimens and their names (`leaf-snow.js`, `leaf-names.js`, #5818)

The empty file list shows one seasonal specimen at a time (`leaf-wind.js`, forms in `leaf-guests.js` and `leaf-snow.js`). The specimen that rests carries a name tooltip: the existing program tooltip (`tooltip.js`), armed on the SVG as `data-tip` only while the object rests, 700 ms of rest (`#fl-hint`), cleared by the event `qtip:hide` when the object moves, is replayed or replaced. No timer or pointer listener of its own, no touch-only popup.

## Winter: 20 snow crystals, one Magono and Lee class each
Source: Magono, C. and Lee, C. W. (1966), Meteorological classification of natural snow crystals, J. Fac. Sci. Hokkaido Univ. Ser. VII 2(4), 321-335 (Hokkaido University repository, huscap 8672). Codes and English names are the ones of its Table 1 and plate captions, checked against the paper. The paper spells «skelton»; we do not use that class. The drawings are stylised: they show the diagnostic feature of the class, not a photograph.

| Id | Code | Name |
|---|---|---|
| snow-0 to snow-5 | P1a to P1f | hexagonal plate, sectorlike branches, broad branches, stellar, ordinary dendritic, fernlike |
| snow-6 to snow-9 | P2a to P2d | stellar with plates at ends, stellar with sectorlike ends, dendritic with plates at ends, dendritic with sectorlike ends |
| snow-10 to snow-12 | P2e to P2g | plate with simple, sectorlike, dendritic extensions |
| snow-13, snow-14 | P3a, P3b | broad branch and dendritic crystal with 12 branches |
| snow-15 to snow-19 | C1e, C1f, N1a, CP1a, C1d | solid column, hollow column, elementary needle, column with plates, hollow bullet |

The tooltip reads «name · code». Texts are in `lang/en/leaf-names.js` (English only, like the rest of the program); keys `leaf.snow.<code>`.

## Not done yet
Spring flowers, summer seeds and autumn leaves still use generic forms without a name. The owner asks for 20 real species per season, each with its scientific name; they come in separate changes (one per season). A fruit is not a seed (a samara is a fruit): the label must name the part drawn.
