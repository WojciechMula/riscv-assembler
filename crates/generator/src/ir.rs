//! The intermediate model of the assembler: what the instructions look like and
//! how they are encoded, as plain data. Both the Rust code and the HTML page
//! are generated from it.

use crate::generator::csr::CsrList;
use crate::generator::extensions::Extensions;
use crate::model::BitVector;
use serde::Serialize;

/// The whole assembler.
#[derive(Serialize)]
pub struct Assembler {
    pub enums: Vec<Enum>,
    pub structs: Vec<Struct>,
    /// In the order of the first use
    pub encoders: Vec<Encoder>,
    /// Sorted by name
    pub mnemonics: Vec<Mnemonic>,
    pub(crate) csrs: CsrList,
    pub(crate) extensions: Extensions,
    /// Ratified RISC-V profiles
    pub profiles: Vec<Profile>,
    /// The version of https://github.com/riscv/sail-riscv/ the model comes from
    pub sail: Version,
    /// Descriptions of the extensions, for those which have one
    pub extension_docs: Vec<ExtensionDoc>,
    /// The version of riscv-unified-db the profiles and descriptions come from
    pub udb: Version,
    /// Descriptions of the instructions, for those which have one
    pub instruction_docs: Vec<InstructionDoc>,
    /// Not shown on the page
    #[serde(skip)]
    pub decoder: Decoder,
}

/// What riscv-unified-db says about an instruction.
#[derive(Debug, Clone, Serialize)]
pub struct InstructionDoc {
    /// The name of the mnemonic
    pub name: String,
    pub long_name: String,
    /// Empty if there is none
    pub description: Vec<Block>,
}

/// A part of a description.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Block {
    Paragraph(Vec<Inline>),
    /// A bullet list
    List(Vec<Vec<Inline>>),
    /// A remark, e.g. with the label `Note`
    Note {
        label: String,
        body: Vec<Block>,
    },
    /// Kept as written, e.g. a table
    Preformatted(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Inline {
    Text(String),
    Code(String),
    Italic(String),
    Bold(String),
}

/// What riscv-unified-db says about an extension.
#[derive(Debug, Clone, Serialize)]
pub struct ExtensionDoc {
    /// E.g. `Ext_Zba`
    pub label: String,
    pub long_name: String,
    /// The definition, relative to `spec/std/isa` of the repository
    pub file: String,
    /// The documents and repositories of the specification
    pub links: Vec<String>,
}

/// A commit of a git repository.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Version {
    /// The address of the repository
    pub url: String,
    pub hash: String,
    /// The date of the commit, `YYYY-MM-DD`
    pub date: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Profile {
    pub name: String,
    /// 32 or 64
    pub xlen: u32,
    /// The mandatory extensions and the ones they require, e.g. `Ext_Zba`
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Enum {
    pub name: String,
    /// The function which gives the bits of a label, if there is one
    pub encoder: Option<String>,
    pub items: Vec<(String, BitVector)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Struct {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Ty {
    Bits(usize),
    Bool,
    Int,
    /// An enumeration, a structure or a type like `regidx`
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Constant {
    Bits(BitVector),
    Bool(bool),
    Int(i64),
    Label {
        typename: String,
        label: String,
    },
    Struct {
        typename: String,
        fields: Vec<(String, Constant)>,
    },
    /// A register such as `x0` or `sp`
    Name(String),
}

/// A value passed to an encoder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Arg {
    /// An operand or a constant of the variant
    Var(String),
    Constant(Constant),
    /// A number cut to the width of the parameter
    Truncated(BitVector),
    Csr {
        name: String,
        code: u16,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum OperandKind {
    Signed {
        width: usize,
    },
    Unsigned {
        width: usize,
    },
    /// May be omitted, then it is zero
    OptionalSigned {
        width: usize,
    },
    SignedOrUnsigned {
        width: usize,
    },
    /// A CSR given by its name or number
    Csr,
    /// An offset or a label
    Label {
        width: usize,
    },
    /// -15..16, for pseudoinstructions which encode the value minus 1
    Imm5Plus1,
    /// Read by a hand-written parser, such as `reg_name`
    Named {
        parser: String,
    },
}

/// A fragment of a value, starting at the bit `lo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Piece {
    /// The bits must have this value
    Constant { lo: usize, bits: BitVector },
    Variable {
        lo: usize,
        width: usize,
        name: String,
    },
}

/// How a parsed value is divided into the bound variables. The pieces are
/// listed from the least significant one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Split {
    /// Constant bits are checked, e.g. an offset must be a multiple of 4
    Bits(Vec<Piece>),
    /// Names and widths of the fields of a packed tuple
    Fields(Vec<(String, usize)>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Step {
    /// `,` surrounded by optional spaces
    Comma,
    Whitespace,
    Literal(String),
    /// A number equal to zero, however it is written
    Zero,
    /// `sp` or `x2`
    StackPointer,
    Operand {
        /// `tmp` for a value which is only split
        binding: String,
        /// The type, if the parsed value itself is bound
        typ: Option<Ty>,
        kind: OperandKind,
        split: Option<Split>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Rhs {
    Constant(Constant),
    Int(i64),
    /// XLEN / 8 multiplied by the factor
    XlenBytes(u32),
}

/// A boolean expression over the operands and the context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Expr {
    /// At least one of the extensions is enabled
    AnyEnabled(Vec<String>),
    /// The hart supports the extension
    Supported(String),
    /// The context is 32-bit or 64-bit
    Mode(u32),
    Compare {
        variable: String,
        /// Compare the number kept in a bit vector
        unsigned: bool,
        op: Op,
        rhs: Rhs,
    },
    BitTest {
        variable: String,
        bit: i64,
        value: u64,
        /// The variable is a register, not a vector of bits
        register: bool,
    },
    /// A boolean argument
    Flag(String),
    Never,
    Not(Box<Expr>),
    All(Vec<Expr>),
    Any(Vec<Expr>),
}

impl Expr {
    pub fn uses_context(&self) -> bool {
        match self {
            Expr::AnyEnabled(_) | Expr::Supported(_) | Expr::Mode(_) => true,
            Expr::Compare { rhs, .. } => matches!(rhs, Rhs::XlenBytes(_)),
            Expr::BitTest { .. } | Expr::Flag(_) | Expr::Never => false,
            Expr::Not(inner) => inner.uses_context(),
            Expr::All(parts) | Expr::Any(parts) => parts.iter().any(Expr::uses_context),
        }
    }
}

/// A condition which has to be met, with the error reported otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Guard {
    pub expr: Expr,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Source {
    Constant(BitVector),
    /// The result of an encoding function, such as `encdec_reg(rd)`
    Function {
        function: String,
        args: Vec<String>,
    },
    /// All bits of a variable
    Variable(String),
    /// Bits of a variable starting at `from`
    Slice {
        variable: String,
        from: usize,
    },
    /// A variable which is already a number
    Raw(String),
}

/// A field of an instruction word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Field {
    pub lo: usize,
    pub width: usize,
    pub source: Source,
}

/// Fields listed from the least significant one.
pub type Word = Vec<Field>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Selector {
    pub param: String,
    /// Match the number kept in a bit vector
    pub unsigned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Case {
    /// One per selector, `None` matches anything
    pub patterns: Vec<Option<Constant>>,
    pub guards: Vec<Guard>,
    pub word: Word,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Body {
    Single {
        guards: Vec<Guard>,
        word: Word,
    },
    /// The word depends on values of some parameters
    Switch {
        selectors: Vec<Selector>,
        cases: Vec<Case>,
        /// Patterns repeat, the cases have to be checked one by one
        ladder: bool,
        /// Some values of the selectors are not covered
        fallback: bool,
    },
    /// An operand is the whole word, as in the illegal instruction
    Verbatim {
        guards: Vec<Guard>,
        variable: String,
        width: usize,
    },
    /// The first case whose condition is met
    FirstMet {
        cases: Vec<ConditionalCase>,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConditionalCase {
    /// Selects the case
    pub when: Guard,
    /// Checked for the selected case
    pub guards: Vec<Guard>,
    pub word: Word,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Encoder {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    /// Parameters divided into pieces before the word is assembled
    pub splits: Vec<(String, Vec<Piece>)>,
    pub body: Body,
}

impl Encoder {
    pub fn needs_context(&self) -> bool {
        let any = |guards: &[Guard]| guards.iter().any(|g| g.expr.uses_context());

        match &self.body {
            Body::Single { guards, .. } | Body::Verbatim { guards, .. } => any(guards),
            Body::Switch { cases, .. } => cases.iter().any(|case| any(&case.guards)),
            Body::FirstMet { .. } => true,
        }
    }
}

/// One syntax of a mnemonic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Variant {
    /// Name of the Sail constructor
    pub constructor: String,
    pub constants: Vec<(String, Constant)>,
    pub steps: Vec<Step>,
    pub guards: Vec<Guard>,
    pub encoder: String,
    pub args: Vec<Arg>,
    /// What has to be true to assemble it, in words; all items are required
    pub requirements: Vec<String>,
    /// The modes, 32 or 64, in which the requirements can be met
    pub modes: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mnemonic {
    pub name: String,
    /// The only extension the instruction depends on, such as `Ext_Zba`
    pub extension: Option<String>,
    /// Tried in this order
    pub variants: Vec<Variant>,
}

/// The decoder: how to recognise an instruction in a word and how to build its
/// operands. It is the inverse of the encoders, derived from the same Sail
/// mappings, `encdec` and `encdec_compressed`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Decoder {
    /// Variants of `union instruction`, without `ILLEGAL` and `C_ILLEGAL`
    pub constructors: Vec<DecoderConstructor>,
    /// Functions which turn bits into values, such as `encdec_iop`
    pub converters: Vec<Converter>,
    /// 16-bit instructions; the first matching rule wins
    pub rules16: Vec<DecoderRule>,
    /// 32-bit instructions; the first matching rule wins
    pub rules32: Vec<DecoderRule>,
    /// The rules of 16 bits arranged for a quick look-up
    pub tree16: Node,
    /// The rules of 32 bits arranged for a quick look-up
    pub tree32: Node,
}

/// A decision tree over the bits of the word. It gives the same result as trying
/// the rules in order, but tests the bits which the rules fix once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Node {
    /// Rules to try in order, the first which matches wins
    Leaf {
        /// The bits already known to match
        tested: u32,
        rules: Vec<DecoderRule>,
    },
    Switch {
        mask: u32,
        /// The values of `word & mask`, each with the rules which can match it
        arms: Vec<(u32, Node)>,
        /// The other values
        otherwise: Box<Node>,
    },
}

impl Default for Node {
    fn default() -> Self {
        Node::Leaf {
            tested: 0,
            rules: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecoderConstructor {
    /// The name of the variant, as in Sail
    pub name: String,
    /// Empty for a variant without fields
    pub fields: Vec<(String, Ty)>,
    /// The names of the fields of Sail which are packed into the first field, if
    /// there are any; they are the arguments of the encoder
    pub packed: Vec<String>,
}

/// A function from bits to a value. It fails for the bit patterns which are not
/// in its table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Converter {
    pub name: String,
    pub width: usize,
    /// The type of the result
    pub result: Ty,
    /// `None` for the registers: the value is the number
    pub table: Option<Vec<(BitVector, Constant)>>,
}

/// A part of a variable, taken from the word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slice {
    /// The least significant bit in the word
    pub word_lo: usize,
    pub width: usize,
    /// The least significant bit in the variable
    pub var_lo: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum BindingSource {
    /// A bit vector assembled from the slices, which cover it without gaps
    Bits { width: usize, slices: Vec<Slice> },
    /// The result of a converter; the rule does not match if it fails
    Convert {
        function: String,
        word_lo: usize,
        width: usize,
    },
    /// A value chosen by the bits of the rule, see `tree::expand`
    Constant(Constant),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Binding {
    pub name: String,
    pub source: BindingSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ConcatPart {
    Variable(String),
    Constant(BitVector),
}

/// A value of a field of the instruction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Operand {
    Variable(String),
    Constant(Constant),
    /// Bits of variables and constants, the most significant first, e.g.
    /// `imm @ 0b0`
    Concat(Vec<ConcatPart>),
    /// A variable of one bit, as `true` if it is set
    Flag(String),
    /// A structure with the bits of a concatenation in its only field
    Wrapped {
        typename: String,
        parts: Vec<ConcatPart>,
    },
}

/// A clause of `encdec` or `encdec_compressed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecoderRule {
    pub constructor: String,
    /// The bits of the word which are fixed
    pub mask: u32,
    /// The values of the fixed bits
    pub value: u32,
    pub bindings: Vec<Binding>,
    /// All have to be met
    pub guards: Vec<Guard>,
    /// One for each field of the constructor
    pub operands: Vec<Operand>,
}
