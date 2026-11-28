//! A tiny rust sample exercising common token scopes.

use std::collections::HashMap;
use std::fmt;

const VERSION: &str = "1.2.0";

#[derive(Debug, Clone)]
enum Status {
    Online,
    Offline { reason: String },
}

struct Server<'a> {
    name: &'a str,
    status: Status,
    hits: u64,
}

impl fmt::Display for Server<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.name, self.hits)
    }
}

fn compute(total: Option<u64>) -> Result<u64, String> {
    match total {
        Some(n) if n > 100 => Ok(n * 2),
        Some(_) => Err("too low".to_string()),
        None => Ok(0),
    }
}

pub fn run() {
    let mut map: HashMap<String, Server> = HashMap::new();
    map.insert(
        "alpha".to_owned(),
        Server {
            name: "alpha",
            status: Status::Offline {
                reason: "reboot".to_owned(),
            },
            hits: 3_141_592,
        },
    );

    for (key, server) in &map {
        println!("{} {:?}", key, server);
        let _ = format!("count {}", compute(server.hits).unwrap_or(0));
    }

    let closure: Box<dyn Fn(u64) -> u64> = Box::new(|x| x + 1);
    println!("{}", VERSION.len() + closure(0));
}