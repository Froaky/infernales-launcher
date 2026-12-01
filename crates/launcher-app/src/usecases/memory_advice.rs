//! Use case: what memory the computer allows the game.

use launcher_domain::launch::MemoryAdvice;

use crate::ports::SystemMemory;

/// Reads the memory of the computer and turns it into advice.
pub struct GetMemoryAdvice<M> {
    memory: M,
}

impl<M: SystemMemory> GetMemoryAdvice<M> {
    /// The use case over `memory`.
    #[must_use]
    pub fn new(memory: M) -> Self {
        Self { memory }
    }

    /// The advice for this computer: the suggested maximum and the highest one accepted, or the
    /// fixed defaults when its memory cannot be read.
    #[must_use]
    pub fn execute(&self) -> MemoryAdvice {
        MemoryAdvice::for_total(self.memory.total_mb())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FixedSystemMemory;

    #[test]
    fn advises_from_the_memory_of_the_computer() {
        let advice = GetMemoryAdvice::new(FixedSystemMemory::of(16_384)).execute();

        assert_eq!(advice.total_mb(), Some(16_384));
        assert_eq!(advice.recommended_mb(), 8192);
        assert_eq!(advice.highest_mb(), 12_288);
    }

    #[test]
    fn advises_the_fixed_defaults_when_the_memory_cannot_be_read() {
        let advice = GetMemoryAdvice::new(FixedSystemMemory::unknown()).execute();

        assert_eq!(advice, MemoryAdvice::for_total(None));
    }
}
