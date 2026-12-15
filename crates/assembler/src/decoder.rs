use crate::Context;
use crate::disassembler::Instruction;
use crate::disassembler::decode;

/// A decoder for one context, with a table of all the 16-bit words.
///
/// The compressed instructions don't need the tree: the table has an entry for
/// each of the 2^16 words, and it depends on the context, so it is built when the
/// decoder is created (it takes a few milliseconds).
pub struct Decoder {
    ctx: Context,
    table: Box<[Option<Instruction>]>,
}

impl Decoder {
    pub fn new(ctx: Context) -> Self {
        let table = (0..1_u32 << 16)
            .map(|word| {
                if word & 0b11 == 0b11 {
                    None
                } else {
                    decode(word, &ctx)
                }
            })
            .collect();

        Self { ctx, table }
    }

    pub fn context(&self) -> &Context {
        &self.ctx
    }

    /// The same as `decode` with the context of the decoder.
    pub fn decode(&self, word: u32) -> Option<Instruction> {
        if word & 0b11 != 0b11 {
            self.table[(word & 0xffff) as usize].clone()
        } else {
            decode(word, &self.ctx)
        }
    }
}
