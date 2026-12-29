//! The objects' contents and guards in a player's world (E31 T6e2, AI-Q84; ADR-0030 point 14,
//! `docs/epics/E31-design.md` §5, survey §5.2's rows 9, 10, 12 to 16, 22, 32 to 37 and 41 to 45;
//! row 27 since T6e4b1):
//! each object the world keeps, with what its viewer may not know of it (`docs/06-security.md`,
//! the adventure map) its observation's fact or a plain guess from public facts, and the state's
//! per-object blocks the same way. **A change of what a viewer may know of an object changes this
//! file in the same change** (as `world.rs`; the adventure lane's `TRAPS.md`).
//!
//! The replacements, the viewer's own knowledge kept (its team's ownership, its visits' knowledge
//! `ADV-VIS-006`, its marks, an open window's):
//! - **A wandering monster** (row 9): its count the middle of its count's word
//!   ([`MonsterParams::count_middle`](crate::ruleset::MonsterParams::count_middle); E31 T7c: the
//!   word's least before, which cost the fair computer player its fights), the survivors folded
//!   in; its aggression a month's monster's least, it may flee and grow, no treasure; no fraction.
//! - **Guards** (row 9): a guarded pile's, artifact's, scroll's or box's none. A mine's its owner's
//!   team's as they stand, else what their hint shows ([`hinted`]). A bank's (rows 13, 36) the
//!   first level whose guards give its team's hint (else the first level whose guards' word it
//!   is, the hint's guards left on it), its guards unsplit and not upgraded, its artifacts as
//!   many as the level's; looted where the viewer knows it; the first level unknown.
//! - **A town** (rows 17, 38; E31 T6e3): the viewer's own as it stands; another's garrison its
//!   upper bar as a map garrison's army at the viewer's level (below), its formation loose, its
//!   boat spot its owner's team's.
//! - **A map garrison** (row 10): its army at the viewer's level (the caller's, [`WorldShown`]):
//!   as it stands to its owner's team, each stack's count to a level of 3 (by Visions), the
//!   middle of each count's word at 2, a week's growth of each creature at 1 (E31 T7c; one of
//!   each before), none at 0; but one nobody owns, as its map's author manned it (E31 T7c), three
//!   weeks' growth at 1 ([`POSTED_WEEKS`]) and at 0 a guard's usual army ([`posted`]); its
//!   removable flag its owner's team's, else removable.
//! - **What it gives**: a pile's or a campfire's least amount of its first resource (row 32); a
//!   chest's least gold; a find's nothing; Pandora's Box empty (row 12); a scroll's
//!   nothing (row 32), an artifact lying on the map itself, a placed one (row 45) as a random
//!   one's draw (row 32; since E24 L5 the observation names both, `ObjectView::artifact`); a
//!   Prison's prisoner none (row 14); a Shrine's spell and a University's skills (row 41), a Witch Hut's
//!   skill and a gift's price its viewer's knowledge, else none; a Scholar's gift and the
//!   Pyramid's spell none.
//! - **A mine** (row 34): an abandoned mine's resource its owner's team's, else the part's first
//!   mine's; its set that one resource. **A Shipyard's** boat tile its owner's team's, else none.
//! - **A Black Market's stock** (row 35) while its window is open to the viewer, else empty.
//! - **A quest** (rows 15, 37): a quest of the viewer's log whole (its target monster renumbered),
//!   held and visited by the viewer alone, its defeat record empty, with what it speaks with
//!   (ADV-QST-014, E24 L9: the log tells it); any other none, but a hut's visited bit and its
//!   seer's name where the viewer visited it (E24 L9b).
//! - **An open question** (row 27, E31 T6e4b1; the caller's [`WorldShown::offer`]): what it tells
//!   the viewer kept at its object: a guarded artifact's or scroll's guards' first stack
//!   (ADV-PIK-007) standing alone at the middle count of its word; a monster's price to join
//!   (ADV-MON-008) its count; a dwelling's guards' creature and word (ADV-DWL-004) its week's
//!   guards alone at the word's middle. Every other question names nothing the world hides.
//! - **The blocks:** the weekly objects' marks the viewer's bit, their contents the kind's first
//!   at its least (row 42); the dwellings as their week begins (row 16), the viewer's team's
//!   without guards, the open window's as it stands; a Refugee Camp its levels' first creature
//!   with none left (row 33), the open window's as it stands; a Fountain of Fortune its kind's
//!   first value (row 43); every Magic Spring full (row 44); the Artifact Merchants' stock while
//!   their window is open, else no entry, and the random artifacts' marks the bans (row 22).

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::{ArtifactTypeId, CreatureTypeId, Formation, ResourceId, Ruleset};
use h3_contracts::{ArmyStack, PlayerId};

use super::super::dwellings::{Camp, DwellingWeek};
use super::super::monsters::join_count;
use super::super::{AdventureState, MapObject, Monster, QuestState, Resolved, StaticMap, Weekly};
use super::WorldShown;
use crate::command::{Offer, OfferKind, bit};
use crate::observe::guards_hint;
use crate::persistent::Table;
use crate::ruleset::{AdventureRuleset, Bank, BankLevel, ObjectKind, Pickup};
use crate::setup::{Guards, Holds, Mission};

/// What the world replaces an object's contents by: the rules, the viewer and what the game
/// shows it beside the map.
pub(super) struct Viewer<'a> {
    /// The core rules.
    pub(super) core: &'a Ruleset,
    /// The adventure part.
    pub(super) part: &'a AdventureRuleset,
    /// The viewer.
    pub(super) player: PlayerId,
    /// What the game shows it.
    pub(super) shown: &'a WorldShown<'a>,
    /// The object its open offer names ([`WorldShown::offer`]), looked up once.
    pub(super) asked: Option<usize>,
}

impl AdventureState {
    /// The object at `index`, which the world keeps whole, as the viewer's world holds it (the
    /// module's documentation), with the army a battle left on it there (none: the object's own).
    pub(super) fn world_object(
        &self,
        viewer: &Viewer<'_>,
        index: usize,
        object: &MapObject,
    ) -> (MapObject, Option<Vec<ArmyStack>>) {
        let part = viewer.part;
        let kind = (object.object_type)
            .and_then(|id| part.object_type(id))
            .map(|ty| &ty.kind);
        let ours = (self.owner(index)).is_some_and(|owner| self.allied(owner, viewer.player));
        let known = self.knows(viewer.player, index);
        let open = viewer.shown.window == Some(index);
        // Field by field, not the object's copy: its hidden contents are never copied.
        let mut world = MapObject {
            anchor: object.anchor,
            blocked: object.blocked,
            visitable: object.visitable,
            object_type: object.object_type,
            drawn: object.drawn,
            scenery: object.scenery,
            class: object.class,
            contents: kind.map_or_else(Vec::new, least_contents),
            monster: (object.monster.as_ref())
                .map(|monster| guessed_monster(part, monster, self.count_of(index, monster))),
            guards: None,
            holds: self.world_holds(viewer, (index, kind), &object.holds, ours),
            resolved: world_resolved(&object.resolved, (kind, known, open, ours)),
        };
        let mut left = None;
        match kind {
            Some(ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. }) => {
                left = self.world_mine(viewer, (index, kind), ours, &mut world);
            }
            Some(ObjectKind::Town { .. }) => left = self.world_town_garrison(viewer, index, ours),
            Some(ObjectKind::Bank(bank)) => {
                let level = self.world_bank(viewer, index, (bank, known), &mut left);
                let guards = bank.levels.get(usize::from(level)).map(|level| Guards {
                    army: unsplit(&level.guards),
                    question: true,
                });
                let artifacts = (bank.levels.get(usize::from(level))).map_or(0, |level| {
                    level.artifacts.iter().copied().map(usize::from).sum()
                });
                world.guards = guards;
                world.resolved = Resolved::Bank {
                    level,
                    // Placeholders: the port reads their number alone (CPU-OBJ-005).
                    artifacts: vec![ArtifactTypeId::from_raw(0); artifacts],
                };
            }
            _ => {}
        }
        let asked = (viewer.shown.offer).filter(|_| viewer.asked == Some(index));
        if let Some(offer) = asked {
            self.world_question(viewer, offer, &mut world);
        }
        (world, left)
    }

    /// What the viewer's open question `offer` at this object tells it, kept on `world` (row 27;
    /// E31 T6e4b1): a guarded artifact's or scroll's question names its guards' first stack
    /// (ADV-PIK-007, [`Self::question_guards`]), which stands alone in the world at the least
    /// count of its word; a monster's price to join (ADV-MON-008) tells its count
    /// ([`join_count`]). A dwelling's guards' question is its block's ([`world_dwellings`]); every
    /// other question names nothing the world hides.
    fn world_question(&self, viewer: &Viewer<'_>, offer: &Offer, world: &mut MapObject) {
        let part = viewer.part;
        match &offer.kind {
            OfferKind::Fight => {
                if let Some(stack) = self.question_guards(part, offer) {
                    let count = word_middle(part, word_of(part, stack.count));
                    world.guards = Some(Guards {
                        army: vec![ArmyStack {
                            slot: 0,
                            creature: stack.creature,
                            count,
                        }],
                        question: true,
                    });
                }
            }
            OfferKind::JoinForGold { price } => {
                let monster = world.monster.as_mut();
                let told = monster.and_then(|m| {
                    join_count(viewer.core, part, m.creature, price).map(|count| (m, count))
                });
                if let Some((monster, count)) = told {
                    monster.count = count;
                }
            }
            _ => {}
        }
    }

    /// The garrison of the town at `index` in the viewer's world (rows 17, 38; E31 T6e3;
    /// TWN-VEW-002, -003; `ours` whether the viewer's team owns it): the viewer's own as it
    /// stands, every other its upper bar (its garrison hero's army where one stands, which the
    /// world drops) as the viewer's level shows it ([`garrison_seen`]); none where that is empty.
    fn world_town_garrison(
        &self,
        viewer: &Viewer<'_>,
        index: usize,
        ours: bool,
    ) -> Option<Vec<ArmyStack>> {
        if self.owner(index) == Some(viewer.player) {
            return self.army_left(index).map(<[_]>::to_vec);
        }
        let bar = (self.map.town_id(index)).map_or(&[][..], |town| self.upper_bar(town));
        let level = (viewer.shown.garrison_level)(index);
        let rules = (viewer.core, viewer.part);
        let seen = garrison_seen(rules, bar, (level, ours), TOWN_WEEKS);
        (!seen.is_empty()).then_some(seen)
    }

    /// What the object at `index` holds in the viewer's world (the module's documentation; `ours`
    /// whether the viewer's team owns it): a map garrison's army at its level (nobody's at level 0
    /// [`posted`]), a quest of its log whole, an abandoned mine's set its world resource, a town's
    /// formation its owner's alone (another's loose), an artifact lying on the map itself (`kind`; a
    /// scroll's none), every other hidden part none.
    fn world_holds(
        &self,
        viewer: &Viewer<'_>,
        (index, kind): (usize, Option<&ObjectKind>),
        holds: &Holds,
        ours: bool,
    ) -> Holds {
        match holds {
            Holds::Town { .. } if self.owner(index) != Some(viewer.player) => Holds::Town {
                formation: Formation::Loose,
            },
            Holds::Artifact(_) if !matches!(kind, Some(ObjectKind::Artifact { .. })) => {
                Holds::Nothing
            }
            Holds::Spell(_) => Holds::Spell(None),
            Holds::Skills(_) => Holds::Skills(None),
            Holds::Gift(_) => Holds::Gift(None),
            Holds::Record(_) => Holds::Record(Box::default()),
            Holds::Garrison { removable, .. } => Holds::Garrison {
                army: {
                    let rules = (viewer.core, viewer.part);
                    let army = self.garrison_army(index);
                    match ((viewer.shown.garrison_level)(index), self.owner(index)) {
                        (0, None) => posted(viewer.core),
                        (level, None) => garrison_seen(rules, army, (level, ours), POSTED_WEEKS),
                        (level, _) => garrison_seen(rules, army, (level, ours), TOWN_WEEKS),
                    }
                },
                removable: !ours || *removable,
            },
            Holds::Quest(_) if !self.in_log(viewer.player, index) => Holds::Nothing,
            Holds::Resources(_) => {
                Holds::Resources(vec![self.world_mine_resource(viewer.part, index, ours)])
            }
            other => other.clone(),
        }
    }

    /// Whether the quest of the object at `index` is in `player`'s quest log (ADV-QST-011): still
    /// held, visited by that player.
    fn in_log(&self, player: PlayerId, index: usize) -> bool {
        self.quest(index)
            .is_some_and(|quest| quest.held && quest.visited_by(player))
    }

    /// The resource of the abandoned mine at `index` in the viewer's world (row 34): its owner's
    /// team's (`ours`) its drawn one, every other viewer's the part's first mine's.
    fn world_mine_resource(&self, part: &AdventureRuleset, index: usize, ours: bool) -> ResourceId {
        let drawn = (self.object_at(index).resolved.mine()).map(|(resource, _)| resource);
        drawn.filter(|_| ours).unwrap_or_else(|| first_mine(part))
    }

    /// The mine `world` at `index` of `kind` in the viewer's world (row 9, row 34): its guards as
    /// its owner's team (`ours`) sees them, else as their hint shows them ([`hinted`]), and an
    /// abandoned mine's resource; with the army left on it there: none where the guards are its
    /// kind's creature alone in slot 0 (the draw's form), else the guards (none at all after
    /// they were beaten), so that two games with one view give one world.
    fn world_mine(
        &self,
        viewer: &Viewer<'_>,
        (index, kind): (usize, Option<&ObjectKind>),
        ours: bool,
        world: &mut MapObject,
    ) -> Option<Vec<ArmyStack>> {
        let part = viewer.part;
        let standing = self.mine_guards(part, index);
        let guards = if ours {
            standing
        } else {
            hinted(part, guards_hint(part, &standing), &[])
        };
        let Some(&ObjectKind::AbandonedMine {
            guards: creature, ..
        }) = kind
        else {
            return (!guards.is_empty()).then_some(guards);
        };
        let resource = self.world_mine_resource(part, index, ours);
        let drawn = match guards[..] {
            [stack] if stack.slot == 0 && stack.creature == creature => Some(stack.count),
            _ => None,
        };
        world.resolved = Resolved::Mine {
            resource,
            guards: drawn.unwrap_or(0),
        };
        drawn.is_none().then_some(guards)
    }

    /// The level of the bank at `index` of the kind `bank` in the viewer's world (rows 13, 36),
    /// with the army left on it there in `left`: unknown to the viewer (its team's mark,
    /// `known`), the first level; known and looted, the first level (the loot kept by the visits'
    /// block); known with no guards standing, the first level with none left; else the first
    /// level whose guards give the hint the viewer sees, or the first whose guards' word is the
    /// hint's (else the first level) with the hint's guards left on it ([`hinted`]).
    fn world_bank(
        &self,
        viewer: &Viewer<'_>,
        index: usize,
        (bank, known): (&Bank, bool),
        left: &mut Option<Vec<ArmyStack>>,
    ) -> u8 {
        let part = viewer.part;
        if !known || self.is_emptied(index) {
            return 0;
        }
        let Some(hint) = guards_hint(part, self.guards_left(index)) else {
            *left = Some(Vec::new());
            return 0;
        };
        let full = |level: &BankLevel| guards_hint(part, &unsplit(&level.guards));
        let at = |test: &dyn Fn(&BankLevel) -> bool| {
            (bank.levels.iter().position(test)).and_then(|at| u8::try_from(at).ok())
        };
        if let Some(level) = at(&|level| full(level) == Some(hint)) {
            return level;
        }
        let level = at(&|level| full(level).is_some_and(|(_, word)| word == hint.1)).unwrap_or(0);
        let template: Vec<CreatureTypeId> = (bank.levels.get(usize::from(level)))
            .map_or_else(Vec::new, |level| {
                level.guards.iter().map(|&(c, _)| c).collect()
            });
        *left = Some(hinted(part, Some(hint), &template));
        level
    }
}

/// `monster`, whose count stands at `count`, in a world (row 9): the middle count of that count's
/// word, a month's monster's least aggression (0 without the months' parameters), free to flee
/// and to grow, no treasure.
fn guessed_monster(part: &AdventureRuleset, monster: &Monster, count: u32) -> Monster {
    Monster {
        creature: monster.creature,
        count: word_middle(part, word_of(part, count)),
        aggression: (part.params().months()).map_or(0, |months| months.spawn_aggression[0]),
        never_flees: false,
        no_growth: false,
        treasure: Vec::new(),
        artifact: None,
    }
}

/// The word of `count` a viewer sees (ADV-FOG-006; 0 for a part without monster parameters).
fn word_of(part: &AdventureRuleset, count: u32) -> u8 {
    (part.params().monsters()).map_or(0, |words| words.count_word(count))
}

/// The middle count of the word `word` (1 for a part without monster parameters).
fn word_middle(part: &AdventureRuleset, word: u8) -> u32 {
    (part.params().monsters()).map_or(1, |words| words.count_middle(word))
}

/// What a pickup of `kind` gives in a world (row 32): a pile's least amount, a campfire's least
/// of its first resource with its paired one, a chest's least gold; nothing for every other kind.
fn least_contents(kind: &ObjectKind) -> Vec<(ResourceId, u32)> {
    match kind {
        ObjectKind::Pickup(Pickup::Resource {
            resource,
            amount: [low, _],
            multiplier,
        }) => vec![(*resource, low.saturating_mul(multiplier.get()))],
        ObjectKind::Pickup(Pickup::Paired {
            amount: [low, _],
            resources,
            paired,
            multiplier,
        }) => resources.first().map_or_else(Vec::new, |&resource| {
            vec![
                (resource, *low),
                (*paired, low.saturating_mul(multiplier.get())),
            ]
        }),
        ObjectKind::Chest(chest) => (chest.gold.iter().map(|&(_, gold)| gold).min())
            .map_or_else(Vec::new, |gold| vec![(chest.resource, gold)]),
        _ => Vec::new(),
    }
}

/// What the build drew for an object of `kind` in a world (the module's documentation): what the
/// viewer learned by its visits (`known`, ADV-VIS-006: a Shrine's spell, a Witch Hut's skill, a
/// gift's price, a University's skills), an open Black Market's stock, a mine's draws and a
/// bank's (set by their own replacements), its owner's team's (`ours`) Shipyard's boat tile and
/// town's boat spot (E31 T6e3); none for everything else, a Black Market's stock empty.
fn world_resolved(
    resolved: &Resolved,
    (kind, known, open, ours): (Option<&ObjectKind>, bool, bool, bool),
) -> Resolved {
    let shrine = matches!(kind, Some(ObjectKind::Shrine { .. }));
    let lies = matches!(kind, Some(ObjectKind::Artifact { .. }));
    match resolved {
        Resolved::Price(_) | Resolved::Skill(_) | Resolved::Skills(_) if known => resolved.clone(),
        Resolved::Spell(_) if known && shrine => resolved.clone(),
        // E24 L5: every viewer that sees an artifact on the map sees which it is.
        Resolved::Artifact(_) if lies => resolved.clone(),
        Resolved::BoatTile(_) if ours => resolved.clone(),
        Resolved::Mine { .. } | Resolved::Bank { .. } => resolved.clone(),
        Resolved::Stock(_) if open => resolved.clone(),
        Resolved::Stock(_) => Resolved::Stock(Vec::new()),
        _ => Resolved::Nothing,
    }
}

/// The weeks' growth of its creature a stack of a town, or of a player's map garrison, counts in
/// the world where the game names the creature alone: over the first four weeks of a hundred
/// games the median stack was one week's growth, in a neutral town and under a hero inside alike
/// (E31 T7c).
const TOWN_WEEKS: u32 = 1;

/// The same of a map garrison nobody owns, whose stacks the map's author placed: the median stack
/// of the manned ones on the installed maps is 2.8 weeks' growth (E31 T7c).
const POSTED_WEEKS: u32 = 3;

/// The army of a map garrison nobody owns in the world of a viewer whom the game shows nothing of
/// it, not even whether it has one ([`posted`]): this many stacks, of a creature of this level,
/// the medians of the manned map garrisons on the installed maps (E31 T7c).
const POSTED: (u8, u8) = (3, 3);

/// The army the world puts in a map garrison nobody owns whose army the game does not show (row
/// 10, level 0): [`POSTED`]'s stacks of [`POSTED_WEEKS`]' growth each of the core's first creature
/// of its level, none in a core without one. Three of four maps with such garrisons man them, and
/// what the world leaves empty the port walks into: the fair computer player lost its army there
/// in its first week (E31 T7c). One a player owns stays empty: whoever took it beat its army and
/// leaves little behind (on Fort Noxis nothing in six of ten, E31 T7c).
fn posted(core: &Ruleset) -> Vec<ArmyStack> {
    let (stacks, level) = POSTED;
    let usual = (0..=u16::MAX)
        .map(CreatureTypeId::from_raw)
        .map_while(|id| core.creature(id).map(|info| (id, info)))
        .find(|(_, info)| info.level == level);
    (0..stacks)
        .filter_map(|slot| {
            usual.map(|(creature, info)| ArmyStack {
                slot,
                creature,
                count: grown(u32::from(info.growth), POSTED_WEEKS),
            })
        })
        .collect()
}

/// `weeks` weeks' growth of a creature that grows `growth` a week, at least one a week.
fn grown(growth: u32, weeks: u32) -> u32 {
    growth.max(1).saturating_mul(weeks)
}

/// A map garrison's or town's army `army` as the viewer's level shows it, `ours` whether its team
/// owns it (row 10; the game's `garrison_view`, TWN-VEW-002, -003): as it stands to its owner's
/// team, each stack by its place with its count from level 3 (Visions), with the middle count of
/// its word at 2; none at 0. At 1 the game names its creature alone: `weeks` weeks' growth of it
/// ([`TOWN_WEEKS`], [`POSTED_WEEKS`]), growth being public.
fn garrison_seen(
    (core, part): (&Ruleset, &AdventureRuleset),
    army: &[ArmyStack],
    (level, ours): (u8, bool),
    weeks: u32,
) -> Vec<ArmyStack> {
    if ours && level >= 3 {
        return army.to_vec();
    }
    let named = |creature| {
        let growth = core.creature(creature).map_or(1, |c| u32::from(c.growth));
        grown(growth, weeks)
    };
    (army.iter().zip(0..))
        .take_while(|_| level > 0)
        .map(|(stack, slot)| ArmyStack {
            slot,
            creature: stack.creature,
            count: match level {
                1 => named(stack.creature),
                2 => word_middle(part, word_of(part, stack.count)),
                _ => stack.count,
            },
        })
        .collect()
}

/// Guards that give `hint` (their creature when all stacks are of one, the word of their total
/// count; `observe::guards_hint`'s), none for none: one stack of the creature at the word's middle
/// count; for several, two stacks of the first two creatures of `template` (else the core's
/// first two ids) whose total is the word's middle count, at least two.
pub(super) fn hinted(
    part: &AdventureRuleset,
    hint: Option<(Option<CreatureTypeId>, u8)>,
    template: &[CreatureTypeId],
) -> Vec<ArmyStack> {
    let Some((creature, word)) = hint else {
        return Vec::new();
    };
    let middle = word_middle(part, word);
    if let Some(creature) = creature {
        return vec![ArmyStack {
            slot: 0,
            creature,
            count: middle,
        }];
    }
    let first = template
        .first()
        .copied()
        .unwrap_or(CreatureTypeId::from_raw(0));
    let second = (template.iter().copied())
        .find(|&creature| creature != first)
        .unwrap_or(CreatureTypeId::from_raw(u16::from(first.raw() == 0)));
    let total = middle.max(2);
    vec![
        ArmyStack {
            slot: 0,
            creature: first,
            count: total - 1,
        },
        ArmyStack {
            slot: 1,
            creature: second,
            count: 1,
        },
    ]
}

/// A bank level's guards unsplit and not upgraded: a stack of each creature in its order, slots
/// 0 up.
fn unsplit(guards: &[(CreatureTypeId, u32)]) -> Vec<ArmyStack> {
    (guards.iter().zip(0..))
        .map(|(&(creature, count), slot)| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect()
}

/// The resource of the part's first mine (an abandoned mine's world resource, row 34); the first
/// resource without one.
fn first_mine(part: &AdventureRuleset) -> ResourceId {
    (part.object_types().iter())
        .find_map(|ty| match ty.kind {
            ObjectKind::Mine { resource, .. } => Some(resource),
            _ => None,
        })
        .unwrap_or(ResourceId::from_raw(0))
}

/// The weekly objects' block of a world `map`, `old_of` the old index of each of its objects: each
/// one's contents its kind's first at the least (a Windmill's first resource at its least amount,
/// a Water Wheel's later amount, a Garden's first gift), its marks `viewer`'s own bit of the
/// game's (row 42); none for a map without weekly objects.
pub(super) fn world_weekly(
    state: &AdventureState,
    part: &AdventureRuleset,
    (map, old_of): (&StaticMap, &[Option<usize>]),
    viewer: PlayerId,
) -> Option<Arc<[Weekly]>> {
    let weekly: Vec<Weekly> = (map.weeklies.iter())
        .map(|&index| {
            let marks = (old_of[index].and_then(|old| state.weekly(old)))
                .map_or(0, |weekly| weekly.marks & bit(viewer));
            let (resource, amount) = least_weekly(kind_of(part, map, index));
            Weekly {
                resource,
                amount,
                marks,
            }
        })
        .collect();
    (!weekly.is_empty()).then(|| weekly.into())
}

/// A weekly object's contents of `kind` in a world (row 42): a Windmill's first resource at its
/// least amount, a Water Wheel's later amount, a Garden's first gift; nothing of the first
/// resource for every other kind.
pub(in crate::state) fn least_weekly(kind: Option<&ObjectKind>) -> (ResourceId, u32) {
    match kind {
        Some(ObjectKind::Windmill { resources, amount }) => (
            resources
                .first()
                .copied()
                .unwrap_or(ResourceId::from_raw(0)),
            amount[0],
        ),
        Some(&ObjectKind::WaterWheel {
            resource, later, ..
        }) => (resource, later),
        Some(ObjectKind::Garden { gifts }) => gifts
            .first()
            .copied()
            .unwrap_or((ResourceId::from_raw(0), 0)),
        _ => (ResourceId::from_raw(0), 0),
    }
}

/// The dwellings' block of a world `map` (row 16), `old_of` the old index of each of its objects:
/// each dwelling's week as it begins, a dwelling of the viewer's team's (`ours`, by old index)
/// without guards, the one whose window is open to the viewer as it stands; the one whose guards'
/// question is open to it (row 27, E31 T6e4b1: ADV-DWL-004's creature and word) its week with
/// those guards alone at the middle count of the word; none while every dwelling is as its week
/// begins (the block's normal form).
pub(super) fn world_dwellings(
    state: &AdventureState,
    part: &AdventureRuleset,
    (map, old_of): (&StaticMap, &[Option<usize>]),
    shown: &WorldShown<'_>,
    ours: impl Fn(usize) -> bool,
) -> Option<Arc<[DwellingWeek]>> {
    let asked = shown.offer.and_then(|offer| match offer.kind {
        OfferKind::Guarded {
            creature,
            count_word,
        } => (state.offer_object(offer)).map(|old| (old, creature, count_word)),
        _ => None,
    });
    let weeks: Vec<DwellingWeek> = (map.dwellings.iter().zip(&map.full_weeks))
        .map(|(&index, &full)| match (old_of[index], asked) {
            (Some(old), _) if shown.window == Some(old) => {
                state.dwelling_week(old).copied().unwrap_or(full)
            }
            (Some(old), Some((at, creature, word))) if at == old => full.with_guards([ArmyStack {
                slot: 0,
                creature,
                count: word_middle(part, word),
            }]),
            (Some(old), _) if ours(old) => full.without_guards(),
            _ => full,
        })
        .collect();
    (weeks[..] != map.full_weeks[..]).then(|| weeks.into())
}

/// The Refugee Camps' block of a world `map` (row 33), `old_of` the old index of each of its
/// objects: each camp its levels' first creature with none left, the one whose window is open
/// (`window`, by old index) as it stands; none for a map without camps.
pub(super) fn world_camps(
    state: &AdventureState,
    (core, part): (&Ruleset, &AdventureRuleset),
    (map, old_of): (&StaticMap, &[Option<usize>]),
    window: Option<usize>,
) -> Option<Arc<[Camp]>> {
    let camps: Vec<Camp> = (map.camps.iter().zip(&map.camp_levels))
        .map(|(&index, &levels)| {
            let open = old_of[index]
                .filter(|&old| window == Some(old))
                .and_then(|old| state.camp(old));
            open.map_or_else(
                || Camp {
                    creature: (part.random_monsters(core, levels).next())
                        .unwrap_or(CreatureTypeId::from_raw(0)),
                    count: 0,
                },
                |(creature, count)| Camp { creature, count },
            )
        })
        .collect();
    (!camps.is_empty()).then(|| camps.into())
}

/// The Fountains of Fortune's block of a world `map` (row 43): each one its kind's first value;
/// none for a map without one.
pub(super) fn world_fortunes(part: &AdventureRuleset, map: &StaticMap) -> Option<Arc<[i8]>> {
    let fortunes: Vec<i8> = (map.fountains.iter())
        .map(|&index| first_fortune(kind_of(part, map, index)))
        .collect();
    (!fortunes.is_empty()).then(|| fortunes.into())
}

/// A Fountain of Fortune's value of `kind` in a world (row 43): its kind's first; 0 for every
/// other kind.
pub(in crate::state) fn first_fortune(kind: Option<&ObjectKind>) -> i8 {
    match kind {
        Some(ObjectKind::FountainOfFortune { values, .. }) => values.first().copied().unwrap_or(0),
        _ => 0,
    }
}

/// The quests' block of a world `map` (rows 15, 37): each quest object's state as the build gives
/// it to what the world's object holds (a quest of the viewer's log alone), visited by the viewer
/// alone where it `visited` it; none for a map without quest objects.
pub(super) fn world_quests(
    map: &StaticMap,
    viewer: PlayerId,
    visited: impl Fn(usize) -> bool,
) -> Option<Arc<[QuestState]>> {
    let quests: Vec<QuestState> = (map.quests.iter())
        .map(|&index| {
            let mut state = QuestState::at_start(&map.objects[index].holds);
            if visited(index) {
                state.visited = bit(viewer);
            }
            state
        })
        .collect();
    (!quests.is_empty()).then(|| quests.into())
}

/// Each quest of a world's `objects` whose mission is a monster's defeat names its monster by its
/// new index (`new` of the old), none where the world does not keep it.
pub(super) fn renumber_targets(objects: &mut [MapObject], new: impl Fn(usize) -> Option<usize>) {
    for object in objects {
        if let Holds::Quest(quest) = &mut object.holds
            && let Mission::DefeatMonster(target) = &mut quest.mission
        {
            *target = (*target)
                .and_then(|old| usize::try_from(old).ok())
                .and_then(&new)
                .and_then(|new| u32::try_from(new).ok());
        }
    }
}

/// The kind of the object at `index` of `map`, if it has a type.
fn kind_of<'p>(
    part: &'p AdventureRuleset,
    map: &StaticMap,
    index: usize,
) -> Option<&'p ObjectKind> {
    (map.objects[index].object_type)
        .and_then(|id| part.object_type(id))
        .map(|ty| &ty.kind)
}

/// The army-left table of a world from each kept object's entry, by new index.
pub(super) fn left_table(left: Vec<(usize, Vec<ArmyStack>)>) -> Table<Vec<ArmyStack>> {
    let mut table = Table::new();
    for (index, army) in left {
        table.set(index, Some(army));
    }
    table
}
