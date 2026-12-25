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

Everything is drawn with `█` and with halves and quarters of it: blocks, landscapes and large letters. For correct appearance, the terminal should use:

- **Font**: Monospace with full Unicode support (JetBrains Mono, Cascadia Code, Fira Code, etc.)
- **Line height**: 1.0 (extra line spacing causes horizontal gaps between blocks)
- **Letter spacing**: 0 (extra spacing causes vertical gaps)

| Terminal | Where to check |
| -------- | -------------- |
| Kitty | `modify_font cell_height 0px` |
| Windows Terminal | Settings > Profile > Appearance |
| iTerm2 | Profiles > Text > Character/Line spacing: 100% |

The window should have at least 80 columns and 24 rows. A smaller one, down to 34 columns and 23 rows, is good enough for a game, but there is no [fancy style](#styles) in it, and a match does not show all of your opponent's side: with less than 71 columns, there is only your own board. In a larger one, there is more to see. Blocks grow in two steps and are twice as large from 150 columns and 47 rows on, in a match from 190 columns on. From 160 columns and 48 rows on, nearly everything is written in pixel letters.

With a Chinese, Japanese or Korean locale, GNU screen tears titles and pictures apart, because it takes lines and blocks for twice as wide as they are. The line `cjkwidth off` in `~/.screenrc` cures that.

The classic style takes its colors from the fixed part of the 256-color palette, so they look the same with every color theme, dark or light. The fancy style mixes its own, so it looks best with true color. If the terminal does not say that it can show that (`COLORTERM=truecolor`), the closest colors of the palette take their place. With a light color theme, it is the better choice, as it covers the whole window.

Holding a key works best where the terminal reports when it is released: on Windows, and in terminals with the [kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) such as kitty, foot, Ghostty and Alacritty. In all others, and inside tmux, a held key repeats as fast as set in the keyboard settings of your system, so DAS and ARR cannot be set in the game, and for Soft drop only 0 makes a difference. The same is true in some terminals on Windows. The Advanced page of the settings says so if yours is one of them.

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

- **Classic**: plain blocks and thin lines on the background of your terminal, with the sound of an old console.
- **Fancy**: boards of frosted glass in front of a landscape. Every mode has a place of its own, every level is another hour of the night, and the sun shows how far you have come. Strings, bells and drums play in a wide room, and can already be heard from afar in the menus. In windows with less than 80 columns or 24 rows, the classic look takes over.

## Music

Every mode has a tune of its own, and all of them are old enough to belong to everybody:

| Mode      | Tune                                                 |
| --------- | ---------------------------------------------------- |
| Marathon  | Korobeiniki, a Russian folk song                     |
| Sprint    | Pyotr Tchaikovsky: Trepak from The Nutcracker        |
| Ultra     | Ivan Larionov: Kalinka                               |
| Endless   | Johann Sebastian Bach: Menuet from French Suite No. 3 |
| Zen       | Erik Satie: Gymnopédie No. 1                         |
| Challenge | Edvard Grieg: In the Hall of the Mountain King       |
| Versus    | Antonio Vivaldi: Summer from The Four Seasons        |

The further a game has come, the faster the tune gets and the more instruments join in, and when the stack is close to the top, everybody hurries. In Zen, the music does not hurry either. Most sound effects take their notes from the chord that is being played. There are no sound files: everything is made while it plays.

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
| Mini T-Spin Single | 0      |
| Mini T-Spin Double | 1      |
| Back-to-Back       | +1     |
| All Clear          | 10     |

Combo bonus (added on top): 0-1 combo = +0, 2-3 = +1, 4-5 = +2, 6-7 = +3, 8-10 = +4, 11+ = +5. An All Clear always sends 10 lines, without any bonus.

Pending garbage is absorbed when you clear lines (cancel before send). Uncleared garbage is applied to your board on lock.

The screen shows the same about both players, as mirror images of each other. The next pieces are between the boards, the piece on hold and the number of cleared lines on the outer sides, and above everything are the matches each of them has won. A red bar next to a board shows how much garbage is pending for this player, with a block for every line.

### Versus Rules

- Every match uses the default rules. DAS, ARR and the speed of soft drops are up to each player and have to be set before the match
- Level is fixed (no level-up during a match)
- Game does not pause; Esc opens a menu, while gravity and network continue
- Esc twice during the countdown leaves the match
- A match ends if the opponent leaves or has not been heard from for 10 seconds
- The matches won are counted until one of the players leaves
- No records are saved for Versus games

## Menu Navigation

All menus use **Up/Down** to navigate, **Left/Right** to change a value or to get to an item beside the current one, **Enter** to select, and **Esc** to go back. **Tab** visits one item after the other. On most screens, the bottom line shows the keys.

```
Main Menu
├── Mode              ← Left/Right to switch, Enter to play
├── Records           → Leaderboard (Left/Right to switch mode)
├── Settings          → Style, audio, rules of the mode, Restore defaults
│   └── Advanced      → Timing, randomizer, rotation, held keys
├── Help              → Controls reference, version
└── Quit              → Exit

Versus Menu
├── Host              → Port Input
│   ├── Confirm       → Host Lobby
│   └── Back          → Versus Menu
├── Join              → IP and Port Input
│   ├── Confirm       → Connect (Esc cancels)
│   └── Back          → Versus Menu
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
└── Menu              → Main Menu (in Marathon and Endless: End game → Result)

Result (single-player, beside the final board)
├── Retry             → Restart game (or R)
└── Menu              → Main Menu

Options (versus, Esc/P to open, the game goes on)
├── Resume            → Close the menu (Esc/P also does that)
├── Forfeit           → Lose and end match, after a question
├── Music             ← Left/Right/Enter to toggle
└── Effects           ← Left/Right/Enter to toggle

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
| Up / X       | Turn right                                                 |
| Z            | Turn left                                                  |
| C            | Hold piece                                                 |
| Esc / P      | Pause (Options in Versus)                                  |
| R            | Retry (after a game, in Sprint and Ultra also when paused) |
| Ctrl+C       | Force quit                                                 |
| Ctrl+L       | Redraw the screen                                          |

A game starts with the first key, or after a second. Turning, holding and moving already work while the next piece is on its way.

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
- **Guideline scoring** - T-Spin (Mini and full), Back-to-Back, Combo, All Clear
- **Guideline gravity** with level cap setting
- **Music and sound effects** that follow the game (see [Music](#music))
- **Leaderboard** - top 10 for each of the modes from Marathon to Endless, for games by the default rules only (see [Settings](#settings)). In Marathon and Endless, your score counts whenever you stop. Kept in `rustris/records.json` in the data directory of your system, on Linux `~/.local/share`; a damaged file is set aside as `records.json.bak1`
- **Two styles** to choose from (see [Styles](#styles))
- **Automatic pause** when you switch to another window or make this one too small. After a pause, the game goes on after a second or with the next key, in Sprint and Ultra at once
- **LAN Versus** - P2P TCP multiplayer with protocol handshake, garbage system, dual-board rendering, rematch support

## Settings

Changes are kept for the next time, in `rustris/settings.json` in the configuration directory of your system, on Linux `~/.config`. The file only contains what differs from the defaults; if it is damaged, it is set aside as `settings.json.bak1` and all settings have their defaults again. In the menus, every value that differs from its default has another color, except those of Style, Music and Effects. Select one to see what the default is.

**Restore defaults** resets everything but Style, Music and Effects, for all modes. On the Advanced page, it only resets what is there, and during a game or for Versus only DAS, ARR and Soft drop. **Undo** takes that back, as long as you do not change anything else or leave the page.

Only games by the default rules enter the leaderboard. If the main menu says `Unranked settings`, something else than Style, Music, Effects, DAS, ARR and Soft drop has been changed for this mode.

| Setting   | Modes             | Range             | Default | Description              |
| --------- | ----------------- | ----------------- | ------- | ------------------------ |
| Style     | All               | Classic / Fancy   | Classic | Look and sound           |
| Music     | All               | On / Off          | On      | Background music         |
| Effects   | All               | On / Off          | On      | Sound effects            |
| Level     | Marathon, Endless | 1-20              | 1       | Starting level           |
| Goal      | Marathon          | 10-300 (step 10)  | 150     | Lines to clear           |
| Goal      | Sprint            | 10-100 (step 10)  | 40      | Lines to clear           |
| Time      | Ultra             | 30-300s (step 10) | 120s    | Time limit               |
| Level cap | Marathon, Endless | 1-20 / INF        | 15      | Maximum level            |
| Next      | All but Versus    | 0-6               | 6       | Next queue preview count |
| Ghost     | All but Versus    | On / Off          | On      | Ghost piece visibility   |
| Hold      | All but Versus    | On / Off          | On      | Hold piece               |

### Advanced

These apply to all modes but Versus and are fixed during a game:

| Setting     | Range                                            | Default | Description                                     |
| ----------- | ------------------------------------------------ | ------- | ----------------------------------------------- |
| Lock delay  | 0-1000ms (step 100), 1500-3000ms (step 500), INF | 500ms   | Time until a piece locks (INF = by hard drops)  |
| Lock resets | 0-15, 20, 25, 30, INF                            | 15      | Moves and turns that restart the lock delay     |
| Entry delay | 0-500ms (step 50)                                | 100ms   | Time until the next piece appears (ARE)         |
| Flash       | 0-1000ms (step 100)                              | 300ms   | Line clear animation (0 = none)                 |
| Bag         | On / Off                                         | On      | 7-bag randomizer (Off = pure random)            |
| SRS         | On / Off                                         | On      | Super Rotation System with wall kicks           |

What held keys do is up to each player. It also applies to Versus, and can be changed during a pause. One step is a frame of 1/60 s:

| Setting   | Range    | Default | Description                                                 |
| --------- | -------- | ------- | ----------------------------------------------------------- |
| DAS       | 17-333ms | 167ms   | How long to hold Left or Right until the piece slides       |
| ARR       | 0-167ms  | 33ms    | Sliding time per column (0 = straight to the wall)          |
| Soft drop | 0-167ms  | 33ms    | Time per row (0 = straight down, without locking)           |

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
│   ├── letters.rs       Letters that are put together from quarters of cells
│   ├── noise.rs         Numbers that look random, but stay the same
│   ├── surface.rs       What pages are drawn on. Each style has a surface of its own
│   ├── pages/           Where everything is on each page, in both styles
│   ├── classic/         Plain blocks and thin lines on the background of the terminal
│   │   ├── canvas.rs    The surface: draws with characters
│   │   ├── palette.rs   Colours
│   │   ├── title.rs     The name of the game
│   │   └── main_menu.rs What is around it
│   └── fancy/           Boards of frosted glass in front of a landscape
│       ├── brush.rs     The surface: words, pieces and menus in front of a landscape
│       ├── board.rs     Glass and blocks
│       ├── picture.rs   Pixels, two to a cell, and the characters in front of them
│       ├── scenery.rs   The landscapes and the sun
│       ├── look.rs      The colours of every place and hour
│       ├── motion.rs    When things move
│       ├── color.rs     Mixing colours
│       ├── title.rs     The name of the game
│       └── ...          What a landscape does on the main page, in a game and in a match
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
