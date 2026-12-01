//! The map generator's object generators (survey `docs/rules/surveys/E14-generator.md` §2.1, "The
//! object generators"; E14 T5c): `rmg_object_generators_create` 0x538B10 builds them in code, every
//! type, subtype, value and density an operand of its instructions or of the constructors it calls,
//! so they are read by running that code here over values, not addresses.
//!
//! The reader decodes the few instruction forms the function and its constructors use (any other
//! is refused) and runs them once in address order: a conditional jump is never taken (an
//! allocation never fails, every loop runs its body once), a forward jump is taken, a backward one
//! ends its loop. A register holds a constant, the object being built, a loop's index or something
//! unknown; the frame's locals and the constructors' arguments are followed. On reaching a loop's
//! first instruction every register and local its body writes becomes the loop's index: a field
//! written from it is "per loop" (a creature, a dwelling subtype, a tent or seer hut prototype).
//! A call of `crt_operator_new` starts an object; a call of one of the vectors' inserts appends the
//! last one; the constructors are run with the pushed arguments. Each appended object's last
//! vtable names its kind, whose fields must have the shape the survey reads (constants, the loop's
//! index, a computed count): a moved or changed function is refused, never read wrong.
//!
//! The per-version counts (the creature rewards' and the dwellings' walks, the prisons' heroes),
//! the creature rewards' rounding thresholds and the seer huts' reward offset are immediates read at
//! their instructions; the budgets by creature level and the dwellings' creatures are tables.

use std::collections::BTreeMap;

use super::{PeImage, identify};
use crate::{FormatError, le};

/// An instruction's immediate operand: the instruction's address, its bytes before the operand
/// (checked) and the operand's width (a sign-extended byte or a dword).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeValue {
    /// Virtual address of the instruction.
    pub va: u32,
    /// Its bytes before the operand.
    pub opcode: &'static [u8],
    /// A dword operand; else a byte, sign-extended.
    pub wide: bool,
}

/// An object generator's kind, by the vtable its record ends with (the 17 of 0x640B64 to 0x640C30;
/// 0x640BAC, a dwelling's first, is overwritten).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RmgGeneratorKind {
    /// `rmg_object_generator_vtable`: a plain object of its type and subtype.
    Plain,
    /// `rmg_random_artifact_generator_vtable`.
    RandomArtifact,
    /// `rmg_creature_pandora_vtable`: a Pandora's Box of a creature, per creature.
    Creature,
    /// `rmg_experience_pandora_vtable`: a Pandora's Box of experience (+0x14).
    Experience,
    /// `rmg_gold_pandora_vtable`: a Pandora's Box of gold (+0x14).
    Gold,
    /// `rmg_spell_pandora_vtable`: a Pandora's Box of spells, levels +0x14 to +0x18 of the schools
    /// +0x1C.
    Spells,
    /// `rmg_keymaster_generator_vtable`: a Keymaster's Tent, per tent prototype.
    Tent,
    /// `rmg_dwelling_generator_vtable`: a dwelling, per subtype.
    Dwelling,
    /// `rmg_resource_generator_vtable`.
    Resource,
    /// `rmg_prison_generator_vtable`: a prison, its hero's experience +0x14.
    Prison,
    /// `rmg_scholar_generator_vtable`.
    Scholar,
    /// `rmg_shrine_generator_vtable`.
    Shrine,
    /// `rmg_witch_hut_generator_vtable`.
    WitchHut,
    /// `rmg_seer_creature_vtable`: a seer hut rewarding a creature, per seer hut prototype and
    /// creature.
    SeerCreature,
    /// `rmg_seer_experience_vtable`: a seer hut rewarding experience (+0x14), per prototype.
    SeerExperience,
    /// `rmg_seer_gold_vtable`: a seer hut rewarding gold (+0x14), per prototype.
    SeerGold,
    /// `rmg_scroll_generator_vtable`: a spell scroll of the level +0x14.
    Scroll,
}

impl RmgGeneratorKind {
    /// Its name in the packs (`packs/README.md`, "The map generator's tables").
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::RandomArtifact => "random_artifact",
            Self::Creature => "creature",
            Self::Experience => "experience",
            Self::Gold => "gold",
            Self::Spells => "spells",
            Self::Tent => "tent",
            Self::Dwelling => "dwelling",
            Self::Resource => "resource",
            Self::Prison => "prison",
            Self::Scholar => "scholar",
            Self::Shrine => "shrine",
            Self::WitchHut => "witch_hut",
            Self::SeerCreature => "seer_creature",
            Self::SeerExperience => "seer_experience",
            Self::SeerGold => "seer_gold",
            Self::Scroll => "scroll",
        }
    }

    /// The loops that build one: 0 once; 1 per creature, dwelling subtype or tent or seer hut
    /// prototype; 2 per seer hut prototype and creature.
    const fn loops(self) -> usize {
        match self {
            Self::Creature
            | Self::Tent
            | Self::Dwelling
            | Self::SeerExperience
            | Self::SeerGold => 1,
            Self::SeerCreature => 2,
            _ => 0,
        }
    }

    /// The subtype is the loop's index (a dwelling's subtype, a tent's or seer hut's prototype).
    const fn looped_subtype(self) -> bool {
        matches!(
            self,
            Self::Tent
                | Self::Dwelling
                | Self::SeerCreature
                | Self::SeerExperience
                | Self::SeerGold
        )
    }

    /// The constants from +0x14 the kind sets: the amount or the level, or the spells' levels and
    /// schools.
    const fn extras(self) -> usize {
        match self {
            Self::Experience
            | Self::Gold
            | Self::Prison
            | Self::SeerExperience
            | Self::SeerGold
            | Self::Scroll => 1,
            Self::Spells => 3,
            _ => 0,
        }
    }

    /// The creature rewards: +0x14 the loop's creature, +0x18 its count, computed.
    const fn creature(self) -> bool {
        matches!(self, Self::Creature | Self::SeerCreature)
    }
}

/// Where a build keeps the object generators (E14 T5c).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RmgGeneratorTables {
    /// `rmg_object_generators_create`'s address.
    pub create_va: u32,
    /// Its length in bytes.
    pub create_len: u32,
    /// `crt_operator_new`.
    pub operator_new_va: u32,
    /// The vector calls that append the last object built (`pointer_vector_insert_one`,
    /// `pointer_vector_insert`, `pointer_vector_push_back`).
    pub appends: &'static [u32],
    /// The other calls the function makes, which build no object generator (the byte vector
    /// +0x1100's insert and erase).
    pub others: &'static [u32],
    /// The constructors it calls, run as its own code (`rmg_object_generator_init`,
    /// `rmg_creature_generator_init`, `rmg_shrine_generator_init`, `rmg_scroll_generator_init`,
    /// `rmg_witch_hut_generator_init`).
    pub constructors: &'static [u32],
    /// Each kind's vtable.
    pub kinds: &'static [(u32, RmgGeneratorKind)],
    /// `rmg_creature_reward_budget`: [`RMG_CREATURE_LEVELS`] `i32` by creature level.
    pub budget_va: u32,
    /// `rmg_creature_generator_init`'s three `cmp eax, imm8`: a count over the first rounds to
    /// tens, over the second to fives, over the third up to even.
    pub rounding: [CodeValue; 3],
    /// `rmg_seer_creature_value`'s `lea ecx, [esi + esi - imm32]`: the offset a seer hut's
    /// creature reward's value loses before its third is taken.
    pub seer_offset: CodeValue,
    /// The creature rewards' walk (`setl; dec; and imm8; add imm8`): RoE's count the `add`'s,
    /// the expansions' the sum; the second pair the seer huts' loop's, which must agree.
    pub reward_creatures: [[CodeValue; 2]; 2],
    /// The dwellings' subtypes: the expansions' `mov edi, imm32`, then RoE's.
    pub dwelling_subtypes: [CodeValue; 2],
    /// `rmg_hero_draw`'s heroes (`setl; dec; and imm8; add imm32`), its count and its walk, which
    /// must agree.
    pub prison_heroes: [[CodeValue; 2]; 2],
    /// `dwelling_creatures`: the creature of each class 17 dwelling, `i32` by subtype.
    pub dwelling_creatures_va: u32,
    /// Its entries.
    pub dwelling_creatures: usize,
}

/// The creature levels `rmg_creature_reward_budget` covers (0 to 6).
pub const RMG_CREATURE_LEVELS: usize = 7;

/// One object generator as the function builds it: a loop's generators stand for every pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RmgGeneratorRecord {
    /// Its kind.
    pub kind: RmgGeneratorKind,
    /// +0x4: the object type.
    pub object_type: i32,
    /// +0x8: the subtype; `None` for the kinds whose subtype is the loop's index.
    pub subtype: Option<i32>,
    /// +0xC: the value (-1 for the kinds whose value is computed).
    pub value: i32,
    /// +0x10: the density.
    pub density: i32,
    /// +0x14 to +0x1C as the kind sets them (the amount or the level, or the spells' levels and
    /// schools; zeros past them).
    pub extra: [i32; 3],
}

/// The object generators and the constants their methods read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RmgGeneratorData {
    /// The generators in their order.
    pub generators: Vec<RmgGeneratorRecord>,
    /// A creature reward's budget by creature level.
    pub budget: [i32; RMG_CREATURE_LEVELS],
    /// The rounding thresholds (tens, fives, even).
    pub rounding: [i32; 3],
    /// The seer huts' creature reward offset (4000: (2v − 4000) / 3).
    pub seer_offset: i32,
    /// The creature ids the creature rewards walk from the top: RoE's, the expansions'.
    pub reward_creatures: [i32; 2],
    /// The dwelling subtypes walked from the top: RoE's, the expansions'.
    pub dwelling_subtypes: [i32; 2],
    /// The heroes a prison draws among: RoE's, the expansions'.
    pub prison_heroes: [i32; 2],
    /// The creature of each class 17 dwelling by subtype.
    pub dwelling_creatures: Vec<i32>,
}

/// Reads the object generators of a known build.
///
/// # Errors
/// Unknown build, or any check of [`rmg_generators_at`].
pub fn rmg_generators(data: &[u8]) -> Result<RmgGeneratorData, FormatError> {
    let (build, image) = identify(data)?;
    rmg_generators_at(&image, &build.rmg_generators)
}

/// Reads the object generators described by `t` (exposed for tests with synthetic images).
///
/// # Errors
/// An unmapped address, an instruction or call the reader does not know, a record whose kind or
/// fields are not of the expected shape, an immediate whose instruction differs, the two readings
/// of a count disagreeing.
pub fn rmg_generators_at(
    image: &PeImage<'_>,
    t: &RmgGeneratorTables,
) -> Result<RmgGeneratorData, FormatError> {
    let mut machine = Machine {
        image,
        t,
        objects: Vec::new(),
        appended: Vec::new(),
        depth: 0,
    };
    let code = bytes(
        image,
        t.create_va,
        t.create_len as usize,
        "rmg generators' code",
    )?;
    let loops = loops(code, t.create_va)?;
    machine.walk(
        t.create_va,
        Frame::new(Val::Unknown, Vec::new()),
        &loops,
        Some(t.create_va.wrapping_add(t.create_len)),
    )?;
    let generators = machine
        .appended
        .iter()
        .map(|&id| record(&machine.objects[id], t, &loops))
        .collect::<Result<_, _>>()?;
    let budget_words = words(image, t.budget_va, RMG_CREATURE_LEVELS, "rmg reward budget")?;
    let mut budget = [0; RMG_CREATURE_LEVELS];
    budget.copy_from_slice(&budget_words);
    let walk = |pairs: [[CodeValue; 2]; 2], what| -> Result<[i32; 2], FormatError> {
        let mut out = None;
        for [and, add] in pairs {
            let (and, add) = (immediate(image, and)?, immediate(image, add)?);
            let counts = [add, add.wrapping_add(and)];
            if out.is_some_and(|o| o != counts) {
                return Err(FormatError::BadMagic(what));
            }
            out = Some(counts);
        }
        out.ok_or(FormatError::BadMagic(what))
    };
    Ok(RmgGeneratorData {
        generators,
        budget,
        rounding: [
            immediate(image, t.rounding[0])?,
            immediate(image, t.rounding[1])?,
            immediate(image, t.rounding[2])?,
        ],
        seer_offset: immediate(image, t.seer_offset)?.wrapping_neg(),
        reward_creatures: walk(t.reward_creatures, "rmg creature rewards' two walks")?,
        dwelling_subtypes: [
            immediate(image, t.dwelling_subtypes[1])?,
            immediate(image, t.dwelling_subtypes[0])?,
        ],
        prison_heroes: walk(t.prison_heroes, "rmg prison heroes' two walks")?,
        dwelling_creatures: words(
            image,
            t.dwelling_creatures_va,
            t.dwelling_creatures,
            "rmg dwelling creatures",
        )?,
    })
}

/// `len` bytes at `va`.
fn bytes<'a>(
    image: &PeImage<'a>,
    va: u32,
    len: usize,
    what: &'static str,
) -> Result<&'a [u8], FormatError> {
    let at = image.file_offset(va).ok_or(FormatError::OutOfRange {
        what,
        value: u64::from(va),
    })?;
    image
        .data
        .get(at..at.saturating_add(len))
        .filter(|b| b.len() == len)
        .ok_or(FormatError::Truncated { what, offset: at })
}

/// `count` little-endian `i32` at `va`.
fn words(
    image: &PeImage<'_>,
    va: u32,
    count: usize,
    what: &'static str,
) -> Result<Vec<i32>, FormatError> {
    let b = bytes(image, va, count.saturating_mul(4), what)?;
    (0..count).map(|i| le::i32_at(b, 4 * i, what)).collect()
}

/// An instruction's immediate, its bytes before it checked.
fn immediate(image: &PeImage<'_>, v: CodeValue) -> Result<i32, FormatError> {
    let what = "rmg generators' instruction";
    let width = if v.wide { 4 } else { 1 };
    let code = bytes(image, v.va, v.opcode.len() + width, what)?;
    if code[..v.opcode.len()] != *v.opcode {
        return Err(FormatError::BadMagic(what));
    }
    let operand = &code[v.opcode.len()..];
    Ok(if v.wide {
        le::i32_at(operand, 0, what)?
    } else {
        i32::from(operand[0].cast_signed())
    })
}

// The registers in their encoding's order.
const EAX: u8 = 0;
const ECX: u8 = 1;
const EDX: u8 = 2;
const ESP: u8 = 4;
const EBP: u8 = 5;

/// A memory operand: `[base + index × scale + disp]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mem {
    base: Option<u8>,
    index: Option<(u8, u8)>,
    disp: i32,
}

/// An operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operand {
    Reg(u8),
    Mem(Mem),
    Imm(i32),
}

/// The arithmetic the reader follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alu {
    Add,
    Or,
    And,
    Sub,
    Xor,
    Cmp,
    Test,
    Shl,
    Shr,
    Sar,
}

/// A decoded instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Insn {
    Mov {
        dst: Operand,
        src: Operand,
        byte: bool,
    },
    Lea {
        dst: u8,
        mem: Mem,
    },
    Alu {
        op: Alu,
        dst: Operand,
        src: Operand,
    },
    Step {
        reg: u8,
        by: i32,
    },
    Push(Operand),
    Pop(u8),
    Call(u32),
    Jump {
        target: u32,
        conditional: bool,
    },
    Ret,
    /// Writes something unknown into the operand (a `setcc`).
    Unknown(Operand),
    /// Writes something unknown into edx (`cdq`), or eax and edx (`imul`, `idiv`).
    Clobber {
        eax: bool,
    },
}

/// An undecodable instruction at `va`.
fn unknown(va: u32) -> FormatError {
    FormatError::OutOfRange {
        what: "rmg generators' instruction",
        value: u64::from(va),
    }
}

/// The ModRM byte (and SIB and displacement) at the start of `b`: the reg field, the operand and
/// the bytes taken.
fn modrm(b: &[u8]) -> Option<(u8, Operand, usize)> {
    let m = *b.first()?;
    let (md, reg, rm) = (m >> 6, (m >> 3) & 7, m & 7);
    if md == 3 {
        return Some((reg, Operand::Reg(rm), 1));
    }
    let mut at = 1;
    let mut base = Some(rm);
    let mut index = None;
    let mut disp32 = md == 2;
    if rm == 4 {
        let sib = *b.get(1)?;
        at = 2;
        let i = (sib >> 3) & 7;
        index = (i != 4).then_some((i, 1u8 << (sib >> 6)));
        base = Some(sib & 7);
        if sib & 7 == 5 && md == 0 {
            base = None;
            disp32 = true;
        }
    } else if rm == 5 && md == 0 {
        base = None;
        disp32 = true;
    }
    let disp = if disp32 {
        let d = le::i32_at(b, at, "").ok()?;
        at += 4;
        d
    } else if md == 1 {
        let d = i32::from(b.get(at)?.cast_signed());
        at += 1;
        d
    } else {
        0
    };
    Some((reg, Operand::Mem(Mem { base, index, disp }), at))
}

/// Decodes the instruction at the start of `b` (virtual address `va`): its form and length.
fn decode(b: &[u8], va: u32) -> Result<(Insn, usize), FormatError> {
    let fail = || unknown(va);
    let op = *b.first().ok_or_else(fail)?;
    let tail = b.get(1..).unwrap_or_default();
    let imm8 = |at: usize| {
        b.get(at)
            .map(|&v| i32::from(v.cast_signed()))
            .ok_or_else(fail)
    };
    let imm32 = |at: usize| le::i32_at(b, at, "").map_err(|_| fail());
    let rel = |len: usize, d: i32| va.wrapping_add(len as u32).wrapping_add(d.cast_unsigned());
    let with_modrm = |f: &dyn Fn(u8, Operand) -> Option<Insn>| {
        let (reg, rm, n) = modrm(tail).ok_or_else(fail)?;
        f(reg, rm).map(|i| (i, 1 + n)).ok_or_else(fail)
    };
    let alu = |n: u8| match n {
        0 => Some(Alu::Add),
        1 => Some(Alu::Or),
        4 => Some(Alu::And),
        5 => Some(Alu::Sub),
        6 => Some(Alu::Xor),
        7 => Some(Alu::Cmp),
        _ => None,
    };
    Ok(match op {
        0x03 | 0x2B | 0x33 | 0x3B => with_modrm(&|reg, rm| {
            let op = match op {
                0x03 => Alu::Add,
                0x2B => Alu::Sub,
                0x33 => Alu::Xor,
                _ => Alu::Cmp,
            };
            Some(Insn::Alu {
                op,
                dst: Operand::Reg(reg),
                src: rm,
            })
        })?,
        0x39 | 0x85 => with_modrm(&|reg, rm| {
            Some(Insn::Alu {
                op: if op == 0x39 { Alu::Cmp } else { Alu::Test },
                dst: rm,
                src: Operand::Reg(reg),
            })
        })?,
        0x40..=0x4F => (
            Insn::Step {
                reg: op & 7,
                by: if op < 0x48 { 1 } else { -1 },
            },
            1,
        ),
        0x50..=0x57 => (Insn::Push(Operand::Reg(op & 7)), 1),
        0x58..=0x5F => (Insn::Pop(op & 7), 1),
        0x68 => (Insn::Push(Operand::Imm(imm32(1)?)), 5),
        0x6A => (Insn::Push(Operand::Imm(imm8(1)?)), 2),
        0x70..=0x7F => (
            Insn::Jump {
                target: rel(2, imm8(1)?),
                conditional: true,
            },
            2,
        ),
        0x0F => match *tail.first().ok_or_else(fail)? {
            0x80..=0x8F => (
                Insn::Jump {
                    target: rel(6, imm32(2)?),
                    conditional: true,
                },
                6,
            ),
            0x90..=0x9F => {
                let (_, rm, n) = modrm(&tail[1..]).ok_or_else(fail)?;
                (Insn::Unknown(rm), 2 + n)
            }
            _ => return Err(fail()),
        },
        0x81 | 0x83 => {
            let (n, rm, len) = modrm(tail).ok_or_else(fail)?;
            let at = 1 + len;
            let (src, len) = if op == 0x81 {
                (imm32(at)?, at + 4)
            } else {
                (imm8(at)?, at + 1)
            };
            let op = alu(n).ok_or_else(fail)?;
            (
                Insn::Alu {
                    op,
                    dst: rm,
                    src: Operand::Imm(src),
                },
                len,
            )
        }
        0x89 | 0x8B => with_modrm(&|reg, rm| {
            let (dst, src) = if op == 0x89 {
                (rm, Operand::Reg(reg))
            } else {
                (Operand::Reg(reg), rm)
            };
            Some(Insn::Mov {
                dst,
                src,
                byte: false,
            })
        })?,
        0x8D => with_modrm(&|reg, rm| match rm {
            Operand::Mem(mem) => Some(Insn::Lea { dst: reg, mem }),
            _ => None,
        })?,
        0x99 => (Insn::Clobber { eax: false }, 1),
        0xB8..=0xBF => (
            Insn::Mov {
                dst: Operand::Reg(op & 7),
                src: Operand::Imm(imm32(1)?),
                byte: false,
            },
            5,
        ),
        0xC1 | 0xD1 => {
            let (n, rm, len) = modrm(tail).ok_or_else(fail)?;
            let op = match n {
                4 => Alu::Shl,
                5 => Alu::Shr,
                7 => Alu::Sar,
                _ => return Err(fail()),
            };
            let (src, len) = if b[0] == 0xC1 {
                (imm8(1 + len)?, len + 2)
            } else {
                (1, len + 1)
            };
            (
                Insn::Alu {
                    op,
                    dst: rm,
                    src: Operand::Imm(src),
                },
                len,
            )
        }
        0xC2 => (Insn::Ret, 3),
        0xC3 => (Insn::Ret, 1),
        0xC6 | 0xC7 => {
            let (n, rm, len) = modrm(tail).ok_or_else(fail)?;
            if n != 0 {
                return Err(fail());
            }
            let (src, len) = if op == 0xC7 {
                (imm32(1 + len)?, len + 5)
            } else {
                (imm8(1 + len)?, len + 2)
            };
            (
                Insn::Mov {
                    dst: rm,
                    src: Operand::Imm(src),
                    byte: op == 0xC6,
                },
                len,
            )
        }
        0xE8 => (Insn::Call(rel(5, imm32(1)?)), 5),
        0xE9 => (
            Insn::Jump {
                target: rel(5, imm32(1)?),
                conditional: false,
            },
            5,
        ),
        0xEB => (
            Insn::Jump {
                target: rel(2, imm8(1)?),
                conditional: false,
            },
            2,
        ),
        0xF7 => {
            let (n, _, len) = modrm(tail).ok_or_else(fail)?;
            if n != 5 && n != 7 {
                return Err(fail());
            }
            (Insn::Clobber { eax: true }, 1 + len)
        }
        _ => return Err(fail()),
    })
}

/// A loop: its first instruction's address, its backward jump's, and what its body writes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Loop {
    head: u32,
    end: u32,
    regs: Vec<u8>,
    locals: Vec<i32>,
}

/// The register or frame local an instruction writes, if any; `cdq`, `imul`, `idiv` and calls
/// write several (every register a call clobbers).
fn writes(insn: Insn) -> (Vec<u8>, Option<i32>) {
    let local = |o: Operand| match o {
        Operand::Mem(Mem {
            base: Some(EBP),
            index: None,
            disp,
        }) => Some(disp),
        _ => None,
    };
    let reg = |o: Operand| match o {
        Operand::Reg(r) => vec![r],
        _ => Vec::new(),
    };
    match insn {
        Insn::Mov { dst, .. } | Insn::Unknown(dst) => (reg(dst), local(dst)),
        Insn::Alu { op, dst, .. } if !matches!(op, Alu::Cmp | Alu::Test) => (reg(dst), local(dst)),
        Insn::Lea { dst, .. } => (vec![dst], None),
        Insn::Step { reg, .. } | Insn::Pop(reg) => (vec![reg], None),
        Insn::Clobber { eax: false } => (vec![EDX], None),
        Insn::Clobber { eax: true } => (vec![EAX, EDX], None),
        Insn::Call(_) => (vec![EAX, ECX, EDX], None),
        _ => (Vec::new(), None),
    }
}

/// The loops of the function `code` at `va`: decoded in address order, each backward jump closes
/// one from its target.
fn loops(code: &[u8], va: u32) -> Result<Vec<Loop>, FormatError> {
    let mut insns = Vec::new();
    let mut at = 0usize;
    while at < code.len() {
        let here = va.wrapping_add(at as u32);
        let (insn, len) = decode(&code[at..], here)?;
        insns.push((here, insn));
        at += len;
    }
    let mut out = Vec::new();
    for &(end, insn) in &insns {
        if let Insn::Jump { target: head, .. } = insn
            && head < end
        {
            let (mut regs, mut locals) = (Vec::new(), Vec::new());
            for &(_, body) in insns.iter().filter(|(a, _)| (head..=end).contains(a)) {
                let (r, l) = writes(body);
                regs.extend(r);
                locals.extend(l);
            }
            out.push(Loop {
                head,
                end,
                regs,
                locals,
            });
        }
    }
    Ok(out)
}

/// What a register, local or field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Val {
    Const(i32),
    /// The object started by the `n`-th allocation.
    Obj(usize),
    /// A loop's index.
    Index,
    Unknown,
}

/// An object started: the allocation's address and its fields by offset.
#[derive(Debug, Clone, Default)]
struct Object {
    va: u32,
    fields: BTreeMap<i32, Val>,
    appended: bool,
}

/// One function's run: its registers, the values pushed since the last call, its locals
/// (`[ebp - d]`) and arguments (`[ebp + 8 + 4k]`).
#[derive(Debug, Clone)]
struct Frame {
    regs: [Val; 8],
    pushes: Vec<Val>,
    locals: BTreeMap<i32, Val>,
    args: Vec<Val>,
}

impl Frame {
    fn new(this: Val, args: Vec<Val>) -> Self {
        let mut regs = [Val::Unknown; 8];
        regs[usize::from(ECX)] = this;
        Self {
            regs,
            pushes: Vec::new(),
            locals: BTreeMap::new(),
            args,
        }
    }

    fn read(&self, o: Operand) -> Val {
        match o {
            Operand::Reg(r) => self.regs[usize::from(r)],
            Operand::Imm(v) => Val::Const(v),
            Operand::Mem(Mem {
                base: Some(EBP),
                index: None,
                disp,
            }) if disp < 0 => self.locals.get(&disp).copied().unwrap_or(Val::Unknown),
            Operand::Mem(Mem {
                base: Some(EBP),
                index: None,
                disp,
            }) if disp >= 8 && disp % 4 == 0 => usize::try_from((disp - 8) / 4)
                .ok()
                .and_then(|k| self.args.get(k))
                .copied()
                .unwrap_or(Val::Unknown),
            Operand::Mem(_) => Val::Unknown,
        }
    }

    fn set(&mut self, r: u8, v: Val) {
        self.regs[usize::from(r)] = v;
    }
}

/// The two constants an operation combines, if both are.
fn alu(op: Alu, a: Val, b: Val) -> Val {
    match (a, b) {
        (Val::Const(a), Val::Const(b)) => Val::Const(match op {
            Alu::Add => a.wrapping_add(b),
            Alu::Or => a | b,
            Alu::And => a & b,
            Alu::Sub | Alu::Cmp => a.wrapping_sub(b),
            Alu::Xor => a ^ b,
            Alu::Test => a & b,
            Alu::Shl => a.wrapping_shl(b.cast_unsigned()),
            Alu::Shr => (a.cast_unsigned() >> (b & 31)).cast_signed(),
            Alu::Sar => a >> (b & 31),
        }),
        _ => Val::Unknown,
    }
}

/// The run over values.
struct Machine<'i, 'd> {
    image: &'i PeImage<'d>,
    t: &'i RmgGeneratorTables,
    objects: Vec<Object>,
    appended: Vec<usize>,
    depth: usize,
}

impl Machine<'_, '_> {
    /// Runs the function at `va` until its `ret` (before `end`, when given), marking each loop's
    /// writes at its head; returns eax. Every step moves forward, so the run ends.
    fn walk(
        &mut self,
        va: u32,
        mut f: Frame,
        loops: &[Loop],
        end: Option<u32>,
    ) -> Result<Val, FormatError> {
        let mut pc = va;
        let mut entered = vec![false; loops.len()];
        loop {
            for (l, seen) in loops.iter().zip(entered.iter_mut()) {
                if l.head == pc && !*seen {
                    *seen = true;
                    for &r in &l.regs {
                        f.set(r, Val::Index);
                    }
                    for &d in &l.locals {
                        f.locals.insert(d, Val::Index);
                    }
                }
            }
            if end.is_some_and(|end| pc >= end) {
                return Err(unknown(pc));
            }
            let at = self.image.file_offset(pc).ok_or_else(|| unknown(pc))?;
            let code = self.image.data.get(at..).unwrap_or_default();
            let (insn, len) = decode(&code[..code.len().min(16)], pc)?;
            let next = pc.wrapping_add(len as u32);
            match insn {
                Insn::Ret => return Ok(f.regs[usize::from(EAX)]),
                Insn::Jump {
                    target,
                    conditional: false,
                } if target > pc => {
                    pc = target;
                    continue;
                }
                Insn::Call(target) => self.call(target, pc, &mut f)?,
                _ => self.exec(insn, &mut f)?,
            }
            pc = next;
        }
    }

    /// An instruction other than a call or a jump.
    fn exec(&mut self, insn: Insn, f: &mut Frame) -> Result<(), FormatError> {
        match insn {
            Insn::Mov { dst, src, byte } => {
                let v = if byte { Val::Unknown } else { f.read(src) };
                self.write(f, dst, v, byte)?;
            }
            Insn::Lea { dst, mem } => {
                let part = |r: Option<u8>| r.map_or(Val::Const(0), |r| f.regs[usize::from(r)]);
                let index = match mem.index {
                    None => Val::Const(0),
                    Some((r, s)) => alu(
                        Alu::Shl,
                        part(Some(r)),
                        Val::Const(s.trailing_zeros() as i32),
                    ),
                };
                let v = alu(
                    Alu::Add,
                    alu(Alu::Add, part(mem.base), index),
                    Val::Const(mem.disp),
                );
                f.set(dst, v);
            }
            Insn::Alu { op, dst, src } => {
                if matches!(op, Alu::Cmp | Alu::Test) {
                    return Ok(());
                }
                let v = if op == Alu::Xor && dst == src {
                    Val::Const(0)
                } else {
                    alu(op, f.read(dst), f.read(src))
                };
                self.write(f, dst, v, false)?;
            }
            Insn::Step { reg, by } => {
                let v = alu(Alu::Add, f.regs[usize::from(reg)], Val::Const(by));
                f.set(reg, v);
            }
            Insn::Push(o) => {
                let v = f.read(o);
                f.pushes.push(v);
            }
            Insn::Pop(r) => {
                let v = f.pushes.pop().unwrap_or(Val::Unknown);
                f.set(r, v);
            }
            Insn::Unknown(dst) => self.write(f, dst, Val::Unknown, true)?,
            Insn::Clobber { eax } => {
                f.set(EDX, Val::Unknown);
                if eax {
                    f.set(EAX, Val::Unknown);
                }
            }
            // A conditional jump is never taken, a backward one ends its loop.
            Insn::Jump { .. } | Insn::Call(_) | Insn::Ret => {}
        }
        Ok(())
    }

    /// Writes `v` to `dst`: a register, a local, an object's field (dwords only); other memory is
    /// not followed.
    fn write(
        &mut self,
        f: &mut Frame,
        dst: Operand,
        v: Val,
        byte: bool,
    ) -> Result<(), FormatError> {
        match dst {
            Operand::Reg(r) => f.set(r, v),
            Operand::Mem(Mem {
                base: Some(EBP),
                index: None,
                disp,
            }) => {
                f.locals.insert(disp, v);
            }
            Operand::Mem(Mem {
                base: Some(r),
                index: None,
                disp,
            }) if r != ESP => {
                if let Val::Obj(id) = f.regs[usize::from(r)] {
                    if byte {
                        return Err(FormatError::BadMagic("rmg generator's field (a byte)"));
                    }
                    self.objects[id].fields.insert(disp, v);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// A call at `at` of `target`: an allocation, an append, another vector call, or a
    /// constructor run with the pushed arguments (the last pushed first).
    fn call(&mut self, target: u32, at: u32, f: &mut Frame) -> Result<(), FormatError> {
        let t = self.t;
        let mut eax = Val::Unknown;
        if target == t.operator_new_va {
            eax = Val::Obj(self.objects.len());
            self.objects.push(Object {
                va: at,
                ..Object::default()
            });
        } else if t.appends.contains(&target) {
            let last = self.objects.len().checked_sub(1);
            match last.and_then(|id| self.objects.get_mut(id)) {
                Some(o) if !o.appended => o.appended = true,
                _ => return Err(FormatError::BadMagic("rmg generators' append")),
            }
            self.appended.extend(last);
        } else if t.constructors.contains(&target) && self.depth == 0 {
            let args = f.pushes.iter().rev().copied().collect();
            self.depth += 1;
            let result = self.walk(
                target,
                Frame::new(f.regs[usize::from(ECX)], args),
                &[],
                None,
            );
            self.depth -= 1;
            eax = result?;
        } else if !t.others.contains(&target) {
            return Err(FormatError::OutOfRange {
                what: "rmg generators' call",
                value: u64::from(target),
            });
        }
        f.pushes.clear();
        f.set(EAX, eax);
        f.set(ECX, Val::Unknown);
        f.set(EDX, Val::Unknown);
        Ok(())
    }
}

/// An appended object as its kind's record: the shape checked.
fn record(
    o: &Object,
    t: &RmgGeneratorTables,
    loops: &[Loop],
) -> Result<RmgGeneratorRecord, FormatError> {
    let bad = FormatError::BadMagic("rmg object generator's shape");
    let field = |offset: i32| o.fields.get(&offset).copied();
    let constant = |offset: i32| match field(offset) {
        Some(Val::Const(v)) => Ok(v),
        _ => Err(bad.clone()),
    };
    let vtable = constant(0)?.cast_unsigned();
    let kind = t
        .kinds
        .iter()
        .find(|(v, _)| *v == vtable)
        .map(|&(_, k)| k)
        .ok_or_else(|| bad.clone())?;
    let depth = loops
        .iter()
        .filter(|l| (l.head..=l.end).contains(&o.va))
        .count();
    let subtype = if kind.looped_subtype() {
        (field(8) == Some(Val::Index)).then_some(None)
    } else {
        constant(8).ok().map(Some)
    }
    .ok_or_else(|| bad.clone())?;
    let mut extra = [0; 3];
    let mut known = vec![0, 4, 8, 0xC, 0x10];
    if kind.creature() {
        if field(0x14) != Some(Val::Index) || field(0x18) != Some(Val::Unknown) {
            return Err(bad);
        }
        known.extend([0x14, 0x18]);
    }
    for (k, slot) in extra.iter_mut().enumerate().take(kind.extras()) {
        let offset = 0x14 + 4 * k as i32;
        *slot = constant(offset)?;
        known.push(offset);
    }
    if depth != kind.loops() || o.fields.keys().any(|k| !known.contains(k)) {
        return Err(bad);
    }
    Ok(RmgGeneratorRecord {
        kind,
        object_type: constant(4)?,
        subtype,
        value: constant(0xC)?,
        density: constant(0x10)?,
        extra,
    })
}

#[cfg(test)]
mod tests;
