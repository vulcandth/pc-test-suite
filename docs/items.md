# Held item tests

The table has 137 entries from the [game constants](../src/ids.rs).
The list includes items with a held effect and Exp. Share.
See [the item rules](mechanics.md#items-and-field-conditions) for the selection limits.

Select a name to open the tests and controls.
Each row gives the number of tests in the specified module.
A test can include more than one battle.
The table does not measure all possible interactions.

Use `cargo battle items::leftovers::` to check one module.
Use `cargo battle items::` for the 504 usual tests.
Use `cargo regressions items::` for the 14 [separate tests](regressions.md).
Use `cargo coverage --write` to update this table.

| Game constant | Usual tests | Separate tests |
| --- | ---: | ---: |
| [`AIR_BALLOON`](../tests/battles/items/air_balloon.rs) | 4 | 0 |
| [`AMULET_COIN`](../tests/battles/items/amulet_coin.rs) | 3 | 0 |
| [`APICOT_BERRY`](../tests/battles/items/apicot_berry.rs) | 4 | 0 |
| [`ARMOR_SUIT`](../tests/battles/items/armor_suit.rs) | 4 | 0 |
| [`ASPEAR_BERRY`](../tests/battles/items/aspear_berry.rs) | 5 | 0 |
| [`ASSAULT_VEST`](../tests/battles/items/assault_vest.rs) | 4 | 0 |
| [`BERRY_JUICE`](../tests/battles/items/berry_juice.rs) | 4 | 0 |
| [`BERSERK_GENE`](../tests/battles/items/berserk_gene.rs) | 5 | 0 |
| [`BIG_ROOT`](../tests/battles/items/big_root.rs) | 3 | 0 |
| [`BINDING_BAND`](../tests/battles/items/binding_band.rs) | 3 | 0 |
| [`BLACKGLASSES`](../tests/battles/items/blackglasses.rs) | 3 | 0 |
| [`BLACK_BELT`](../tests/battles/items/black_belt.rs) | 3 | 0 |
| [`BLACK_SLUDGE`](../tests/battles/items/black_sludge.rs) | 2 | 0 |
| [`BLUESKY_MAIL`](../tests/battles/items/bluesky_mail.rs) | 3 | 0 |
| [`BLUNDRPOLICY`](../tests/battles/items/blundrpolicy.rs) | 5 | 0 |
| [`BRIGHTPOWDER`](../tests/battles/items/brightpowder.rs) | 2 | 0 |
| [`CHARCOAL`](../tests/battles/items/charcoal.rs) | 3 | 0 |
| [`CHERI_BERRY`](../tests/battles/items/cheri_berry.rs) | 5 | 0 |
| [`CHESTO_BERRY`](../tests/battles/items/chesto_berry.rs) | 5 | 0 |
| [`CHOICE_BAND`](../tests/battles/items/choice_band.rs) | 5 | 0 |
| [`CHOICE_SCARF`](../tests/battles/items/choice_scarf.rs) | 5 | 0 |
| [`CHOICE_SPECS`](../tests/battles/items/choice_specs.rs) | 5 | 0 |
| [`CLEANSE_TAG`](../tests/battles/items/cleanse_tag.rs) | 2 | 0 |
| [`CLEAR_AMULET`](../tests/battles/items/clear_amulet.rs) | 2 | 0 |
| [`COVERT_CLOAK`](../tests/battles/items/covert_cloak.rs) | 4 | 0 |
| [`CUSTAP_BERRY`](../tests/battles/items/custap_berry.rs) | 5 | 0 |
| [`DAMP_ROCK`](../tests/battles/items/damp_rock.rs) | 3 | 0 |
| [`DESTINY_KNOT`](../tests/battles/items/destiny_knot.rs) | 4 | 0 |
| [`DRAGON_FANG`](../tests/battles/items/dragon_fang.rs) | 3 | 0 |
| [`EJECT_BUTTON`](../tests/battles/items/eject_button.rs) | 5 | 0 |
| [`EJECT_PACK`](../tests/battles/items/eject_pack.rs) | 5 | 0 |
| [`ENIGMA_BERRY`](../tests/battles/items/enigma_berry.rs) | 4 | 0 |
| [`EON_MAIL`](../tests/battles/items/eon_mail.rs) | 3 | 0 |
| [`EVIOLITE`](../tests/battles/items/eviolite.rs) | 4 | 0 |
| [`EXPERT_BELT`](../tests/battles/items/expert_belt.rs) | 2 | 0 |
| [`EXP_SHARE`](../tests/battles/items/exp_share.rs) | 4 | 0 |
| [`FAIRYFEATHER`](../tests/battles/items/fairyfeather.rs) | 3 | 0 |
| [`FIGY_BERRY`](../tests/battles/items/figy_berry.rs) | 4 | 0 |
| [`FLAME_ORB`](../tests/battles/items/flame_orb.rs) | 2 | 0 |
| [`FLOWER_MAIL`](../tests/battles/items/flower_mail.rs) | 3 | 0 |
| [`FOCUS_BAND`](../tests/battles/items/focus_band.rs) | 3 | 0 |
| [`FOCUS_SASH`](../tests/battles/items/focus_sash.rs) | 4 | 0 |
| [`GANLON_BERRY`](../tests/battles/items/ganlon_berry.rs) | 4 | 0 |
| [`GREPA_BERRY`](../tests/battles/items/grepa_berry.rs) | 2 | 0 |
| [`GRIP_CLAW`](../tests/battles/items/grip_claw.rs) | 3 | 0 |
| [`HARD_STONE`](../tests/battles/items/hard_stone.rs) | 3 | 0 |
| [`HEAT_ROCK`](../tests/battles/items/heat_rock.rs) | 3 | 0 |
| [`HEAVY_BOOTS`](../tests/battles/items/heavy_boots.rs) | 5 | 0 |
| [`HONDEW_BERRY`](../tests/battles/items/hondew_berry.rs) | 2 | 0 |
| [`ICY_ROCK`](../tests/battles/items/icy_rock.rs) | 3 | 0 |
| [`IRON_BALL`](../tests/battles/items/iron_ball.rs) | 5 | 0 |
| [`JABOCA_BERRY`](../tests/battles/items/jaboca_berry.rs) | 4 | 0 |
| [`KEE_BERRY`](../tests/battles/items/kee_berry.rs) | 4 | 0 |
| [`KELPSY_BERRY`](../tests/battles/items/kelpsy_berry.rs) | 2 | 0 |
| [`KINGS_ROCK`](../tests/battles/items/kings_rock.rs) | 3 | 0 |
| [`LAGGING_TAIL`](../tests/battles/items/lagging_tail.rs) | 2 | 0 |
| [`LANSAT_BERRY`](../tests/battles/items/lansat_berry.rs) | 4 | 0 |
| [`LEEK`](../tests/battles/items/leek.rs) | 5 | 0 |
| [`LEFTOVERS`](../tests/battles/items/leftovers.rs) | 4 | 0 |
| [`LEPPA_BERRY`](../tests/battles/items/leppa_berry.rs) | 5 | 0 |
| [`LIECHI_BERRY`](../tests/battles/items/liechi_berry.rs) | 4 | 0 |
| [`LIFE_ORB`](../tests/battles/items/life_orb.rs) | 5 | 0 |
| [`LIGHT_BALL`](../tests/battles/items/light_ball.rs) | 4 | 0 |
| [`LIGHT_CLAY`](../tests/battles/items/light_clay.rs) | 5 | 0 |
| [`LITEBLUEMAIL`](../tests/battles/items/litebluemail.rs) | 3 | 0 |
| [`LOADED_DICE`](../tests/battles/items/loaded_dice.rs) | 4 | 0 |
| [`LOVELY_MAIL`](../tests/battles/items/lovely_mail.rs) | 3 | 0 |
| [`LUCKY_EGG`](../tests/battles/items/lucky_egg.rs) | 2 | 0 |
| [`LUCKY_PUNCH`](../tests/battles/items/lucky_punch.rs) | 4 | 0 |
| [`LUM_BERRY`](../tests/battles/items/lum_berry.rs) | 12 | 0 |
| [`MACHO_BRACE`](../tests/battles/items/macho_brace.rs) | 4 | 2 |
| [`MAGNET`](../tests/battles/items/magnet.rs) | 3 | 0 |
| [`MARANGABERRY`](../tests/battles/items/marangaberry.rs) | 4 | 0 |
| [`MENTAL_HERB`](../tests/battles/items/mental_herb.rs) | 5 | 0 |
| [`METAL_COAT`](../tests/battles/items/metal_coat.rs) | 3 | 0 |
| [`METAL_POWDER`](../tests/battles/items/metal_powder.rs) | 3 | 0 |
| [`METRONOME_I`](../tests/battles/items/metronome_i.rs) | 2 | 0 |
| [`MIRACLE_SEED`](../tests/battles/items/miracle_seed.rs) | 3 | 0 |
| [`MIRAGE_MAIL`](../tests/battles/items/mirage_mail.rs) | 3 | 0 |
| [`MIRROR_HERB`](../tests/battles/items/mirror_herb.rs) | 5 | 0 |
| [`MORPH_MAIL`](../tests/battles/items/morph_mail.rs) | 3 | 0 |
| [`MUSCLE_BAND`](../tests/battles/items/muscle_band.rs) | 2 | 0 |
| [`MUSIC_MAIL`](../tests/battles/items/music_mail.rs) | 3 | 0 |
| [`MYSTIC_WATER`](../tests/battles/items/mystic_water.rs) | 3 | 0 |
| [`NEVERMELTICE`](../tests/battles/items/nevermeltice.rs) | 3 | 0 |
| [`ORAN_BERRY`](../tests/battles/items/oran_berry.rs) | 7 | 0 |
| [`PECHA_BERRY`](../tests/battles/items/pecha_berry.rs) | 6 | 0 |
| [`PERSIM_BERRY`](../tests/battles/items/persim_berry.rs) | 5 | 0 |
| [`PETAYA_BERRY`](../tests/battles/items/petaya_berry.rs) | 4 | 0 |
| [`POISON_BARB`](../tests/battles/items/poison_barb.rs) | 3 | 0 |
| [`POMEG_BERRY`](../tests/battles/items/pomeg_berry.rs) | 2 | 0 |
| [`PORTRAITMAIL`](../tests/battles/items/portraitmail.rs) | 3 | 0 |
| [`POWER_ANKLET`](../tests/battles/items/power_anklet.rs) | 3 | 2 |
| [`POWER_BAND`](../tests/battles/items/power_band.rs) | 3 | 2 |
| [`POWER_BELT`](../tests/battles/items/power_belt.rs) | 3 | 2 |
| [`POWER_BRACER`](../tests/battles/items/power_bracer.rs) | 3 | 2 |
| [`POWER_HERB`](../tests/battles/items/power_herb.rs) | 4 | 0 |
| [`POWER_LENS`](../tests/battles/items/power_lens.rs) | 3 | 2 |
| [`POWER_WEIGHT`](../tests/battles/items/power_weight.rs) | 3 | 2 |
| [`PROTECT_PADS`](../tests/battles/items/protect_pads.rs) | 3 | 0 |
| [`PUNCHINGLOVE`](../tests/battles/items/punchinglove.rs) | 4 | 0 |
| [`QUALOT_BERRY`](../tests/battles/items/qualot_berry.rs) | 2 | 0 |
| [`QUICK_CLAW`](../tests/battles/items/quick_claw.rs) | 3 | 0 |
| [`QUICK_POWDER`](../tests/battles/items/quick_powder.rs) | 4 | 0 |
| [`RAWST_BERRY`](../tests/battles/items/rawst_berry.rs) | 5 | 0 |
| [`RAZOR_CLAW`](../tests/battles/items/razor_claw.rs) | 3 | 0 |
| [`RAZOR_FANG`](../tests/battles/items/razor_fang.rs) | 3 | 0 |
| [`RED_CARD`](../tests/battles/items/red_card.rs) | 5 | 0 |
| [`ROCKY_HELMET`](../tests/battles/items/rocky_helmet.rs) | 3 | 0 |
| [`ROOM_SERVICE`](../tests/battles/items/room_service.rs) | 4 | 0 |
| [`ROWAP_BERRY`](../tests/battles/items/rowap_berry.rs) | 4 | 0 |
| [`SAFE_GOGGLES`](../tests/battles/items/safe_goggles.rs) | 6 | 0 |
| [`SALAC_BERRY`](../tests/battles/items/salac_berry.rs) | 4 | 0 |
| [`SCOPE_LENS`](../tests/battles/items/scope_lens.rs) | 3 | 0 |
| [`SHARP_BEAK`](../tests/battles/items/sharp_beak.rs) | 3 | 0 |
| [`SHED_SHELL`](../tests/battles/items/shed_shell.rs) | 2 | 0 |
| [`SHELL_BELL`](../tests/battles/items/shell_bell.rs) | 3 | 0 |
| [`SILK_SCARF`](../tests/battles/items/silk_scarf.rs) | 3 | 0 |
| [`SILVERPOWDER`](../tests/battles/items/silverpowder.rs) | 3 | 0 |
| [`SITRUS_BERRY`](../tests/battles/items/sitrus_berry.rs) | 6 | 0 |
| [`SMOKE_BALL`](../tests/battles/items/smoke_ball.rs) | 7 | 0 |
| [`SMOOTH_ROCK`](../tests/battles/items/smooth_rock.rs) | 3 | 0 |
| [`SOFT_SAND`](../tests/battles/items/soft_sand.rs) | 3 | 0 |
| [`SOOTHE_BELL`](../tests/battles/items/soothe_bell.rs) | 3 | 0 |
| [`SPELL_TAG`](../tests/battles/items/spell_tag.rs) | 3 | 0 |
| [`STARF_BERRY`](../tests/battles/items/starf_berry.rs) | 4 | 0 |
| [`SURF_MAIL`](../tests/battles/items/surf_mail.rs) | 3 | 0 |
| [`TAMATO_BERRY`](../tests/battles/items/tamato_berry.rs) | 2 | 0 |
| [`THICK_CLUB`](../tests/battles/items/thick_club.rs) | 4 | 0 |
| [`THROAT_SPRAY`](../tests/battles/items/throat_spray.rs) | 5 | 0 |
| [`TOXIC_ORB`](../tests/battles/items/toxic_orb.rs) | 2 | 0 |
| [`TWISTEDSPOON`](../tests/battles/items/twistedspoon.rs) | 3 | 0 |
| [`WEAK_POLICY`](../tests/battles/items/weak_policy.rs) | 6 | 0 |
| [`WHITE_HERB`](../tests/battles/items/white_herb.rs) | 6 | 0 |
| [`WIDE_LENS`](../tests/battles/items/wide_lens.rs) | 4 | 0 |
| [`WISE_GLASSES`](../tests/battles/items/wise_glasses.rs) | 2 | 0 |
| [`ZOOM_LENS`](../tests/battles/items/zoom_lens.rs) | 4 | 0 |
