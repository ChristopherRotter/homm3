use super::*;
use crate::exe::build_test_image;

/// The payload's first address (`build_test_image`'s RVA 0x1000, image base 0x400000).
const BASE: u32 = 0x0040_1000;

/// A payload of code and tables, assembled in place.
#[derive(Default)]
struct Asm {
    bytes: Vec<u8>,
}

impl Asm {
    fn va(&self) -> u32 {
        BASE + u32::try_from(self.bytes.len()).unwrap()
    }

    fn emit(&mut self, b: &[u8]) -> u32 {
        let va = self.va();
        self.bytes.extend_from_slice(b);
        va
    }

    fn call(&mut self, target: u32) -> u32 {
        let next = self.va() + 5;
        let mut b = vec![0xE8];
        b.extend_from_slice(&target.wrapping_sub(next).to_le_bytes());
        self.emit(&b)
    }

    /// `mov dword [reg + disp8], imm32`.
    fn field(&mut self, reg: u8, disp: u8, imm: i32) {
        let mut b = vec![0xC7, 0x40 | reg, disp];
        b.extend_from_slice(&imm.to_le_bytes());
        self.emit(&b);
    }

    /// `mov dword [reg], imm32`.
    fn vtable(&mut self, reg: u8, imm: u32) {
        let mut b = vec![0xC7, reg];
        b.extend_from_slice(&imm.to_le_bytes());
        self.emit(&b);
    }

    fn ints(&mut self, values: &[i32]) -> u32 {
        let va = self.va();
        for v in values {
            self.bytes.extend_from_slice(&v.to_le_bytes());
        }
        va
    }
}

const PLAIN: u32 = 0x10;
const EXPERIENCE: u32 = 0x20;
const TENT: u32 = 0x30;
const CREATURE: u32 = 0x40;

/// A function building four generators (a plain one inline, an experience one through a
/// constructor, a tent per prototype, a creature reward per creature through a constructor), its
/// immediates and tables; `edit` changes the bytes before the image is made.
fn image(edit: impl Fn(&mut Asm, &mut RmgGeneratorTables)) -> (Vec<u8>, RmgGeneratorTables) {
    let mut a = Asm::default();
    let new = a.emit(&[0xC3]);
    let append = a.emit(&[0xC2, 0x04, 0x00]);
    let other = a.emit(&[0xC3]);
    // The experience's constructor: type, value as arguments; subtype 0, density 20, amount 5000.
    let experience = a.emit(&[0x55, 0x8B, 0xEC, 0x8B, 0xC1, 0x8B, 0x4D, 0x08]);
    a.emit(&[0x89, 0x48, 0x04, 0x8B, 0x55, 0x0C, 0x89, 0x50, 0x0C]);
    a.field(EAX, 0x08, 0);
    a.field(EAX, 0x10, 20);
    a.field(EAX, 0x14, 5000);
    a.vtable(EAX, EXPERIENCE);
    a.emit(&[0x5D, 0xC2, 0x08, 0x00]);
    // The creature's constructor: the creature as its argument, its count computed.
    let creature = a.emit(&[0x55, 0x8B, 0xEC, 0x8B, 0x45, 0x08, 0x89, 0x41, 0x14]);
    a.field(ECX, 0x04, 6);
    a.field(ECX, 0x08, 0);
    a.field(ECX, 0x0C, -1);
    a.field(ECX, 0x10, 3);
    a.vtable(ECX, CREATURE);
    // A count: `mov eax, [eax*4 + table]`, `cdq`, `idiv dword [esi + 0x40]`, `imul edx`,
    // `shl edx, 1`, `sar edx, 2`, `lea edx, [edx + edx*4]`, stored.
    a.emit(&[
        0x8B, 0x04, 0x85, 0x00, 0x20, 0x40, 0x00, 0x99, 0xF7, 0x7E, 0x40, 0xF7, 0xEA,
    ]);
    a.emit(&[
        0xD1, 0xE2, 0xC1, 0xFA, 0x02, 0x8D, 0x14, 0x92, 0x89, 0x51, 0x18,
    ]);
    let rounding = a.emit(&[0x83, 0xF8, 0x32, 0x83, 0xF8, 0x0C, 0x83, 0xF8, 0x05]);
    a.emit(&[0x8B, 0xC1, 0x5D, 0xC2, 0x04, 0x00]);
    let seer = a.emit(&[0x8D, 0x8C, 0x36, 0x60, 0xF0, 0xFF, 0xFF]);
    let heroes = a.emit(&[0x83, 0xE0, 0x11, 0x05, 0x80, 0x00, 0x00, 0x00]);

    let start = a.emit(&[0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x10, 0x56, 0x57, 0x8B, 0xF1]);
    // A plain generator inline: type 2, subtype edi (0), value 100, density ebx (20).
    a.emit(&[0x33, 0xFF, 0xBB, 0x14, 0x00, 0x00, 0x00, 0x6A, 0x14]);
    a.call(new);
    a.emit(&[0x83, 0xC4, 0x04, 0x3B, 0xC7, 0x74, 0x1C]);
    a.vtable(EAX, PLAIN);
    a.field(EAX, 0x04, 2);
    a.emit(&[0x89, 0x78, 0x08]);
    a.field(EAX, 0x0C, 100);
    a.emit(&[0x89, 0x58, 0x10, 0xEB, 0x02, 0x33, 0xC0]);
    a.emit(&[0x89, 0x45, 0xF0, 0x8D, 0x45, 0xF0, 0x50]);
    a.call(append);
    // An experience generator through its constructor (`push value; push type`).
    a.emit(&[0x6A, 0x18]);
    a.call(new);
    a.emit(&[0x68, 0x70, 0x17, 0x00, 0x00, 0x6A, 0x06, 0x8B, 0xC8]);
    a.call(experience);
    a.emit(&[0x50]);
    a.call(append);
    // Another call, the byte vector's: `mov byte [ecx + ebx], 0`, `mov byte [ebp - 1], 0`.
    a.emit(&[
        0xC6, 0x04, 0x19, 0x00, 0xC6, 0x45, 0xFF, 0x00, 0x0F, 0x9C, 0xC3,
    ]);
    a.call(other);
    // A tent per prototype: ebx the loop's (`dec ebx`, `jne` back), edi its type and density.
    let subtypes = a.emit(&[0xBF, 0x50, 0x00, 0x00, 0x00, 0xBF, 0x3A, 0x00, 0x00, 0x00]);
    a.emit(&[0xBF, 0x0A, 0x00, 0x00, 0x00, 0x8B, 0x5E, 0x08]);
    let tents = a.emit(&[0x6A, 0x14]);
    a.call(new);
    a.vtable(EAX, TENT);
    a.emit(&[0x89, 0x78, 0x04, 0x89, 0x58, 0x08]);
    a.field(EAX, 0x0C, 5000);
    a.emit(&[0x89, 0x78, 0x10, 0x89, 0x45, 0xF4, 0x50]);
    a.call(append);
    let back = a.va() + 3;
    a.emit(&[0x4B, 0x85, 0xDB, 0x75]);
    a.emit(&[tents.wrapping_sub(back + 2) as u8]);
    // A creature reward per creature: the creature a local the loop steps.
    let walk = a.emit(&[0x83, 0xE3, 0x1B, 0x83, 0xC3, 0x76]);
    a.emit(&[0x89, 0x5D, 0xF8]);
    let creatures = a.emit(&[0x6A, 0x1C]);
    a.call(new);
    a.emit(&[0x8B, 0x55, 0xF8, 0x52, 0x8B, 0xC8]);
    a.call(creature);
    a.emit(&[0x50]);
    a.call(append);
    a.emit(&[
        0x8B, 0x45, 0xF8, 0x48, 0x89, 0x45, 0xF8, 0x83, 0xF8, 0x00, 0x0F, 0x85,
    ]);
    let next = a.va() + 4;
    a.emit(&creatures.wrapping_sub(next).to_le_bytes());
    a.emit(&[0x5F, 0x5E, 0x8B, 0xE5, 0x5D, 0xC3]);
    let len = a.va() - start;
    let budget = a.ints(&[5000, 7000, 9000, 12_000, 16_000, 21_000, 27_000]);
    let dwellings = a.ints(&[106, 96]);
    let cv = |va, opcode: &'static [u8], wide| CodeValue { va, opcode, wide };
    let mut t = RmgGeneratorTables {
        create_va: start,
        create_len: len,
        operator_new_va: new,
        appends: Vec::leak(vec![append]),
        others: Vec::leak(vec![other]),
        constructors: Vec::leak(vec![experience, creature]),
        kinds: &[
            (PLAIN, RmgGeneratorKind::Plain),
            (EXPERIENCE, RmgGeneratorKind::Experience),
            (TENT, RmgGeneratorKind::Tent),
            (CREATURE, RmgGeneratorKind::Creature),
        ],
        budget_va: budget,
        rounding: [
            cv(rounding, &[0x83, 0xF8], false),
            cv(rounding + 3, &[0x83, 0xF8], false),
            cv(rounding + 6, &[0x83, 0xF8], false),
        ],
        seer_offset: cv(seer, &[0x8D, 0x8C, 0x36], true),
        reward_creatures: [
            [
                cv(walk, &[0x83, 0xE3], false),
                cv(walk + 3, &[0x83, 0xC3], false),
            ],
            [
                cv(walk, &[0x83, 0xE3], false),
                cv(walk + 3, &[0x83, 0xC3], false),
            ],
        ],
        dwelling_subtypes: [cv(subtypes, &[0xBF], true), cv(subtypes + 5, &[0xBF], true)],
        prison_heroes: [
            [
                cv(heroes, &[0x83, 0xE0], false),
                cv(heroes + 3, &[0x05], true),
            ],
            [
                cv(heroes, &[0x83, 0xE0], false),
                cv(heroes + 3, &[0x05], true),
            ],
        ],
        dwelling_creatures_va: dwellings,
        dwelling_creatures: 2,
    };
    edit(&mut a, &mut t);
    (build_test_image(1, &a.bytes), t)
}

fn read(edit: impl Fn(&mut Asm, &mut RmgGeneratorTables)) -> Result<RmgGeneratorData, FormatError> {
    let (img, t) = image(edit);
    rmg_generators_at(&PeImage::parse(&img).unwrap(), &t)
}

/// The function's byte at `offset` from its start replaced.
fn patch(a: &mut Asm, t: &RmgGeneratorTables, offset: u32, byte: u8) {
    a.bytes[(t.create_va - BASE + offset) as usize] = byte;
}

#[test]
fn the_function_is_run_over_values_and_its_records_read() {
    let record = |kind, object_type, subtype, value, density, extra| RmgGeneratorRecord {
        kind,
        object_type,
        subtype,
        value,
        density,
        extra,
    };
    assert_eq!(
        read(|_, _| {}).unwrap(),
        RmgGeneratorData {
            generators: vec![
                record(RmgGeneratorKind::Plain, 2, Some(0), 100, 20, [0; 3]),
                record(
                    RmgGeneratorKind::Experience,
                    6,
                    Some(0),
                    6000,
                    20,
                    [5000, 0, 0]
                ),
                record(RmgGeneratorKind::Tent, 10, None, 5000, 10, [0; 3]),
                record(RmgGeneratorKind::Creature, 6, Some(0), -1, 3, [0; 3]),
            ],
            budget: [5000, 7000, 9000, 12_000, 16_000, 21_000, 27_000],
            rounding: [50, 12, 5],
            seer_offset: 4000,
            reward_creatures: [118, 145],
            dwelling_subtypes: [58, 80],
            prison_heroes: [128, 145],
            dwelling_creatures: vec![106, 96],
        }
    );
}

#[test]
fn a_changed_function_is_refused() {
    // An instruction the reader does not know (`nop` for the first `push ebp`).
    assert!(read(|a, t| patch(a, t, 0, 0x90)).is_err());
    // A call of a function it does not know (the append's call aimed at the allocation's
    // neighbour).
    assert!(read(|_, t| t.appends = &[]).is_err());
    // A vtable of no kind.
    assert!(read(|_, t| t.kinds = &[(PLAIN, RmgGeneratorKind::Plain)]).is_err());
    // A kind of another shape: the tent read as a plain generator (its subtype the loop's).
    assert!(
        read(|_, t| {
            t.kinds = &[
                (PLAIN, RmgGeneratorKind::Plain),
                (EXPERIENCE, RmgGeneratorKind::Experience),
                (TENT, RmgGeneratorKind::Plain),
                (CREATURE, RmgGeneratorKind::Creature),
            ];
        })
        .is_err()
    );
    // The plain generator read as a tent (not in a loop), the experience as a prison (fine) or
    // a seer's (not in a loop), the creature as a seer's (one loop, not two).
    for (k, kind) in [
        (0, RmgGeneratorKind::Tent),
        (1, RmgGeneratorKind::SeerExperience),
        (3, RmgGeneratorKind::SeerCreature),
        (1, RmgGeneratorKind::Spells),
    ] {
        let mut kinds = vec![
            (PLAIN, RmgGeneratorKind::Plain),
            (EXPERIENCE, RmgGeneratorKind::Experience),
            (TENT, RmgGeneratorKind::Tent),
            (CREATURE, RmgGeneratorKind::Creature),
        ];
        kinds[k].1 = kind;
        let kinds = Vec::leak(kinds);
        assert!(read(|_, t| t.kinds = kinds).is_err(), "{kind:?}");
    }
    let kinds = Vec::leak(vec![
        (PLAIN, RmgGeneratorKind::Plain),
        (EXPERIENCE, RmgGeneratorKind::Prison),
        (TENT, RmgGeneratorKind::Tent),
        (CREATURE, RmgGeneratorKind::Creature),
    ]);
    assert_eq!(
        read(|_, t| t.kinds = kinds).unwrap().generators[1].kind,
        RmgGeneratorKind::Prison
    );
    // The function cut before its `ret`; an unmapped start.
    assert!(read(|_, t| t.create_len -= 1).is_err());
    assert!(read(|_, t| t.create_va = 0x10).is_err());
    // An append before any allocation (the allocator taken for another call).
    assert!(
        read(|_, t| {
            t.others = Vec::leak(vec![t.others[0], t.operator_new_va]);
            t.operator_new_va = 0;
        })
        .is_err()
    );
    // A constructor's byte write into the object (its `mov [eax + 0x10], imm32` made a byte's).
    assert!(
        read(|a, t| {
            let at = (t.constructors[0] - BASE) as usize + 17 + 7;
            a.bytes[at] = 0xC6;
        })
        .is_err()
    );
}

#[test]
fn the_immediates_and_tables_are_checked() {
    // An instruction of another opcode; the two walks disagreeing; a table unmapped.
    assert!(read(|_, t| t.rounding[1].opcode = &[0x83, 0xF9]).is_err());
    assert!(read(|_, t| t.reward_creatures[1][0] = t.prison_heroes[0][0]).is_err());
    assert!(read(|_, t| t.dwelling_creatures_va = 0x10).is_err());
    assert!(read(|_, t| t.dwelling_creatures = 1 << 20).is_err());
    assert!(read(|_, t| t.seer_offset.va = 0x10).is_err());
}

#[test]
fn every_form_decodes_to_its_length() {
    let cases: &[(&[u8], usize)] = &[
        (&[0x03, 0xD0], 2),
        (&[0x2B, 0x45, 0xF8], 3),
        (&[0x3B, 0x0D, 0, 0, 0, 0], 6),
        (&[0x39, 0x7C, 0x08, 0x04], 4),
        (&[0x85, 0xC0], 2),
        (&[0x0F, 0x84, 1, 0, 0, 0], 6),
        (&[0x0F, 0x9C, 0xC3], 3),
        (&[0x81, 0xC6, 0xF0, 0x10, 0, 0], 6),
        (&[0x83, 0x7C, 0x11, 0x04, 0x00], 5),
        (&[0x83, 0xC8, 0xFF], 3),
        (&[0x83, 0xF0, 0x01], 3),
        (&[0x8B, 0x82, 0xD8, 0, 0, 0], 6),
        (&[0x8D, 0x14, 0xC5, 0, 0, 0, 0], 7),
        (&[0xC1, 0xE8, 0x1F], 3),
        (&[0xD1, 0xF8], 2),
        (&[0xC6, 0x04, 0x19, 0x00], 4),
        (&[0xE9, 0, 0, 0, 0], 5),
        (&[0xF7, 0xEA], 2),
        (&[0x99], 1),
    ];
    for &(b, len) in cases {
        assert_eq!(decode(b, BASE).unwrap().1, len, "{b:02X?}");
    }
    for b in [
        &[0x90][..],
        &[0x0F, 0x05],
        &[0x83, 0xD0, 0x01],
        &[0xC1, 0xC0, 0x01],
        &[0xC7, 0xC8, 0, 0, 0, 0],
        &[0xF7, 0xD0],
        &[0x8D, 0xC0],
        &[0x8B],
        &[],
    ] {
        assert!(decode(b, BASE).is_err(), "{b:02X?}");
    }
    // A loop's writes: registers, locals, the clobbered ones.
    assert_eq!(writes(Insn::Call(0)), (vec![EAX, ECX, EDX], None));
    assert_eq!(
        writes(decode(&[0x89, 0x45, 0xF8], BASE).unwrap().0),
        (Vec::new(), Some(-8))
    );
    assert_eq!(writes(Insn::Clobber { eax: false }), (vec![EDX], None));
    assert_eq!(writes(Insn::Ret), (Vec::new(), None));
    assert_eq!(
        alu(Alu::Shr, Val::Const(-1), Val::Const(28)),
        Val::Const(15)
    );
    assert_eq!(alu(Alu::Or, Val::Const(4), Val::Const(1)), Val::Const(5));
    assert_eq!(alu(Alu::Xor, Val::Const(6), Val::Const(3)), Val::Const(5));
    assert_eq!(alu(Alu::Sar, Val::Const(-8), Val::Const(1)), Val::Const(-4));
    assert_eq!(alu(Alu::Test, Val::Const(6), Val::Const(3)), Val::Const(2));
    assert_eq!(alu(Alu::Add, Val::Index, Val::Const(3)), Val::Unknown);
}
