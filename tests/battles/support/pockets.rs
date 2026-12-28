// Supply the action and one pocket. Each case starts a separate battle.
macro_rules! pocket_cases {
    ($name:ident, $check:ident($method:expr), $item:ident, $filler:ident, $capacity:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn uses_the_last_free_slot() -> Result<()> {
                $check($method, $item, $filler, $capacity - 1, 0, true)
            }

            #[test]
            fn a_full_pocket_rejects_a_new_item() -> Result<()> {
                $check($method, $item, $filler, $capacity, 0, false)
            }

            #[test]
            fn a_full_pocket_accepts_the_last_unit_of_a_stack() -> Result<()> {
                $check($method, $item, $filler, $capacity - 1, 98, true)
            }

            #[test]
            fn a_full_pocket_rejects_a_second_stack() -> Result<()> {
                $check($method, $item, $filler, $capacity - 1, 99, false)
            }

            #[test]
            fn a_free_slot_accepts_a_second_stack() -> Result<()> {
                $check($method, $item, $filler, $capacity - 2, 99, true)
            }
        }
    };
}

pub(crate) use pocket_cases;
