use crate::assembler::Extension;
use crate::assembler::Extensions;
use crate::assembler::is_extension_supported;

#[derive(Debug, Clone)]
pub struct Context {
    pub xlen: Xlen,
    pub extensions: Extensions,
}

#[derive(Debug, Clone)]
pub enum Xlen {
    Xlen32,
    Xlen64,
}

impl Context {
    /// All extensions which are possible in the 32-bit mode.
    pub fn xlen32() -> Self {
        Self::new(Xlen::Xlen32)
    }

    /// All extensions which are possible in the 64-bit mode.
    pub fn xlen64() -> Self {
        Self::new(Xlen::Xlen64)
    }

    fn new(xlen: Xlen) -> Self {
        let mut ctx = Self {
            xlen,
            extensions: Extensions::all(),
        };

        for (ext, _) in ctx.inconsistent_extensions() {
            ctx.extensions.set(ext, false);
        }

        ctx
    }

    /// Returns extensions which are set but whose requirements are not met,
    /// e.g. `D` without `F`, with the description of the requirements.
    /// The assembler treats them as not supported.
    pub fn inconsistent_extensions(&self) -> Vec<(Extension, String)> {
        Extension::ALL
            .into_iter()
            .filter(|ext| self.extensions.has(*ext) && !is_extension_supported(self, *ext))
            .map(|ext| (ext, format!("{ext:?} requires {}", ext.requirements())))
            .collect()
    }

    /// The width of a register in bytes
    pub const fn xlen_bytes(&self) -> u8 {
        match self.xlen {
            Xlen::Xlen32 => 4,
            Xlen::Xlen64 => 8,
        }
    }

    pub const fn is_32bit(&self) -> bool {
        matches!(&self.xlen, Xlen::Xlen32)
    }

    pub const fn is_64bit(&self) -> bool {
        matches!(&self.xlen, Xlen::Xlen64)
    }
}
