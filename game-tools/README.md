# Game tools

Tools that connect Path of Building to the running game. Each one is a crate here
(a workspace member) that does the game side; the app evaluates and draws.

| Tool | What it does |
| --- | --- |
| [Loupe](loupe/) | Press Shift+C over an item in Path of Exile 2 to see what it would change on the build open in Path of Building: an upgrade, sidegrade or downgrade, with PoB's stat differences for each slot it fits. |

## Loupe

- Runs while Path of Building is open with a build loaded; turn it off or change the hotkey under
  Options > Loupe. The hotkey is only taken while Path of Exile 2 is the foreground window;
  elsewhere it types as usual.
- The game copies the item (Ctrl+C, or Ctrl+Alt+C with advanced copy); the clipboard text from
  before is put back.
- The overlay closes on Esc, when the mouse moves away, when the game loses focus, or after
  30 seconds. It needs the game in windowed or borderless fullscreen.
- `pob --build <build.xml> --loupe-item <item.txt>` shows the overlay for copied item text
  without the game.
