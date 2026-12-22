//! Step 10's placed hooks (survey `docs/rules/surveys/E14-generator.md` §2.4, "The placed
//! hooks"; §3.2.10, RMG-TRS-009 to -011; E14 T5e): what a committed pile's Keymaster's Tent and
//! seer hut's quest artifact do (their vtables' slot 2, run by `Treasuring::committed` in the
//! pile's order). A quest artifact draws its artifact among the treasure artifacts left and
//! places its seer hut alone in a pile of its own ([`Treasuring::seer_hut`],
//! `rmg_quest_artifact_object_placed` 0x533A50 and `rmg_seer_hut_place` 0x54B490); a tent marks
//! its colour and places a pile of 1.5 times its value guarded by that colour's Border Guard
//! ([`Treasuring::keymaster`], `rmg_keymaster_object_placed` 0x5338E0 and
//! `rmg_keymaster_guard_pile_place` 0x54B8C0); both piles go to a near zone
//! ([`Treasuring::near_zone`], `rmg_pile_place_in_near_zone` 0x54B300 over
//! `rmg_zone_hop_distances` 0x54B180), committed there in turn, so a tent's pile's own tents
//! and quest artifacts chain. A hook whose pile finds no zone removes its object
//! (`rmg_generator_remove_object` 0x54BC50, [`Objects::remove`]) and puts an object worth v to
//! 1.5 v in its place ([`Treasuring::replace`]).
//!
//! In `faithful` no tent is ever placed (RMG-QUIRK-27: the Keymaster colour +0xF5C is never
//! written, so no tent's generator has a value): only `strict-fixed` reaches the tents' hook.

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{ArtifactClass, Ruleset};

use crate::choose::{Ask, choose};
use crate::generate::Trace;
use crate::objects::{ARTIFACT_IDS, ARTIFACTS, BORDER_GUARDS, ObjectFault};
use crate::painter::WATER;
use crate::part::ZoneKind;
use crate::pile::{Goal, Item, Pile};
use crate::treasures::{Hook, SeerHut, Treasure, TreasureInput, Treasuring};

/// The call site of a seer hut's quest artifact (`rmg_seer_hut_place`,
/// `rmg_quest_artifact_draw`): `rand() %` the treasure artifacts not disabled nor asked for
/// (signed), per quest artifact committed while one is left.
pub const SITE_QUEST_ARTIFACT: u32 = 0x0054_B511;

/// The call site of a near zone's key one hop away (`rmg_pile_place_in_near_zone`,
/// `rmg_near_zone_neighbour_draw`): `rand() % 10` (signed), + 1000.
pub const SITE_NEAR_ZONE_NEIGHBOUR: u32 = 0x0054_B366;

/// The call site of any other zone generator's key (`rmg_pile_place_in_near_zone`,
/// `rmg_near_zone_order_draw`): `rand() % 10` (signed), + 10 × its hops (the source's and the
/// unreachable ones' too).
pub const SITE_NEAR_ZONE_ORDER: u32 = 0x0054_B382;

/// The artifacts left under which the seer huts are blocked (`rmg_seer_hut_place` 0x54B4EC:
/// 0x14).
const SEERS_LEFT: usize = 20;

/// A zone generator's hops before the walk (`rmg_zone_hop_distances` 0x54B1B9: 0x4E20): an
/// unreachable one keeps it.
const NO_HOPS: i32 = 20_000;

/// A neighbour's key base (0x54B376: 0x3E8), the keys' factor per hop (0x54B396) and their
/// greatest kept (0x54B3D4: 0x7D0).
const NEIGHBOUR_KEY: i32 = 1_000;
const HOP_KEY: i32 = 10;
const NEAR_KEYS: i32 = 2_000;

/// The spacing a near zone's pile is placed at (0x54B437: 1).
const NEAR_SPACING: i32 = 1;

/// The packs' artifact keys by the original's artifact id, 0 to 140 (`h3_map`'s import codes,
/// the packs' `# original id`); 141 to 143 have none: the three ids `artifact_table_load`
/// 0x44CFFB disables (`artifacts_disabled` 0x63B98C, +0x1C).
const ARTIFACT_KEYS: [&str; 141] = [
    "base:spell_book",
    "base:spell_scroll",
    "base:the_grail",
    "base:catapult",
    "base:ballista",
    "base:ammo_cart",
    "base:first_aid_tent",
    "base:centaurs_axe",
    "base:blackshard_of_the_dead_knight",
    "base:greater_gnolls_flail",
    "base:ogres_club_of_havoc",
    "base:sword_of_hellfire",
    "base:titans_gladius",
    "base:shield_of_the_dwarven_lords",
    "base:shield_of_the_yawning_dead",
    "base:buckler_of_the_gnoll_king",
    "base:targ_of_the_rampaging_ogre",
    "base:shield_of_the_damned",
    "base:sentinels_shield",
    "base:helm_of_the_alabaster_unicorn",
    "base:skull_helmet",
    "base:helm_of_chaos",
    "base:crown_of_the_supreme_magi",
    "base:hellstorm_helmet",
    "base:thunder_helmet",
    "base:breastplate_of_petrified_wood",
    "base:rib_cage",
    "base:scales_of_the_greater_basilisk",
    "base:tunic_of_the_cyclops_king",
    "base:breastplate_of_brimstone",
    "base:titans_cuirass",
    "base:armor_of_wonder",
    "base:sandals_of_the_saint",
    "base:celestial_necklace_of_bliss",
    "base:lions_shield_of_courage",
    "base:sword_of_judgement",
    "base:helm_of_heavenly_enlightenment",
    "base:quiet_eye_of_the_dragon",
    "base:red_dragon_flame_tongue",
    "base:dragon_scale_shield",
    "base:dragon_scale_armor",
    "base:dragonbone_greaves",
    "base:dragon_wing_tabard",
    "base:necklace_of_dragonteeth",
    "base:crown_of_dragontooth",
    "base:still_eye_of_the_dragon",
    "base:clover_of_fortune",
    "base:cards_of_prophecy",
    "base:ladybird_of_luck",
    "base:badge_of_courage",
    "base:crest_of_valor",
    "base:glyph_of_gallantry",
    "base:speculum",
    "base:spyglass",
    "base:amulet_of_the_undertaker",
    "base:vampires_cowl",
    "base:dead_mans_boots",
    "base:garniture_of_interference",
    "base:surcoat_of_counterpoise",
    "base:boots_of_polarity",
    "base:bow_of_elven_cherrywood",
    "base:bowstring_of_the_unicorns_mane",
    "base:angel_feather_arrows",
    "base:bird_of_perception",
    "base:stoic_watchman",
    "base:emblem_of_cognizance",
    "base:statesmans_medal",
    "base:diplomats_ring",
    "base:ambassadors_sash",
    "base:ring_of_the_wayfarer",
    "base:equestrians_gloves",
    "base:necklace_of_ocean_guidance",
    "base:angel_wings",
    "base:charm_of_mana",
    "base:talisman_of_mana",
    "base:mystic_orb_of_mana",
    "base:collar_of_conjuring",
    "base:ring_of_conjuring",
    "base:cape_of_conjuring",
    "base:orb_of_the_firmament",
    "base:orb_of_silt",
    "base:orb_of_tempestuous_fire",
    "base:orb_of_driving_rain",
    "base:recanters_cloak",
    "base:spirit_of_oppression",
    "base:hourglass_of_the_evil_hour",
    "base:tome_of_fire_magic",
    "base:tome_of_air_magic",
    "base:tome_of_water_magic",
    "base:tome_of_earth_magic",
    "base:boots_of_levitation",
    "base:golden_bow",
    "base:sphere_of_permanence",
    "base:orb_of_vulnerability",
    "base:ring_of_vitality",
    "base:ring_of_life",
    "base:vial_of_lifeblood",
    "base:necklace_of_swiftness",
    "base:boots_of_speed",
    "base:cape_of_velocity",
    "base:pendant_of_dispassion",
    "base:pendant_of_second_sight",
    "base:pendant_of_holiness",
    "base:pendant_of_life",
    "base:pendant_of_death",
    "base:pendant_of_free_will",
    "base:pendant_of_negativity",
    "base:pendant_of_total_recall",
    "base:pendant_of_courage",
    "base:everflowing_crystal_cloak",
    "base:ring_of_infinite_gems",
    "base:everpouring_vial_of_mercury",
    "base:inexhaustible_cart_of_ore",
    "base:eversmoking_ring_of_sulfur",
    "base:inexhaustible_cart_of_lumber",
    "base:endless_sack_of_gold",
    "base:endless_bag_of_gold",
    "base:endless_purse_of_gold",
    "base:legs_of_legion",
    "base:loins_of_legion",
    "base:torso_of_legion",
    "base:arms_of_legion",
    "base:head_of_legion",
    "base:sea_captains_hat",
    "base:spellbinders_hat",
    "base:shackles_of_war",
    "base:orb_of_inhibition",
    "ab:vial_of_dragon_blood",
    "ab:armageddons_blade",
    "sod:angelic_alliance",
    "sod:cloak_of_the_undead_king",
    "sod:elixir_of_life",
    "sod:armor_of_the_damned",
    "sod:statue_of_legion",
    "sod:power_of_the_dragon_father",
    "sod:titans_thunder",
    "sod:admirals_hat",
    "sod:bow_of_the_sharpshooter",
    "sod:wizards_well",
    "sod:ring_of_the_magi",
    "sod:cornucopia",
];

/// The artifacts a seer hut may ask for, by the original's id 0 to 143, as
/// `rmg_seer_hut_place` 0x54B4C9 tests `artifact_setup_pointer` 0x660B68's records: of the
/// treasure class (+0xC bit 1, ARTRAITS.TXT's T: `core`'s [`ArtifactClass::Treasure`]) and not
/// disabled (+0x1C, the ids 141 to 143, which have no key); an id whose key `core` lacks never.
/// The format does not matter (every version reads 0 to 143).
// rule: RMG-TRS-010
pub fn quest_artifacts(core: &Ruleset) -> Vec<bool> {
    (0..ARTIFACT_IDS)
        .map(|id| {
            ARTIFACT_KEYS
                .get(id)
                .and_then(|key| core.artifact_by_key(key))
                .and_then(|a| core.artifact(a))
                .is_some_and(|a| a.class == ArtifactClass::Treasure)
        })
        .collect()
}

impl<T: Trace> Treasuring<'_, '_, '_, T> {
    /// The placed object `object`'s `hook` (its vtable's slot 2, RMG-TRS-009 and -010):
    /// whether it removed the object.
    // rule: RMG-TRS-009, RMG-TRS-010
    pub(crate) fn hook(&mut self, object: usize, hook: Hook) -> bool {
        match hook {
            Hook::Keymaster { value } => self.keymaster(object, value),
            Hook::QuestArtifact { hut, generator } => self.seer_hut(object, hut, generator),
        }
    }

    /// `rmg_quest_artifact_object_placed` 0x533A50 and `rmg_seer_hut_place` 0x54B490 for the
    /// quest artifact `artifact` of a seer hut of prototype `hut` and object generator
    /// `generator` (RMG-TRS-010): the artifacts 0 to 143 a seer hut may ask for
    /// ([`quest_artifacts`]) that none asks for yet (+0x1024) counted; under 20 the seer huts
    /// blocked (+0x10B4, for good); none: the hut deleted, the artifact left as it is. Else
    /// `rand() %` them (0x54B511, signed) is the quest, the r-th by id; the artifact object
    /// takes the first prototype of class group 5 of its subclass ([`Objects::retype`]; none:
    /// the original reads past the vector, [`ObjectFault::Prototype`], the hut deleted). The
    /// zone generator of its anchor's zone byte ([`Treasuring::zone_at`]); a pile holding the hut
    /// alone at its centre ([`Pile::centre`]), its box, its ring traced and marked (bit 23),
    /// placed by [`Treasuring::near_zone`]. Placed: the artifact asked for and +0xF58 moved
    /// ([`Objects::seer_placed`]), the hut kept ([`SeerHut`]). Not placed: v the hut generator's
    /// value for that zone generator now (+0x10B4 may have just blocked it: −1), the artifact
    /// replaced ([`Treasuring::replace`]) and the hut deleted. Whether the artifact was removed.
    // rule: RMG-TRS-010
    fn seer_hut(&mut self, artifact: usize, hut: usize, generator: usize) -> bool {
        let free: Vec<usize> = (0..ARTIFACT_IDS)
            .filter(|&a| self.input.quests.get(a) == Some(&true) && !self.objects.quests()[a])
            .collect();
        if free.len() < SEERS_LEFT {
            self.objects.block_seers();
        }
        if free.is_empty() {
            self.objects.deleted(hut);
            return false;
        }
        // `rand()` is not negative: the signed remainder is the unsigned one.
        let quest = free[self.stream.draw(SITE_QUEST_ARTIFACT) as usize % free.len()];
        let found = self.objects.with_subclass(ARTIFACTS, quest as u32).next();
        let at = self.objects.placed()[artifact].position;
        let (Some(prototype), Some(from)) = (found, self.zone_at(at)) else {
            self.objects.fail(ObjectFault::Prototype);
            self.objects.deleted(hut);
            return false;
        };
        self.objects.retype(artifact, prototype);
        let mut pile = Pile::new();
        let centre = pile.centre(self.objects, hut);
        pile.place(self.objects, Item::Hut(hut), centre);
        pile.compute_box();
        pile.trace();
        pile.mark_ring(self.objects);
        if self.near_zone(&mut pile, from) {
            // The hut's pile holds no hook: the hut is the last object placed.
            let placed = self.objects.placed().len() - 1;
            self.objects.seer_placed(quest);
            self.out.seers.push(SeerHut {
                hut: placed,
                artifact,
                quest: quest as u32,
            });
            return false;
        }
        let choose = &self.input.pile.choose;
        let values = choose.values(&self.input.zone(from).choice(), self.objects);
        let v = choose
            .generators
            .value(&choose.generators.generators()[generator], &values);
        self.replace(artifact, v, from);
        self.objects.deleted(hut);
        true
    }

    /// `rmg_keymaster_object_placed` 0x5338E0 for the tent `tent` worth `value` (RMG-TRS-009):
    /// the zone generator of its anchor's zone byte ([`Treasuring::zone_at`]; none: nothing
    /// done); its guarded pile ([`Treasuring::guarded_pile`]) of 1.5 × its value (signed,
    /// truncated); not placed: the tent replaced by an object worth v to 1.5 v
    /// ([`Treasuring::replace`]). Whether the tent was removed.
    // rule: RMG-TRS-009
    fn keymaster(&mut self, tent: usize, value: i32) -> bool {
        let at = self.objects.placed()[tent].position;
        let Some(from) = self.zone_at(at) else {
            return false;
        };
        if self.guarded_pile(tent, from, value.wrapping_mul(3) / 2) {
            return false;
        }
        self.replace(tent, value, from);
        true
    }

    /// `rmg_keymaster_guard_pile_place` 0x54B8C0 for the tent `tent` in zone generator `from`
    /// with the target `target`: its colour c (its template's subclass); the first Border Guard
    /// prototype of subclass c (class group 9; none: false, no draw); a Border Guard object of it
    /// created; c marked (+0x1100) and +0xF5C moved ([`Objects::keymaster_placed`]: so the
    /// fill may choose a tent of the next colour); a fresh pile filled to `target` for `from`
    /// ([`Pile::fill`], no density filter); a total of 0 or a guard that finds no cell
    /// ([`Pile::guard`] with the Border Guard): the Border Guard deleted. Else the box, the ring
    /// traced (it is already) and marked (bit 23), and the pile placed by
    /// [`Treasuring::near_zone`]: true. Not placed (any of the three): the pile's objects
    /// released and deleted ([`Pile::release`], the Border Guard among them when it stood), c
    /// unmarked and +0xF5C moved again ([`Objects::keymaster_unmarked`]), false.
    // rule: RMG-TRS-009
    fn guarded_pile(&mut self, tent: usize, from: usize, target: i32) -> bool {
        let colour = self.objects.placed()[tent].subclass;
        let Some(guard) = self
            .objects
            .with_subclass(BORDER_GUARDS as usize, colour)
            .next()
        else {
            return false;
        };
        let zone = self.input.zone(from);
        let mut pile = Pile::new();
        self.objects.created(guard);
        self.objects.keymaster_placed(colour);
        let goal = Goal {
            target,
            density: false,
        };
        let total = pile.fill(
            self.stream,
            &self.input.pile.choose,
            &zone.choice(),
            goal,
            self.objects,
            self.banned,
        );
        let shift = self.input.pile.pile_guard_shift;
        if total == 0 || !pile.guard(self.stream, self.objects, Item::BorderGuard(guard), shift) {
            self.objects.deleted(guard);
        } else {
            pile.compute_box();
            pile.trace();
            pile.mark_ring(self.objects);
            if self.near_zone(&mut pile, from) {
                return true;
            }
        }
        pile.release(self.objects, self.banned);
        self.objects.keymaster_unmarked(colour);
        false
    }

    /// `rmg_pile_place_in_near_zone` 0x54B300 for `pile` from zone generator `from`
    /// (RMG-TRS-011): the hops from it ([`hops`]); per zone generator in order a key, one hop
    /// away 1000 + `rand() % 10` (0x54B366), else 10 × its hops + `rand() % 10` (0x54B382; the
    /// source and the unreachable ones drawn too); those not `from`, not junctions (type 3), keyed
    /// 2000 or less and not water, sorted by key, ties in their order (an insertion after the
    /// equal keys): so the neighbours come after every zone up to 99 hops away. The pile placed
    /// in the first that takes it ([`Pile::place_in_zone`] at spacing 1) and committed, its own
    /// hooks run ([`Treasuring::committed`]): true. None: false.
    // rule: RMG-TRS-011
    fn near_zone(&mut self, pile: &mut Pile, from: usize) -> bool {
        let input = self.input;
        let mut order: Vec<(i32, usize)> = Vec::new();
        for (g, &n) in hops(&input, from).iter().enumerate() {
            // `rand()` is not negative: the signed remainder is the unsigned one.
            let key = if n == 1 {
                NEIGHBOUR_KEY + (self.stream.draw(SITE_NEAR_ZONE_NEIGHBOUR) % 10) as i32
            } else {
                let r = (self.stream.draw(SITE_NEAR_ZONE_ORDER) % 10) as i32;
                n.wrapping_mul(HOP_KEY).wrapping_add(r)
            };
            let generator = &input.gens[g];
            if g != from
                && input.zones[generator.zone].kind != ZoneKind::Junction
                && key <= NEAR_KEYS
                && generator.terrain != i32::from(WATER)
            {
                let at = order.partition_point(|&(k, _)| k <= key);
                order.insert(at, (key, g));
            }
        }
        for (_, g) in order {
            if let Some(placement) = pile.place_in_zone(
                self.stream,
                self.cells,
                self.objects,
                &input.zone(g),
                NEAR_SPACING,
                input.pile.pile_way_in_other_zone,
            ) {
                self.committed(placement);
                return true;
            }
        }
        false
    }

    /// A failed hook's object `object` worth `v` replaced (`rmg_keymaster_object_placed`
    /// 0x53390D to 0x5339A8, `rmg_seer_hut_place` 0x54B701 to 0x54B7AC): removed
    /// ([`Objects::remove`], not deleted; its treasure dropped), then in zone generator `from`
    /// (its anchor's zone's, read again by the original: the removal keeps the zone byte) an
    /// object chosen at its position worth v to 1.5 v (signed, truncated; [`choose`]: neither
    /// any type nor the constant generators, no density filter, its footprint tested there) and,
    /// one chosen, placed there through slot 1 ([`Objects::add`]), its placed hook not run.
    // rule: RMG-TRS-009, RMG-TRS-010
    fn replace(&mut self, object: usize, v: i32, from: usize) {
        let at = self.objects.placed()[object].position;
        self.objects.remove(self.cells, object);
        self.out.removed(object);
        let ask = Ask {
            min: v,
            max: v.wrapping_mul(3) / 2,
            any_type: false,
            constant: false,
            density: false,
            at: Some(at),
        };
        let zone = self.input.zone(from).choice();
        if let Some(chosen) = choose(
            self.stream,
            &self.input.pile.choose,
            &zone,
            &ask,
            self.cells,
            self.objects,
            self.banned,
        ) {
            let index = self.objects.add(self.cells, chosen.object.prototype, at);
            #[cfg(feature = "lab")]
            self.out.groups.replaced(index, chosen.value);
            self.out.treasures.push(Treasure {
                object: index,
                generator: chosen.generator,
                content: chosen.object.content,
            });
        }
    }

    /// The zone generator of the zone byte of the cell at `at` (+0x10E4 by it, unchecked: a
    /// cell off the map, of no zone or of a byte past the zone generators is a fault the
    /// original reads past its arrays at, [`ObjectFault::Zone`], RMG-QUIRK-4; never for a pile's
    /// object, whose cells are its zone's).
    fn zone_at(&mut self, [x, y, z]: [i32; 3]) -> Option<usize> {
        let g = self
            .cells
            .get(x, y, z)
            .and_then(|c| usize::try_from(c.zone_index()).ok())
            .filter(|&g| g < self.input.gens.len());
        if g.is_none() {
            self.objects.fail(ObjectFault::Zone);
        }
        g
    }
}

/// `rmg_zone_hop_distances` 0x54B180 from zone generator `from` (RMG-TRS-011): per zone
/// generator the fewest connections from `from`'s zone, over each template zone's list (+0xC4:
/// its connections, the template's and step 2's, the other end's id naming its zone generator by
/// +0x10E4; an id past them skipped); 20 000 for one not reached. The original's walk takes the
/// least distance first, a breadth-first walk.
// rule: RMG-TRS-011
fn hops(input: &TreasureInput<'_>, from: usize) -> Vec<i32> {
    let mut hops = vec![NO_HOPS; input.gens.len()];
    hops[from] = 0;
    let mut wave = vec![from];
    let mut n = 0;
    while !wave.is_empty() {
        n += 1;
        let mut next = Vec::new();
        for g in wave {
            let zone = input.gens[g].zone;
            for c in input.connections {
                let [a, b] = c.zones;
                let ends = [(a == zone).then_some(b), (b == zone).then_some(a)];
                for far in ends.into_iter().flatten() {
                    let k = input
                        .zones
                        .get(far)
                        .and_then(|z| usize::try_from(z.id).ok())
                        .filter(|&k| k < hops.len());
                    if let Some(k) = k
                        && hops[k] > n
                    {
                        hops[k] = n;
                        next.push(k);
                    }
                }
            }
        }
        wave = next;
    }
    hops
}

#[cfg(test)]
mod tests;
