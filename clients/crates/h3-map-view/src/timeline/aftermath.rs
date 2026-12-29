//! What a battle leaves on the map (E24 L4, `docs/epics/E24-design-last.md` §9.40), in one place and
//! the original's one order, for a battle shown and a hidden one, an attack of the viewer's whatever
//! it is fought against:
//!
//! 1. the map back, the mouse shown, the hero not lifted yet, with the army it has left
//!    (`manager_run`'s return, `adventure_battle` 0x4AE2F8);
//! 2. the attacker's level-ups (0x4AE324), then the defending hero's (0x4AE42C; at its owner's
//!    machine the wait for them, 0x4AE3DA);
//! 3. a winning attacker's Necromancy: a pickup's sound and the raised creatures' box (0x4AE50E to
//!    0x4AE674), the sound ended with it;
//! 4. the outcome (0x4AE687): the hero lifted and chosen again ([`Loop::choose_again`]); the beaten
//!    attacker leaves, or the beaten defender, after a draw the one then the other; a town's
//!    garrison hero with nothing shown;
//! 5. the handler's rest: a town taken, a garrison's flag and its exchange, a monster's treasure and
//!    its removal, what an object's guards leave, an event's rewards;
//! 6. the visit that goes on after its guard's ([`Loop::go_on`]).
//!
//! A battle the viewer defends in another's turn is `defend`'s, with the same order.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_ui::message::MessageBox;

use super::{
    Action, After, AfterBattle, Answer, Defender, Dissolving, Fade, Fight, Found, Gain, LevelBox,
    Leveling, Loop, Phase, Selected, Switching, Then, Told, Unplayable,
};
use crate::engine::follow;
use crate::finds::pickup;
use h3_render::Bugs;

/// What a won battle tells before the visit's handler goes on, and that handler's rest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wake {
    /// The box of the creatures the winning attacker's Necromancy raised.
    pub raised: Option<Arc<MessageBox>>,
    /// What the handler shows once the battle is won, where no question's answer began it (an
    /// answer's is the answer itself): a monster's treasure, a guarded pile's, artifact's or
    /// scroll's take, an event's rewards, a garrison's flag.
    pub rest: Option<Box<Answer>>,
    /// What the battle alone gave its winner that the status window shows (the artifacts of the hero
    /// it beat), as it is chosen again (recorded, `after-hidden` at 1460).
    pub gain: Gain,
    /// The next choice is made once more after a beaten hero's leaving ([`chooses_twice`]).
    pub again: bool,
}

/// Whether the player's next choice is made once more after a battle lost to the guards of an object of
/// `class`, its owner `owner`: `monster_battle` 0x4AC580 (0x4AC917; a wandering monster's, a Pyramid's, a
/// neutral mine's of one stack, 0x4A3ADE) and `bank_battle_reward` 0x4ABDC0 (0x4ABEEA; a creature bank's, a
/// Derelict Ship's, a Dragon Utopia's, a Crypt's, a Shipwreck's) call `mobilize_hero` after
/// `adventure_battle`'s own; every other object's guards' battle is `adventure_battle` itself. (A
/// neutral mine's guards are one stack but for one its owner left in the game.)
#[must_use]
pub fn chooses_twice(class: u32, owner: Option<u8>) -> bool {
    matches!(class, 16 | 24 | 25 | 54 | 63 | 84 | 85) || class == 53 && owner.is_none()
}

/// A battle's end under way: its find, its fight and what comes next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Aftermath {
    find: usize,
    pub(super) fight: Fight,
    stage: Stage,
}

/// The parts of a battle's end, in order (the module's documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Levels,
    Defender,
    Wait,
    Raised,
    Outcome,
}

/// What follows the selected hero's leaving, beaten or drawn: the other player's hero (its place among
/// the map's) or the monster leaves too.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Fallen {
    defender: Option<usize>,
    monster: Option<usize>,
    /// The next choice made once more: a monster's or an object's guards' battle
    /// (`monster_battle` 0x4AC917 after `adventure_battle`'s own).
    again: bool,
}

/// The rest of the battle `battle` in the finds whose own fight it is ([`Loop::add_rest`]).
pub(super) fn rest_in_finds(finds: &mut [Found], battle: u32, answer: &Answer) {
    let fights = finds.iter_mut().filter_map(|f| f.fight.as_mut());
    for fight in fights.filter(|f| f.battle == battle) {
        (fight.wake.rest.iter_mut()).for_each(|rest| **rest = answer.clone());
    }
}

impl Found {
    /// Whether it is a guard's visit where the walk ended (E24 L4): the monster in whose zone the
    /// hero stands, met before the tile's object.
    pub(super) fn guards(&self) -> bool {
        let fights = |f: &Fight| f.object.is_some() && f.defender.is_none();
        self.blocks.is_none()
            && (self.fight.as_ref().is_some_and(fights)
                || self.ask.as_ref().is_some_and(|q| q.attacker.is_some()))
    }
}

/// Whether the battle takes the selected hero off the map.
const fn leaves(after: AfterBattle) -> bool {
    matches!(
        after,
        AfterBattle::Lost | AfterBattle::Both | AfterBattle::Draw
    )
}

impl Loop {
    /// A battle's result on the map at the end of its switch at `t` (E24 M4 T5b2, design §5.19's
    /// rest): the map as the return shows it, then the battle's end ([`Loop::aftermath`]).
    pub(super) fn after_battle(&mut self, t: u32, switching: Switching) -> Result<(), Unplayable> {
        let Switching {
            find,
            phase,
            mut fight,
            rest,
            ..
        } = switching;
        // A computer's attack on a hot seat's human (E24 M5 T6c): its own return.
        if fight.after == AfterBattle::Defended {
            return self.defended_after(t);
        }
        // The mouse shown after `manager_run` (0x4AE30F), the map as it drew it: the hero is lifted
        // again after the battle's boxes alone (E24 M7's review, recorded: `battle-garrison`;
        // [`Loop::choose_again`]). The battle's visitor is the selected hero
        // ([`Loop::visit_beside`], [`Loop::answered`]).
        self.cursor.shown = true;
        // A hidden battle's: its army as the engine projects it (E24 M5 T6a: its losses).
        if phase == Phase::Hidden {
            self.army_left(fight.army, fight.mana);
        }
        // The rest its handler goes on with: the answer that began it, else its own.
        let rest = rest.or_else(|| fight.wake.rest.take());
        self.rest = rest.map(|answer| (fight.battle, answer));
        self.chosen_again = Some(Vec::from([fight.wake.gain]));
        if !leaves(fight.after) {
            self.gain(Gain {
                experience: fight.experience,
                ..Gain::default()
            });
        }
        self.stand();
        self.draw(t);
        let stage = Stage::Levels;
        self.aftermath(t, Box::new(Aftermath { find, fight, stage }))
    }

    /// A battle's end `battle` from its next part on at `t` (the module's documentation): each part
    /// that opens a box waits for its close, which comes back here.
    pub(super) fn aftermath(
        &mut self,
        t: u32,
        mut battle: Box<Aftermath>,
    ) -> Result<(), Unplayable> {
        loop {
            let find = battle.find;
            let after = match battle.stage {
                Stage::Levels => {
                    battle.stage = Stage::Defender;
                    self.level_up(t, After::Battle(battle))?
                }
                // A defending human's level-ups (E24 M5 T9b, design §5.42: 0x4AE42C), its hero the
                // one on the find's tile.
                Stage::Defender => {
                    battle.stage = Stage::Wait;
                    let levels = core::mem::take(&mut battle.fight.defender_levels);
                    let hero = self.defender_hero(find).unwrap_or(usize::MAX);
                    self.defender_level_up(t, hero, levels, After::Battle(battle))
                }
                // A network game's wait for them (E24 M8 T6b3, design-m8 §8.38: 0x4AE3DA).
                Stage::Wait => {
                    battle.stage = Stage::Raised;
                    if let Some(wait) = battle.fight.defender_wait.take() {
                        self.open_wait(t, battle, &wait);
                        return Ok(());
                    }
                    continue;
                }
                Stage::Raised => {
                    battle.stage = Stage::Outcome;
                    if let Some(raised) = battle.fight.wake.raised.take() {
                        self.raised_told(t, raised, battle);
                        return Ok(());
                    }
                    continue;
                }
                Stage::Outcome => return self.outcome(t, find, &battle.fight),
            };
            let Some(After::Battle(back)) = after else {
                return Ok(());
            };
            battle = back;
        }
    }

    /// The battle's hero lifted and chosen again at `t`, after the level-ups and the raised
    /// creatures' box (`mobilize_hero(0, 0, 1)`: `adventure_battle` 0x4AE8F3; recorded, `after-order`
    /// at 1860, `battle-garrison-exchange` at 1660; a beaten defender's leaving does it before its
    /// dissolve, `hero_leave_game` 0x4D9FD9): the view drawn with it, its path made again (design
    /// §5.19), none to the tile it fought for, so move hero is disabled (`battle-won` at 810). One that
    /// `leaves` shows lifted in the draw before (0x4AE6BB: recorded, `battle-retreat` at 810, by a
    /// lift not read), its path gone with it (`path_cancel` 0x4D9FE7).
    ///
    /// One that stays: what the battle and its level-ups raised is shown (the status window built again), the
    /// ambient sounds around the view's middle are restarted (E24 M5 T1c, MCL-Q52 (a), design §5.24;
    /// 0x4180FF: each slot stopped and emptied, then found again), so the loops the hand-over's
    /// `effects_stop_all` ended play again, and the terrain's music is asked for only where it
    /// differs from the one asked for last (none on the same terrain: the walk's end asks for it
    /// again after the visit's rest, E24 M5 T6a, MCL-Q47, [`Loop::walk_end_music`]). One that leaves
    /// restarts none here: the next choice's lift does ([`Loop::next_choice`]).
    fn choose_again(&mut self, t: u32, leaves: bool) {
        let raised = self.chosen_again.take().unwrap_or_default();
        self.path.clear();
        self.buttons.move_hero = false;
        self.lifted = true;
        self.stand();
        if !leaves {
            for gain in raised {
                self.gain(gain);
            }
            let middle = self.middle();
            if let (Some(sound), Some(hero)) = (&mut self.sound, self.hero) {
                sound.select(t, middle, hero.at, true);
            }
        }
        self.draw(t);
    }

    /// The raised creatures' box `raised` opened at `t` with a pickup's sound before it
    /// (`adventure_battle` 0x4AE56B), which its close ends ([`Loop::raised_closed`]); `battle` goes
    /// on after it.
    // stub: MCL-STUB-164 (in a network game the box closes by itself after 15 s)
    fn raised_told(&mut self, t: u32, raised: Arc<MessageBox>, battle: Box<Aftermath>) {
        self.raised_sound = self.pickup_sound(t);
        self.open_box(raised, Told::Raised(battle));
    }

    /// The raised creatures' box closed at `t`: what is left of its sound ended (0x4AE674).
    pub(super) fn raised_closed(&mut self, t: u32) {
        let name = self.raised_sound.take();
        if let Some((sound, name)) = self.sound.as_mut().zip(name) {
            sound.effect_end(t, &name);
        }
    }

    /// The pickup's sound taken of `turn` (a recording's from the one the original drew, a record's in
    /// turn), in play the client's own pick (E24 M5 T4b).
    pub(super) fn pickup_pick(&mut self, turn: usize) -> usize {
        match &mut self.picks {
            Some(picks) => picks.below(self.rules.finds.pickups.len()),
            None => turn.saturating_add(self.took.pickup),
        }
    }

    /// A pickup's sound played at `t` with nothing taken (a box's of a battle's end): its name.
    pub(super) fn pickup_sound(&mut self, t: u32) -> Option<alloc::string::String> {
        let n = self.pickup_pick(self.drawn.gone.len());
        pickup(&self.rules.finds, n).map(|name| {
            if let Some(sound) = &mut self.sound {
                sound.effect(t, name);
            }
            name.into()
        })
    }

    /// The outcome of the battle `fight` of find `find` at `t` and the handler's rest (the module's
    /// documentation, 4 and 5).
    fn outcome(&mut self, t: u32, find: usize, fight: &Fight) -> Result<(), Unplayable> {
        // The monster: the find's blocking object, else the fight's own (E24 M5 T6a: live, told
        // where the walk stopped or by an answer on the way, [`Fight::object`]).
        let beside = self.finds.get(find).and_then(|f| f.blocks);
        let object = beside.or(fight.object);
        self.choose_again(t, leaves(fight.after));
        match fight.after {
            // The rest of its handler (E24 M4 T5b2: a mine's boxes and its flag; since E24 M5 T6e2,
            // design §5.37, every object's guards', since E24 L4 a walk's fight's own).
            AfterBattle::Boxes => return self.rest_after(t, find),
            // A monster beaten: its treasure (E24 L4), then its removal (`monster_fight`
            // 0x4A6CBC to 0x4A6DD9).
            AfterBattle::Taken => {
                let rest = self.rest.take().map(|(_, answer)| *answer);
                let answer = Answer {
                    taken: object.map(|object| (object, Fade::Killfade)),
                    ..rest.unwrap_or_default()
                };
                return self.answered(t, find, 0, answer);
            }
            AfterBattle::Beaten | AfterBattle::Captured => {
                let defender = fight.defender.unwrap_or(Defender::Hero);
                self.won(t, find, defender);
            }
            AfterBattle::Lost => self.lost(
                t,
                Fallen {
                    again: fight.wake.again,
                    ..Fallen::default()
                },
            ),
            // A draw's monster taken off after the hero (E24 M4 T6, R5-4), another player's hero
            // leaving after it (E24 L4).
            AfterBattle::Both => self.lost(
                t,
                Fallen {
                    defender: None,
                    monster: object,
                    again: true,
                },
            ),
            AfterBattle::Draw => {
                let defender = self.defender_hero(find);
                // A town's garrison hero, on no tile of the map, leaves without a sound, but its leaving
                // chooses all the same (`hero_leave_game` 0x4D9FD9, then 0x4AE8F3).
                self.lost(
                    t,
                    Fallen {
                        defender,
                        monster: None,
                        again: defender.is_none(),
                    },
                );
            }
            AfterBattle::Stays | AfterBattle::Defended => self.visited(t, find),
        }
        Ok(())
    }

    /// Find `i`'s guards' battle's rest (E24 M5 T6e2, design §5.37): the answer that began it or
    /// the fight's own, its boxes, its flag and what follows them ([`Loop::answered`]); none: the
    /// visit's end.
    pub(super) fn rest_after(&mut self, t: u32, i: usize) -> Result<(), Unplayable> {
        match self.rest.take() {
            Some((_, answer)) => self.answered(t, i, 0, *answer),
            None => {
                self.visited(t, i);
                Ok(())
            }
        }
    }

    /// The visit that goes on once find `i`'s is over at `t` (the object the hero stands on, or an
    /// event there, after its guard's; [`follow`]): its own sound (`visit_and_update` 0x4AAAA0 after
    /// the step's guard), then its find told; whether one goes on.
    pub(super) fn go_on(&mut self, t: u32, i: usize) -> bool {
        let walk = self.finds.get(i).and_then(|f| f.walk).map(follow);
        let next = walk.and_then(|walk| self.finds.iter().position(|f| f.walk == Some(walk)));
        let Some(next) = next else {
            return false;
        };
        self.settle(t);
        self.visit_sound(t, self.hero.map(|h| h.at));
        if !self.tell_found(t, next) && self.dissolving.is_none() {
            self.column = None;
            self.moved();
            self.walk_end_music(t);
            self.idle_message(t);
        }
        true
    }

    /// The selected hero's battle lost at `t`, or drawn (`fallen` leaves after it), `battle_aftermath` 0x4AC930's way: the view shown
    /// with the hero, its objects stepped (`view_show_step`: recorded, `battle-retreat`'s at 810,
    /// the flag's frame the step's), the hero leaving the game (none selected, the lists drawn
    /// so), then its dissolve (`killfade.82M`, the palettes cycling on) into the view without it.
    /// The view's draw shows the hero lifted, the panel's sleep and cast a spell as its selection
    /// left them until the next choice (E24 M5 T1a, design §5.22: recorded, `battle-retreat` 810
    /// to 1265).
    fn lost(&mut self, t: u32, fallen: Fallen) {
        self.step_objects(t);
        // Its tile and facing kept in the map's heroes (as a choice away from it does).
        self.keep_path();
        self.aim(None);
        let (slot, index) = (self.selected_hero(), self.index);
        // The engine's walk under way ends here (E24 M4 T6: the next visit from beside takes the
        // next), the slot left told ([`Loop::slots_left`]).
        self.walking = None;
        self.slots_left.extend(slot);
        self.kingdom.selected = Selected::None;
        self.buttons.left = !self.buttons.off;
        // Its slot out of the kingdom's list at once (`hero_leave_game` 0x4D9EC0: recorded,
        // `battle-retreat`'s list at 810).
        let mut i = 0;
        self.kingdom.heroes.retain(|_| {
            i += 1;
            Some(i - 1) != slot
        });
        let mut i = 0;
        self.chosen.heroes.retain(|_| {
            i += 1;
            Some(i - 1) != slot
        });
        self.draw_lists();
        self.draw(t);
        self.lifted = false;
        self.hero = None;
        self.index = None;
        self.selected_id = None;
        self.left.extend(index);
        self.lose(t, Then::Lost(fallen));
    }

    /// The defending hero's level-ups `levels` (E24 M5 T9b, design §5.42:
    /// [`Fight::defender_levels`]) shown one after another from `t`, the hero `hero` (its place
    /// among the map's heroes: the host's key), `after` following the last; `after` given back
    /// when there are none. As a defended battle's (`seat-defend-level`, design §5.34): over the
    /// map as the return left it, none of the viewer's panels'.
    pub(super) fn defender_level_up(
        &mut self,
        t: u32,
        hero: usize,
        levels: Vec<LevelBox>,
        after: After,
    ) -> Option<After> {
        let mut rest = VecDeque::from(levels);
        let Some(open) = rest.pop_front() else {
            return Some(after);
        };
        self.open_level(
            t,
            Leveling {
                open,
                rest,
                raised: Gain::default(),
                after,
                hero: Some(hero),
            },
        );
        None
    }

    /// The other player's hero find `find`'s battle was fought against (E24 M5 T6c): the map's
    /// hero standing on the find's tile (since E24 L1 on its teleporter's exit), not the selected
    /// one nor one gone; none where none stands there (a town's garrison's).
    fn defender_hero(&self, find: usize) -> Option<usize> {
        let exit = self.leaps(find).map(|leap| leap.to);
        let at = exit.or_else(|| self.finds.get(find).map(|f| f.at));
        (0..self.heroes.len()).find(|&i| {
            Some(self.heroes[i].at) == at && Some(i) != self.index && !self.left.contains(&i)
        })
    }

    /// A battle against another player's side won at `t` (E24 M5 T6c, design §5.34,
    /// *provisional*), find `find`'s, after the winner's level-ups: its defending hero (the map's
    /// hero standing on the find's tile, not the selected one) leaves as a beaten defender does
    /// (`adventure_battle` 0x4AE80F: the view drawn and shown with the objects' step,
    /// `hero_leave_game`, `hero_loss_effect` with 0, then the minimap and the lists,
    /// [`Then::Beaten`]); or its town (the find's object) becomes the viewer's (`town_visit`'s
    /// change of owner after the return, 0x4AB35C: its flag in `colour`, the town at the end of
    /// the kingdom's list with no choice of its own, both lists and the minimap drawn, the view
    /// with it; no town screen); then the visit's end. Since E24 M5 T8 (F5, R5-1, *provisional*:
    /// read, not recorded) a town's beaten visitor (the map's hero in its gate) leaves first, as a
    /// beaten defender, the town taken at its dissolve's end ([`Then::Beaten`]). Since E24 M7's
    /// review (item 3, design-m7 §7.106) a map garrison the viewer's in memory
    /// (`garrison_set_owner` 0x4C6960), then the find the host opens after it, its exchange
    /// ([`Loop::open_find`]); none: the visit's end.
    fn won(&mut self, t: u32, find: usize, defender: Defender) {
        let beaten = self.defender_hero(find);
        match (defender, beaten) {
            (Defender::Town(town, colour), None) => self.captured(t, find, town, colour),
            // Its exchange in the same millisecond, the flag drawn at its close alone (recorded,
            // `battle-garrison-exchange` at 1 660 and 2 660).
            (Defender::Garrison(object, colour), _) => {
                self.raise(Some((object, colour)));
                if !self.find_opens(t) {
                    self.visited(t, find);
                }
            }
            _ => {
                beaten.into_iter().for_each(|beaten| self.beaten(t, beaten));
                self.lose(t, Then::Beaten(find, defender));
            }
        }
    }

    /// The other player's hero `hero` (its place among the map's) off the map at `t`, the view drawn and
    /// shown with it first (`view_draw_here`, `view_show_step`: the objects' step), its dissolve next.
    fn beaten(&mut self, t: u32, hero: usize) {
        self.step_objects(t);
        self.draw(t);
        self.left.push(hero);
    }

    /// A hero's dissolve off the map ended at `t` (E24 M4 T5b2, design §5.19): the lists and the
    /// minimap drawn (`hero_list_update`, `minimap_redraw`), then the player's next hero or town chosen
    /// ([`Loop::next_choice`]), the actions given meanwhile, the idle step; since E24 M4 T6 (R5-4,
    /// a draw) its monster taken off the map first if any (`monster_fight`'s rest after
    /// `battle_aftermath`: `killfade.82M`, the actions given meanwhile after its dissolve).
    ///
    /// Since E24 L4 (recorded, `after-draw`) the other player's hero after a draw leaves in the view
    /// already chosen, where it rarely stands: its own leaving chooses before its sound
    /// (`battle_aftermath` 0x4AC962, `hero_leave_game` 0x4D9FD9), the choice made again after it
    /// (`adventure_battle` 0x4AE8F3; `monster_battle`'s own 0x4AC917 after a monster's or guards').
    pub(super) fn left_map(
        &mut self,
        t: u32,
        queued: Vec<Action>,
        fallen: Fallen,
    ) -> Result<(), Unplayable> {
        self.draw_lists();
        self.draw_minimap();
        if fallen.defender.is_some() {
            self.step_objects(t);
            self.draw(t);
        }
        // Once, after a monster's or an object's guards' battle twice.
        for _ in 0..=usize::from(fallen.again) {
            self.next_choice(t)?;
        }
        if let Some(defender) = fallen.defender {
            // It stands on the view and the minimap that choice drew (it leaves its owner's list
            // after: `hero_leave_game` 0x4DA101; recorded, `after-draw` 1830 to 2350).
            self.left.push(defender);
            let fallen = Fallen {
                defender: None,
                ..fallen
            };
            self.lose(t, Then::Lost(fallen));
            self.dissolving = self.dissolving.take().map(|d| Dissolving { queued, ..d });
            return Ok(());
        }
        // The original's visit's end draws sleep by the hero gone (0x4AAB3F, [`Buttons::sleep`]).
        let town = matches!(self.kingdom.selected, Selected::Town(_));
        self.buttons.sleep = town && self.rules.bugs == Bugs::Original;
        self.lost_redraws(t);
        if let Some(object) = fallen.monster {
            self.take_then(t, object, Gain::default(), Fade::Killfade, Then::Resume);
            self.dissolving = self.dissolving.take().map(|d| Dissolving { queued, ..d });
            return Ok(());
        }
        // The walk's end's request after the next choice's own (E24 M5 T6a, design §5.33,
        // MCL-Q47: a repeat where that choice asked for its terrain's track).
        self.walk_end_music(t);
        self.cursor.shown = true;
        self.resume(t, queued)
    }

    /// The panels as a visit that ended in the hero's loss leaves them at `t` (`visit_and_update` 0x4AAB2D,
    /// 0x4AAB58, as after every visit; the resource bar first by the map's return, 0x4174C8: a surrender's
    /// gold paid): the quest log's button, the resource bar.
    fn lost_redraws(&mut self, t: u32) {
        self.log_button(t);
        self.purse(t);
    }

    /// The messages `queued` through a dissolve dropped where the visit after it opened a box, which empties
    /// the input as it opens (`message_box` 0x4F6570).
    pub(super) fn flushed(&self, queued: &mut Vec<Action>) {
        if self.boxed.is_some() {
            queued.clear();
        }
    }

    /// The raised creatures' box or a hidden battle's gone at `t` with the turn's time, nothing it holds
    /// done but what is the view's own: what the battle and its levels raised shown, the sound ended; a
    /// battle that is over told no more.
    pub(super) fn aftermath_dismissed(&mut self, t: u32, told: &Told) {
        match told {
            Told::Raised(_) => {
                self.raised_closed(t);
                for gain in self.chosen_again.take().unwrap_or_default() {
                    self.gain(gain);
                }
                self.rest = None;
            }
            Told::Hidden(_) | Told::HiddenResult | Told::HiddenBox(_) => {
                let over = |s: &mut Switching| s.hidden.result.is_some();
                if self.switching.take_if(over).is_some() {
                    self.clip_close();
                    (self.drawn.under, self.drawn.clip) = (None, None);
                }
            }
            _ => {}
        }
    }

    /// The viewer's choice at `t` as `mobilize_hero(0, 0, 1)` 0x4175E0 makes it: nothing with a hero
    /// selected (lifted already); else its first hero awake that can move (`next_hero_find` 0x4BAA40),
    /// else its first town, with a town chosen the one after it (`next_town_find` 0x4BAB40); nothing
    /// without any.
    fn next_choice(&mut self, t: u32) -> Result<(), Unplayable> {
        let next = match (self.kingdom.selected, self.kingdom.turn_selection()) {
            (Selected::Hero(_), _) => return Ok(()),
            (Selected::Town(i), Selected::Town(_)) => {
                Selected::Town((i + 1) % self.kingdom.towns.len().max(1))
            }
            (_, next) => next,
        };
        match next {
            Selected::Hero(i) => self.choose_slot(t, i)?,
            Selected::Town(i) => {
                if let Some(chosen) = self.chosen.towns.get(i).cloned().flatten() {
                    self.choose_town(t, i, chosen);
                }
            }
            Selected::None | Selected::Ally(..) => {}
        }
        Ok(())
    }
}
