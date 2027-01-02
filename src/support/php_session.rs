//! Reads the sessions of the PHP app this app replaced, so that nobody is logged out by the switch. Can be deleted once every
//! session the PHP app issued has expired, which is `SESSION_LIFETIME` after the last request it served.

use laravel::str::Uuid;
use serde::Deserialize;

/// Where Laravel's session guard keeps the ID of the logged-in user; the suffix is the SHA-1 of the guard's class name
const USER_KEY: &[u8] = b"login_web_59ba36addc2b2f9401580f014c7f58ea4e30989d";

const MAX_DEPTH: usize = 16;

#[derive(Deserialize)]
struct Payload {
    data: String,
    expires: i64,
}

/// Laravel session IDs are 40 letters and digits. The cookie driver names the cookie that holds a session's data after its ID.
pub fn is_session_id(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The ID of the user who is logged in according to the (already decrypted) data cookie of a session, unless it expired
pub fn user_id(cookie: &str, now: i64) -> Option<Uuid> {
    let payload: Payload = serde_json::from_str(cookie).ok()?;
    if payload.expires < now {
        return None;
    }

    top_level_string(payload.data.as_bytes(), USER_KEY)?.parse().ok()
}

/// The string under `wanted` in a serialized PHP array. Sessions hold text that visitors control, such as flashed form input,
/// so this walks the structure by its length prefixes and never searches the text for the key.
fn top_level_string(data: &[u8], wanted: &[u8]) -> Option<String> {
    let mut reader = Reader { rest: data };
    reader.expect(b"a:")?;
    let entries = reader.number(b':')?;
    reader.expect(b"{")?;

    let mut found = None;
    for _ in 0..entries {
        let is_wanted = if reader.rest.starts_with(b"s:") {
            reader.string()? == wanted
        } else {
            reader.skip(0)?;
            false
        };

        if is_wanted && reader.rest.starts_with(b"s:") {
            found = Some(String::from_utf8(reader.string()?.to_vec()).ok()?);
        } else {
            reader.skip(0)?;
        }
    }
    reader.expect(b"}")?;

    found.filter(|_| reader.rest.is_empty())
}

struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn expect(&mut self, prefix: &[u8]) -> Option<()> {
        self.rest = self.rest.strip_prefix(prefix)?;
        Some(())
    }

    fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.rest.split_at_checked(length)?;
        self.rest = rest;
        Some(taken)
    }

    fn until(&mut self, end: u8) -> Option<&'a [u8]> {
        let position = self.rest.iter().position(|byte| *byte == end)?;
        let taken = self.take(position)?;
        self.take(1)?;
        Some(taken)
    }

    fn number(&mut self, end: u8) -> Option<usize> {
        std::str::from_utf8(self.until(end)?).ok()?.parse().ok()
    }

    /// `"<length bytes>"`, without what follows it
    fn quoted(&mut self) -> Option<&'a [u8]> {
        let length = self.number(b':')?;
        self.expect(b"\"")?;
        let value = self.take(length)?;
        self.expect(b"\"")?;
        Some(value)
    }

    fn string(&mut self) -> Option<&'a [u8]> {
        self.expect(b"s:")?;
        let value = self.quoted()?;
        self.expect(b";")?;
        Some(value)
    }

    fn members(&mut self, depth: usize) -> Option<()> {
        let entries = self.number(b':')?;
        self.expect(b"{")?;
        for _ in 0..entries {
            self.skip(depth + 1)?;
            self.skip(depth + 1)?;
        }
        self.expect(b"}")
    }

    fn skip(&mut self, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }

        match *self.rest.first()? {
            b'N' => self.expect(b"N;"),
            b'b' | b'i' | b'd' | b'r' | b'R' => self.until(b';').map(|_| ()),
            b's' => self.string().map(|_| ()),
            b'E' => {
                self.expect(b"E:")?;
                self.quoted()?;
                self.expect(b";")
            }
            b'a' => {
                self.expect(b"a:")?;
                self.members(depth)
            }
            b'O' => {
                self.expect(b"O:")?;
                self.quoted()?;
                self.expect(b":")?;
                self.members(depth)
            }
            b'C' => {
                self.expect(b"C:")?;
                self.quoted()?;
                self.expect(b":")?;
                let length = self.number(b':')?;
                self.expect(b"{")?;
                self.take(length)?;
                self.expect(b"}")
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0b6f3c1e-58a4-4a53-9a43-2f0f3f9a1c11";

    fn string(value: &str) -> String {
        format!("s:{}:\"{value}\";", value.len())
    }

    fn login(id: &str) -> String {
        string(std::str::from_utf8(USER_KEY).unwrap()) + &string(id)
    }

    fn cookie(entries: usize, body: &str, expires: i64) -> String {
        serde_json::json!({ "data": format!("a:{entries}:{{{body}}}"), "expires": expires }).to_string()
    }

    #[test]
    fn a_logged_in_session_names_its_user() {
        let body = string("_token") + &string("abc") + &login(ID);

        assert_eq!(user_id(&cookie(2, &body, 100), 50), Some(ID.parse().unwrap()));
    }

    #[test]
    fn nested_values_are_stepped_over() {
        let body = string("_flash")
            + "a:2:{s:3:\"old\";a:0:{}s:3:\"new\";a:1:{i:0;b:1;}}"
            + &string("errors")
            + "O:8:\"stdClass\":2:{s:1:\"a\";N;s:1:\"b\";d:1.5;}"
            + &login(ID);

        assert_eq!(user_id(&cookie(3, &body, 100), 50), Some(ID.parse().unwrap()));
    }

    #[test]
    fn a_guest_session_names_nobody() {
        let body = string("_token") + &string("abc");

        assert_eq!(user_id(&cookie(1, &body, 100), 50), None);
    }

    #[test]
    fn an_expired_session_names_nobody() {
        assert_eq!(user_id(&cookie(1, &login(ID), 100), 101), None);
    }

    #[test]
    fn the_key_inside_a_value_is_just_text() {
        let body = string("url") + &string(&login(ID));

        assert_eq!(user_id(&cookie(1, &body, 100), 50), None);
    }

    #[test]
    fn the_key_inside_a_nested_array_is_not_the_login() {
        let body = string("_old_input") + "a:1:{" + &login(ID) + "}";

        assert_eq!(user_id(&cookie(1, &body, 100), 50), None);
    }

    #[test]
    fn malformed_data_names_nobody() {
        for data in ["", "a:", "a:1:{", "a:1:{s:999:\"x\";", "a:99999999999:{}", "x:1;"] {
            let cookie = serde_json::json!({ "data": data, "expires": 100 }).to_string();
            assert_eq!(user_id(&cookie, 50), None, "{data}");
        }
        assert_eq!(user_id("not json", 50), None);
        assert_eq!(user_id(&cookie(1, &(login(ID) + "trailing"), 100), 50), None);
    }

    #[test]
    fn deep_nesting_is_refused() {
        let body = string("deep") + &"a:1:{i:0;".repeat(10_000) + "N;" + &"}".repeat(10_000) + &login(ID);

        assert_eq!(user_id(&cookie(2, &body, 100), 50), None);
    }
}
