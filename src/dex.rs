//! The names agree with the game constants. The display names can be different.

macro_rules! ids {
    ($module:ident, $kind:ident, $int:ty; $($name:ident = $id:literal,)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        #[repr($int)]
        pub enum $kind { $($name = $id,)+ }

        impl $kind {
            /// These constants use the same order as the game data.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// Use the exact name from the assembly constants.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(Self::$name),)+
                    _ => None,
                }
            }

            pub const fn id(self) -> $int {
                self as $int
            }

            pub const fn from_id(id: $int) -> Option<Self> {
                #[allow(unreachable_patterns, reason = "Move uses every possible u8 value")]
                match id {
                    $($id => Some(Self::$name),)+
                    _ => None,
                }
            }
        }

        pub mod $module {
            pub use super::$kind::*;
        }
    };
}

include!("ids.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn species_preserve_the_gap_at_256() {
        assert_eq!(Species::from_id(256), None);
        assert_eq!(species::MISMAGIUS.id(), 257);
    }

    #[test]
    fn ability_names_match_the_constants() {
        for &a in Ability::ALL {
            assert_eq!(Ability::from_name(&format!("{a:?}")), Some(a));
        }
        assert_eq!(Ability::from_name("UNKNOWN_ABILITY"), None);
    }

    #[test]
    fn every_move_slot_round_trips() {
        for id in 0..=255 {
            assert_eq!(Move::from_id(id).unwrap().id(), id);
        }
    }
}
