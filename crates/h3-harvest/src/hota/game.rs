//! The game's content as the packs below `hota` give it (E34 M2 T2d): each entry's fields of both
//! files with every override no profile gates, and the pack a field comes from, whose keys its
//! references leave out. What HotA changes is compared with it.

use std::collections::BTreeMap;

use crate::quote;

/// The pack tables read: a kind's entries and their overrides.
const TABLES: [(&str, &str); 5] = [
    ("creature", "creature_override"),
    ("hero", "hero_override"),
    ("hero_class", "hero_class_override"),
    ("spell", "spell_override"),
    ("artifact", "artifact_override"),
];

/// The content by pack table and full key.
#[derive(Debug)]
pub struct Game(BTreeMap<(&'static str, String), Entry>);

/// An entry: each field with the pack that gives it.
#[derive(Debug, Default)]
pub struct Entry(BTreeMap<String, (String, toml::Value)>);

/// A key without its pack.
pub fn own_name(key: &str) -> &str {
    key.split_once(':').map_or(key, |(_, name)| name)
}

/// A key with its pack: `pack`'s where it names none.
fn full(pack: &str, key: &str) -> String {
    if key.contains(':') {
        key.to_owned()
    } else {
        format!("{pack}:{key}")
    }
}

impl Game {
    /// Reads the packs, in load order: the id, the texts of `core.toml` and `battle.toml`.
    ///
    /// # Errors
    /// A text that is no TOML, or an entry without its key.
    pub fn read(packs: &[[&str; 3]]) -> Result<Self, String> {
        let mut out: BTreeMap<(&'static str, String), Entry> = BTreeMap::new();
        for [pack, core, battle] in packs {
            for text in [core, battle] {
                let parsed: toml::Table = text.parse().map_err(|e| format!("{pack}: {e}"))?;
                for (kind, changes) in TABLES {
                    for (table, name) in [(kind, "id"), (changes, "target")] {
                        let entries = parsed.get(table).and_then(toml::Value::as_array);
                        let entries = entries.into_iter().flatten();
                        for entry in entries.filter_map(toml::Value::as_table) {
                            if entry.contains_key("fixes") {
                                continue;
                            }
                            let key = entry.get(name).and_then(toml::Value::as_str);
                            let key =
                                key.ok_or_else(|| format!("{pack}: a {table} without `{name}`"))?;
                            let fields = &mut out.entry((kind, full(pack, key))).or_default().0;
                            for (field, value) in entry {
                                fields.insert(field.clone(), ((*pack).to_owned(), value.clone()));
                            }
                        }
                    }
                }
            }
        }
        Ok(Self(out))
    }

    /// The entry of a pack table by its full key.
    ///
    /// # Errors
    /// None there.
    pub fn entry(&self, table: &'static str, key: &str) -> Result<&Entry, String> {
        self.0
            .get(&(table, key.to_owned()))
            .ok_or_else(|| format!("no {table} `{key}`"))
    }
}

impl Entry {
    /// A field's value and the pack that gives it.
    fn field(&self, field: &str) -> Result<(&str, &toml::Value), String> {
        let found = self.0.get(field);
        found
            .map(|(pack, value)| (pack.as_str(), value))
            .ok_or_else(|| format!("no `{field}`"))
    }

    /// A field as text.
    ///
    /// # Errors
    /// No such field, or no text.
    pub fn text(&self, field: &str) -> Result<&str, String> {
        let (_, value) = self.field(field)?;
        value
            .as_str()
            .ok_or_else(|| format!("`{field}` is {value}"))
    }

    /// A field as a number.
    ///
    /// # Errors
    /// No such field, or none of the wanted type.
    pub fn number<T: TryFrom<i64>>(&self, field: &str) -> Result<T, String> {
        fit(self.field(field)?.1, field)
    }

    /// A field as a list of `N` numbers.
    ///
    /// # Errors
    /// No such field, another length, or no numbers of the wanted type.
    pub fn numbers<T: TryFrom<i64>, const N: usize>(&self, field: &str) -> Result<[T; N], String> {
        let (_, value) = self.field(field)?;
        list(value, field)
    }

    /// A list field's items; none where the entry has not the field.
    pub fn items(&self, field: &str) -> &[toml::Value] {
        let list = self.0.get(field).and_then(|(_, value)| value.as_array());
        list.map_or(&[], Vec::as_slice)
    }

    /// A reference in the field `field` with its pack.
    ///
    /// # Errors
    /// No such field.
    pub fn reference(&self, field: &str, key: &str) -> Result<String, String> {
        Ok(full(self.field(field)?.0, key))
    }

    /// A field that maps references to numbers, in the pack's order; empty where the entry has
    /// not the field.
    ///
    /// # Errors
    /// A value that is no number of the wanted type.
    pub fn map<T: TryFrom<i64>>(&self, field: &str) -> Result<BTreeMap<String, T>, String> {
        let Some((pack, value)) = self.0.get(field) else {
            return Ok(BTreeMap::new());
        };
        let table = value
            .as_table()
            .ok_or_else(|| format!("`{field}` is {value}"))?;
        table
            .iter()
            .map(|(key, value)| Ok((full(pack, key), fit(value, field)?)))
            .collect()
    }
}

/// A value as a number.
///
/// # Errors
/// None of the wanted type.
pub fn fit<T: TryFrom<i64>>(value: &toml::Value, field: &str) -> Result<T, String> {
    let number = value.as_integer().and_then(|n| T::try_from(n).ok());
    number.ok_or_else(|| format!("`{field}` is {value}"))
}

/// A value as a list of `N` numbers.
///
/// # Errors
/// Another length, or no numbers of the wanted type.
pub fn list<T: TryFrom<i64>, const N: usize>(
    value: &toml::Value,
    field: &str,
) -> Result<[T; N], String> {
    let items = value.as_array().map_or(&[][..], Vec::as_slice);
    let numbers = items
        .iter()
        .map(|v| fit(v, field))
        .collect::<Result<Vec<T>, String>>()?;
    numbers
        .try_into()
        .map_err(|_| format!("`{field}` is {value}"))
}

/// An override's text: its fields behind its target and the lines naming what is not built; empty
/// without either.
pub fn override_text(table: &str, key: &str, unbuilt: &[String], fields: &str) -> String {
    if unbuilt.is_empty() && fields.is_empty() {
        return String::new();
    }
    let lines: String = unbuilt.iter().map(|line| format!("{line}\n")).collect();
    format!("\n[[{table}]]\ntarget = {}\n{lines}{fields}", quote(key))
}
