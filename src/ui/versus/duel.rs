use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::{CALM_POLL_INTERVAL, Exit, Failure, POLL_INTERVAL, message, wait_for};
use crate::audio::{Audio, Channel, Sfx};
use crate::game::{BoardSnapshot, Event, Game, GameMode, Settings};
use crate::net::{Connection, MatchOutcome, NetError, NetMessage};
use crate::render::{Duel, DuelState, Panel, Screen, Tone, text};
use crate::storage::History;
use crate::ui::console::{Console, add_sound_switches};
use crate::ui::session::{Session, is_menu_key, show_match};

const COUNTDOWN_START: u8 = 3;
const COUNTDOWN_STEP: Duration = Duration::from_secs(1);
/// How long the host may take for a step of the countdown.
const COUNTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
const BOARD_SYNC_INTERVAL: Duration = Duration::from_millis(66);
/// An unchanged board is sent again after this time, to show that this player is still there.
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(1);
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
    history: &mut History,
) -> io::Result<Exit> {
    let settings = Settings {
        handling: console.settings.handling,
        ..rules
    };
    let result = play_matches(console, &mut conn, is_host, &settings, history);
    console.audio.stop_bgm();
    // An opponent who is still there must not play on until this player has read the message below.
    conn.send(&NetMessage::Disconnect);
    drop(conn);
    match result {
        Ok(()) => Ok(Exit::MainMenu),
        Err(Failure::Cancelled) => {
            console.audio.play(Sfx::MenuBack);
            Ok(Exit::VersusMenu)
        }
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
    history: &mut History,
) -> Result<(), Failure> {
    let mut wins = [0, 0];
    loop {
        let end = play(console, conn, is_host, settings, wins, history);
        console.audio.stop_bgm();
        // The sound switches are among the options. A match cannot wait for a slow disk.
        console.save_settings();
        let mut end = end?;
        let again = show_result(console, conn, is_host, &mut end, wins);
        // Only now it is certain who has won.
        history.keep_match(&end.game, Some(end.won));
        if !again? {
            return Ok(());
        }
        wins = end.wins_after(wins);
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
    conn.send(&NetMessage::BoardState(game.snapshot()));
    let mut opponent = None;
    let mut count = is_host.then_some(COUNTDOWN_START);
    // The host sets the pace. It follows its own messages like the client does.
    let mut steps = (1..=COUNTDOWN_START).rev().map(NetMessage::Countdown);
    let mut next_step = Instant::now();
    let mut is_leaving = false;
    loop {
        let duel = Duel {
            game,
            opponent: opponent.as_ref(),
            wins: Some(wins),
        };
        let screen = Screen::Duel(&duel, DuelState::Countdown { count, is_leaving });
        let answer = wait_for(console, &screen, COUNTDOWN_TIMEOUT, || {
            if is_host && Instant::now() >= next_step {
                next_step = Instant::now() + COUNTDOWN_STEP;
                let step = steps.next().unwrap_or(NetMessage::GameStart);
                conn.send(&step);
                return Ok(Some(step));
            }
            // This also notices if the other side leaves.
            let message = conn.try_recv()?;
            Ok(message.filter(|m| !is_host || matches!(m, NetMessage::BoardState(_))))
        });
        let message = match answer {
            // The match would be over for both players, and one of them may only have wanted a pause.
            Err(Failure::Cancelled) if !is_leaving => {
                console.audio.play(Sfx::MenuSelect);
                is_leaving = true;
                console.settle_key(KeyCode::Esc);
                continue;
            }
            answer => answer?,
        };
        match message {
            NetMessage::Countdown(step) => {
                count = Some(step);
                console.audio.play(Sfx::Count);
            }
            NetMessage::BoardState(board) => opponent = Some(board),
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

impl End {
    fn wins_after(&self, [own, opponent]: Wins) -> Wins {
        [own + u32::from(self.won), opponent + u32::from(!self.won)]
    }
}

fn play(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    settings: &Settings,
    wins: Wins,
    history: &mut History,
) -> Result<End, Failure> {
    console.audio.stop_bgm();
    let game = Game::new(GameMode::Versus, settings);
    let mut opponent = count_down(console, conn, is_host, &game, wins)?;
    let mut session = Session::start(game);
    let won = fight(console, conn, &mut session, &mut opponent, wins);
    if won.is_err() {
        // It has been played, but nobody has won it.
        history.keep_match(&session.game, None);
    }
    let won = won?;
    // Both players look at the final boards for as long as they like. The last move has to be on them.
    conn.send(&NetMessage::BoardState(session.game.snapshot()));
    if !won {
        conn.send(&NetMessage::PlayerDead);
    }
    Ok(End {
        won,
        game: session.game,
        opponent,
    })
}

/// Plays until one side tops out or gives up. Returns whether that is the opponent.
fn fight(
    console: &mut Console,
    conn: &mut Connection,
    session: &mut Session,
    opponent: &mut Option<BoardSnapshot>,
    wins: Wins,
) -> Result<bool, Failure> {
    let mut board_sync = BoardSync::new();
    // While this menu is open, the match goes on.
    let mut options: Option<Options> = None;
    let mut last_heard = Instant::now();
    let mut last_view = None;
    console.audio.start_bgm(&session.game);
    console.audio.play(Sfx::Go);

    loop {
        for message in conn.incoming() {
            last_heard = Instant::now();
            match message? {
                NetMessage::GarbageAttack(attack) => {
                    session.game.receive_attack(attack);
                    console.audio.play(Sfx::GarbageReceived);
                }
                NetMessage::BoardState(board) => *opponent = Some(board),
                NetMessage::PlayerDead => return Ok(true),
                _ => {}
            }
        }

        if last_heard.elapsed() > MAX_SILENCE {
            return Err(NetError::Unresponsive.into());
        }

        send_attacks(session.advance(console), conn);
        board_sync.update(conn, &session.game);
        console.audio.follow(&session.game);

        let Some(idle) = session.idle_time() else {
            return Ok(false);
        };
        // The menu gets painted again each time.
        let interval = match options {
            Some(_) => CALM_POLL_INTERVAL,
            None => POLL_INTERVAL,
        };
        let timeout = idle.min(interval);

        let duel = Duel {
            game: &session.game,
            opponent: opponent.as_ref(),
            wins: Some(wins),
        };
        if let Some(open) = &mut options {
            match open.ask(console, &duel, timeout)? {
                Some(true) => return Ok(false),
                Some(false) => options = None,
                None => {}
            }
            last_view = None;
            continue;
        }
        show_match(console, &duel, false, &mut last_view)?;
        match console.terminal.poll_key(timeout)? {
            Some(key) if is_menu_key(key.code) && !key.repeated => {
                console.audio.play(Sfx::Pause);
                options = Some(Options::default());
                console.settle_key(key.code);
            }
            Some(key) => {
                send_attacks(session.press(key, console), conn);
            }
            None => {}
        }
    }
}

fn send_attacks(events: Vec<Event>, conn: &mut Connection) {
    for attack in events.into_iter().filter_map(Event::attack) {
        conn.send(&NetMessage::GarbageAttack(attack));
    }
}

/// Keeps the opponent's view of this board up to date.
struct BoardSync {
    next: Instant,
    /// What the opponent has seen last, and since when.
    last: Option<(NetMessage, Instant)>,
}

impl BoardSync {
    fn new() -> Self {
        Self {
            next: Instant::now(),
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
        if !self.last.as_ref().is_some_and(is_known) {
            conn.send(&state);
            self.last = Some((state, now));
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum OptionsItem {
    #[default]
    Resume,
    Forfeit,
    Sound(Channel),
}

/// The menu during a match.
#[derive(Default)]
struct Options {
    cursor: OptionsItem,
    /// The item that the player has been asked about.
    asked: Option<OptionsItem>,
}

impl Options {
    fn menu(&self, audio: &Audio) -> Panel<OptionsItem> {
        let menu = Panel::new("OPTIONS")
            .muted("Game goes on")
            .blank()
            .item(OptionsItem::Resume, "Resume")
            .item_or_question(OptionsItem::Forfeit, "Forfeit", self.asked)
            .blank();
        add_sound_switches(menu, audio, OptionsItem::Sound)
    }

    /// Shows the menu and waits up to `timeout` for a key. Returns whether to give up once the player
    /// has decided.
    fn ask(
        &mut self,
        console: &mut Console,
        duel: &Duel,
        timeout: Duration,
    ) -> io::Result<Option<bool>> {
        let menu = self.menu(&console.audio);
        let screen = |menu| Screen::Duel(duel, DuelState::Menu(menu));
        let answer = console.poll(screen, &menu, &mut self.cursor, timeout)?;
        // Going to another item is an answer as well.
        self.asked = self.asked.filter(|item| *item == self.cursor);
        match answer {
            Some((KeyCode::Enter, OptionsItem::Forfeit)) => {
                if self.asked.is_some() {
                    return Ok(Some(true));
                }
                console.audio.play(Sfx::MenuSelect);
                self.asked = Some(OptionsItem::Forfeit);
                console.settle_key(KeyCode::Enter);
            }
            Some((key, item))
                if is_menu_key(key) || (key, item) == (KeyCode::Enter, OptionsItem::Resume) =>
            {
                console.audio.play(Sfx::Resume);
                return Ok(Some(false));
            }
            Some((
                KeyCode::Enter | KeyCode::Left | KeyCode::Right,
                OptionsItem::Sound(channel),
            )) => {
                console.audio.toggle(channel);
            }
            _ => {}
        }
        Ok(None)
    }
}

/// How far a rematch has come.
#[derive(Default)]
struct Rematch {
    we_asked: bool,
    they_asked: bool,
    /// When this player has asked, until it is certain that the question has arrived.
    unheard: Option<Instant>,
    lost_peer: Option<NetError>,
}

impl Rematch {
    /// Whether nobody may be left to answer. That is not certain: a laptop that has only been closed for
    /// a while comes back.
    fn is_unheard(&self) -> bool {
        self.unheard
            .is_some_and(|since| since.elapsed() > MAX_SILENCE)
    }

    /// The page after a match. Its items stand for whether to play again.
    fn page(&self, won: bool) -> Panel<bool> {
        let page = if won {
            Panel::toned("YOU WIN!", Tone::Highlight)
        } else {
            Panel::toned("YOU LOSE", Tone::Alert)
        };
        let page = match self.lost_peer {
            // Why that is so only helps those who cannot connect.
            Some(NetError::Io(_)) => page.status("Connection lost", Tone::Alert),
            Some(e) => page.status(&text::net_error(e), Tone::Alert),
            None if self.is_unheard() => page.status("No answer", Tone::Alert),
            None if self.we_asked => page.status("Awaiting reply", Tone::Normal),
            None if self.they_asked => page.status("Opponent ready!", Tone::Highlight),
            None => page.status("", Tone::Normal),
        }
        .blank();
        if self.we_asked || self.lost_peer.is_some() {
            // A request cannot be taken back, one can only leave. As long as somebody may still answer,
            // the cursor stays where it was. Otherwise pressing Enter once too often would be enough to
            // lose the opponent.
            page.gone("Rematch").item(false, "Menu")
        } else {
            page.item(true, "Rematch").item(false, "Menu")
        }
    }
}

/// Shows who won and offers a rematch. Returns whether both players want one.
fn show_result(
    console: &mut Console,
    conn: &mut Connection,
    is_host: bool,
    end: &mut End,
    wins: Wins,
) -> io::Result<bool> {
    let verdict_sound = |won| if won { Sfx::VersusWin } else { Sfx::VersusLose };
    if is_host {
        conn.send(&NetMessage::MatchResult(MatchOutcome::from_win(end.won)));
    }
    console.audio.play(verdict_sound(end.won));

    let mut rematch = Rematch::default();
    let mut cursor = true;
    let mut last_view = None;
    console.settle();
    loop {
        if rematch.lost_peer.is_none() {
            let had_asked = rematch.they_asked;
            for message in conn.incoming() {
                match message {
                    Ok(NetMessage::Rematch) if rematch.we_asked => {
                        // Whoever waits for this may be in another window by now.
                        console.terminal.ring()?;
                        // What comes next belongs to the next match.
                        return Ok(true);
                    }
                    Ok(NetMessage::Rematch) => rematch.they_asked = true,
                    Ok(NetMessage::Ready) => rematch.unheard = None,
                    Ok(NetMessage::BoardState(board)) => end.opponent = Some(board),
                    // If both players top out at the same moment, each believes to have lost. The
                    // word of the host decides, but it cannot take back a victory.
                    Ok(NetMessage::MatchResult(MatchOutcome::Lose)) if !is_host && !end.won => {
                        end.won = true;
                        console.audio.hush();
                        console.audio.play(verdict_sound(end.won));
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
            if rematch.they_asked && !had_asked {
                console.terminal.ring()?;
                // Whoever has asked wants to know that somebody is still there. Without a question, nothing
                // is sent: only a quiet connection survives a laptop that sleeps for a while.
                conn.send(&NetMessage::Ready);
            }
        }

        let page = rematch.page(end.won);
        let duel = Duel {
            game: &end.game,
            opponent: end.opponent.as_ref(),
            wins: Some(end.wins_after(wins)),
        };
        let state = DuelState::Over {
            won: Some(end.won),
            menu: page.at(cursor),
        };
        // Who has won is on the page.
        let view = (cursor, page.clone(), end.opponent.clone());
        console.show_news(&Screen::Duel(&duel, state), view, &mut last_view)?;
        match console.listen(&page, &mut cursor, CALM_POLL_INTERVAL)? {
            Some((KeyCode::Enter, true)) if rematch.we_asked => {}
            Some((KeyCode::Enter, true)) => {
                // The end of this match must not be heard in the next one.
                console.audio.hush();
                console.audio.play(Sfx::MenuSelect);
                conn.send(&NetMessage::Rematch);
                if rematch.they_asked {
                    return Ok(true);
                }
                rematch.we_asked = true;
                rematch.unheard = Some(Instant::now());
            }
            Some((KeyCode::Enter | KeyCode::Esc, _)) => {
                console.audio.hush();
                console.audio.play(Sfx::MenuBack);
                return Ok(false);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Sketch, assert_tidy};

    /// Calls `check` with the page of a match in such a state.
    fn with_page(state: DuelState, check: impl FnOnce(&Screen)) {
        let game = Game::new(GameMode::Versus, &Settings::default());
        let duel = Duel {
            game: &game,
            opponent: None,
            wins: Some([0, 0]),
        };
        check(&Screen::Duel(&duel, state));
    }

    /// Checks that all of these texts can be read between the boards, in a window of the usual size.
    fn assert_shows(state: DuelState, texts: &[&str]) {
        with_page(state, |screen| {
            assert_tidy(screen);
            let sketch = Sketch::of(screen, (80, 24));
            for text in texts {
                assert!(sketch.shows(text), "{text}");
            }
        });
    }

    #[test]
    fn the_options_fit_between_the_boards() {
        let audio = Audio::without_device();
        for (cursor, asked, forfeit) in [
            (OptionsItem::Resume, None, "Forfeit"),
            (OptionsItem::Sound(Channel::Sfx), None, "Forfeit"),
            (OptionsItem::Forfeit, Some(OptionsItem::Forfeit), "Forfeit?"),
        ] {
            let menu = Options { cursor, asked }.menu(&audio);
            let state = DuelState::Menu(menu.at(cursor));
            let texts = ["Game goes on", "Resume", forfeit, "Music", "Effects"];
            assert_shows(state, &texts);
        }
    }

    #[test]
    fn every_result_page_fits_between_the_boards() {
        let rematch = |we_asked, they_asked, lost_peer| Rematch {
            we_asked,
            they_asked,
            lost_peer,
            ..Rematch::default()
        };
        for (rematch, expected) in [
            (rematch(false, false, None), &["Rematch", "Menu"][..]),
            (
                rematch(false, true, None),
                &["Opponent ready!", "Rematch", "Menu"],
            ),
            (rematch(true, false, None), &["Awaiting reply", "Menu"]),
            (
                Rematch {
                    unheard: Some(Instant::now() - 2 * MAX_SILENCE),
                    ..rematch(true, false, None)
                },
                &["No answer", "Menu"],
            ),
            (
                rematch(true, false, Some(NetError::Disconnected)),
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
            (
                rematch(
                    false,
                    false,
                    Some(NetError::Io(io::ErrorKind::HostUnreachable)),
                ),
                &["Connection lost", "Menu"],
            ),
        ] {
            // In two lines, so that they can be large.
            for (won, verdict) in [(true, ["YOU", "WIN!"]), (false, ["YOU", "LOSE"])] {
                let page = rematch.page(won);
                let menu = page.at(true);
                let texts = [&verdict, expected].concat();
                let won = Some(won);
                assert_shows(DuelState::Over { won, menu }, &texts);
            }
        }
    }

    /// The player may just be pressing Enter.
    #[test]
    fn nothing_moves_when_the_opponent_answers() {
        for size in [(34, 23), (80, 24), (120, 40), (160, 48), (251, 63)] {
            let places = [
                Rematch::default(),
                Rematch {
                    they_asked: true,
                    ..Rematch::default()
                },
                Rematch {
                    lost_peer: Some(NetError::Disconnected),
                    ..Rematch::default()
                },
            ]
            .map(|rematch| {
                let page = rematch.page(false);
                let menu = page.at(rematch.lost_peer.is_none());
                let mut place = 0;
                with_page(
                    DuelState::Over {
                        won: Some(false),
                        menu,
                    },
                    |screen| {
                        place = Sketch::of(screen, size).place_of("Menu").y.start;
                    },
                );
                place
            });
            assert_eq!(places, [places[0]; 3], "in {size:?}");
        }
    }

    #[test]
    fn the_only_item_is_in_the_middle() {
        let rematch = Rematch {
            we_asked: true,
            ..Rematch::default()
        };
        let menu = rematch.page(true);
        let menu = menu.at(true);
        with_page(DuelState::Over { won: None, menu }, |screen| {
            for size in [(80, 24), (84, 63), (125, 31), (125, 63), (251, 63)] {
                let sketch = Sketch::of(screen, size);
                let [item, status] = ["Menu", "Awaiting reply"].map(|text| {
                    let place = sketch.place_of(text);
                    place.x.start + place.x.end
                });
                // Not every text can be exactly in the middle.
                assert!((item - status).abs() <= 4, "in {size:?}");
            }
        });
    }
}
