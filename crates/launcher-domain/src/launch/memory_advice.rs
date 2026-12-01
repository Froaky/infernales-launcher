//! Memory advice: what to suggest for a computer and the most it makes sense to give the game.
//!
//! The rules are pure: the total memory of the computer is read outside the domain and handed
//! in. When it is unknown the advice falls back to the fixed defaults, so a failed reading
//! never blocks the player.

use super::{Memory, MemoryError};

/// Memory is suggested and limited in steps of this size, so the numbers look like what a
/// player would type.
const STEP_MB: u32 = 256;
/// The game gets at most this share of the computer's memory (three quarters): the system and
/// the launcher need the rest.
const HIGHEST_SHARE: (u32, u32) = (3, 4);
/// The suggestion is half of the memory, but never less than this while the computer allows it.
const SUGGESTION_FLOOR_MB: u32 = 2048;
/// Few players gain from a bigger suggestion: more memory makes garbage collection pauses
/// longer without making the game faster.
const SUGGESTION_CEILING_MB: u32 = 8192;

/// The memory suggested for a computer with `total_mb`: half of it, between 2 GB and 8 GB, but
/// never more than half of the computer's memory and never less than the lowest maximum.
///
/// # Examples
///
/// ```
/// use launcher_domain::launch::recommended_memory_mb;
///
/// assert_eq!(recommended_memory_mb(16_384), 8192);
/// assert_eq!(recommended_memory_mb(8192), 4096);
/// assert_eq!(recommended_memory_mb(2048), 1024);
/// ```
#[must_use]
pub fn recommended_memory_mb(total_mb: u32) -> u32 {
    let half = total_mb / 2;
    let wanted = half.clamp(SUGGESTION_FLOOR_MB, SUGGESTION_CEILING_MB);
    round_down_to_step(wanted.min(half)).max(Memory::LOWEST_MAXIMUM_MB)
}

/// The most that makes sense to give the game on a computer with `total_mb`: three quarters of
/// it, inside the fixed range of [`Memory`].
///
/// # Examples
///
/// ```
/// use launcher_domain::launch::highest_memory_mb;
///
/// assert_eq!(highest_memory_mb(16_384), 12_288);
/// assert_eq!(highest_memory_mb(256), 512);
/// ```
#[must_use]
pub fn highest_memory_mb(total_mb: u32) -> u32 {
    let (numerator, denominator) = HIGHEST_SHARE;
    let share = u64::from(total_mb) * u64::from(numerator) / u64::from(denominator);
    let share = u32::try_from(share).unwrap_or(u32::MAX);
    round_down_to_step(share).clamp(Memory::LOWEST_MAXIMUM_MB, Memory::HIGHEST_MAXIMUM_MB)
}

fn round_down_to_step(megabytes: u32) -> u32 {
    megabytes / STEP_MB * STEP_MB
}

/// What the computer allows for the game's memory.
///
/// # Examples
///
/// ```
/// use launcher_domain::launch::MemoryAdvice;
///
/// let advice = MemoryAdvice::for_total(Some(8192));
/// assert_eq!((advice.recommended_mb(), advice.highest_mb()), (4096, 6144));
/// assert_eq!(advice.choose(None).unwrap().maximum_mb(), 4096);
/// assert!(advice.choose(Some(8192)).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryAdvice {
    total: Option<u32>,
    recommended: u32,
    highest: u32,
}

impl MemoryAdvice {
    /// The advice for a computer with `total_mb` of memory, or the fixed defaults when the
    /// total is unknown.
    #[must_use]
    pub fn for_total(total_mb: Option<u32>) -> Self {
        match total_mb {
            Some(total) => Self {
                total: total_mb,
                recommended: recommended_memory_mb(total),
                highest: highest_memory_mb(total),
            },
            None => Self {
                total: None,
                recommended: Memory::DEFAULT_MAXIMUM_MB,
                highest: Memory::HIGHEST_MAXIMUM_MB,
            },
        }
    }

    /// The memory of the computer, in megabytes, when it is known.
    #[must_use]
    pub const fn total_mb(&self) -> Option<u32> {
        self.total
    }

    /// The suggested maximum.
    #[must_use]
    pub const fn recommended_mb(&self) -> u32 {
        self.recommended
    }

    /// The highest maximum accepted.
    #[must_use]
    pub const fn highest_mb(&self) -> u32 {
        self.highest
    }

    /// The memory for `wanted_mb`, or the suggested one when the player chose nothing.
    ///
    /// # Errors
    /// Returns [`MemoryAdviceError`] when the value is outside the fixed range or above what
    /// the computer allows.
    pub fn choose(&self, wanted_mb: Option<u32>) -> Result<Memory, MemoryAdviceError> {
        let memory =
            Memory::with_maximum(wanted_mb.unwrap_or(self.recommended)).map_err(|error| {
                MemoryAdviceError::OutOfRange {
                    error,
                    highest_mb: self.highest,
                }
            })?;
        self.accept(memory)
    }

    /// `memory` itself when the computer allows it.
    ///
    /// # Errors
    /// Returns [`MemoryAdviceError::AboveComputer`] when it is above [`Self::highest_mb`].
    pub fn accept(&self, memory: Memory) -> Result<Memory, MemoryAdviceError> {
        if memory.maximum_mb() > self.highest {
            return Err(MemoryAdviceError::AboveComputer {
                highest_mb: self.highest,
            });
        }
        Ok(memory)
    }
}

/// Why a memory value is not accepted for this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MemoryAdviceError {
    /// Outside the fixed range of [`Memory`]. The range that matters to the player is the one
    /// this computer allows, so it carries the highest accepted maximum.
    #[error("{error}")]
    OutOfRange {
        /// The value that was refused.
        error: MemoryError,
        /// The highest maximum this computer accepts: the top of the range to tell the player.
        highest_mb: u32,
    },
    /// More than the computer can reasonably give the game.
    #[error("the computer cannot give the game more than {highest_mb} MB")]
    AboveComputer {
        /// The highest accepted maximum.
        highest_mb: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_half_of_the_memory_between_two_and_eight_gigabytes() {
        assert_eq!(recommended_memory_mb(4096), 2048);
        assert_eq!(recommended_memory_mb(8192), 4096);
        assert_eq!(recommended_memory_mb(12_288), 6144);
        assert_eq!(recommended_memory_mb(16_384), 8192);
        assert_eq!(recommended_memory_mb(65_536), 8192);
    }

    #[test]
    fn never_suggests_more_than_half_of_a_small_computer() {
        assert_eq!(recommended_memory_mb(3072), 1536);
        assert_eq!(recommended_memory_mb(2048), 1024);
        assert_eq!(recommended_memory_mb(1024), 512);
    }

    #[test]
    fn never_suggests_less_than_the_lowest_maximum() {
        assert_eq!(recommended_memory_mb(512), Memory::LOWEST_MAXIMUM_MB);
        assert_eq!(recommended_memory_mb(0), Memory::LOWEST_MAXIMUM_MB);
    }

    #[test]
    fn suggests_whole_steps() {
        assert_eq!(recommended_memory_mb(5000), 2304);
    }

    #[test]
    fn limits_the_game_to_three_quarters_of_the_memory() {
        assert_eq!(highest_memory_mb(8192), 6144);
        assert_eq!(highest_memory_mb(16_384), 12_288);
        assert_eq!(highest_memory_mb(32_768), 24_576);
    }

    #[test]
    fn keeps_the_highest_inside_the_fixed_range() {
        assert_eq!(highest_memory_mb(0), Memory::LOWEST_MAXIMUM_MB);
        assert_eq!(highest_memory_mb(512), Memory::LOWEST_MAXIMUM_MB);
        assert_eq!(highest_memory_mb(u32::MAX), Memory::HIGHEST_MAXIMUM_MB);
    }

    #[test]
    fn the_suggestion_is_never_above_the_highest() {
        for total in (0..=131_072).step_by(97) {
            assert!(
                recommended_memory_mb(total) <= highest_memory_mb(total),
                "{total}"
            );
        }
    }

    #[test]
    fn falls_back_to_the_fixed_defaults_when_the_memory_is_unknown() {
        let advice = MemoryAdvice::for_total(None);

        assert_eq!(advice.total_mb(), None);
        assert_eq!(advice.recommended_mb(), Memory::DEFAULT_MAXIMUM_MB);
        assert_eq!(advice.highest_mb(), Memory::HIGHEST_MAXIMUM_MB);
    }

    #[test]
    fn chooses_the_suggestion_when_the_player_chose_nothing() {
        let advice = MemoryAdvice::for_total(Some(16_384));

        assert_eq!(advice.choose(None).unwrap().maximum_mb(), 8192);
    }

    #[test]
    fn accepts_the_highest_and_refuses_one_step_above_it() {
        let advice = MemoryAdvice::for_total(Some(8192));

        assert_eq!(advice.choose(Some(6144)).unwrap().maximum_mb(), 6144);
        assert_eq!(
            advice.choose(Some(6145)),
            Err(MemoryAdviceError::AboveComputer { highest_mb: 6144 })
        );
    }

    #[test]
    fn refuses_a_value_outside_the_fixed_range_first() {
        let advice = MemoryAdvice::for_total(Some(8192));

        assert_eq!(
            advice.choose(Some(100)),
            Err(MemoryAdviceError::OutOfRange {
                error: MemoryError { maximum_mb: 100 },
                highest_mb: 6144,
            })
        );
    }
}
