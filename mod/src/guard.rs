//! Zoner og claims (aftale med KANi Permissions, uden fælles kode; samme mønster som KANi Computers' guard.rs).
//!
//! Staven sætter blokke med `set_block`, så permissions-moddets egne spillerhooks ser dem ikke. Derfor spørges der
//! for hver blok med kommandoen `kp may <spiller> place <x> <y> <z> <dim>`, som svarer `kp-may allow` eller
//! `kp-may deny`. Findes kommandoen ikke (intet permissions-mod), må staven alt, som spilleren selv må.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mod_api::ServerHost;

/// Svar gemmes så længe (en maskine spørger ofte om den samme kiste).
const KEEP: Duration = Duration::from_secs(2);

/// Hvad svaret på `kp may` betyder: `Some(allow)`, eller `None`, når der ikke kom et svar.
pub fn answer(feedback: &[String]) -> Option<bool> {
    feedback.iter().rev().find_map(|l| {
        if l.contains("kp-may allow") {
            Some(true)
        } else if l.contains("kp-may deny") {
            Some(false)
        } else {
            None
        }
    })
}

type Key = (u128, &'static str, String, [i32; 3]);
static CACHE: Mutex<Option<HashMap<Key, (bool, Instant)>>> = Mutex::new(None);

/// Må ejeren `owner` gøre `action` ("break", "place", "use") ved `pos`? Uden permissions-mod: ja. Med et, der ikke
/// svarer forståeligt: nej (hellere for lidt end for meget).
pub fn may(host: &mut dyn ServerHost, owner: u128, action: &'static str, dim: &str, pos: [i32; 3]) -> bool {
    let key = (owner, action, dim.to_owned(), pos);
    let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let map = cache.get_or_insert_with(HashMap::new);
    if let Some((ok, at)) = map.get(&key)
        && at.elapsed() < KEEP
    {
        return *ok;
    }
    if map.len() > 4096 {
        map.retain(|_, (_, at)| at.elapsed() < KEEP);
    }
    let ok = if host.commands().command_info("kp").is_none() {
        true
    } else {
        let line = format!("kp may {owner:032x} {action} {} {} {} {dim}", pos[0], pos[1], pos[2]);
        answer(&host.commands().run_command_with_output(&line).feedback).unwrap_or(false)
    };
    map.insert(key, (ok, Instant::now()));
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_is_read_from_the_feedback() {
        let f = |v: &[&str]| answer(&v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(f(&["[kp] kp-may allow"]), Some(true));
        assert_eq!(f(&["[kp] kp-may deny"]), Some(false));
        assert_eq!(f(&["Unknown or incomplete command"]), None);
        assert_eq!(f(&[]), None);
    }
}
