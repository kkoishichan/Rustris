# Rustris

[![CI](https://img.shields.io/github/actions/workflow/status/kkoishichan/Rustris/rust.yml?branch=main&label=CI&style=flat-square&logo=github&logoColor=white)](https://github.com/kkoishichan/Rustris/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/rustris?style=flat-square&logo=rust&logoColor=white)](https://crates.io/crates/rustris)
[![Release](https://img.shields.io/github/v/release/kkoishichan/Rustris?style=flat-square&logo=github&logoColor=white)](https://github.com/kkoishichan/Rustris/releases)
[![License](https://img.shields.io/badge/License-GPL--3.0-green?style=flat-square&logo=opensourceinitiative&logoColor=white)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.85-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)

A guideline-compliant terminal Tetris with LAN multiplayer support.

## Install

```sh
cargo install rustris
```

Or build from source:

```sh
git clone https://github.com/kkoishichan/Rustris.git
cd Rustris
cargo run --release
```

> Requires Rust 2024 edition (1.85+). On Linux, building needs `pkg-config` and `libasound2-dev` (or equivalents).

## Recommended Terminal Settings

The classic style renders blocks as `██` (two full-block characters), and the fancy one paints with halves and quarters of `█`. For correct appearance, the terminal should use:

- **Font**: Monospace with full Unicode support (JetBrains Mono, Cascadia Code, Fira Code, etc.)
- **Line height**: 1.0 (extra line spacing causes horizontal gaps between blocks)
- **Letter spacing**: 0 (extra spacing breaks block and border alignment)

| Terminal | Where to check |
| -------- | -------------- |
| Kitty | `modify_font cell_height 0px` |
| Windows Terminal | Settings > Profile > Appearance |
| iTerm2 | Profiles > Text > Character/Line spacing: 100% |

The window should have at least 80 columns and 30 rows. In a lower one, down to 23 rows, the title is left out. In a narrower one, down to 34 columns, whatever does not fit on the right is cut off. The [fancy style](#styles) needs 80 columns and 24 rows.

With a Chinese, Japanese or Korean locale, GNU screen tears the title and the match screen apart, because it takes the characters of boxes and blocks for twice as wide as they are. The line `cjkwidth off` in `~/.screenrc` cures that.

The classic style takes its colors from the fixed part of the 256-color palette, so they look the same with every color theme, dark or light. The fancy style mixes its own. If the terminal does not say that it can show them (`COLORTERM=truecolor`), the closest ones of the palette take their place.

Holding a key works best where the terminal reports when it is released: on Windows, and in terminals with the [kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) such as kitty, foot, Ghostty and Alacritty. In all others, and inside tmux, a held key repeats as fast as set in the keyboard settings of your system, so DAS and ARR cannot be set in the game, and for Soft only 0 makes a difference. The same is true in some terminals on Windows. The Advanced page of the settings says so if yours is one of them.

## Game Modes

<p align="center">
  <img src="assets/demo_solo.gif" alt="Solo gameplay">
</p>

| Mode     | Objective                                                    |
| -------- | ------------------------------------------------------------ |
| Marathon | Clear a target number of lines (default 150)                 |
| Sprint   | Clear lines (default 40) as fast as possible                 |
| Ultra    | Score as high as possible within a time limit (default 120s) |
| Endless  | Play with no goal, until game over or until you end the game |
| Zen      | Take it easy: no goal, no hurry and no game over             |
| Versus   | LAN 1v1 - send garbage lines to your opponent                |

In Zen, the pieces never fall faster than at the start. When there is no room for another one, the board is emptied, and the game goes on. There is nothing to win either: no result, and no records.

## Styles

The setting **Style** decides what the game looks and sounds like. The screens and the keys are the same in both styles.

- **CLASSIC**: lines and blocks on the background of your terminal, with the sound of an old console.
- **FANCY**: boards that stand like towers in a landscape. Every mode has a place of its own, every level is another hour of the night, and the sun shows how far you have come. Strings, bells and drums play in a wide room, and can already be heard from afar in the menus. In windows with at least 150 columns (158 in a match) and 46 rows, the blocks are twice as large. In windows with less than 80 columns or 24 rows, the classic look takes over.

## Music

Every mode has a tune of its own, and all of them are old enough to belong to everybody:

| Mode     | Tune                                           |
| -------- | ---------------------------------------------- |
| Marathon | Korobeiniki, a Russian folk song               |
| Sprint   | Edvard Grieg: In the Hall of the Mountain King |
| Ultra    | Drunken Sailor, a sea shanty                   |
| Endless  | Johann Sebastian Bach: Prelude in C major      |
| Zen      | Erik Satie: Gymnopédie No. 1                   |
| Versus   | Wolfgang Amadeus Mozart: Turkish March         |

The further a game has come, the faster the tune gets and the more instruments join in. When the stack is close to the top, everybody hurries, except in Zen. Most sound effects take their notes from the chord that is being played. There are no sound files: everything is made while it plays.

## Versus Mode (LAN Multiplayer)

<p align="center">
  <img src="assets/demo_pvp.gif" alt="Versus gameplay">
</p>

Play 1v1 over a local network. One player hosts, the other joins.

### Quick Start

Start the game and select **Versus** mode from the menu. One player selects **Host** and confirms the port. The lobby screen then shows the host's LAN IP (if not, look it up in the network settings of your system). The other player selects **Join** and enters this IP; the port only needs to be changed if the host has done so. The terminal bell calls players back from another window when somebody joins or wants a rematch.

Both players should use the same version, which is shown on the Help page. If the versions do not fit together, the game says who has to update.

### Garbage System

Clearing lines sends garbage to your opponent:

| Clear Type         | Attack |
| ------------------ | ------ |
| Single             | 0      |
| Double             | 1      |
| Triple             | 2      |
| Tetris             | 4      |
| T-Spin Single      | 2      |
| T-Spin Double      | 4      |
| T-Spin Triple      | 6      |
| T-Spin Mini Single | 0      |
| T-Spin Mini Double | 1      |
| Back-to-Back       | +1     |
| Perfect Clear      | 10     |

Combo bonus (added on top): 0-1 combo = +0, 2-3 = +1, 4-5 = +2, 6-7 = +3, 8-10 = +4, 11+ = +5. A Perfect Clear always sends 10 lines, without any bonus.

Pending garbage is absorbed when you clear lines (cancel before send). Uncleared garbage is applied to your board on lock.

The screen shows the same about both players, as mirror images of each other. Between the boards are the matches each of them has won, the pieces on hold, score and lines. A red bar next to a board shows how much garbage is pending for this player.

### Versus Rules

- Every match uses the default rules. DAS, ARR and the speed of soft drops are up to each player and have to be set before the match
- Level is fixed (no level-up during a match)
- Game does not pause; Esc opens a non-blocking Options menu between the boards (gravity and network continue)
- A match ends if the opponent leaves or has not been heard from for 10 seconds
- The matches won are counted until one of the players leaves
- No records are saved for Versus games

## Menu Navigation

All menus use **Up/Down** to navigate, **Left/Right** to change a value or to get to an item beside the current one, **Enter** to select, and **Esc** to go back. **Tab** visits one item after the other. The bottom line of the screen shows the keys.

```
Main Menu
├── Mode              ← Left/Right to switch, Enter to play
├── Records           → Leaderboard (Left/Right to switch mode)
├── Settings          → Settings (mode-specific, style, audio), Restore defaults
│   └── Advanced      → Timing, randomizer, rotation, held keys
├── Help              → Controls reference, version
└── Quit              → Exit

Versus Menu
├── Host              → Port Input
│   ├── Confirm       → Host Lobby
│   ├── Back          → Versus Menu
│   └── Menu          → Main Menu
├── Join              → IP and Port Input
│   ├── Confirm       → Connect (Esc cancels)
│   ├── Back          → Versus Menu
│   └── Menu          → Main Menu
└── Back              → Main Menu

Host Lobby (waiting for player, Esc leads back to the port input)

Cannot Join (connection failed)
├── Retry             → Retry connection
└── Back              → IP and Port Input

Pause (single-player, Esc/P to open, also opens when you switch to another window)
├── Resume            → Resume game (Esc/P also resumes)
├── Settings          → Style, audio, held keys (DAS, ARR, soft drop)
├── Help              → Controls reference
├── Retry             → Restart game (in Sprint and Ultra also R)
└── Menu              → Main Menu (in Endless: End Game → Result)

Result (single-player, beside the final board)
├── Retry             → Restart game (or R)
└── Menu              → Main Menu

Options (versus, Esc/P to open, non-blocking)
├── Continue          → Resume (Esc/P also resumes)
├── Forfeit           → Lose and end match
├── BGM               ← Left/Right/Enter to toggle
└── SFX               ← Left/Right/Enter to toggle

Versus Result (between the final boards)
├── Rematch           → Request rematch, starts once both players want one
└── Menu              → Disconnect, Main Menu
```

## Controls

| Key          | Action                                                     |
| ------------ | ---------------------------------------------------------- |
| Left / Right | Move piece                                                 |
| Down         | Soft drop (+1 per cell)                                    |
| Space        | Hard drop (+2 per cell)                                    |
| Up / X       | Rotate clockwise                                           |
| Z            | Rotate counter-clockwise                                   |
| C            | Hold piece                                                 |
| Esc / P      | Pause (Options in Versus)                                  |
| R            | Retry (after a game, in Sprint and Ultra also when paused) |
| Ctrl+C       | Force quit                                                 |
| Ctrl+L       | Redraw the screen                                          |

A game starts with the first key, or after a second. Rotating, holding and moving already work while the next piece is on its way.

## Features

- **Super Rotation System (SRS)** with full wall kick tables (toggleable)
- **7-bag randomizer** (or pure random)
- **Hold piece** (toggleable)
- **Next queue** preview (0-6 pieces, configurable)
- **Ghost piece** (toggleable)
- **Lock delay** (0-3 s or unlimited) with move/rotate reset (0-30 or unlimited)
- **DAS/ARR** input handling (167 ms / 33 ms by default, down to an instant slide)
- **Soft drop** speed (33 ms per row by default, down to an instant drop)
- **IRS/IHS** - rotate or hold the next piece before it appears
- **Line clear animation** (up to 1 s) and **entry delay** (up to 0.5 s), or none
- **Guideline scoring** - T-Spin (Mini/Full), Back-to-Back, Combo, All Clear
- **Guideline gravity** with level cap setting
- **BGM & SFX** that follow the game (see [Music](#music))
- **Leaderboard** - top 10 for each of the modes from Marathon to Endless, for games by the default rules only (see [Settings](#settings)). Kept in `rustris/records.json` in the data directory of your system, on Linux `~/.local/share`; a damaged file is set aside as `records.json.bak1`
- **Two styles** to choose from (see [Styles](#styles))
- **Automatic pause** when you switch to another window or make this one too small. After a pause, the game goes on after a second or with the next key, in Sprint and Ultra at once
- **LAN Versus** - P2P TCP multiplayer with protocol handshake, garbage system, dual-board rendering, rematch support

## Settings

Changes are kept for the next time, in `rustris/settings.json` in the configuration directory of your system, on Linux `~/.config`. The file only contains what differs from the defaults; if it is damaged, it is set aside as `settings.json.bak1` and all settings have their defaults again. In the menus, a `*` marks every setting that differs from its default, except Style, BGM and SFX.

**Restore defaults** resets everything but Style, BGM and SFX, for all modes. On the Advanced page, it only resets what is there, and during a game or for Versus only DAS, ARR and Soft. **Undo** takes that back, as long as you do not change anything else or leave the page.

Only games by the default rules enter the leaderboard. If the main menu says `Unranked settings`, something else than Style, BGM, SFX, DAS, ARR and Soft has been changed for this mode.

| Setting | Modes             | Range             | Default | Description              |
| ------- | ----------------- | ----------------- | ------- | ------------------------ |
| Level   | Marathon, Endless | 1-20              | 1       | Starting level           |
| Goal    | Marathon          | 10-300 (step 10)  | 150     | Lines to clear           |
| Goal    | Sprint            | 10-100 (step 10)  | 40      | Lines to clear           |
| Time    | Ultra             | 30-300s (step 10) | 120s    | Time limit               |
| Cap     | Marathon, Endless | 1-20 / INF        | 15      | Maximum level            |
| Next    | All but Versus    | 0-6               | 6       | Next queue preview count |
| Ghost   | All but Versus    | ON / OFF          | ON      | Ghost piece visibility   |
| Hold    | All but Versus    | ON / OFF          | ON      | Hold piece               |
| Style   | All               | CLASSIC / FANCY   | CLASSIC | Look and sound           |
| BGM     | All               | ON / OFF          | ON      | Background music         |
| SFX     | All               | ON / OFF          | ON      | Sound effects            |

### Advanced

These apply to all modes but Versus and are fixed during a game:

| Setting | Range                                            | Default | Description                                     |
| ------- | ------------------------------------------------ | ------- | ----------------------------------------------- |
| Lock    | 0-1000ms (step 100), 1500-3000ms (step 500), INF | 500ms   | Lock delay (INF = only hard drops lock a piece) |
| Resets  | 0-15, 20, 25, 30, INF                            | 15      | Moves and turns that restart the lock delay     |
| Flash   | 0-1000ms (step 100)                              | 300ms   | Line clear animation (0 = none)                 |
| Entry   | 0-500ms (step 50)                                | 100ms   | Entry delay (ARE) before the next piece appears |
| Bag     | ON / OFF                                         | ON      | 7-bag randomizer (OFF = pure random)            |
| SRS     | ON / OFF                                         | ON      | Super Rotation System with wall kicks           |

What held keys do is up to each player. It also applies to Versus, and can be changed during a pause. One step is a frame of 1/60 s:

| Setting | Range    | Default | Description                                                 |
| ------- | -------- | ------- | ----------------------------------------------------------- |
| DAS     | 17-333ms | 167ms   | How long to hold Left or Right until the piece slides       |
| ARR     | 0-167ms  | 33ms    | Sliding time per column (0 = straight to the wall)          |
| Soft    | 0-167ms  | 33ms    | Soft drop time per row (0 = straight down, without locking) |

### Troubleshooting

If joining ends with "No answer" or "Host unreachable", the host's firewall is likely blocking incoming TCP connections.

**Linux**

```sh
# firewalld
sudo firewall-cmd --add-port=21711/tcp
# ufw
sudo ufw allow 21711/tcp
# iptables
sudo iptables -I INPUT -p tcp --dport 21711 -j ACCEPT
```

**Windows**

Windows Firewall usually prompts automatically when hosting. If not:

```powershell
netsh advfirewall firewall add rule name="Rustris" dir=in action=allow protocol=tcp localport=21711
```

Or go to **Windows Defender Firewall > Advanced Settings > Inbound Rules > New Rule**, select **Port**, enter `TCP` / `21711`, and allow the connection.

**macOS**

macOS usually prompts automatically when hosting. If not:

```sh
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --add "$(which rustris)"
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --unblockapp "$(which rustris)"
```

Or go to **System Settings > Network > Firewall > Options**, click **+**, and add Rustris to the allowed list.

Replace `21711` with the actual port if you changed it.

## Project Structure

The code is layered. Each layer only uses the ones above it in this list:

```
src/
├── game/                The rules, free of I/O. Callers pass in the time and get back events
│   ├── mod.rs           Game: state, phases (falling, clearing, garbage, entry delay), deadlines
│   ├── control.rs       Player actions, DAS/ARR, input during the entry delay
│   ├── movement.rs      Spawning, hold, movement, rotation (SRS), gravity, lock delay
│   ├── scoring.rs       T-Spin detection, line clears, points, levels
│   ├── garbage.rs       Attack table, garbage queue, cancelling
│   ├── history.rs       What has just happened, for as long as it leaves traces on the screen
│   ├── progress.rs      How far a game has come
│   ├── board.rs         Board queries, removing and inserting rows
│   ├── piece.rs         Pieces, SRS data (rotation states, kick tables), 7-bag
│   ├── settings.rs      Settings with their defaults, ranges and steps
│   ├── snapshot.rs      What the opponent gets to see of a game
│   ├── types.rs         GameMode, Phase, Event
│   └── tests.rs         Tests of whole games
│
├── terminal/            Raw mode, restoring the terminal
│   ├── frame.rs         What the window shows, cell by cell
│   ├── output.rs        Sends only what has changed since the last frame
│   ├── color.rs         Finds the closest colours if the terminal does not know all of them
│   ├── events.rs        Reads the input on a thread of its own
│   ├── keyboard.rs      Which keys are down, as far as the terminal tells
│   ├── signals.rs       Restores the terminal if the game gets killed
│   └── stderr.rs        Keeps messages of sound libraries off the screen
├── audio/               Made while it plays, without waiting for the sound device
│   ├── player.rs        Which song to play when, and how exciting it has to be
│   ├── songs.rs         The tunes, written down
│   ├── notation.rs      Reads what is written there
│   ├── band.rs          Who plays the songs in each style, and how
│   ├── instruments.rs   What the bands play on
│   ├── sfx.rs           The effects, in harmony with the music
│   ├── engine.rs        Mixes everything on the thread of the sound device
│   ├── synth.rs         Waves, strings, filters and the echo of a room
│   └── output.rs        Opens the sound device
├── net/                 Never waits for the network, whatever takes time is polled
│   ├── protocol.rs      NetMessage, protocol version, format and checks of what is received
│   ├── transport.rs     Connection: message framing, buffers, limits
│   ├── handshake.rs     Exchange of version and settings
│   ├── host.rs          Listener, LAN IP detection
│   ├── client.rs        Connecting with a timeout
│   └── error.rs         What can go wrong
├── storage/             JSON files, replaced in one step, damaged ones are set aside
│   ├── records.rs       Leaderboards
│   └── preferences.rs   Settings, style and sound switches
│
├── render/              Turns state into frames, in the style that the player has chosen
│   ├── screen.rs        What there is to see, whatever it looks like
│   ├── panel.rs         Messages and menus
│   ├── board.rs         What a board shows: blocks, falling piece, ghost piece, full lines
│   ├── duel.rs          What is known about the players of a match
│   ├── news.rs          What a game calls out
│   ├── text.rs          How modes, settings, times, errors, ... are written
│   ├── noise.rs         Numbers that look random, but stay the same
│   ├── classic/         Lines and blocks on the background of the terminal
│   │   ├── layout.rs    What all screens share: title, box, key hints
│   │   ├── letters.rs   Large letters
│   │   ├── canvas.rs    Writes text into a part of the window
│   │   ├── playfield.rs Board, next queue, hold: shared by solo.rs and duel.rs
│   │   ├── palette.rs   Colours
│   │   └── ...          A file for each kind of screen
│   └── fancy/           A landscape in which boards stand like towers
│       ├── picture.rs   Pixels, two to a cell, and the text in front of them
│       ├── scenery.rs   The landscapes and the sun
│       ├── look.rs      The colours of every place and hour
│       ├── tower.rs     Board, next queue, hold: shared by solo.rs and duel.rs
│       ├── stage.rs     Where a game calls something out
│       ├── lines.rs     Menus and texts
│       ├── letters.rs   Large letters
│       ├── motion.rs    When things move
│       ├── color.rs     Mixing colours
│       └── ...          A file for each kind of screen
│
├── ui/                  The screens
│   ├── console.rs       Shows menus and reads the answers, keeps the settings
│   ├── session.rs       A running game: clock, keys and sounds around the rules
│   ├── main_menu.rs     Main menu, leaderboard
│   ├── settings.rs      Settings menu with its advanced page
│   ├── help.rs          Controls reference
│   ├── solo.rs          Single-player game, pause, result
│   └── versus/
│       ├── prompt.rs    IP and port input
│       ├── lobby.rs     Hosting and joining
│       └── duel.rs      Countdown, match, options, result, rematch
└── main.rs              Entry point
```

## Dependencies

- [crossterm](https://crates.io/crates/crossterm) - Terminal manipulation
- [rand](https://crates.io/crates/rand) - Bag shuffling and random generation
- [cpal](https://crates.io/crates/cpal) - Access to the sound device
- [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) - Record, settings and network message serialization
- [dirs](https://crates.io/crates/dirs) - Platform data and configuration directory resolution

## License

[GPL-3.0](./LICENSE)
