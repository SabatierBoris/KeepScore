# PROTOTYPE: scoring screen (throwaway, never merge)

Question: [What does the scoring screen look like?](https://github.com/SabatierBoris/KeepScore/issues/10)

Four variants of the scoring screen, each in Free scoring and Round scoring,
with 2 to 16 players. State lives in memory only.

Open `index.html` in a browser, or from a phone on the same network:

    python3 -m http.server 8000 --directory prototypes/scoring-screen

The bar at the bottom is not part of the design. It switches variant, mode and
number of players. The URL hash holds the same choice, for example
`#b-rounds-8` (d = Original, a = List, b = Tiles, c = Scoresheet).

Variant D follows the original KeepScore: one card per player, one column in
portrait and two in landscape. Holding + or - opens a popup with preset amounts
that add up. The original's defaults (-1, +1, +5, +10) come from
`CONSTANT_pref_button_*_default` in its `res/values/strings.xml`.

Decided since: the presets are +1, +5, +10 and +20. Tap a player's name to change
the name or the optional colour.
