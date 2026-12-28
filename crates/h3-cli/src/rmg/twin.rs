//! A map that is the same for both its players by construction, made of a generated one: the control of `h3 rmg
//! games` (`--twin`, E30 T7b). Level 0 is the one-level map, level 1 a copy of it; one start is kept, the lower
//! colour's on level 0 and the other colour's on level 1, and the other start's town stands empty on both.
//! A two-way monolith in place of the pile nearest to the middle of the two starts joins the levels, on both at
//! the same place; prisons are left out. Exchanging the levels gives the same map with the colours swapped, so whatever makes one of
//! the players win more often is not the map.

use h3_map::RawMap;
use h3_map::model::{Body, MainTown, Object, Pos, Template};

/// The class of a two-way monolith.
const MONOLITH: u32 = 45;
/// Its types.
const MONOLITHS: u32 = 8;
/// What a copied town's or monster's identifier gets added, so that it stays the map's only one.
const COPIED: u32 = 1 << 24;
/// The class of a prison.
const PRISON: u32 = 62;
const NOBODY: u8 = 0xFF;

/// `raw` as a map of two equal levels, the start of its lower (`kept` 0) or its other colour (1) on both. The file
/// names level 0's objects first, with `turned` level 1's.
///
/// # Errors
///
/// A map of two levels or not of two colours with a town each, no pile, no free monolith type.
pub(super) fn twin(raw: &RawMap, kept: usize, turned: bool) -> Result<RawMap, String> {
    if raw.header.two_levels {
        return Err("a twin is made of a map of one level".to_owned());
    }
    let mut towns = Vec::new();
    for colour in 0..8 {
        if let Some(details) = &raw.players[colour].details {
            towns.push((colour, details.main_town.ok_or("a colour without a town")?));
        }
    }
    let [(a, first), (b, second)] = towns[..] else {
        return Err(format!("{} colours", towns.len()));
    };
    let (keeper, main) = [(a, first), (b, second)][kept];
    let mut map = raw.clone();
    map.templates.push(monolith(raw)?);
    let monolith = raw.templates.len() as u32;
    let portal = (raw.objects.iter().enumerate())
        .filter(|(_, o)| matches!(o.body, Body::Resource { .. }))
        .min_by_key(|(i, o)| (far(o.pos, first.pos).max(far(o.pos, second.pos)), *i))
        .ok_or("no pile")?
        .0;
    let level = |z: u8| -> Vec<Object> {
        let mut objects = raw.objects.clone();
        (objects[portal].template, objects[portal].body) = (monolith, Body::None);
        // A prison holds a hero of its own, of whom there is one.
        objects.retain(|o| {
            raw.templates
                .get(o.template as usize)
                .is_none_or(|t| t.class != PRISON)
        });
        for object in &mut objects {
            object.pos.z = z;
            let identifier = match &mut object.body {
                Body::Town(town) => {
                    if town.owner != NOBODY {
                        let ours = usize::from(town.owner) == keeper;
                        town.owner = if ours {
                            [a, b][usize::from(z)] as u8
                        } else {
                            NOBODY
                        };
                    }
                    &mut town.identifier
                }
                Body::Monster(monster) => &mut monster.identifier,
                _ => continue,
            };
            *identifier = identifier.map(|i| i + COPIED * u32::from(z));
        }
        objects
    };
    map.objects = level(u8::from(turned));
    map.objects.extend(level(u8::from(!turned)));
    for (z, colour) in [(0, a), (1, b)] {
        map.players[colour] = raw.players[keeper].clone();
        let details = map.players[colour].details.as_mut().ok_or("no colour")?;
        let pos = Pos { z, ..main.pos };
        details.main_town = Some(MainTown { pos, ..main });
    }
    map.header.two_levels = true;
    map.terrain.levels = 2;
    map.terrain.tiles.extend_from_within(..);
    Ok(map)
}

/// A monolith of one tile, of a type `raw` has not.
fn monolith(raw: &RawMap) -> Result<Template, String> {
    let subclass = (0..MONOLITHS)
        .find(|&s| (raw.templates.iter()).all(|t| (t.class, t.subclass) != (MONOLITH, s)))
        .ok_or("no free monolith")?;
    let pile = (raw.objects.iter())
        .find(|o| matches!(o.body, Body::Resource { .. }))
        .ok_or("no pile")?;
    let mut template = raw.templates[pile.template as usize].clone();
    (template.class, template.subclass) = (MONOLITH, subclass);
    (template.passable, template.visitable) = ([0xFF; 6], [0; 6]);
    (template.passable[5], template.visitable[5]) = (0x7F, 0x80);
    Ok(template)
}

fn far(a: Pos, b: Pos) -> u8 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}
