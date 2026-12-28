//! What a server opens before it hosts a game (E22 M1 T2): the key, the peers, the accounts, the
//! ladders, the offers, maps and rules on their packs, the game ids. One sequence for the two who
//! need it, an [`Opener`] saying which: the start ([`crate::launch`]) stops at the first fault and
//! writes what it lacks (a key at once; a season's line and a bot's account once nothing it opens
//! can stop it any more, [`write_held`]); `h3-server check` ([`crate::check`]) goes on past a fault
//! to name them all and writes nothing, its new accounts and seasons in memory only. What can stop
//! a start belongs here, or the check misses it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_protocol::connection::Signer as _;
use h3_protocol::wire::CardContent;

use crate::accounts::{Accounts, Ed25519};
use crate::game::{Offer, Stores};
use crate::ids::GameIds;
use crate::journal::{self, Log};
use crate::key::{KEY_FILE, ServerKey};
use crate::ladders::{self, Ladders};
use crate::peers::{Peers, Tls};
use crate::saves::Saves;
use crate::shipped::Shipped;
use crate::whole::host::{self, HostRules};
use crate::whole::{self, MapOffer};
use crate::{Config, Error};

/// Who opens: a start, or a check, which writes nothing.
#[derive(Debug)]
pub(crate) struct Opener {
    check: bool,
    /// A check's faults, each of which would stop a start.
    faults: RefCell<Vec<Error>>,
    /// What a start would say, for a check.
    notes: RefCell<Vec<String>>,
    /// The logs a check read before their turn ([`Opener::read_ahead`]).
    ahead: RefCell<BTreeMap<PathBuf, io::Result<(Log, String)>>>,
}

impl Opener {
    /// A start: a note goes to standard error, a fault ends it.
    pub(crate) fn start() -> Self {
        Self::new(false)
    }

    /// A check: notes and faults are kept, for its report.
    pub(crate) fn check() -> Self {
        Self::new(true)
    }

    fn new(check: bool) -> Self {
        Self {
            check,
            faults: RefCell::default(),
            notes: RefCell::default(),
            ahead: RefCell::default(),
        }
    }

    /// Says `text` to the operator.
    pub(crate) fn note(&self, text: String) {
        if self.check {
            self.notes.borrow_mut().push(text);
        } else {
            eprintln!("h3-server: {text}");
        }
    }

    /// What `made` made. A fault ends a start; a check keeps it and goes on without.
    pub(crate) fn take<T>(&self, made: Result<T, Error>) -> Result<Option<T>, Vec<Error>> {
        match made {
            Ok(made) => Ok(Some(made)),
            Err(fault) if self.check => {
                self.faults.borrow_mut().push(fault);
                Ok(None)
            }
            Err(fault) => Err(vec![fault]),
        }
    }

    /// [`Opener::take`] for what `make` makes of each of `configs`.
    fn each<C, T>(
        &self,
        configs: &[C],
        make: impl Fn(&C) -> Result<T, Error>,
    ) -> Result<Vec<T>, Vec<Error>> {
        let mut made = Vec::with_capacity(configs.len());
        for config in configs {
            made.extend(self.take(make(config))?);
        }
        Ok(made)
    }

    /// The log at `path` and its complete lines: opened, and created if missing; by a check, read,
    /// or as it was read ahead.
    pub(crate) fn log(&self, path: &Path) -> io::Result<(Log, String)> {
        if self.check {
            let ahead = self.ahead.borrow_mut().remove(path);
            ahead.unwrap_or_else(|| journal::read_log(path))
        } else {
            journal::open_log(path)
        }
    }

    /// A check reads the logs at `paths` now, for their turn. A start has the data directory to
    /// itself and needs no such order.
    fn read_ahead(&self, paths: impl Iterator<Item = PathBuf>) {
        if self.check {
            let read = paths.map(|path| {
                let read = journal::read_log(&path);
                (path, read)
            });
            self.ahead.borrow_mut().extend(read);
        }
    }

    /// The key of the data directory `data`, written there first if there is none; by a check, one
    /// of its own then, which nobody sees.
    fn key(&self, data: &Path) -> Result<ServerKey, Error> {
        let path = data.join(KEY_FILE);
        if !matches!(path.try_exists(), Ok(false)) {
            return ServerKey::existing(data);
        }
        // An operator who lost the key file has a data directory without it.
        let used = ["players.log", "next-game", "games", "whole", "ladders"];
        self.note(if used.iter().any(|name| data.join(name).exists()) {
            format!(
                "WARNING: no key in {} though the data directory was in use: the server gets a new \
                 one, a new identity that every client which pinned the old one refuses; if a \
                 backup has the old key, stop and put it back",
                path.display()
            )
        } else {
            format!("a new key in {}", path.display())
        });
        if !self.check {
            return ServerKey::open(data);
        }
        let mut seed = [0; 32];
        getrandom::fill(&mut seed).map_err(|e| Error(format!("OS randomness: {e}")))?;
        Ok(ServerKey::from_seed(seed))
    }

    /// The faults and the notes a check kept so far, taken.
    pub(crate) fn told(&self) -> (Vec<Error>, Vec<String>) {
        (self.faults.take(), self.notes.take())
    }
}

/// The first of `faults`: a start's only one.
pub(crate) fn first(faults: Vec<Error>) -> Error {
    (faults.into_iter().next()).unwrap_or_else(|| Error(String::from("not everything opened")))
}

/// What a server opened.
pub(crate) struct Opened {
    /// The server's identity (E16 M6 T1).
    pub key: ServerKey,
    /// The servers it vouches for, whose cards it fetches (E16 M6 T3), and the TLS client that
    /// fetches them.
    pub peers: Arc<Peers>,
    pub tls: Tls,
    pub offers: Vec<Arc<Offer>>,
    pub maps: Vec<Arc<MapOffer>>,
    /// The rules hosts' maps may play on (E24 M8 T2c1), compiled once.
    pub hosts: Vec<Arc<HostRules>>,
    /// The rulesets the server's card names (E16 M6 T2).
    pub content: Vec<CardContent>,
    pub stores: Stores,
}

/// Writes what a start's opening of `stores` added to the player log and the ladders' logs, a
/// format line before it where one needs it (E22 M2): called once nothing the start opens or checks
/// can stop it any more. So a newer build that fails to start leaves the logs as the older one
/// reads them.
pub(crate) fn write_held(stores: &Stores) -> Result<(), Error> {
    stores.accounts.write_held()?;
    stores.ladders.write_held()
}

/// Opens what `config` names, `by` a start or a check; `roots` gives the certificates a `wss://`
/// peer is checked against. The faults otherwise: a start's first, a check's all.
pub(crate) fn open(
    config: &Config,
    roots: fn() -> rustls::RootCertStore,
    by: &Opener,
) -> Result<Opened, Vec<Error>> {
    let (data, packs) = (&config.server.data, &config.content.packs);
    let key = by.take(by.key(data))?;
    let own = key.as_ref().map(|key| key.key()).unwrap_or_default();
    let peers = by.take(Peers::new(&config.peers, &config.discovery, own))?;
    let tls = by.take(Tls::new(roots))?;
    // A ladder's line names accounts registered before it. Beside a server that writes on, a check
    // reads the lines first, or it misses an account they name (a backup's order, `backup::take`).
    let logs = (config.ladders.iter()).map(|ladder| ladders::path(data, &ladder.id));
    by.read_ahead(logs);
    let accounts = by.take(Accounts::opened(data, Box::new(Ed25519), by))?;
    // The ladders' bots are accounts of their own (E16 M4 T5), before the ladders name them.
    let bots = (config.ladders.iter().flat_map(|ladder| &ladder.bots))
        .map(|bot| (bot.login.as_str(), bot.display.as_str()));
    let named = match &accounts {
        Some(accounts) => by.take(accounts.bots(bots))?.is_some(),
        None => false,
    };
    // Where the accounts have a fault, the ladders' logs are not blamed for the names they miss.
    let known = |login: &str| {
        !named || (accounts.as_ref()).is_some_and(|accounts| accounts.get(login).is_some())
    };
    let ladders = Ladders::opened(&config.ladders, packs, data, (&known, by))?;
    let offers = by.each(&config.offers, |offer| {
        Offer::load(offer, packs).map(Arc::new)
    })?;
    let pinned = |kind: &str, id: &str, seeds: Option<(u64, u64)>| {
        if let Some(note) = whole::pinned_seeds(kind, id, seeds) {
            by.note(note);
        }
    };
    let maps = by.each(&config.maps, |map| {
        let loaded = MapOffer::load(map, packs).map(Arc::new)?;
        pinned("map", &map.id, map.seeds);
        Ok(loaded)
    })?;
    let hosts = by.each(&config.host_rules, |rules| {
        let loaded = HostRules::load(rules, packs).map(Arc::new)?;
        pinned("host_rules", &rules.id, rules.seeds);
        Ok(loaded)
    })?;
    let ids = by.take(GameIds::open(data))?;
    let content = crate::card_content(&offers, &ladders);
    // The hosts' stored maps (E24 M8 T2c3a), the shipped ones never kept beside a replay.
    let shipped = by.take(Shipped::load())?;
    #[cfg(test)]
    let shipped = shipped.map(|shipped| shipped.with(&config.server.test_shipped));
    let faults = by.faults.take();
    let (Some(key), Some(peers), Some(tls), Some(accounts), Some(ids), Some(shipped), true) =
        (key, peers, tls, accounts, ids, shipped, faults.is_empty())
    else {
        return Err(faults);
    };
    let maps_kept = host::Store::new(data, shipped, config.limits.host_map_file_bytes);
    let maps_kept = Arc::new(maps_kept);
    let saves = Saves::open(data, config.limits.saves(), Arc::clone(&maps_kept));
    Ok(Opened {
        key,
        peers: Arc::new(peers),
        tls,
        offers,
        maps,
        hosts,
        content,
        stores: Stores {
            accounts: Arc::new(accounts),
            ladders: Arc::new(ladders),
            ids: Arc::new(ids),
            maps: maps_kept,
            saves: Arc::new(saves),
        },
    })
}
