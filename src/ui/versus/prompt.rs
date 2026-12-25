use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use crossterm::event::KeyCode;

use crate::audio::Sfx;
use crate::net::{self, DEFAULT_PORT};
use crate::render::Panel;
use crate::ui::console::Console;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Field {
    Ip,
    Port,
}

/// What keeps a text from being a valid value of a field.
type Invalid = (Field, &'static str);

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Ip => "IP",
            Self::Port => "Port",
        }
    }

    /// The longest value, which is also the widest one.
    fn widest(self) -> &'static str {
        match self {
            Self::Ip => "255.255.255.255",
            Self::Port => "65535",
        }
    }

    /// Whether a character can be part of a value.
    fn accepts(self, c: char) -> bool {
        c.is_ascii_digit() || (c == '.' && self == Self::Ip)
    }
}

/// What the player has entered so far. It is offered again the next time.
pub struct Address {
    ip: String,
    port: String,
}

impl Default for Address {
    fn default() -> Self {
        // Opponents are most likely in the same network, so only the last part is left to type.
        let ip = match net::local_ip() {
            Some(IpAddr::V4(ip)) if !ip.is_loopback() => {
                let [a, b, c, _] = ip.octets();
                format!("{a}.{b}.{c}.")
            }
            _ => Ipv4Addr::LOCALHOST.to_string(),
        };
        Self {
            ip,
            port: DEFAULT_PORT.to_string(),
        }
    }
}

impl Address {
    fn text(&mut self, field: Field) -> &mut String {
        match field {
            Field::Ip => &mut self.ip,
            Field::Port => &mut self.port,
        }
    }

    /// Types a character that the field accepts. `is_first` tells whether the field is as it was
    /// offered.
    fn push(&mut self, field: Field, c: char, is_first: bool) {
        let is_complete = match field {
            Field::Ip => self.ip.parse::<Ipv4Addr>().is_ok(),
            Field::Port => self.port().is_ok(),
        };
        if is_first && is_complete {
            // There is nothing to add, so this is another value.
            self.text(field).clear();
        }
        if (field, c) == (Field::Ip, '.') && self.ip.matches('.').count() == 3 {
            // One dot too many: somebody enters a whole address behind the suggested beginning.
            let last_number = self.ip.rfind('.').map_or(0, |dot| dot + 1);
            self.ip.drain(..last_number);
        }
        let text = self.text(field);
        if text.len() < field.widest().len() {
            text.push(c);
        }
    }

    fn port(&self) -> Result<u16, Invalid> {
        match self.port.parse() {
            Ok(port) if port > 0 => Ok(port),
            _ => Err((Field::Port, "Invalid port")),
        }
    }

    fn socket(&self) -> Result<SocketAddr, Invalid> {
        let ip: Result<Ipv4Addr, _> = self.ip.parse();
        let ip = ip.map_err(|_| (Field::Ip, "Invalid IP"))?;
        Ok((ip, self.port()?).into())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Edit(Field),
    Confirm,
    Back,
}

/// The page with `fields`, and with what is wrong with one of them.
fn form(title: &str, address: &mut Address, fields: &[Field], error: &str) -> Panel<Item> {
    let mut page = Panel::new(title);
    for &field in fields {
        let id = Item::Edit(field);
        page = page.input(id, field.label(), address.text(field), field.widest());
    }
    page.blank()
        .item(Item::Confirm, "Confirm")
        .item(Item::Back, "Back")
        .blank()
        .alert(error)
        .menu_keys("Del Clear   Esc Back")
}

/// Lets the player fill in `fields` until `parse` is satisfied. Returns `None` if they leave.
fn fill_in<T>(
    console: &mut Console,
    title: &str,
    address: &mut Address,
    fields: &[Field],
    parse: fn(&Address) -> Result<T, Invalid>,
) -> io::Result<Option<T>> {
    let mut cursor = Item::Edit(fields[0]);
    let mut error = "";
    // Fields that no longer contain what was offered.
    let mut edited = Vec::new();
    loop {
        let page = form(title, address, fields, error);
        let (key, item) = console.ask(&page, &mut cursor)?;
        match (key, item) {
            (KeyCode::Esc, _) | (KeyCode::Enter, Item::Back) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(None);
            }
            (KeyCode::Enter, _) => match parse(address) {
                Ok(value) => {
                    console.audio.play(Sfx::MenuSelect);
                    return Ok(Some(value));
                }
                Err((field, message)) => {
                    cursor = Item::Edit(field);
                    error = message;
                }
            },
            (_, Item::Edit(field)) => {
                // Nobody ever lets go of the keys of a text that has been pasted.
                console.terminal.release_keys();
                match key {
                    KeyCode::Backspace => drop(address.text(field).pop()),
                    KeyCode::Delete => address.text(field).clear(),
                    // This is how addresses are usually written, so it may also be typed like that.
                    KeyCode::Char(':') if field == Field::Ip => {
                        address.port.clear();
                        cursor = Item::Edit(Field::Port);
                    }
                    KeyCode::Char(c) if field.accepts(c) => {
                        address.push(field, c, !edited.contains(&field));
                    }
                    _ => continue,
                }
                if !edited.contains(&field) {
                    edited.push(field);
                }
                error = "";
            }
            _ => {}
        }
    }
}

/// Asks for the port to listen on.
pub fn port(console: &mut Console, title: &str, address: &mut Address) -> io::Result<Option<u16>> {
    fill_in(console, title, address, &[Field::Port], Address::port)
}

/// Asks for the address to connect to.
pub fn socket(
    console: &mut Console,
    title: &str,
    address: &mut Address,
) -> io::Result<Option<SocketAddr>> {
    let fields = [Field::Ip, Field::Port];
    fill_in(console, title, address, &fields, Address::socket)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Screen, assert_tidy};

    fn address(ip: &str, port: &str) -> Address {
        let mut address = Address {
            ip: String::new(),
            port: String::new(),
        };
        for (field, text) in [(Field::Ip, ip), (Field::Port, port)] {
            for c in text.chars().filter(|c| field.accepts(*c)) {
                address.push(field, c, false);
            }
        }
        address
    }

    #[test]
    fn the_longest_address_fits_into_the_form() {
        let mut long = address("255.255.255.255", "65535");
        let mut wrong = address("255.255.255.", "0");
        for fields in [&[Field::Port][..], &[Field::Ip, Field::Port]] {
            for address in [&mut long, &mut wrong] {
                let error = address.socket().map_or_else(|(_, error)| error, |_| "");
                let page = form("JOIN GAME", address, fields, error);
                for cursor in [Item::Edit(Field::Port), Item::Confirm, Item::Back] {
                    assert_tidy(&Screen::Panel(page.at(cursor)));
                }
            }
        }
    }

    #[test]
    fn addresses_are_checked_field_by_field() {
        let valid = address("192.168.1.23", "21711").socket();
        assert_eq!(valid, Ok(([192, 168, 1, 23], 21711).into()));
        for (ip, port, wrong) in [
            ("", "21711", Field::Ip),
            ("192.168.1.", "21711", Field::Ip),
            ("1.2.3.256", "21711", Field::Ip),
            ("", "", Field::Ip),
            ("127.0.0.1", "", Field::Port),
            ("127.0.0.1", "0", Field::Port),
            ("127.0.0.1", "65536", Field::Port),
        ] {
            let error = address(ip, port).socket().unwrap_err();
            assert_eq!(error.0, wrong, "{ip}:{port}");
        }
    }

    #[test]
    fn a_whole_address_replaces_the_suggested_beginning() {
        for beginning in ["10.0.0.", "192.168.1.", "192.168.17.", "192.168.178."] {
            let address = address(&format!("{beginning}192.168.178.25"), "21711");
            assert_eq!(address.ip, "192.168.178.25", "after {beginning}");
        }
    }

    #[test]
    fn typing_replaces_a_complete_value_that_was_offered() {
        let mut address = address("192.168.1.42", "21711");
        address.push(Field::Ip, '1', true);
        address.push(Field::Ip, '0', false);
        address.push(Field::Port, '4', true);
        assert_eq!((&*address.ip, &*address.port), ("10", "4"));
        // An incomplete one is the beginning of what is typed.
        address.ip = "192.168.1.".to_string();
        address.push(Field::Ip, '7', true);
        assert_eq!(address.ip, "192.168.1.7");
    }

    #[test]
    fn only_what_can_be_part_of_an_address_is_accepted() {
        let address = address("1x.2 é.3:.4", "-1.2e34567");
        assert_eq!((&*address.ip, &*address.port), ("1.2.3.4", "12345"));
    }
}
