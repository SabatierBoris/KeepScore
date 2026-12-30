# PROTOTYPE: scoring screen (throwaway, never merge)

Question: [What does the scoring screen look like?](https://github.com/SabatierBoris/KeepScore/issues/10)

Three variants of the scoring screen, each in Free scoring and Round scoring,
with 2 to 16 players. State lives in memory only.

Open `index.html` in a browser, or from a phone on the same network:

    python3 -m http.server 8000 --directory prototypes/scoring-screen

The bar at the bottom is not part of the design. It switches variant, mode and
number of players. The URL hash holds the same choice, for example
`#b-rounds-8` (a = List, b = Tiles, c = Scoresheet).
