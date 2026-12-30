//! A computer's attack on a hot seat's human (E24 M5 T6c, *provisional*;
//! `docs/epics/E24-design.md` §5.34): `adventure_battle` 0x4AD470 with a human here defending
//! against a computer. At the attacking walk's end (out of the shown human's sight: in its step's
//! millisecond) the cover (`covered_view_new_week` 0x4CA840 with the defender's owner: the arrow,
//! the music faded and the cover's sound, the view covered, the empty lists, the blank resource
//! bar, the shield; kind 5 under it, the current player a computer) and its box (GENRLTXT 48 with
//! the defender's crest); its OK waits for the cover's sound (at most [`TurnArt::wait`]), then the
//! lists and the quest log are drawn over the cover (0x4CA9A4 to 0x4CA9D0: recorded reaching the
//! screen) and the battle's switch begins (no busy cursor: the walk's end sets none here). At the
//! map's return the computer's screen drawn whole (the shown human's view under the shield, the
//! cover gone: `covered_view_redraw`), the defender's level-ups over it, then what the battle's
//! end changes on the map: a town's or a garrison's flag at once, a beaten hero's leave
//! (`hero_leave_game` 0x4AE80F: the objects stepped, `killfade.82M` where it stood, then the
//! minimap and the lists; the computer's walking hero no longer selected); the computer's turn
//! goes on after it. Neither the shown player nor the current one changes: the seat changes
//! hands by the box alone.
//!
//! A network game's (E24 M8 T6b1, design-m8 §8.36, *provisional*: a server's computer attacking
//! the waiting viewer) shows no box and no cover (`covered_view_new_week` does nothing in a
//! network game; the attacker's machine sends the battle as message 1005, `sub_4AEB50`, nothing
//! drawn; the defender's handler of it not read): the hero put back on its tile and the view
//! drawn, then the switch at once; the rest as the hot seat's. Live its end is the host's, given
//! after the battle ([`Loop::add_defended`]). An attack with no walk of its hero's in sight (E24 M8
//! T8a, design-m8 §8.50 step 5) comes in a walk of no hero ([`super::Steps::bare`]). What is
//! attacked is selected first ([`Defend::at`]; since E24 M8 T10 of every attack), the window told
//! to come to the front ([`Loop::called`]). The walks a waiting viewer missed show before the
//! battle (`super::before`, MCL-Q193), after the box's OK where one shows.
//!
//! [`TurnArt::wait`]: crate::turn::TurnArt::wait

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use crate::hover::Hint;
use crate::live::Covered;

use super::{
    AfterBattle, Attacked, CURSOR_TYPE, DEFAULT_CURSOR, Defend, Due, Fight, Loop, Phase, Selected,
    Switching, Then, Told, Unplayable,
};

/// A computer's attack under way (its facts, the cover's sound's end, once its box's OK came the
/// switch's millisecond, and whether its battle was handed over).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Defending {
    defend: Defend,
    /// The millisecond its cover's sound began.
    covered: u32,
    /// The wait after its box's OK: its beginning and its end at most.
    wait: Option<(u32, u32)>,
    switched: bool,
}

impl Defending {
    /// The battle's number.
    pub(super) const fn battle(&self) -> u32 {
        self.defend.battle
    }

    /// The battle's end as the host gave it (E24 M8 T6b1: live, [`Loop::add_defended`]), if it
    /// is this one's: its winner, level-ups, losses and flags; its box kept.
    pub(super) fn ended(&mut self, end: &Defend) {
        if self.defend.battle == end.battle {
            self.defend = Defend {
                told: self.defend.told.clone(),
                at: self.defend.at,
                ..end.clone()
            };
        }
    }
}

/// The hero the host's answers to the level-ups of the defended battle `battle` are kept under
/// ([`Hosted::leveled`](crate::reach::Hosted::leveled); E24 L2, R-l2-3): none of the map's, one for
/// each battle.
pub(super) fn defended_key(battle: u32) -> usize {
    usize::MAX - usize::try_from(battle).unwrap_or(usize::MAX)
}

/// The switch's find for a defended battle: none of [`super::Start::finds`].
const NO_FIND: usize = usize::MAX;

impl Loop {
    /// The battle `defend` the computer's walk begins at `t` (0x4AE1B1 to 0x4AE238): the cover,
    /// its box over it; without a box (a network game's, E24 M8 T6b1) the switch at once.
    pub(super) fn defend_start(&mut self, t: u32, defend: Defend) -> Result<(), Unplayable> {
        self.attacked = true;
        // The battle's start (`adventure_hero_stop` with 0, 1 at 0x4AD54E, before the cover): the
        // computer's walking hero, lifted off its tile by its selection out of sight, put back on
        // it, standing, so that nothing draws it at the view's middle after the return (E24 M5
        // T6c's frames: `seat-defend-*` at 12 510 drew Tan's hero over Blue's). Its view's draw
        // falls under the cover in the same millisecond. *Provisional:* `adventure_battle`'s end
        // (`mobilize_hero` with 0, 0, 1, 0x4AE8F3) lifts it again, the view centred on it where
        // the viewer sees its tile (not recorded: every recorded walk is out of sight); here it
        // stays on its tile until the turn's next selection or step.
        self.lifted = false;
        self.stand();
        self.keep_hero();
        self.set_cursor(DEFAULT_CURSOR, 0);
        // The map's sounds heard from here (0x4AE1BB, cover or none; E24 M8, design-m8 §8.53)
        // until the battle's return to the other's turn ([`Loop::defended_sound`]).
        if let Some(sound) = &mut self.sound {
            sound.defended();
        }
        // A network game's (E24 M8 T6b1): no cover, no box; the screen as it shows switched, what
        // is attacked selected first (E24 M8 T8a, T10).
        let Some(told) = defend.told.clone() else {
            self.called = Some((t, defend.battle));
            let attack = Defending {
                defend,
                covered: t,
                wait: Some((t, t)),
                switched: false,
            };
            self.defend_now(t, attack);
            return Ok(());
        };
        if let Some(sound) = &mut self.sound {
            sound.fade(t);
            sound.cover(t, &self.rules.turn.cover);
        }
        self.covered = Some(Covered {
            frame: self.framed,
            date: self.kingdom.date,
            quests: self.kingdom.quests,
            resources: None,
            started: false,
            lists: false,
            shown: None,
        });
        self.drawn.hint = Hint::Empty;
        self.draw(t);
        self.defending = Some(Box::new(Defending {
            defend,
            covered: t,
            wait: None,
            switched: false,
        }));
        self.open_box(told, Told::Defend);
        Ok(())
    }

    /// The battle of the attack `attack` from `t`: what is attacked selected on the map as it
    /// stands (a hot seat's cover left as it is), then the switch, after what is left of the cover's
    /// sound's wait. Live, its end as the host gave it ([`Loop::add_defended`]).
    fn defend_now(&mut self, t: u32, mut attack: Defending) {
        let told = (self.host.as_ref()).and_then(|h| h.defended(attack.defend.battle));
        if let Some(end) = told {
            attack.ended(end);
        }
        if self.covered.is_none() {
            self.attacked_selected(t, attack.defend.at);
            self.set_cursor(DEFAULT_CURSOR, 0);
            self.draw(t);
        }
        attack.switched = attack.wait.is_some_and(|wait| self.wait_over(t, wait));
        let fight = (attack.defend.battle, attack.defend.winner);
        let (over, boxed) = (attack.switched, attack.defend.told.is_some());
        self.defending = Some(Box::new(attack));
        if over {
            self.defend_switch(t, fight, boxed);
        }
    }

    /// The viewer's hero or town attacked selected at `t` as it selects one itself on another's
    /// turn (`network_battle` 0x4ACEF4 to 0x4ACF1E: `hero_select` with its not-here flag, else
    /// `town_select`), the view centred on it, whether the attacker's walk was in sight or not (E24
    /// M8 T10, design-m8 §8.57); a hero in its town's garrison, which its list does not hold, with
    /// no slot marked; nothing for guards of the viewer's elsewhere.
    pub(super) fn attacked_selected(&mut self, t: u32, attacked: Option<Attacked>) {
        let Some(Attacked { at, hero }) = attacked else {
            return;
        };
        let standing = |i: &usize| {
            let hero = self.map_hero(*i).and_then(|j| self.heroes.get(j));
            hero.is_some_and(|h| h.at == at)
        };
        let place = (0..self.kingdom.heroes.len()).find(standing);
        let town = self.town_place([at.x, at.y, at.z].map(i32::from));
        match (hero, place, town) {
            (true, Some(i), _) => self.wait_choose_hero(t, i),
            (true, None, _) => self.wait_choose(t, Selected::None, (0, 0), Some(at)),
            (false, _, Some(i)) => self.wait_choose_town(t, i),
            (false, _, None) => {}
        }
    }

    /// The last battle against the waiting viewer that began over the map, by its millisecond and
    /// the record's number of it (E24 M8 T10, design-m8 §8.57): the original brings its window to
    /// the front for it (`network_battle` 0x4ACE76 to 0x4ACE96); none in a hot seat.
    #[must_use]
    pub const fn called(&self) -> Option<(u32, u32)> {
        self.called
    }

    /// The cover's box closed by its OK at `t` (0x4CA994): the switch once the cover's sound ends,
    /// at most the tables' wait from now; at once without a wait.
    pub(super) fn defend_ok(&mut self, t: u32) {
        let from = self.defending.as_ref().map(|d| d.covered);
        let sample = from.and_then(|from| self.cover_sample(from, t));
        let until = self.sample_until(t, sample.as_ref());
        if let Some(mut attack) = self.defending.take() {
            attack.wait = Some((t, until));
            self.defend_now(t, *attack);
        }
    }

    /// The loop's turn at `t` during an attack: its boxes' own loop (the cover's, a level-up's),
    /// the wait and at its end the switch. Whether an attack holds the loop.
    pub(super) fn defend_on(&mut self, t: u32) -> bool {
        let wait = self.defending.as_ref().and_then(|d| d.wait);
        let over = wait.is_some_and(|wait| self.wait_over(t, wait));
        let Some(defending) = &mut self.defending else {
            return false;
        };
        if self.boxed.is_some() {
            self.box_step(t);
        } else if !defending.switched && over {
            defending.switched = true;
            let fight = (defending.defend.battle, defending.defend.winner);
            self.defend_switch(t, fight, true);
        }
        true
    }

    /// The wait's end at `t`: what is left of the cover's sound ended (E24 M5 T9b), the lists
    /// and the quest log drawn over the cover (`covered`: none without one, E24 M8 T6b1), then
    /// the switch of the battle `battle` won by `winner` from the screen as it shows (its fades
    /// as a walk's battle's, the battle handed over at its whole: [`Loop::battles`]).
    fn defend_switch(&mut self, t: u32, (battle, winner): (u32, i32), covered: bool) {
        if covered {
            self.cover_over(t);
            self.covered = self.covered.map(|c| Covered { lists: true, ..c });
            self.drawn.cover = self.covered;
            self.draw_lists();
        }
        let hidden = (self.defending.as_ref()).and_then(|d| d.defend.hidden.clone());
        let fight = Fight {
            attacker: None,
            battle,
            winner,
            after: AfterBattle::Defended,
            experience: 0,
            object: None,
            army: None,
            mana: None,
            defender: None,
            defender_levels: Vec::new(),
            defender_wait: None,
            hidden,
            wake: super::Wake::default(),
        };
        // A hidden one (E24 M8 T6c, design-m8 §8.39): its boxes over the waiting view.
        if fight.hidden.is_some() {
            self.hidden_out(t, (NO_FIND, Due::None), fight, None);
            return;
        }
        self.cursor.shown = false;
        self.switched.push(fight.battle);
        self.due = Due::None;
        self.switching = Some(Switching {
            phase: Phase::Out,
            start: t,
            before: Arc::new(self.drawn.clone()),
            find: NO_FIND,
            fight,
            rest: None,
            hidden: super::Hidden::default(),
            answered: 0,
        });
    }

    /// The map back after the battle at `t` (its fade in's end): the mouse shown, the defender's
    /// level-ups, then [`Loop::defended_end`].
    pub(super) fn defended_after(&mut self, t: u32) -> Result<(), Unplayable> {
        self.set_cursor(CURSOR_TYPE, self.rules.arrow);
        self.cursor.shown = true;
        let levels = self
            .defending
            .as_ref()
            .map(|d| d.defend.levels.clone())
            .unwrap_or_default();
        self.due_levels.extend(levels);
        match self.level_up(t, super::After::Defended)? {
            Some(_) => self.defended_end(t),
            None => Ok(()),
        }
    }

    /// The sounds of the other's turn going on at `t` after the battle (`adventure_battle` 0x4AE8BA;
    /// E24 M8, design-m8 §8.53): a computer's its tune again (`computer_turn_music` 0x4AE8D8); after
    /// another human's attack in a server's game nothing is asked and the map's sounds stay heard
    /// (its +0x84 as the battle set it) until the next turn.
    fn defended_sound(&mut self, t: u32) {
        if !(self.drawn.waiting && self.chat_humans.contains(&self.player)) {
            self.others_sound(t);
        }
    }

    /// The viewer's battle over at `t`, the turn it came in going on: what was told meanwhile laid at
    /// once (E24 M8, design-m8 §8.69), the map drawn as it rests.
    fn fought(&mut self, t: u32) {
        self.laid_until(t);
        self.at_once();
    }

    /// What the battle's end changes on the map at `t`, after the defender's level-ups: a beaten hero
    /// on the map leaving with its dissolve (after a draw the attacker, then the defender, each in
    /// turn: E24 L4, `adventure_battle` 0x4AE860); then the flags raised (`town_change_owner`
    /// 0x4C61E0, `garrison_set_owner` 0x4C6960 after the battle's return), the other's turn going
    /// on.
    pub(super) fn defended_end(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(defend) = self.defending.as_mut().map(|d| &mut d.defend) else {
            return Ok(());
        };
        let lost = core::mem::take(&mut defend.lost);
        let on_map = |&at: &Pos| {
            (0..self.heroes.len()).find(|&i| self.heroes[i].at == at && !self.left.contains(&i))
        };
        let beaten = (lost.iter().enumerate()).find_map(|(k, at)| on_map(at).map(|i| (k, i)));
        let Some((k, beaten)) = beaten else {
            let flags = core::mem::take(&mut defend.flags);
            if !flags.is_empty() {
                (flags.into_iter()).for_each(|flag| self.raise(Some(flag)));
                self.draw_minimap();
                self.draw_lists();
            }
            self.defending = None;
            self.defended_sound(t);
            self.fought(t);
            return self.ai_on(t).map(|_| ());
        };
        defend.lost = lost[k + 1..].to_vec();
        self.step_objects(t);
        if Some(beaten) == self.index {
            self.lifted = false;
            self.hero = None;
            self.index = None;
            self.selected_id = None;
        }
        self.leave_list(beaten);
        // Under Blackout Computer the map shows for the dissolve (E24 M8 T10: `hero_loss_effect`
        // draws the view with no cover), then the turn's cover again ([`Loop::defended_left`]).
        self.covered = None;
        self.draw(t);
        self.left.push(beaten);
        self.lose(t, Then::Defended);
        Ok(())
    }

    /// The beaten map hero `beaten` out of the kingdom's list shown, if it holds it (E24 M8 T6b1,
    /// design-m8 §8.36, *provisional*: a network game's defender beaten on its own machine,
    /// `hero_leave_game` 0x4AE80F taking it off its owner's list, which the lists' draw then
    /// shows; a hot seat's computer turn shows the last human's list, which holds another's
    /// hero none): its slot out at once, as the selected hero's loss takes it ([`Loop::lost`]),
    /// the slot left told; the selection and the one the viewer's turn ended with moved past it.
    pub(super) fn leave_list(&mut self, beaten: usize) {
        let Some(slot) = self
            .chosen
            .heroes
            .iter()
            .position(|c| c.as_ref().is_some_and(|c| c.hero == beaten))
        else {
            return;
        };
        let out = |selected: &mut Selected| match *selected {
            Selected::Hero(i) if i == slot => *selected = Selected::None,
            Selected::Hero(i) if i > slot => *selected = Selected::Hero(i - 1),
            _ => {}
        };
        out(&mut self.kingdom.selected);
        if let Some(ai) = &mut self.ai {
            out(&mut ai.ended.before);
        }
        self.slots_left.push(slot);
        self.aim_lost(beaten);
        let mut i = 0;
        self.kingdom.heroes.retain(|_| {
            i += 1;
            i - 1 != slot
        });
        self.chosen.heroes.remove(slot);
        self.unlisted(slot);
    }

    /// The kingdom's slot `slot` gone from the mouse-over's list too ([`crate::hover::Hover::unlist`]), in a
    /// live game: its next day comes with a list of its own ([`NextTurn::list`]), a recording's is chosen
    /// by the start's.
    pub(super) fn unlisted(&mut self, slot: usize) {
        if let Some(hover) = self.hover.as_mut().filter(|_| self.live) {
            Arc::make_mut(hover).unlist(slot);
        }
    }

    /// The beaten hero's dissolve ended at `t`: the minimap and the lists drawn, the mouse shown
    /// (`mouse_show` with 1 at `adventure_battle`'s end, 0x4AE91F), then the rest of the battle's end
    /// ([`Loop::defended_end`]).
    pub(super) fn defended_left(&mut self, t: u32) -> Result<(), Unplayable> {
        self.cursor.shown = true;
        self.draw_minimap();
        self.draw_lists();
        self.black_out(t);
        self.defended_end(t)
    }
}
