//! Which pages a plugin can ask for.

use crate::limits::LONGEST_ADDRESS;

/// How every address of the internet a plugin can ask for or open begins.
pub const SCHEME: &str = "https://";
/// How the address of a program on this computer begins.
pub const LOCAL_SCHEMES: [&str; 2] = ["http://", "https://"];
/// The names a program on this computer can have.
pub const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// The host of an address of the internet that can be asked for, or what is wrong with it.
///
/// # Errors
/// When a plugin can never ask for that address, whatever its hosts are.
pub fn host_of(address: &str) -> Result<&str, String> {
    if address.len() > LONGEST_ADDRESS {
        return Err(format!("the address has more than {LONGEST_ADDRESS} letters"));
    }
    let Some(rest) = address.strip_prefix(SCHEME) else {
        return Err(format!("the address has to start with {SCHEME}, and it is {address}"));
    };
    if !address.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
        return Err("the address has a space or a letter that has to be written with %".to_owned());
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.contains(['@', ':']) {
        return Err(format!("{host} can only be the name of a host, without a user or a port"));
    }
    Ok(host)
}

fn is_port(text: &str) -> bool {
    let is_plain = !text.is_empty() && text.len() <= 5 && text.bytes().all(|byte| byte.is_ascii_digit()) && !text.starts_with('0');
    is_plain && text.parse::<u16>().is_ok_and(|port| port > 0)
}

/// The origin of the program on this computer an address asks for, when it is one of them.
pub fn local_origin(address: &str) -> Option<&str> {
    if address.len() > LONGEST_ADDRESS || !address.bytes().all(|byte| byte.is_ascii_graphic() && byte != b'\\') {
        return None;
    }
    let scheme = LOCAL_SCHEMES.iter().find(|scheme| address.starts_with(**scheme))?;
    let rest = &address[scheme.len()..];
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let (host, port) = authority.rsplit_once(':')?;
    if !LOCAL_HOSTS.contains(&host) || !is_port(port) {
        return None;
    }
    Some(&address[..scheme.len() + authority.len()])
}

/// Whether a text is the address of a program on this computer, written as it goes in Cargo.toml.
pub fn is_local_origin(origin: &str) -> bool {
    local_origin(origin) == Some(origin)
}

/// Why a plugin that declares these hosts cannot ask for an address, and what to write.
pub fn refusal(address: &str, hosts: &[String]) -> Option<String> {
    let host = match host_of(address) {
        Ok(host) => host,
        Err(why) => return Some(why),
    };
    if hosts.iter().any(|allowed| allowed == host) {
        return None;
    }
    Some(if hosts.is_empty() {
        format!("write web = {{ hosts = [\"{host}\"] }} among the permissions of Cargo.toml")
    } else {
        format!("add \"{host}\" to the hosts of web in Cargo.toml")
    })
}

/// Why a plugin that declares these programs on this computer cannot ask for an address, and what to write.
pub fn local_refusal(address: &str, local: &[String]) -> Option<String> {
    let origin = local_origin(address)?;
    if local.iter().any(|allowed| allowed == origin) {
        return None;
    }
    Some(if local.is_empty() {
        format!("write web = {{ local = [\"{origin}\"] }} among the permissions of Cargo.toml")
    } else {
        format!("add \"{origin}\" to the local of web in Cargo.toml")
    })
}

/// Where an address goes: the host of a page of the internet or the origin of a program on this computer.
pub fn place(address: &str) -> Option<&str> {
    host_of(address).ok().or_else(|| local_origin(address))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_asked_says_what_to_write() {
        let hosts = ["example.com".to_owned()];
        assert_eq!(refusal("https://example.com/a?b=c#d", &hosts), None);
        let add = "add \"api.example.com\" to the hosts of web in Cargo.toml";
        assert_eq!(refusal("https://api.example.com/a", &hosts).as_deref(), Some(add));
        let write = "write web = { hosts = [\"example.com\"] } among the permissions of Cargo.toml";
        assert_eq!(refusal("https://example.com", &[]).as_deref(), Some(write));
        for address in ["http://example.com", "https://example.com:8080/", "https://example.com/ a", "file:///c/secret"] {
            assert!(host_of(address).is_err(), "{address}");
        }
    }

    #[test]
    fn a_program_on_this_computer_is_a_loopback_origin_with_a_port() {
        for origin in ["http://localhost:11434", "https://localhost:443", "http://127.0.0.1:3456", "https://[::1]:8080"] {
            assert!(is_local_origin(origin), "{origin}");
        }
        for origin in [
            "http://localhost",
            "http://localhost:",
            "http://localhost:0",
            "http://localhost:080",
            "http://localhost:70000",
            "http://localhost:11434/",
            "http://localhost:11434/v1",
            "http://127.0.0.2:11434",
            "http://192.168.1.5:11434",
            "http://example.com:11434",
            "http://localhost:11434?x",
            "http://user@localhost:11434",
            "http://localhost:11434@evil.test",
            "ftp://localhost:21",
        ] {
            assert!(!is_local_origin(origin), "{origin}");
        }
        assert_eq!(local_origin("http://localhost:11434/v1/chat"), Some("http://localhost:11434"));
        assert_eq!(local_origin("https://[::1]:8080/a?b#c"), Some("https://[::1]:8080"));
        assert_eq!(local_origin("http://localhost:11434x/"), None);
        assert_eq!(local_origin("https://example.com:443/v1"), None);
    }

    #[test]
    fn a_local_address_is_told_which_origin_to_declare() {
        let none: &[String] = &[];
        let write = "write web = { local = [\"http://localhost:11434\"] } among the permissions of Cargo.toml";
        assert_eq!(local_refusal("http://localhost:11434/v1", none).as_deref(), Some(write));
        let declared = ["http://localhost:11434".to_owned()];
        assert_eq!(local_refusal("http://localhost:11434/v1", &declared), None);
        let add = "add \"https://localhost:11434\" to the local of web in Cargo.toml";
        assert_eq!(local_refusal("https://localhost:11434/v1", &declared).as_deref(), Some(add));
        assert_eq!(local_refusal("https://example.com/a", &declared), None);
    }

    #[test]
    fn a_place_is_the_host_or_the_origin() {
        assert_eq!(place("https://example.com/a"), Some("example.com"));
        assert_eq!(place("http://127.0.0.1:3456/v1/chat"), Some("http://127.0.0.1:3456"));
        assert_eq!(place("http://localhost:80"), Some("http://localhost:80"));
        assert_eq!(place("not an address"), None);
        assert_eq!(place("http://localhost/v1"), None);
    }
}
