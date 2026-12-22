use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::{Exit, Failure, POLL_INTERVAL, message, wait_for};
use crate::audio::{Audio, Channel, Sfx};
use crate::game::{BoardSnapshot, Event, Game, GameMode, GarbageAttack, Settings};
use crate::net::{Connection, MatchOutcome, NetError, NetMessage};
use crate::render::{Duel, Panel, text};
use crate::terminal::Frame;
use crate::ui::console::{Console, add_sound_switches};
use crate::ui::session::{Session, is_menu_key, key_hints};

const COUNTDOWN_START: u8 = 3;
const COUNTDOWN_STEP: Duration = Duration::from_secs(1);
/// How long the host may take for a step of the countdown.
const COUNTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
const BOARD_SYNC_INTERVAL: Duration = Duration::from_millis(66);
/// An unchanged board is sent again after this time, to show that this player is still there.
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(1);
/// For this long, unchanged boards are sent as well. Releases up to 0.6.4 still have messages to read
/// when a rematch begins, and only get on with that when more of them arrive.
const OPENING: Duration = Duration::from_millis(500);
/// An opponent who has not sent anything for this long is gone. A machine that loses power or its
/// network does not say goodbye, and it takes the system many minutes to notice.
const MAX_SILENCE: Duration = Duration::from_secs(10);

/// How many matches this player and the opponent have won since they met.
type Wins = [u32; 2];

/// Plays matches against a connected opponent until one side leaves. The rules are the same for both,
/// but what held keys do is up to each player.
pub fn run(
    console: &mut Console,
    mut conn: Connection,
    is_host: bool,
    rules: Settings,
) -> io::Result<Exit> {
    let settings = Settings {
        handling: console.settings.handling,
        ..rules
    };
    let result = play_matches(console, &mut conn, is_host, &settings);
    console.audio.stop_bgm();
    // An opponent who is still there must not play on until this player has read the message below.
    conn.send(&NetMessage::Disconnect);
    drop(conn);
    match result {
        Ok(()) => Ok(Exit::MainMenu),
        Err(Failure::Cancelled) => Ok(Exit::VersusMenu),
        Err(Failure::Peer(e)) => {
            console.settle();
            console.read(message("VERSUS", &["Match cancelled"], Some(e)))?;
            Ok(Exit::VersusMenu)
        }
        Err(Failure::Terminal(e)) => Err(e),
    }
}

/// Returns when one of the players has had enough.
fn play_matches(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    settings: &Settings,
) -> Result<(), Failure> {
    let mut wins = [0, 0];
    loop {
        let end = play(console, conn, is_host, settings, wins);
        console.audio.stop_bgm();
        // The sound switches are among the options. A match cannot wait for a slow disk.
        console.save_settings();
        match show_result(console, conn, is_host, end?, wins)? {
            Some(after) => wins = after,
            None => return Ok(()),
        }
    }
}

/// Meanwhile, the players can already see what the first pieces are. Returns the board of the
/// opponent if it has come by then.
fn count_down(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    game: &Game,
    wins: Wins,
) -> Result<Option<BoardSnapshot>, Failure> {
    // Releases up to 0.7.0 send theirs only after the countdown. Those up to 0.6.4 even fall behind
    // by a step if a board arrives together with one, so the host just answers.
    let own_board = NetMessage::BoardState(game.snapshot());
    if !is_host {
        conn.send(&own_board);
    }
    let mut opponent = None;
    let mut count = is_host.then_some(COUNTDOWN_START);
    // The host sets the pace. It follows its own messages like the client does.
    let mut steps = (1..=COUNTDOWN_START).rev().map(NetMessage::Countdown);
    let mut next_step = Instant::now();
    loop {
        let duel = Duel {
            game,
            opponent: opponent.as_ref(),
            wins,
        };
        let lines = count.map_or_else(|| vec!["...".to_string()], text::countdown);
        let panel = Panel::new("").keys("Esc Cancel");
        let panel = lines
            .iter()
            .fold(panel, |panel, line| panel.highlight(line));
        let paint = |frame: &mut Frame| duel.draw_with_menu(frame, &panel, ());
        let message = wait_for(&mut console.terminal, paint, COUNTDOWN_TIMEOUT, || {
            if is_host && Instant::now() >= next_step {
                next_step = Instant::now() + COUNTDOWN_STEP;
                let step = steps.next().unwrap_or(NetMessage::GameStart);
                conn.send(&step);
                return Ok(Some(step));
            }
            // This also notices if the other side leaves.
            let message = conn.try_recv()?;
            Ok(message.filter(|m| !is_host || matches!(m, NetMessage::BoardState(_))))
        })?;
        match message {
            NetMessage::Countdown(step) => {
                count = Some(step);
                console.audio.play(Sfx::MenuMove);
            }
            NetMessage::BoardState(board) => {
                if is_host && opponent.is_none() {
                    conn.send(&own_board);
                }
                opponent = Some(board);
            }
            NetMessage::GameStart => return Ok(opponent),
            _ => {}
        }
    }
}

/// How a match ended.
struct End {
    won: bool,
    /// The final boards.
    game: Game,
    opponent: Option<BoardSnapshot>,
}

fn play(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    settings: &Settings,
    wins: Wins,
) -> Result<End, Failure> {
    let game = Game::new(GameMode::Versus, settings);
    let mut opponent = Opponent {
        board: count_down(console, conn, is_host, &game, wins)?,
        claimed_attack: None,
    };
    let mut session = Session::start(game);
    let mut board_sync = BoardSync::new();
    // The cursor while the options menu is open. The match goes on meanwhile.
    let mut options: Option<OptionsItem> = None;
    let mut last_heard = Instant::now();
    let keys = key_hints(settings, "Options");
    console.audio.start_bgm();

    let won = 'playing: loop {
        for message in conn.incoming() {
            last_heard = Instant::now();
            match message? {
                NetMessage::GarbageAttack(attack) => opponent.claimed_attack = Some(attack),
                NetMessage::BoardState(board) => {
                    if let Some(attack) = opponent.update(board) {
                        session.game.receive_attack(attack);
                        console.audio.play(Sfx::GarbageReceived);
                    }
                }
                NetMessage::PlayerDead => break 'playing true,
                _ => {}
            }
        }

        if last_heard.elapsed() > MAX_SILENCE {
            return Err(NetError::Unresponsive.into());
        }

        let events = session.advance(console);
        send_attacks(conn, events, &mut board_sync);
        board_sync.update(conn, &session.game);

        let Some(idle) = session.idle_time() else {
            break false;
        };
        let timeout = idle.min(POLL_INTERVAL);

        let duel = Duel {
            game: &session.game,
            opponent: opponent.board.as_ref(),
            wins,
        };
        if let Some(cursor) = &mut options {
            let menu = options_menu(&console.audio);
            console
                .terminal
                .draw(|frame| duel.draw_with_menu(frame, &menu, *cursor))?;
            match ask_options(console, &menu, cursor, timeout)? {
                Some(true) => break false,
                Some(false) => options = None,
                None => {}
            }
            continue;
        }
        console.terminal.draw(|frame| duel.draw(frame, &keys))?;
        match console.terminal.poll_key(timeout)? {
            Some(key) if is_menu_key(key.code) && !key.repeated => {
                console.audio.play(Sfx::Pause);
                options = Some(OptionsItem::Continue);
            }
            Some(key) => {
                let events = session.press(key, console);
                send_attacks(conn, events, &mut board_sync);
            }
            None => {}
        }
    };
    // Both players look at the final boards for as long as they like. The last move has to be on them.
    conn.send(&NetMessage::BoardState(session.game.snapshot()));
    if !won {
        conn.send(&NetMessage::PlayerDead);
    }
    Ok(End {
        won,
        game: session.game,
        opponent: opponent.board,
    })
}

fn send_attacks(conn: &mut Connection, events: Vec<Event>, board_sync: &mut BoardSync) {
    for event in events {
        if let Event::Locked(lock) = event {
            if let Some(attack) = lock.attack {
                conn.send(&NetMessage::GarbageAttack(attack));
                // It does not count before the opponent has seen the board.
                board_sync.next = Instant::now();
            }
        }
    }
}

/// What the other side has told about its game.
#[derive(Default)]
struct Opponent {
    board: Option<BoardSnapshot>,
    /// An attack that came after this board.
    claimed_attack: Option<GarbageAttack>,
}

impl Opponent {
    /// Returns the attack that belongs to the new board, if there is one.
    ///
    /// An attack only counts if the board shows that lines were cleared for it. Releases up to 0.6.4
    /// repeat their last one with every piece that clears nothing.
    fn update(&mut self, board: BoardSnapshot) -> Option<GarbageAttack> {
        let lines_before = self.board.as_ref().map_or(0, |board| board.lines);
        let has_cleared = board.lines > lines_before;
        self.board = Some(board);
        self.claimed_attack.take().filter(|_| has_cleared)
    }
}

/// Keeps the opponent's view of this board up to date.
struct BoardSync {
    start: Instant,
    next: Instant,
    /// What the opponent has seen last, and since when.
    last: Option<(NetMessage, Instant)>,
}

impl BoardSync {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            start: now,
            next: now,
            last: None,
        }
    }

    /// Sends the board if that is due.
    fn update(&mut self, conn: &mut Connection, game: &Game) {
        let now = Instant::now();
        if now < self.next {
            return;
        }
        self.next = (self.next + BOARD_SYNC_INTERVAL).max(now);
        let state = NetMessage::BoardState(game.snapshot());
        let is_known =
            |(last, at): &(NetMessage, Instant)| *last == state && now - *at < KEEP_ALIVE_INTERVAL;
        if now - self.start < OPENING || !self.last.as_ref().is_some_and(is_known) {
            conn.send(&state);
            self.last = Some((state, now));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum OptionsItem {
    Continue,
    Forfeit,
    Sound(Channel),
}

fn options_menu(audio: &Audio) -> Panel<OptionsItem> {
    let menu = Panel::new("")
        .muted("Game goes on!")
        .blank()
        .item(OptionsItem::Continue, "Continue")
        .item(OptionsItem::Forfeit, "Forfeit")
        .blank();
    add_sound_switches(menu, audio, OptionsItem::Sound, text::narrow_choice)
        .menu_keys("Esc Continue")
}

/// Waits up to `timeout` for a key in the options menu. Returns whether to give up once the player
/// has decided.
fn ask_options(
    console: &mut Console,
    menu: &Panel<OptionsItem>,
    cursor: &mut OptionsItem,
    timeout: Duration,
) -> io::Result<Option<bool>> {
    match console.poll_shown(menu, cursor, timeout)? {
        Some((KeyCode::Enter, OptionsItem::Forfeit)) => return Ok(Some(true)),
        Some((key, item))
            if is_menu_key(key) || (key, item) == (KeyCode::Enter, OptionsItem::Continue) =>
        {
            console.audio.play(Sfx::Resume);
            return Ok(Some(false));
        }
        Some((KeyCode::Enter | KeyCode::Left | KeyCode::Right, OptionsItem::Sound(channel))) => {
            console.audio.toggle(channel);
        }
        _ => {}
    }
    Ok(None)
}

/// How far a rematch has come.
#[derive(Default)]
struct Rematch {
    we_asked: bool,
    they_asked: bool,
    lost_peer: Option<NetError>,
}

impl Rematch {
    /// The page after a match. Its items stand for whether to play again.
    fn page(&self, won: bool) -> Panel<bool> {
        let page = if won {
            Panel::new("").highlight("YOU WIN!")
        } else {
            Panel::new("").alert("YOU LOSE")
        }
        .blank();
        let page = match self.lost_peer {
            Some(e) => page.alert(&text::net_error(e)),
            None if self.we_asked => page.text("Awaiting reply"),
            None if self.they_asked => page.highlight("Opponent ready!"),
            None => page.blank(),
        }
        .blank();
        // All versions of the page are equally high, so that nothing moves.
        if self.lost_peer.is_some() {
            page.item(false, "Menu").blank().keys("Esc Menu")
        } else if self.we_asked {
            // A request cannot be taken back, one can only leave. That is not an item, because then
            // pressing Enter once too often would be enough to lose the opponent.
            page.blank().blank().keys("Esc Menu")
        } else {
            page.item(true, "Rematch")
                .item(false, "Menu")
                .menu_keys("Esc Menu")
        }
    }
}

/// Shows who won and offers a rematch. If both players want one, returns the wins so far.
fn show_result(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    end: End,
    wins: Wins,
) -> io::Result<Option<Wins>> {
    let End {
        mut won,
        game,
        mut opponent,
    } = end;
    let verdict_sound = |won| if won { Sfx::VersusWin } else { Sfx::VersusLose };
    let wins_after = |won: bool| [wins[0] + u32::from(won), wins[1] + u32::from(!won)];
    if is_host {
        conn.send(&NetMessage::MatchResult(MatchOutcome::from_win(won)));
    }
    console.audio.play(verdict_sound(won));

    let mut rematch = Rematch::default();
    let mut cursor = true;
    console.settle();
    loop {
        if rematch.lost_peer.is_none() {
            for message in conn.incoming() {
                match message {
                    Ok(NetMessage::RematchRequest) => {
                        if !rematch.they_asked {
                            console.terminal.ring()?;
                        }
                        rematch.they_asked = true;
                    }
                    Ok(NetMessage::BoardState(board)) => opponent = Some(board),
                    Ok(NetMessage::RematchAccept) if rematch.we_asked => {
                        return Ok(Some(wins_after(won)));
                    }
                    // If both players top out at the same moment, each believes to have lost. The
                    // word of the host decides, but it cannot take back a victory.
                    Ok(NetMessage::MatchResult(MatchOutcome::Lose)) if !is_host && !won => {
                        won = true;
                        console.audio.play(verdict_sound(won));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        // The result stays on screen, but nobody is left for a rematch.
                        rematch.lost_peer = Some(e);
                        cursor = false;
                        console.settle();
                        break;
                    }
                }
            }
            if rematch.we_asked && rematch.they_asked && rematch.lost_peer.is_none() {
                conn.send(&NetMessage::RematchAccept);
                return Ok(Some(wins_after(won)));
            }
        }

        let page = rematch.page(won);
        let duel = Duel {
            game: &game,
            opponent: opponent.as_ref(),
            wins: wins_after(won),
        };
        console
            .terminal
            .draw(|frame| duel.draw_with_result(frame, &page, cursor))?;
        match console.poll_shown(&page, &mut cursor, POLL_INTERVAL)? {
            Some((KeyCode::Enter, true)) => {
                if !rematch.we_asked {
                    console.audio.play(Sfx::MenuSelect);
                    conn.send(&NetMessage::RematchRequest);
                    rematch.we_asked = true;
                }
            }
            Some((KeyCode::Enter | KeyCode::Esc, _)) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(None);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that a menu shows all of these texts in a window of the usual size, with space on both
    /// sides. The bars that show garbage may be next to it.
    fn assert_shows<T: Copy + PartialEq>(menu: &Panel<T>, cursor: T, texts: &[&str]) {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let duel = Duel {
            game: &game,
            opponent: None,
            wins: [0, 0],
        };
        let mut frame = Frame::default();
        frame.max_width = 80;
        duel.draw_with_menu(&mut frame, menu, cursor);
        for text in texts {
            let text = format!(" {text} ");
            assert!(frame.lines().any(|line| line.contains(&text)), "{text}");
        }
    }

    #[test]
    fn the_options_fit_between_the_boards() {
        let menu = options_menu(&Audio::without_device());
        let texts = ["Game goes on!", "> Continue", "Forfeit", "BGM < OFF >"];
        assert_shows(&menu, OptionsItem::Continue, &texts);
    }

    #[test]
    fn every_result_page_fits_between_the_boards() {
        let rematch = |we_asked, they_asked, lost_peer| Rematch {
            we_asked,
            they_asked,
            lost_peer,
        };
        for (rematch, expected) in [
            (rematch(false, false, None), &["> Rematch", "Menu"][..]),
            (
                rematch(false, true, None),
                &["Opponent ready!", "> Rematch", "Menu"],
            ),
            (rematch(true, false, None), &["Awaiting reply"]),
            (
                rematch(true, true, Some(NetError::Disconnected)),
                &["Opponent left", "Menu"],
            ),
            (
                rematch(false, false, Some(NetError::Unresponsive)),
                &["Connection lost", "Menu"],
            ),
            (
                rematch(false, false, Some(NetError::InvalidMessage)),
                &["Not Rustris", "Menu"],
            ),
        ] {
            for (won, verdict) in [(true, "YOU WIN!"), (false, "YOU LOSE")] {
                let texts = [&[verdict], expected].concat();
                assert_shows(&rematch.page(won), true, &texts);
            }
        }
    }

    #[test]
    fn an_attack_needs_lines_that_were_cleared_for_it() {
        let board = |lines| {
            let mut game = Game::new(GameMode::Versus, &Settings::default());
            game.lines = lines;
            game.snapshot()
        };
        let attack = GarbageAttack {
            lines: 4,
            hole_column: 0,
        };
        let mut opponent = Opponent::default();
        for (claims, lines, counts) in [
            (false, 0, false),
            (true, 4, true),
            // The same again for a piece that has cleared nothing.
            (true, 4, false),
            // Lines cleared later do not make up for that.
            (false, 5, false),
            (true, 6, true),
        ] {
            if claims {
                opponent.claimed_attack = Some(attack.clone());
            }
            assert_eq!(opponent.update(board(lines)).is_some(), counts);
        }
    }
}
