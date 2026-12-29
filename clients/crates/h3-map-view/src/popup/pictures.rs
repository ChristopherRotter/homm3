//! A right press on a message box's picture (E24 L3; `docs/epics/E24-design-last.md` §9.34:
//! `choice_frame_popup` 0x4F0B20, read whole): the hidden frame around each of the box's pictures
//! holds what the picture is, by its type and subtype (`message_box_picture` 0x4F4EB0's,
//! [`crate::finds::picture`]): the resources' and gold's text (GENRLTXT 243), an artifact's
//! description, a spell's without its school's skill, luck's and morale's, the experience's (242),
//! a secondary skill's at its level, a primary skill's, the spell points' (150). A crest, a
//! creature, a building and the resources' types past gold tell nothing.

// stub: MCL-STUB-161 — the boxes over the map alone, none of the town screen's or another window's.

use alloc::format;
use alloc::string::String;
use core::ops::RangeInclusive;

use h3_ui::text::{Args, Catalogue};

use crate::finds::{
    ARTIFACT, EXPERIENCE, FindArt, GOLD, LUCK, MORALE, PRIMARY, RESOURCES, SECONDARY, SPELL,
    SPELL_POINTS, Told,
};
use crate::levels::Offer;

/// The catalogue's keys the pictures' popups take that no other text does.
pub const KEYS: [&str; 3] = [
    "map.popup.picture.resource",
    "map.popup.picture.experience",
    "map.popup.picture.spell-points",
];

/// The type and subtype of the box's picture that shows frame `frame` of `def` in the art `art`
/// ([`crate::finds::picture`]'s; a resource's amount and an experience's not told: 0); none for a
/// picture whose right press shows nothing.
#[must_use]
pub fn kind(art: &FindArt, def: &str, frame: u32) -> Option<(u32, i32)> {
    let subtype = i32::try_from(frame).unwrap_or(i32::MAX);
    // Good, neutral and bad: the frames 4, 3 and 2.
    let from = |kinds: &RangeInclusive<u32>| {
        let mut kinds = kinds.clone().zip([4, 3, 2]);
        kinds.find(|&(_, f)| f == frame).map(|(kind, _)| (kind, 0))
    };
    match def {
        d if d == art.resources => RESOURCES.contains(&frame).then_some((frame, 0)),
        d if d == art.gold => Some((GOLD, 0)),
        d if d == art.artifacts => Some((ARTIFACT, subtype)),
        d if d == art.spells => Some((SPELL, subtype)),
        d if d == art.luck => from(&LUCK),
        d if d == art.morale => from(&MORALE),
        d if d == art.secondary => Some((SECONDARY, subtype)),
        d if d == art.skills => match frame {
            0..=3 => Some((PRIMARY.start().saturating_add(frame), 0)),
            4 => Some((EXPERIENCE, 0)),
            5 => Some((SPELL_POINTS, 0)),
            _ => None,
        },
        _ => None,
    }
}

/// What a right press on the picture of `kind` and `subtype` holds; none for a type that tells
/// nothing.
#[must_use]
pub fn told(texts: &Catalogue, kind: u32, subtype: i32) -> Option<Told> {
    let plain = |key: &str| texts.text(key, &Args::new());
    let known = |key: String, args: &Args| texts.known(&key, args).unwrap_or_default();
    let of = |k: u32| ["good", "neutral", "bad"][usize::from(k > 0) + usize::from(k > 1)];
    let text = match kind {
        k if RESOURCES.contains(&k) || k == GOLD => plain("map.popup.picture.resource"),
        ARTIFACT => {
            let artifact = u32::try_from(subtype).unwrap_or_default();
            crate::hero::artifact_text(texts, artifact, None)
        }
        SPELL => known(
            format!("spell-text.{subtype}"),
            &Args::new().context(crate::book::MASTERY_FORMS[0]),
        ),
        k if LUCK.contains(&k) => plain(&format!("stats.luck.{}", of(k - LUCK.start()))),
        k if MORALE.contains(&k) => plain(&format!("stats.morale.{}", of(k - MORALE.start()))),
        EXPERIENCE => plain("map.popup.picture.experience"),
        SECONDARY => {
            let skill = u8::try_from(subtype / 3 - 1).unwrap_or(u8::MAX);
            let level = u8::try_from(subtype.rem_euclid(3) + 1).unwrap_or(1);
            Offer { skill, level }.description(texts)
        }
        k if PRIMARY.contains(&k) => {
            let mut skills = PRIMARY.zip(["attack", "defense", "power", "knowledge"]);
            let skill = skills
                .find(|&(kind, _)| kind == k)
                .map_or("", |(_, skill)| skill);
            texts.text("map.hero.box.primary", &Args::new().context(skill))
        }
        SPELL_POINTS => plain("map.popup.picture.spell-points"),
        _ => return None,
    };
    Some(Told {
        text,
        pictures: alloc::vec::Vec::new(),
    })
}

#[cfg(test)]
mod tests;
