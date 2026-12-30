use super::*;

use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    AltarWindow, Amount, Choice, ChoiceKind, HillFortState, HillFortWindow, Hire, HireSeen,
    HireTarget, LevelUp, MarketScreen, MarketSeen, MarketWindow, ObjectRef, Offer, OfferKind, Pos,
    PrimarySkill, UniversitySeen, UniversityVisit,
};

const ANCHOR: Pos = Pos {
    x: 5,
    y: 4,
    level: 0,
};

const OBJECT: ObjectRef = ObjectRef {
    object_type: 1,
    anchor: ANCHOR,
};

fn offer(kind: OfferKind) -> Decision {
    Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor: ANCHOR,
            kind,
        },
    }
}

/// Every decision kind (each offer's, each choice's), with its notice and its closing answer (since
/// E24 M5 T8, F3, R3-1: the engine's default, `h3_game::default_answer`, for every decision but a
/// level-up, the view's asked offers and choices too: their visit's notice's).
fn decisions() -> Vec<(Decision, Option<Notice>, Option<Answer>)> {
    let decline = Some(Answer::Offer {
        consent: Consent::Decline,
    });
    let close = Some(Answer::Close {});
    let gold = vec![Amount {
        resource: 6,
        amount: 1000,
    }];
    let asked = [
        OfferKind::Reveal {
            price: gold.clone(),
        },
        OfferKind::Pass {},
        OfferKind::Join {},
        OfferKind::JoinForGold {
            price: gold.clone(),
            asking: None,
        },
        OfferKind::Pursue {},
        OfferKind::Gift {
            price: gold.clone(),
        },
        OfferKind::Search {},
        OfferKind::OpenBox { text: None },
        OfferKind::SearchPyramid {},
        // The guards' questions, asked since E24 M5 T6e1 (design §5.37).
        OfferKind::Fight {
            text: None,
            guards: None,
        },
        OfferKind::Guarded {
            creature: 0,
            count_word: 2,
        },
    ];
    let mut all: Vec<_> = asked
        .into_iter()
        .map(|k| (offer(k), None, decline))
        .collect();
    let choice = |kind| Decision::Choice {
        choice: Choice {
            hero: 0,
            object_type: 1,
            anchor: ANCHOR,
            kind,
        },
    };
    let primary = |leave| {
        choice(ChoiceKind::Primary {
            skills: [PrimarySkill::Attack, PrimarySkill::Defense],
            amount: 1,
            price: Vec::new(),
            leave,
        })
    };
    all.extend([
        (
            primary(false),
            None,
            Some(Answer::Arena {
                choice: ArenaChoice::Attack,
            }),
        ),
        (
            primary(true),
            None,
            Some(Answer::School {
                choice: SchoolChoice::Leave,
            }),
        ),
    ]);
    all.extend([
        (
            // Asked since E24 M6 T6a (`crate::engine::visits::opened`: its dialog): no notice.
            offer(OfferKind::Boat {
                price: gold.clone(),
            }),
            None,
            decline,
        ),
        (
            // Asked since E24 M6 T2b (`crate::engine::visits::opened`): no notice.
            offer(OfferKind::Hire { creatures: vec![0] }),
            None,
            decline,
        ),
        (
            Decision::LevelUp {
                level_up: LevelUp {
                    hero: 0,
                    level: 2,
                    primary: PrimarySkill::Attack,
                    offers: [0, 1],
                    levels: [1, 1],
                },
            },
            None,
            None,
        ),
        (
            choice(ChoiceKind::Chest {
                gold: gold[0],
                experience: 500,
            }),
            None,
            Some(Answer::Chest {
                choice: ChestChoice::Gold,
            }),
        ),
        (
            Decision::Meeting { heroes: [0, 1] },
            Some(Notice::Meeting),
            close,
        ),
        (
            Decision::ArmyDialog {
                hero: 0,
                group: Vec::new(),
                mine: None,
            },
            Some(Notice::Army),
            close,
        ),
        (
            Decision::University {
                visit: UniversityVisit {
                    hero: 0,
                    place: UniversitySeen::Town { town: 2 },
                    skills: Vec::new(),
                    price: gold.clone(),
                },
                slots: Vec::new(),
            },
            Some(Notice::University),
            Some(Answer::University {
                answer: UniversityAnswer::Leave {},
            }),
        ),
        (
            Decision::Hire {
                hire: Hire {
                    target: HireTarget::Hero { hero: 0 },
                    source: HireSeen::Object {
                        object_type: 1,
                        anchor: ANCHOR,
                    },
                    creatures: Vec::new(),
                },
            },
            Some(Notice::Recruit),
            Some(Answer::Hire {
                answer: HireAnswer::Close {},
            }),
        ),
        (
            Decision::Exchange {
                hero: 0,
                object: OBJECT,
                removable: true,
                army: Vec::new(),
            },
            Some(Notice::Garrison),
            close,
        ),
        (
            Decision::Tavern {
                hero: 0,
                object: OBJECT,
            },
            Some(Notice::Tavern),
            Some(Answer::Tavern {
                answer: TavernAnswer::Close {},
            }),
        ),
        (
            Decision::Market {
                market: MarketWindow {
                    hero: Some(0),
                    place: MarketSeen::Object { object: OBJECT },
                    screens: Vec::new(),
                    count: 1,
                    trades: Vec::new(),
                    sales: Vec::new(),
                    stock: Vec::new(),
                    artifact_sales: Vec::new(),
                    recipients: Vec::new(),
                },
            },
            Some(Notice::Market),
            Some(Answer::Market {
                answer: MarketAnswer::Leave {},
            }),
        ),
        // E24 M6 T6d1: a Trading Post's, its window hosted.
        (
            Decision::Market {
                market: MarketWindow {
                    hero: Some(0),
                    place: MarketSeen::Object { object: OBJECT },
                    screens: vec![MarketScreen::Trade, MarketScreen::Transfer],
                    count: 5,
                    trades: Vec::new(),
                    sales: Vec::new(),
                    stock: Vec::new(),
                    artifact_sales: Vec::new(),
                    recipients: Vec::new(),
                },
            },
            Some(Notice::Trade),
            Some(Answer::Market {
                answer: MarketAnswer::Leave {},
            }),
        ),
        // E24 M6 T6d2: a Freelancer's Guild's, its window hosted; since T6d3a a Black Market's
        // too, since T6d3b a town's with its artifacts' sale (screen 3).
        (
            Decision::Market {
                market: MarketWindow {
                    hero: Some(0),
                    place: MarketSeen::Object { object: OBJECT },
                    screens: vec![MarketScreen::Sell],
                    count: 5,
                    trades: Vec::new(),
                    sales: Vec::new(),
                    stock: Vec::new(),
                    artifact_sales: Vec::new(),
                    recipients: Vec::new(),
                },
            },
            Some(Notice::Trade),
            Some(Answer::Market {
                answer: MarketAnswer::Leave {},
            }),
        ),
        (
            Decision::Market {
                market: MarketWindow {
                    hero: Some(0),
                    place: MarketSeen::Object { object: OBJECT },
                    screens: vec![MarketScreen::Buy],
                    count: 5,
                    trades: Vec::new(),
                    sales: Vec::new(),
                    stock: Vec::new(),
                    artifact_sales: Vec::new(),
                    recipients: Vec::new(),
                },
            },
            Some(Notice::Trade),
            Some(Answer::Market {
                answer: MarketAnswer::Leave {},
            }),
        ),
        (
            Decision::Market {
                market: MarketWindow {
                    hero: Some(0),
                    place: MarketSeen::Town { town: 0 },
                    screens: vec![MarketScreen::Buy, MarketScreen::SellArtifact],
                    count: 5,
                    trades: Vec::new(),
                    sales: Vec::new(),
                    stock: Vec::new(),
                    artifact_sales: Vec::new(),
                    recipients: Vec::new(),
                },
            },
            Some(Notice::Trade),
            Some(Answer::Market {
                answer: MarketAnswer::Leave {},
            }),
        ),
        (
            Decision::Altar {
                altar: AltarWindow {
                    hero: 0,
                    object: OBJECT,
                    artifacts: true,
                    creatures: false,
                    places: 18,
                    items: Vec::new(),
                    stacks: Vec::new(),
                    to_next_level: 1000,
                },
            },
            Some(Notice::Altar),
            Some(Answer::Altar {
                answer: AltarAnswer::Leave {},
            }),
        ),
        (
            Decision::HillFort {
                fort: HillFortWindow {
                    hero: 0,
                    object: OBJECT,
                    rows: Vec::new(),
                    all: Vec::new(),
                    all_state: HillFortState::NoUpgrade {},
                },
            },
            Some(Notice::HillFort),
            Some(Answer::HillFort {
                answer: HillFortAnswer::Leave {},
            }),
        ),
        // Protocol v112 (F5): a walk in progress, no notice, stopped.
        (Decision::Walk { hero: 0 }, None, Some(Answer::Stop {})),
    ]);
    all
}

#[test]
fn each_decision_s_notice_and_its_closing_answer() {
    for (decision, notice, answer) in decisions() {
        assert_eq!(Notice::of(&decision), notice, "{decision:?}");
        assert_eq!(closing(&decision), answer, "{decision:?}");
    }
}

#[test]
fn a_decision_s_visitor_is_the_hero_whose_visit_asks_it() {
    // E24 M8 T10: every decision of a visit names its hero; a walk the server steps on and a town's
    // windows none, whatever hero of the town's they name.
    for (decision, ..) in decisions() {
        let hero = match &decision {
            Decision::Walk { .. } => None,
            Decision::University { visit, .. }
                if matches!(visit.place, UniversitySeen::Town { .. }) =>
            {
                None
            }
            Decision::Market { market } if matches!(market.place, MarketSeen::Town { .. }) => None,
            _ => Some(0),
        };
        assert_eq!(visitor(&decision), hero, "{decision:?}");
    }
    assert_eq!(visitor(&Decision::Walk { hero: 0 }), None);
    let university = Decision::University {
        visit: UniversityVisit {
            hero: 3,
            place: UniversitySeen::Object { object: OBJECT },
            skills: Vec::new(),
            price: Vec::new(),
        },
        slots: Vec::new(),
    };
    assert_eq!(visitor(&university), Some(3));
    let garrison = Decision::Hire {
        hire: Hire {
            target: HireTarget::Garrison { town: 2 },
            source: HireSeen::Object {
                object_type: 1,
                anchor: ANCHOR,
            },
            creatures: Vec::new(),
        },
    };
    assert_eq!(visitor(&garrison), None);
}

#[test]
fn each_notice_its_key() {
    for (notice, key) in Notice::ALL.into_iter().zip(KEYS) {
        assert_eq!(notice.key(), key);
    }
    assert_eq!(Notice::Garrison.key(), "map.stub.garrison");
    assert_eq!(Notice::Visit.key(), "map.stub.visit");
    assert_eq!(Notice::Trade.key(), "map.stub.trade");
    // The screens without a decision and a visit's notice (by its object's class): none a
    // decision's own notice.
    for (decision, notice, _) in decisions() {
        assert!(
            notice.is_none_or(|n| !Notice::SCREENS.contains(&n) && n != Notice::Visit),
            "{decision:?}"
        );
    }
}
