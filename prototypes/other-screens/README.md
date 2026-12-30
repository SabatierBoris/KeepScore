# PROTOTYPE: screens other than scoring (throwaway, never merge)

Question: [What do the other screens look like, and how do you move between them?](https://github.com/SabatierBoris/KeepScore/issues/19)

Four variants on one page. State lives in memory only: reloading resets it.

Open `index.html` in a browser, or from a phone on the same network:

    python3 -m http.server 8000 --directory prototypes/other-screens

- `#d` Chosen (default): A's pages, with C's new Match form and finished Match
- `#a` Pages: the Match list is home, each task is a page behind a menu
- `#b` Tabs: a Match has tabs for Scores, History, Players and Match
- `#c` Table first: opens on the current Match, other Matches in a drawer

The yellow bar is not part of the design. It switches variant, stands in for
Android's Back, and loads situations such as first launch or a failed save.

The scoring cards come from the `prototype/scoring-screen` branch.
