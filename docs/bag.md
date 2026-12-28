# Bag item tests

The table has 85 entries from the [game constants](../src/ids.rs).
The list includes items with a Use command in the battle Bag.
See [the Bag rules](mechanics.md#bag-items) for the selection limits.

Select a name to open the tests and controls.
Each row gives the number of tests in the specified module.
A test can include more than one battle.
The table does not measure all possible interactions.

Use `cargo battle bag::potion::` to check one module.
Use `cargo battle bag::` for the 243 usual tests.
Use `cargo regressions bag::` for the 12 [separate tests](regressions.md).
Use `cargo coverage --write` to update this table.

| Game constant | Usual tests | Separate tests |
| --- | ---: | ---: |
| [`ANTIDOTE`](../tests/battles/bag/antidote.rs) | 3 | 0 |
| [`APICOT_BERRY`](../tests/battles/bag/apicot_berry.rs) | 2 | 0 |
| [`ASPEAR_BERRY`](../tests/battles/bag/aspear_berry.rs) | 2 | 0 |
| [`AWAKENING`](../tests/battles/bag/awakening.rs) | 2 | 0 |
| [`BERRY_JUICE`](../tests/battles/bag/berry_juice.rs) | 2 | 0 |
| [`BURN_HEAL`](../tests/battles/bag/burn_heal.rs) | 2 | 0 |
| [`CHERISH_BALL`](../tests/battles/bag/cherish_ball.rs) | 3 | 0 |
| [`CHERI_BERRY`](../tests/battles/bag/cheri_berry.rs) | 2 | 0 |
| [`CHESTO_BERRY`](../tests/battles/bag/chesto_berry.rs) | 2 | 0 |
| [`CUSTAP_BERRY`](../tests/battles/bag/custap_berry.rs) | 2 | 0 |
| [`DIRE_HIT`](../tests/battles/bag/dire_hit.rs) | 2 | 0 |
| [`DIVE_BALL`](../tests/battles/bag/dive_ball.rs) | 3 | 0 |
| [`DREAM_BALL`](../tests/battles/bag/dream_ball.rs) | 4 | 0 |
| [`DUSK_BALL`](../tests/battles/bag/dusk_ball.rs) | 3 | 2 |
| [`ELIXIR`](../tests/battles/bag/elixir.rs) | 3 | 0 |
| [`ENERGYPOWDER`](../tests/battles/bag/energypowder.rs) | 3 | 0 |
| [`ENERGY_ROOT`](../tests/battles/bag/energy_root.rs) | 3 | 0 |
| [`ENIGMA_BERRY`](../tests/battles/bag/enigma_berry.rs) | 2 | 0 |
| [`ETHER`](../tests/battles/bag/ether.rs) | 3 | 0 |
| [`FAST_BALL`](../tests/battles/bag/fast_ball.rs) | 3 | 0 |
| [`FIGY_BERRY`](../tests/battles/bag/figy_berry.rs) | 2 | 0 |
| [`FRESH_WATER`](../tests/battles/bag/fresh_water.rs) | 2 | 0 |
| [`FRIEND_BALL`](../tests/battles/bag/friend_ball.rs) | 3 | 0 |
| [`FULL_HEAL`](../tests/battles/bag/full_heal.rs) | 8 | 0 |
| [`FULL_RESTORE`](../tests/battles/bag/full_restore.rs) | 3 | 0 |
| [`GANLON_BERRY`](../tests/battles/bag/ganlon_berry.rs) | 2 | 0 |
| [`GREAT_BALL`](../tests/battles/bag/great_ball.rs) | 3 | 0 |
| [`GUARD_SPEC`](../tests/battles/bag/guard_spec.rs) | 4 | 0 |
| [`HEAL_BALL`](../tests/battles/bag/heal_ball.rs) | 7 | 0 |
| [`HEAL_POWDER`](../tests/battles/bag/heal_powder.rs) | 8 | 0 |
| [`HEAVY_BALL`](../tests/battles/bag/heavy_ball.rs) | 3 | 0 |
| [`HYPER_POTION`](../tests/battles/bag/hyper_potion.rs) | 2 | 0 |
| [`ICE_HEAL`](../tests/battles/bag/ice_heal.rs) | 2 | 0 |
| [`JABOCA_BERRY`](../tests/battles/bag/jaboca_berry.rs) | 2 | 0 |
| [`KEE_BERRY`](../tests/battles/bag/kee_berry.rs) | 2 | 0 |
| [`LANSAT_BERRY`](../tests/battles/bag/lansat_berry.rs) | 2 | 0 |
| [`LEMONADE`](../tests/battles/bag/lemonade.rs) | 2 | 0 |
| [`LEPPA_BERRY`](../tests/battles/bag/leppa_berry.rs) | 3 | 0 |
| [`LEVEL_BALL`](../tests/battles/bag/level_ball.rs) | 6 | 6 |
| [`LIECHI_BERRY`](../tests/battles/bag/liechi_berry.rs) | 2 | 0 |
| [`LOVE_BALL`](../tests/battles/bag/love_ball.rs) | 3 | 2 |
| [`LUM_BERRY`](../tests/battles/bag/lum_berry.rs) | 7 | 0 |
| [`LURE_BALL`](../tests/battles/bag/lure_ball.rs) | 2 | 1 |
| [`LUXURY_BALL`](../tests/battles/bag/luxury_ball.rs) | 3 | 0 |
| [`MARANGABERRY`](../tests/battles/bag/marangaberry.rs) | 2 | 0 |
| [`MASTER_BALL`](../tests/battles/bag/master_ball.rs) | 2 | 0 |
| [`MAX_ELIXIR`](../tests/battles/bag/max_elixir.rs) | 3 | 0 |
| [`MAX_ETHER`](../tests/battles/bag/max_ether.rs) | 3 | 0 |
| [`MAX_POTION`](../tests/battles/bag/max_potion.rs) | 3 | 0 |
| [`MAX_REVIVE`](../tests/battles/bag/max_revive.rs) | 2 | 0 |
| [`MOOMOO_MILK`](../tests/battles/bag/moomoo_milk.rs) | 2 | 0 |
| [`MOON_BALL`](../tests/battles/bag/moon_ball.rs) | 3 | 0 |
| [`NEST_BALL`](../tests/battles/bag/nest_ball.rs) | 4 | 0 |
| [`NET_BALL`](../tests/battles/bag/net_ball.rs) | 3 | 0 |
| [`ORAN_BERRY`](../tests/battles/bag/oran_berry.rs) | 2 | 0 |
| [`PARALYZEHEAL`](../tests/battles/bag/paralyzeheal.rs) | 2 | 0 |
| [`PECHA_BERRY`](../tests/battles/bag/pecha_berry.rs) | 3 | 0 |
| [`PERSIM_BERRY`](../tests/battles/bag/persim_berry.rs) | 2 | 0 |
| [`PETAYA_BERRY`](../tests/battles/bag/petaya_berry.rs) | 2 | 0 |
| [`PEWTERCRUNCH`](../tests/battles/bag/pewtercrunch.rs) | 7 | 0 |
| [`POKE_BALL`](../tests/battles/bag/poke_ball.rs) | 3 | 0 |
| [`POKE_DOLL`](../tests/battles/bag/poke_doll.rs) | 2 | 0 |
| [`POTION`](../tests/battles/bag/potion.rs) | 4 | 0 |
| [`PREMIER_BALL`](../tests/battles/bag/premier_ball.rs) | 3 | 0 |
| [`QUICK_BALL`](../tests/battles/bag/quick_ball.rs) | 2 | 0 |
| [`RAGECANDYBAR`](../tests/battles/bag/ragecandybar.rs) | 7 | 0 |
| [`RAWST_BERRY`](../tests/battles/bag/rawst_berry.rs) | 2 | 0 |
| [`REPEAT_BALL`](../tests/battles/bag/repeat_ball.rs) | 2 | 0 |
| [`REVIVAL_HERB`](../tests/battles/bag/revival_herb.rs) | 2 | 0 |
| [`REVIVE`](../tests/battles/bag/revive.rs) | 2 | 0 |
| [`ROWAP_BERRY`](../tests/battles/bag/rowap_berry.rs) | 2 | 0 |
| [`SAFARI_BALL`](../tests/battles/bag/safari_ball.rs) | 3 | 0 |
| [`SALAC_BERRY`](../tests/battles/bag/salac_berry.rs) | 2 | 0 |
| [`SITRUS_BERRY`](../tests/battles/bag/sitrus_berry.rs) | 2 | 0 |
| [`SODA_POP`](../tests/battles/bag/soda_pop.rs) | 2 | 0 |
| [`STARF_BERRY`](../tests/battles/bag/starf_berry.rs) | 2 | 0 |
| [`SUPER_POTION`](../tests/battles/bag/super_potion.rs) | 2 | 0 |
| [`TIMER_BALL`](../tests/battles/bag/timer_ball.rs) | 5 | 1 |
| [`ULTRA_BALL`](../tests/battles/bag/ultra_ball.rs) | 3 | 0 |
| [`X_ACCURACY`](../tests/battles/bag/x_accuracy.rs) | 2 | 0 |
| [`X_ATTACK`](../tests/battles/bag/x_attack.rs) | 2 | 0 |
| [`X_DEFEND`](../tests/battles/bag/x_defend.rs) | 2 | 0 |
| [`X_SPEED`](../tests/battles/bag/x_speed.rs) | 2 | 0 |
| [`X_SP_ATK`](../tests/battles/bag/x_sp_atk.rs) | 2 | 0 |
| [`X_SP_DEF`](../tests/battles/bag/x_sp_def.rs) | 2 | 0 |
