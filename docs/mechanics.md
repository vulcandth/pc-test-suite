# Battle rules and test coverage

## Source of the expected result

The [source index](sources.md) links each article to the applicable test group.
The [cartridge test results](cartridge-audit.md) give the game, the test number, and the limits of each comparison.
The [additional checks](cartridge-audit.md#checks-of-the-cartridge-results) cover Future Sight, Mold Breaker, Thief, Magic Bounce, Leech Seed, Synchronize, and Life Orb.

Use this order to select the expected result.

1. Check the selected Polished Crystal build and the game options.
   Use the [features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#battle-mechanics), [FAQ](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md), [change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md), and explicit decisions from the maintainers.
   An intentional change in Polished Crystal takes priority over the rule in a retail game.
2. Look for a cartridge test with the same game mechanics and conditions.
   Check [Linathan's Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0) and [published test results on Smogon](https://www.smogon.com/forums/threads/sword-shield-battle-mechanics-research.3655528/page-57).
   Check the game, generation, options, and order of actions in the test.
3. Use the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) as the first general reference.
   Polished Crystal uses rules from more than one generation.
   Check the [turn order](https://wiki.pokemonwiki.com/wiki/ターン) and the article for the move, item, or ability.
4. Check the applicable retail game if the order or the exact calculation is unclear.
   The [Crystal](https://github.com/pret/pokecrystal), [Emerald](https://github.com/pret/pokeemerald), and [Platinum](https://github.com/pret/pokeplatinum) projects show how those games work.
5. Compare the result with [Bulbapedia](https://bulbapedia.bulbagarden.net/), [Smogon](https://www.smogon.com/dex/), [The Cave of Dragonflies](https://www.dragonflycave.com/mechanics/gen-vi-vii-capturing), [Pokémon Database](https://pokemondb.net/), or [Psypoke](https://www.psypokes.com/dex/techdex/035).
   Check [PolishedDex](https://www.polisheddex.app/) for the available species, items, and moves in this game.
6. Use [Pokémon Showdown](https://github.com/smogon/pokemon-showdown/tree/master/sim) or [`@pkmn/sim`](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) to repeat an interaction.
   Count them as one source. They use the same simulator.

Use the game code, emulator output, and issue reports to identify a possible cause.
Keep the expected result independent of the result under test.
If the references disagree, record the difference and the reason for the selected rule.
If the intended rule is unclear, mark it for confirmation in the [regression report](regressions.md).

The [audit of the failed tests](failure-audit.md) gives the article revisions and differences between generations.
The [passing test audit](passing-audit.md) gives the findings for the other battle tests and the test software.
The [catalog audit](catalog-audit.md) lists the abilities, moves and items by module.

The tables below give independent references for specific results.
A reference to a standard game applies only to the specified rule.
The game code gives the addresses, the data formats, and the points at which the emulator stops.

## Moves and turns

The [message tests](../tests/battles/messages.rs) check the names, the results, and the order of the messages.
The [game text](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/text/battle.asm) gives the English words and punctuation.
The test for each message has a fixed expected result.
The test software reads the actual text after the game inserts the names and numbers.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Turn order](../tests/battles/order.rs) | Priority takes precedence over Speed. Trick Room reverses the order at equal priority. Either side can win a Speed tie. | [Priority](https://bulbapedia.bulbagarden.net/wiki/Priority), [Trick Room](https://pokemondb.net/move/trick-room) |
| [Accuracy](../tests/battles/accuracy.rs) | A decrease of one stage changes 100% accuracy to 75%. A miss costs one PP. | [Accuracy](https://bulbapedia.bulbagarden.net/wiki/Stat#Accuracy), [PP](https://bulbapedia.bulbagarden.net/wiki/PP) |
| [Critical hits](../tests/battles/damage/critical.rs) | A critical hit adds 50% damage. It ignores a decrease in Attack, an increase in Defense, and protective screens. It keeps favorable changes. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#battle-mechanics), [Critical hit](https://bulbapedia.bulbagarden.net/wiki/Critical_hit) |
| [Recall](../tests/battles/switches/recall.rs) | A switch removes stat changes and confusion. It resets the count for bad poison. It preserves sleep and the current PP. | [Recall](https://bulbapedia.bulbagarden.net/wiki/Recall), [Poison](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)), [Sleep](https://bulbapedia.bulbagarden.net/wiki/Sleep_(status_condition)) |
| [Replacement](../tests/battles/switches/replacement.rs) | The next member cannot use the move of a member that fainted. Spikes can cause another knockout. | [Faint](https://bulbapedia.bulbagarden.net/wiki/Fainting), [Spikes](https://pokemondb.net/move/spikes) |
| [Actions](../tests/battles/actions.rs) | A faster member acts first at equal priority. Quick Attack can change that order. | [Quick Attack](https://pokemondb.net/move/quick-attack), [Trick Room](https://pokemondb.net/move/trick-room) |
| [Dragon Rage](../tests/battles/moves/dragon_rage.rs), [Seismic Toss](../tests/battles/moves/seismic_toss.rs), [Night Shade](../tests/battles/moves/night_shade.rs) | Dragon Rage removes 40 HP. Seismic Toss and Night Shade use the level of the attacker. | [Dragon Rage](https://pokemondb.net/move/dragon-rage), [Seismic Toss](https://pokemondb.net/move/seismic-toss), [Night Shade](https://pokemondb.net/move/night-shade) |
| [False Swipe](../tests/battles/moves/false_swipe.rs), [Super Fang](../tests/battles/moves/super_fang.rs) | False Swipe leaves at least 1 HP. Super Fang uses the current HP. | [False Swipe](https://pokemondb.net/move/false-swipe), [Super Fang](https://pokemondb.net/move/super-fang) |
| [Protect](../tests/battles/moves/protect.rs), [Endure](../tests/battles/moves/endure.rs) | Protect stops a direct hit. Endure lets a member survive a lethal hit. | [Protect](https://pokemondb.net/move/protect), [Endure](https://pokemondb.net/move/endure) |
| [Dig](../tests/battles/moves/dig.rs) | Dig prevents a hit from Tackle. Earthquake can hit the same target underground. | [Dig](https://pokemondb.net/move/dig), [Earthquake](https://pokemondb.net/move/earthquake), [Fly](https://pokemondb.net/move/fly) |
| [Solar Beam](../tests/battles/moves/solar_beam.rs), [Hyper Beam](../tests/battles/moves/hyper_beam.rs) | Solar Beam needs no charge in sunlight. Hyper Beam needs a recharge after a hit. | [Solar Beam](https://pokemondb.net/move/solar-beam), [Hyper Beam](https://pokemondb.net/move/hyper-beam) |
| [Growth](../tests/battles/moves/growth.rs) | Growth increases Attack and Special Attack by one stage each. In sunlight, the increase is two stages. | [Growth](https://pokemondb.net/move/growth), [Calm Mind](https://pokemondb.net/move/calm-mind), [Agility](https://pokemondb.net/move/agility), [Haze](https://pokemondb.net/move/haze) |
| [Disable](../tests/battles/moves/disable.rs), [Encore](../tests/battles/moves/encore.rs) | Disable blocks a move. Encore makes the member repeat a move. | [Disable](https://pokemondb.net/move/disable), [Encore](https://pokemondb.net/move/encore), [Mental Herb](https://bulbapedia.bulbagarden.net/wiki/Mental_Herb) |
| [Volt Switch](../tests/battles/moves/volt_switch.rs), [Baton Pass](../tests/battles/moves/baton_pass.rs) | Volt Switch needs a hit. Baton Pass transfers a stat change to the replacement. | [Volt Switch](https://pokemondb.net/move/volt-switch), [U-turn](https://pokemondb.net/move/u-turn), [Baton Pass](https://pokemondb.net/move/baton-pass) |
| [Substitute](../tests/battles/moves/substitute.rs) | A substitute can take damage in place of the member. | [Substitute](https://bulbapedia.bulbagarden.net/wiki/Substitute_(move)) |
| [Leech Seed](../tests/battles/moves/leech_seed.rs) | The effect stays when the user leaves. Rapid Spin removes it. | [Leech Seed](https://pokemondb.net/move/leech-seed), [Rapid Spin](https://pokemondb.net/move/rapid-spin) |
| [Freeze](../tests/battles/freeze.rs) | Scald can remove freeze. A different Water move does not have this effect. | [Freeze](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)), [Scald](https://pokemondb.net/move/scald) |

### Priority and Speed

Move priority takes precedence over Speed.
The [game routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L630-L690) supplies both priority values.
The [item check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L695-L714) also compares priorities to select the order of messages.
The test records priority and the Speed tie only for calls that return to [DetermineMoveOrder](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L328-L345).
The [order tests](../tests/battles/order.rs) check these values and the side that acts first.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Move priority](../tests/battles/order/tiers.rs) | A slower user with higher priority acts first. At equal priority, the usual Speed rules apply. | [Priority](https://bulbapedia.bulbagarden.net/wiki/Priority) |
| [Speed ties](../tests/battles/order/ties.rs) | Either side can act first. A different priority prevents the tie. | [Speed](https://bulbapedia.bulbagarden.net/wiki/Stat#Speed) |
| [Prankster](../tests/battles/order/prankster.rs) | A status move gets one more priority point. A Dark target can block this move. | [Prankster](https://bulbapedia.bulbagarden.net/wiki/Prankster_(Ability)#Effect) |
| [Soundproof](../tests/battles/order/soundproof.rs) | Soundproof stops the sound move from the opponent. A priority increase cannot remove the immunity. | [Soundproof](https://bulbapedia.bulbagarden.net/wiki/Soundproof_(Ability)#Effect) |
| [Armor Tail](../tests/battles/order/armor_tail.rs) | A move with positive priority cannot hit the target. An ordinary move with Quick Claw can hit. | [Armor Tail](https://bulbapedia.bulbagarden.net/wiki/Armor_Tail_(Ability)#Effect) |
| [Items and abilities](../tests/battles/order/held.rs) | Quick Draw can act before Quick Claw. Lagging Tail delays the holder at equal priority. | [Quick Draw](https://bulbapedia.bulbagarden.net/wiki/Quick_Draw_(Ability)#Effect), [Lagging Tail](https://bulbapedia.bulbagarden.net/wiki/Lagging_Tail#Effect) |
| [Custap Berry](../tests/battles/order/custap.rs) | The holder can eat the berry for a move at low HP. A higher priority still takes precedence. | [Custap Berry](https://bulbapedia.bulbagarden.net/wiki/Custap_Berry#Effect) |
| [Item messages](../tests/battles/order/announcements.rs) | The game announces active items before the moves. Higher move priority comes first. At equal priority, the faster holder comes first. | [Quick Claw](https://wiki.pokemonwiki.com/wiki/せんせいのツメ) 692833, [Custap Berry](https://wiki.pokemonwiki.com/wiki/イバンのみ) 649817, [game change bab44fc2](https://github.com/Rangi42/polishedcrystal/commit/bab44fc26deb3ea9f3a16b6412f7aef59aa85a13) |
| [Two switches](../tests/battles/order/switches.rs) | Speed determines the order. The holder keeps the berry. | [Switching](https://bulbapedia.bulbagarden.net/wiki/Recall), [battle queue](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-queue.ts#L228-L236) |

### Accuracy and evasion

The [accuracy tests](../tests/battles/accuracy.rs) use values from 0 to 99.
The last value for a hit is one less than the limit.
A move can hit without an accuracy check.
A move can also fail before the check.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Separate rolls](../tests/battles/accuracy/rolls.rs) | The hit check for Ember and its burn check use different values. | [Accuracy](https://bulbapedia.bulbagarden.net/wiki/Accuracy), [Ember](https://bulbapedia.bulbagarden.net/wiki/Ember_(move)#Effect) |
| [Evasion](../tests/battles/accuracy/evasion.rs) | Unaware ignores changes in the other member's relevant stages. Foresight ignores only an increase in evasion. | [Unaware](https://bulbapedia.bulbagarden.net/wiki/Unaware_(Ability)#Effect), [Foresight](https://bulbapedia.bulbagarden.net/wiki/Foresight_(move)#Effect) |
| [Items and abilities](../tests/battles/accuracy/modifiers.rs) | Wide Lens and Bright Powder have a combined effect. Zoom Lens requires the user to act after the target. | [Wide Lens](https://bulbapedia.bulbagarden.net/wiki/Wide_Lens#Effect), [Bright Powder](https://bulbapedia.bulbagarden.net/wiki/Bright_Powder#Effect), [Zoom Lens](https://bulbapedia.bulbagarden.net/wiki/Zoom_Lens#Effect) |
| [Move category](../tests/battles/accuracy/modifiers.rs) | Hustle decreases the accuracy of physical attacks. Wonder Skin limits the base accuracy of status moves. | [Hustle](https://bulbapedia.bulbagarden.net/wiki/Hustle_(Ability)#Effect), [Wonder Skin](https://bulbapedia.bulbagarden.net/wiki/Wonder_Skin_(Ability)#Effect) |
| [Evasion abilities](../tests/battles/accuracy/avoidance.rs) | Sand Veil needs a sandstorm. Snow Cloak needs hail. Tangled Feet needs confusion. | [Sand Veil](https://bulbapedia.bulbagarden.net/wiki/Sand_Veil_(Ability)#Effect), [Snow Cloak](https://bulbapedia.bulbagarden.net/wiki/Snow_Cloak_(Ability)#Effect), [Tangled Feet](https://bulbapedia.bulbagarden.net/wiki/Tangled_Feet_(Ability)#Effect) |
| [Weather](../tests/battles/accuracy/weather.rs) | Thunder and Hurricane skip the roll in rain. Blizzard skips it in hail. Cloud Nine stops these effects. | [Thunder](https://bulbapedia.bulbagarden.net/wiki/Thunder_(move)#Effect), [Hurricane](https://bulbapedia.bulbagarden.net/wiki/Hurricane_(move)#Effect), [Blizzard](https://bulbapedia.bulbagarden.net/wiki/Blizzard_(move)#Effect) |
| [Moves without a roll](../tests/battles/accuracy/guaranteed.rs) | Either side can supply No Guard. Protect and type immunity still apply. Pursuit skips the roll on a switch. | [No Guard](https://bulbapedia.bulbagarden.net/wiki/No_Guard_(Ability)#Effect), [Pursuit](https://bulbapedia.bulbagarden.net/wiki/Pursuit_(move)#Effect) |
| [Fly and Dig](../tests/battles/accuracy/hidden.rs) | Thunder can hit a flying target. Magnitude can hit an underground target. Swift misses both. | [Fly](https://bulbapedia.bulbagarden.net/wiki/Fly_(move)#Effect), [Dig](https://bulbapedia.bulbagarden.net/wiki/Dig_(move)#Effect) |
| [Minimize](../tests/battles/accuracy/hidden.rs) | Body Slam and Stomp skip the accuracy check and do double damage. Double Team does not give this effect. | [Minimize](https://bulbapedia.bulbagarden.net/wiki/Minimize_(move)#Effect) |

See the [regression tables](regressions.md) for the observed differences and the controls that passed.

### Move power and damage

The [move index](moves.md) gives the tests for each game move.
The standard game uses Brick Break in slot 249.
The alternative name `ROCK_SMASH` has the same number.
The tests use the standard build without the Faithful option.

The [damage helper](../tests/battles/support/attacks.rs) calculates the expected damage for a neutral hit.
It uses the specified power, the level, and the applicable stats.
The attacker gets no bonus for its type.
For an ordinary hit, the tests can select 85% or 100% of the calculated damage.
The [damage formula](https://bulbapedia.bulbagarden.net/wiki/Damage) and the [critical hit table](https://bulbapedia.bulbagarden.net/wiki/Critical_hit) give the general rules.

The [game descriptions](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm) specify double damage for some moves.
For [Acrobatics, Hex, Avalanche and Venoshock](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm#L760-L778), the tests double the damage after the base calculation.
The description for [Facade](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/descriptions.asm#L1084-L1087) also specifies double damage.
A change to the power before the calculation can give a different result.
For example, [Acrobatics](../tests/battles/moves/acrobatics.rs) causes 43 HP of damage with a Metal Coat and 86 HP without it.
The [Japanese wiki](https://wiki.pokemonwiki.com/wiki/アクロバット) doubles the power in the [standard formula](https://wiki.pokemonwiki.com/wiki/ダメージ).

For [Gyro Ball](../tests/battles/moves/gyro_ball.rs), use the [formula with the extra point](https://wiki.pokemonwiki.com/wiki/ジャイロボール).
The [regression report](regressions.md#gyro-ball-power) shows how rounding can hide the difference.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Acrobatics](../tests/battles/moves/acrobatics.rs), [Avalanche](../tests/battles/moves/avalanche.rs), [Facade](../tests/battles/moves/facade.rs) | Check the item, the previous hit, or the status of the user. | [Acrobatics](https://www.polisheddex.app/moves/acrobatics), [Avalanche](https://www.polisheddex.app/moves/avalanche), [Facade](https://www.polisheddex.app/moves/facade) |
| [Venoshock](../tests/battles/moves/venoshock.rs), [Hex](../tests/battles/moves/hex.rs) | Poison increases the damage from both moves. Burn increases the damage from Hex only. | [Venoshock](https://pokemondb.net/move/venoshock), [Hex](https://pokemondb.net/move/hex) |
| [Psystrike](../tests/battles/moves/psystrike.rs) | Use Special Attack against Defense. A change to Special Defense has no effect. | [Psystrike](https://pokemondb.net/move/psystrike) |
| [Counter](../tests/battles/moves/counter.rs), [Mirror Coat](../tests/battles/moves/mirror_coat.rs) | Return twice the HP loss for the correct attack category. | [Counter](https://pokemondb.net/move/counter), [Mirror Coat](https://pokemondb.net/move/mirror-coat) |
| [Low Kick](../tests/battles/moves/low_kick.rs), [Gyro Ball](../tests/battles/moves/gyro_ball.rs) | Weight changes the power of Low Kick. Relative Speed changes the power of Gyro Ball. | [Low Kick](https://pokemondb.net/move/low-kick), [Rapidash](https://pokemondb.net/pokedex/rapidash), [Gyro Ball](https://pokemondb.net/move/gyro-ball) |
| [Magnitude](../tests/battles/moves/magnitude.rs) | Compare each of seven messages with the damage for that value. | [Magnitude](https://pokemondb.net/move/magnitude) |
| [Future Sight](../tests/battles/moves/future_sight.rs) | The attack hits two turns later. It can hit a replacement. | [Future Sight](https://pokemondb.net/move/future-sight) |
| [Pursuit](../tests/battles/moves/pursuit.rs) | The attack hits the member that leaves. An ordinary attack hits the replacement. | [Pursuit](https://pokemondb.net/move/pursuit) |
| [Wrap](../tests/battles/moves/wrap.rs), [Fire Spin](../tests/battles/moves/fire_spin.rs), [Whirlpool](../tests/battles/moves/whirlpool.rs) | A hit prevents a switch. A miss permits a switch. | [Wrap](https://pokemondb.net/move/wrap), [Fire Spin](https://pokemondb.net/move/fire-spin), [Whirlpool](https://pokemondb.net/move/whirlpool) |
| [Outrage](../tests/battles/moves/outrage.rs), [Thrash](../tests/battles/moves/thrash.rs), [Petal Dance](../tests/battles/moves/petal_dance.rs) | Confusion starts after the last hit of two or three hits. | [Outrage](https://pokemondb.net/move/outrage), [Thrash](https://pokemondb.net/move/thrash), [Petal Dance](https://pokemondb.net/move/petal-dance) |
| [Rollout](../tests/battles/moves/rollout.rs) | A miss ends the sequence. Defense Curl increases the damage. | [Rollout](https://pokemondb.net/move/rollout) |
| [Tri Attack](../tests/battles/moves/tri_attack.rs) | The tests use one susceptible type and one immune type for each status. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#battle-mechanics), [Tri Attack](https://pokemondb.net/move/tri-attack) |

[Return](../tests/battles/moves/return.rs) reaches 102 power at 160 friendship in the reference game.
The [minimum power](https://bulbapedia.bulbagarden.net/wiki/Return_(move)) is 1, even at zero friendship.
The [game constants](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/pokemon_data_constants.asm) specify the limit.
The [standard formula](https://bulbapedia.bulbagarden.net/wiki/Return_(move)) uses a different limit.
[Hidden Power](../tests/battles/moves/hidden_power.rs) has 70 power for both sets of DVs.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md) also permits the Fairy type.

### Reversal and Hidden Power

The [Reversal tests](../tests/battles/power/reversal.rs) use the two HP values at each change in power.
Use the integer part of 48 times the current HP divided by the maximum HP.
[きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい), revision 685835, gives the limits 2, 5, 10, 17 and 33.
The [game table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/reversal_power.asm) gives the six power values 200, 150, 100, 80, 40 and 20.
The checks use the HP when the user attacks.
An earlier hit from Dragon Rage can change the power.
See the [HP differences](regressions.md#reversal-with-more-than-255-hp).

The [Hidden Power tests](../tests/battles/power/hidden_power.rs) use each possible combination of six even or odd DVs.
[めざめるパワー計算法](https://wiki.pokemonwiki.com/wiki/めざめるパワー計算法), revision 655612, specifies the bit order.
Use HP, Attack, Defense, Speed, Special Attack and Special Defense, in that order.
An odd HP value sets bit 0. An odd Special Defense value sets bit 5.
The [non-Faithful build](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/hidden_power.asm) uses the integer part of this number times 16 divided by 63.
This change adds Fairy to the types.
The tests check the actual type of each hit.
See the [Transform comparison](regressions.md#hidden-power-after-transform).

### Low Kick and weight

The [Low Kick tests](../tests/battles/power/low_kick.rs) use the Generation V limits.
[けたぐり](https://wiki.pokemonwiki.com/wiki/けたぐり), revision 711286, specifies the following values.

| Minimum weight in kg | Power | Target below the limit | Target at or above the limit |
| ---: | ---: | --- | --- |
| 0 | 20 | None | Vulpix, 9.9 kg |
| 10 | 40 | Vulpix, 9.9 kg | Magikarp, 10 kg |
| 25 | 60 | Jolteon, 24.5 kg | Flareon, 25 kg |
| 50 | 80 | Hitmonlee, 49.8 kg | Hitmonchan, 50.2 kg |
| 100 | 100 | Rapidash, 95 kg | Venusaur, 100 kg |
| 200 | 120 | Entei, 198 kg | Tyranitar, 202 kg |

The [species table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/body_data.asm) gives the weight for each regional form.
[おもさ](https://wiki.pokemonwiki.com/wiki/おもさ), revision 650079, includes the weight change after Transform.
[ライトメタル](https://wiki.pokemonwiki.com/wiki/ライトメタル), revision 693715, halves the weight of Scizor from 118 kg to 59 kg.
[かたやぶり](https://wiki.pokemonwiki.com/wiki/かたやぶり), revision 735582, lists Light Metal as an ability that Mold Breaker ignores.

### Magnitude and Rollout

The [Magnitude tests](../tests/battles/power/magnitude.rs) check the lowest and highest roll for each level.
[マグニチュード](https://wiki.pokemonwiki.com/wiki/マグニチュード), revision 686111, gives the Generation II probabilities.
The seven intervals contain 14, 25, 51, 77, 51, 25 and 13 of the 256 values.
The [game table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/magnitude_power.asm) lists the last value in each interval.
A target that uses Dig takes twice the damage while it is underground.

The [Rollout tests](../tests/battles/locks/rollout.rs) check the number of hits and the effect of Defense Curl.
[ころがる](https://wiki.pokemonwiki.com/wiki/ころがる), revision 728972, gives the limit of five consecutive hits.
[まるくなる](https://wiki.pokemonwiki.com/wiki/まるくなる), revision 697550, permits only one bonus.
[まるくなる (状態変化)](https://wiki.pokemonwiki.com/wiki/まるくなる_%28状態変化%29), revision 614523, distinguishes the Generation II damage multiplier from the later power multiplier.
The [game](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/rollout.asm) doubles damage.
[くろいきり](https://wiki.pokemonwiki.com/wiki/くろいきり), revision 713407, resets stat stages.
The tests check that the Rollout bonus stays in effect.
See the [cartridge results](cartridge-audit.md#magnitude-and-defense-curl) for the messages and the Defense limit.

### Pay Day

[ネコにこばん](https://wiki.pokemonwiki.com/wiki/ネコにこばん), revision 695179, describes the money from Pay Day.
The [game change](https://github.com/Rangi42/polishedcrystal/commit/56541fcd15647594b03df85b5b69afde5a025d43) gives five times the level of the user.
The [coin tests](../tests/battles/pay_day/coins.rs) check the total before payment.
They include levels 51 and 52. The amount changes from ¥255 to ¥260.
A [substitute that breaks](regressions.md#pay-day-against-a-substitute) can change the result.
See the [version differences](https://bulbapedia.bulbagarden.net/wiki/Pay_Day_(move)#Effect) and the [Sheer Force comparison](cartridge-audit.md#pay-day-and-sheer-force).

The [payment tests](../tests/battles/pay_day/wallet.rs) check the money after the battle ends.
[おまもりこばん](https://wiki.pokemonwiki.com/wiki/おまもりこばん), revision 688904, specifies a single bonus for an active holder.
The tests check the amount and the message with and without the bonus.
See the [capture and Battle Tower comparisons](regressions.md#pay-day-after-capture-and-in-the-battle-tower).

### Move selection and PP

The [Fight menu tests](../tests/battles/locks/menu.rs) check the available moves and the cause of each restriction.
The game uses [a separate check for each slot](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5601-L5743).
The tests also execute the selected move and compare the PP in battle with the PP in the party.

| Test | Rule | Reference |
| --- | --- | --- |
| [PP Ups](../tests/battles/locks/points.rs) | Each use adds one fifth of the base PP, to a limit of 7 more PP per use. | [PP Up](https://bulbapedia.bulbagarden.net/wiki/PP_Up), [game limit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/item_effects.asm#L2874-L2920) |
| [Pressure](../tests/battles/locks/pressure.rs) | An attack against the holder costs an extra PP. This rule also applies to misses. | [Pressure](https://bulbapedia.bulbagarden.net/wiki/Pressure_(Ability)) |
| [Encore](../tests/battles/locks/encore.rs) | A faster Encore changes the move and the PP cost. The last PP ends the restriction. | [Encore](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)), [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L138) |
| [Disable](../tests/battles/locks/disable.rs) | A faster Disable can stop the selected move. That move keeps its PP. | [Disable](https://bulbapedia.bulbagarden.net/wiki/Disable_(move)) |
| [Two restrictions](../tests/battles/locks/conflict.rs) | If Disable blocks the only move that Encore permits, the user must use Struggle. | [Encore](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)#Effect) |
| [Struggle](../tests/battles/locks/struggle.rs) | Struggle can hit Ghost types. It causes recoil through Rock Head and Magic Guard. | [Move rules](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18185-L18205), [direct damage](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle-actions.ts#L1369-L1384) |

The [Choice tests](../tests/battles/locks/choice.rs) compare an interruption before the first move with a miss after PP use.
The [Trick tests](../tests/battles/locks/exchange.rs) change the Speed of Mew to set the order of the exchange.
If the first attack uses PP, a Choice item or Gorilla Tactics restricts the user to that move.
An interruption before PP use must leave the other moves available.
The [slot tests](../tests/battles/locks/slots.rs) move Tackle through all four slots. The other team stays the same.
The [Imposter tests](../tests/battles/locks/imposter.rs) use the first move after Ditto copies Eevee.
See [Choice Scarf](https://wiki.pokemonwiki.com/wiki/こだわりスカーフ) 724455, [Gorilla Tactics](https://wiki.pokemonwiki.com/wiki/ごりむちゅう) 679075, and [Transform](https://wiki.pokemonwiki.com/wiki/へんしん) 711340.
See the results for [the selected slot](regressions.md#choice-items-and-the-selected-move), [Gorilla Tactics](regressions.md#gorilla-tactics-and-move-selection), and [Imposter](regressions.md#choice-items-after-imposter).

### Moves and abilities that copy a target

Use `cargo battle copying::` to run the [copy tests](../tests/battles/copying.rs).
The tests compare the active member with the party record.
Each side has a separate test for each battle condition.
Only the player has a permanent party after a trainer battle.
The four victory tests check that party.

| Group | Checks | Passed | Differences |
| --- | ---: | ---: | ---: |
| [Transform](../tests/battles/copying/transform.rs) | 102 | 96 | [2](regressions.md#ability-and-bonus-before-transform) + [4](regressions.md#transform-and-target-selection) |
| [Imposter](../tests/battles/copying/imposter.rs) | 40 | 40 | 0 |
| [Sketch](../tests/battles/copying/sketch.rs) | 58 | 54 | [2](regressions.md#choice-items-and-the-selected-move) + [2](regressions.md#sketch-after-metronome) |
| [Metronome](../tests/battles/copying/metronome.rs) | 64 | 62 | [2](regressions.md#pressure-on-a-move-from-metronome) |
| [Defense and Speed items](../tests/battles/copying/defense_and_speed.rs) | 36 | 34 | [2](regressions.md#quick-powder-on-a-copy-of-ditto) |
| [Attack items](../tests/battles/copying/offense.rs) | 36 | 22 | [14](regressions.md#attack-items-after-transform) |
| [Flash Fire](../tests/battles/copying/flash_fire.rs) | 16 | 13 | [2](regressions.md#ability-and-bonus-before-transform) + [1](regressions.md#flash-fire-after-a-change-of-ability) |

These counts apply to [game 1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0).
Each number in the last column links to one cause.
Use `cargo regressions copying::` to repeat the 31 separate checks.

**Transform and Imposter**

[Transform](https://wiki.pokemonwiki.com/wiki/へんしん), revision 711340, and the [transformed state](https://wiki.pokemonwiki.com/wiki/へんしん_%28状態変化%29), revision 711977, specify the copy.
The user keeps its level, HP, status and item. It copies five stats, seven stat stages, types, moves and the ability.
Each move starts with 5 PP. Sketch starts with 1 PP. A switch removes the copy.
[Smogon](https://www.smogon.com/dex/sm/moves/transform/) also identifies the stats that change.
The [game](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/transform.asm#L1-L34) prevents a copy of Mewtwo with the Armor Suit.

[Imposter](https://wiki.pokemonwiki.com/wiki/かわりもの), revision 686687, acts on entry.
The tests check two Ditto, two switches on the same turn and the effect of Intimidate after the copy.
[Neutralizing Gas](https://wiki.pokemonwiki.com/wiki/かがくへんかガス), revision 662392, prevents the copy.
After the gas ends, Ditto must enter again to activate Imposter.

**Sketch and Metronome**

[Sketch](https://wiki.pokemonwiki.com/wiki/スケッチ), revision 719064, replaces the move in the party.
The [game](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/sketch.asm) blocks a copy through a substitute.
This rule agrees with generations II to IV. Protect permits the copy.
The tests check the PP in the other slots, [Choice Band](https://wiki.pokemonwiki.com/wiki/こだわりハチマキ) and [Leppa Berry](https://wiki.pokemonwiki.com/wiki/ヒメリのみ).

[Metronome](https://wiki.pokemonwiki.com/wiki/ゆびをふる), revision 733728, excludes known moves in generations II and IV.
The [move selector](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/metronome.asm) applies this rule to all four slots.
The tests supply each of the 12 values on the [exclusion list](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/metronome_exception_moves.asm).
They check the next draw, the move effect and the PP cost.
Move 1 and move 254 are valid. Move 0 and Struggle are invalid.

**Items and abilities**

The [Eviolite rule](https://wiki.pokemonwiki.com/wiki/しんかのきせき), revision 662938, uses the original species.
Eevee keeps the bonus after it copies Machamp. Ditto gets no bonus when it copies Machop.
The [Metal Powder article](https://wiki.pokemonwiki.com/wiki/メタルパウダー), revision 735119, distinguishes the rules by generation.
The [game without the Faithful option](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3883-L3952) uses the original Ditto for Metal Powder.
It increases Defense by half. It does not increase Special Defense.
The [cartridge checks](cartridge-audit.md#transform-and-sketch) give the results for Red Card, Eviolite and Flash Fire.

### Moves that continue on the next turn

| Test | Rule | Reference |
| --- | --- | --- |
| [Charge](../tests/battles/locks/charge.rs) | The first turn costs PP. A Power Herb can remove the delay before the hit. | [Power Herb](https://bulbapedia.bulbagarden.net/wiki/Power_Herb), [Dig](https://bulbapedia.bulbagarden.net/wiki/Dig_(move)) |
| [Recharge](../tests/battles/locks/recharge.rs) | A hit requires a recharge if the battle continues. A miss permits a new selection. | [Hyper Beam](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Effect) |
| [Rampage](../tests/battles/locks/rampage.rs) | Protect can stop a sequence early. On the last turn, the user can still become confused. | [Thrash](https://bulbapedia.bulbagarden.net/wiki/Thrash_(move)), [Petal Dance](https://bulbapedia.bulbagarden.net/wiki/Petal_Dance_(move)) |
| [Rollout](../tests/battles/locks/rollout.rs) | The effect of Defense Curl applies once. Baton Pass transfers the Defense stage only. | [Defense Curl](https://bulbapedia.bulbagarden.net/wiki/Defense_Curl_(move)), [Rollout](https://pokemondb.net/move/rollout) |
| [Rage](../tests/battles/locks/rage.rs) | Each direct hit can raise Attack by one stage. Each increase has a message. | [Rage](https://pokemondb.net/move/rage) |

### Protection and survival

[Protect](https://bulbapedia.bulbagarden.net/wiki/Protect_(move)) stops most moves that target the user.
[Endure](https://bulbapedia.bulbagarden.net/wiki/Endure_(move)) lets the user survive a direct hit with 1 HP.
[The tests](../tests/battles/protection/) compare these effects on the same moves.
They also check effects on the field, forced switches, and damage at the end of the turn.

Both moves use the same counter for consecutive successes.
The [sequence tests](../tests/battles/protection/chain.rs) check each roll and the maximum number of checks.
A failed attempt, a switch or a different move starts a new sequence.
In this game, [a Potion also starts a new sequence](passing-audit.md#hp-and-stat-calculations).
The [survival tests](../tests/battles/protection/survival.rs) check the HP, message, and item after a lethal hit.
Check the [priority of affection](regressions.md#affection-and-survival-priority) with each survival effect.
The [survival tests](../tests/battles/protection/survival.rs) check Sturdy before Focus Sash and Focus Band.
The [Focus Band tests](../tests/battles/items/focus_band.rs) use the [10% chance](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) from revision 736367.
A roll of 9 saves the holder. A roll of 10 does not.
See the [item data](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L301) and the [survival check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2725-L2752).

The [Roar tests](../tests/battles/protection/roar.rs) check Protect, Fly, Dig, and No Guard.
Roar bypasses Protect. Suction Cups still prevents a switch.
The target can avoid Roar during Fly or Dig unless either member has No Guard.
See [Roar](https://wiki.pokemonwiki.com/wiki/ほえる) 686039, [Fly](https://wiki.pokemonwiki.com/wiki/そらをとぶ_%28状態変化%29) 614564, [Dig](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29) 614563, and [No Guard](https://wiki.pokemonwiki.com/wiki/ノーガード) 718787.
The [hidden target check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L6534-L6541) tests No Guard on both sides.

### Counter and Mirror Coat

[Counter](https://bulbapedia.bulbagarden.net/wiki/Counter_(move)#Effect) returns twice the physical damage to the user.
[Mirror Coat](https://bulbapedia.bulbagarden.net/wiki/Mirror_Coat_(move)#Effect) does the same for special damage.
The [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L137) sets a minimum of 1 HP after a valid hit.
A move that fails has a different message from a move that cannot affect the target.

| Tests | Rule | Reference |
| --- | --- | --- |
| [Damage category](../tests/battles/counterattacks/categories.rs) | The move category determines which move can return the damage. | [Psystrike](https://bulbapedia.bulbagarden.net/wiki/Psystrike_(move)#Effect) |
| [Turn](../tests/battles/counterattacks/timing.rs) | Damage from a previous turn cannot cause a return hit. | [Counter](https://bulbapedia.bulbagarden.net/wiki/Counter_(move)#Effect), [Mirror Coat](https://bulbapedia.bulbagarden.net/wiki/Mirror_Coat_(move)#Effect) |
| [Immunity](../tests/battles/counterattacks/immunity.rs) | Immunity can prevent the hit. A weakness or a resistance cannot change its damage. | [Set damage](https://bulbapedia.bulbagarden.net/wiki/Set-damage_move), [Scrappy](https://bulbapedia.bulbagarden.net/wiki/Scrappy_(Ability)#Effect), [Inverse Battle](https://bulbapedia.bulbagarden.net/wiki/Inverse_Battle) |
| [Last hit](../tests/battles/counterattacks/hits.rs) | Only the last hit counts. Parental Bond can also repeat the return hit. | [Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)#Effect), [simulator](https://github.com/pkmn/ps/tree/main/sim) |
| [Replacement](../tests/battles/counterattacks/pivots.rs) | After U-turn or Volt Switch, the replacement takes the return hit if its type permits it. | [U-turn](https://bulbapedia.bulbagarden.net/wiki/U-turn_(move)#Effect), [simulator](https://github.com/pkmn/ps/tree/main/sim) |
| [Substitute](../tests/battles/counterattacks/substitute.rs) | Damage to the substitute does not count. A direct hit through the substitute counts. | [Counter](https://bulbapedia.bulbagarden.net/wiki/Counter_(move)#Effect), [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect), [simulator](https://github.com/pkmn/ps/tree/main/sim) |

The comparison used [@pkmn/sim 0.11.3](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3).
The tests for U-turn, Volt Switch, and repeated hits used generations VII and IX.
The tests for a substitute used generations VI through IX.
See the [differences for a substitute](regressions.md#counter-and-mirror-coat).

### More than one hit

The [hit tests](../tests/battles/hits/) check each strike separately.
A loss of 0 HP can indicate a hit on a substitute or an effect that prevents a knockout.
A miss gives no hit record.

| Test | Rule | Reference |
| --- | --- | --- |
| [Strike count](../tests/battles/hits/counts.rs) | Fixed counts stay the same. Skill Link and Loaded Dice can change variable counts. | [Multistrike moves](https://bulbapedia.bulbagarden.net/wiki/Multistrike_move), [Loaded Dice](https://bulbapedia.bulbagarden.net/wiki/Loaded_Dice) |
| [Critical hits](../tests/battles/hits/critical.rs) | Each strike can give a different result. | [Critical hits](https://bulbapedia.bulbagarden.net/wiki/Multistrike_move#Effect) |
| [Survival](../tests/battles/hits/survival.rs) | Endure can save the target again. A Focus Sash can save it once. | [Endure](https://bulbapedia.bulbagarden.net/wiki/Endure_(move)), [Focus Sash](https://bulbapedia.bulbagarden.net/wiki/Focus_Sash) |
| [Status](../tests/battles/hits/ailments.rs) | Sleep from Effect Spore stops the next strike unless the user wakes up immediately. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L140) |
| [Contact](../tests/battles/hits/contact.rs) | Each strike that makes contact can cause damage to the user. | [Contact](https://bulbapedia.bulbagarden.net/wiki/Contact), [contact exceptions](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/abnormal_contact_moves.asm) |
| [Stat changes](../tests/battles/hits/reaction.rs) | Each applicable hit can change a stat. | [PolishedDex](https://www.polisheddex.app/abilities/weakarmor), [Rattled](https://bulbapedia.bulbagarden.net/wiki/Rattled_(Ability)), [Weak Armor](https://bulbapedia.bulbagarden.net/wiki/Weak_Armor_(Ability)) |
| [Items](../tests/battles/hits/recovery.rs) | Life Orb costs HP once. Shell Bell uses the total damage. | [Life Orb](https://bulbapedia.bulbagarden.net/wiki/Life_Orb), [Shell Bell](https://bulbapedia.bulbagarden.net/wiki/Shell_Bell) |
| [Substitute](../tests/battles/hits/substitute.rs) | The next strike can hit the holder after a substitute breaks. | [Parental Bond](https://bulbapedia.bulbagarden.net/wiki/Parental_Bond_(Ability)), [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L135) |
| [Effects on the holder](../tests/battles/hits/shield.rs) | A hit on the substitute can destroy an Air Balloon without a hit on the holder. | [Air Balloon](https://bulbapedia.bulbagarden.net/wiki/Air_Balloon), [substitute damage](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18315-L18346) |

### Secondary effects

Use the [Polished Crystal move list](https://www.polisheddex.app/moves) and the [standard move list](https://pokemondb.net/move/all) to compare the effects.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L106) specifies a 20% chance for Iron Head and a 10% chance for Moonblast.
[Octazooka](https://www.polisheddex.app/moves/octazooka) has a 30% chance to decrease accuracy.
The [Faithful build](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/moves/moves.asm#L246-L250) has a 50% chance.
Use these values for the reference game.

The [test helper](../tests/battles/support.rs) uses No Guard to prevent a miss.
For most effects, the target acts first.
For a flinch, the target must act last.
The two tests select the last value that causes the effect and the first value that prevents it.
For an effect with a 100% chance, a control can use Shield Dust.

## Stat stages and damage

The [stat table](https://bulbapedia.bulbagarden.net/wiki/Stat_modifier#Stage_multipliers) gives the factors for Attack, Defense, Special Attack, Special Defense, and Speed.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L798) specifies Generation VI accuracy and evasion.
Subtract the target's evasion stage from the user's accuracy stage.
Use −6 or +6 if the difference exceeds the applicable limit.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Accuracy](../tests/battles/stages/accuracy.rs) | At stage −6, Zap Cannon hits on roll 15 and misses on roll 16. | [Zap Cannon](https://bulbapedia.bulbagarden.net/wiki/Zap_Cannon_(move)), [stat stages](https://bulbapedia.bulbagarden.net/wiki/Stat_modifier#Stage_multipliers) |
| [Speed](../tests/battles/stages/speed.rs) | At stage −1, Speed 120 becomes 80. At stage +1, it becomes 180. | [Stat stages](https://bulbapedia.bulbagarden.net/wiki/Stat_modifier#Stage_multipliers) |
| [Stage changes](../tests/battles/stages/changes.rs) | Contrary reverses a boost. Haze clears stages. Baton Pass keeps them. | [Contrary](https://bulbapedia.bulbagarden.net/wiki/Contrary_(Ability)), [Haze](https://bulbapedia.bulbagarden.net/wiki/Haze_(move)), [Baton Pass](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)) |
| [Damage](../tests/battles/stages/damage.rs) | The two attacks have equal power. Only the applicable pair of stats changes the damage. | [Dragon Claw](https://bulbapedia.bulbagarden.net/wiki/Dragon_Claw_(move)), [Power Gem](https://bulbapedia.bulbagarden.net/wiki/Power_Gem_(move)) |
| [Damage rolls](../tests/battles/damage/rolls.rs) | At 134 HP of base damage, the 16 possible rolls give 16 different results. | [Damage](https://bulbapedia.bulbagarden.net/wiki/Damage) |
| [Same-type bonus](../tests/battles/damage/same_type.rs) | The factor is 1.5 for either type. Adaptability changes the factor to 2. | [Damage](https://bulbapedia.bulbagarden.net/wiki/Damage), [Adaptability](https://bulbapedia.bulbagarden.net/wiki/Adaptability_(Ability)) |
| [Critical chance](../tests/battles/damage/chance.rs) | In 24 possible rolls, 1, 3, and 12 rolls give a critical hit at stages 0, 1, and 2. | [Critical hit](https://bulbapedia.bulbagarden.net/wiki/Critical_hit#Probability) |
| [Psystrike](../tests/battles/damage/psystrike.rs) | The move uses Special Attack and Defense. | [Psystrike](https://bulbapedia.bulbagarden.net/wiki/Psystrike_(move)) |

The [damage routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L4309-L4346) applies stat changes before the final division.
The stage tests use equal base stats and an attack with 80 power at level 50.
Multiply 22 by 80 and apply the stage factor.
Divide by 50 and discard the remainder.
Add 2 to get the HP loss for the highest roll.
The tests use a table of fixed results for both sides.

## HP loss and recovery

The [HP tests](../tests/battles/health.rs) use a separate battle for each side.
The tests use [integer division](https://github.com/smogon/pokemon-showdown/blob/master/sim/battle.ts#L2074-L2084) for drain and discard the remainder.
If the hit removes HP, the minimum drain or recoil is 1 HP.
A miss does not cause recoil.
Crash damage has a separate rule.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Drain](../tests/battles/health/drain.rs) | Use the HP that the target lost. Most moves restore half. Draining Kiss restores three quarters. Big Root increases recovery by 30%. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L751), [Big Root](https://bulbapedia.bulbagarden.net/wiki/Big_Root#Effect) |
| [Dream Eater](../tests/battles/health/dream_eater.rs) | The target must be asleep when the attack starts. A faster Rest permits the hit. A Chesto Berry prevents it. | [Dream Eater](https://bulbapedia.bulbagarden.net/wiki/Dream_Eater_(move)#Effect) |
| [Liquid Ooze](../tests/battles/health/liquid_ooze.rs) | The user loses the HP that the move would restore. This effect applies at full HP. Magic Guard prevents this loss. | [Liquid Ooze](https://bulbapedia.bulbagarden.net/wiki/Liquid_Ooze_(Ability)#Effect), [Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) |
| [Leech Seed](../tests/battles/health/leech_seed.rs) | The target loses up to 1/8 of maximum HP. The active recipient uses its own held item. The [standard comparison](regressions.md#leech-seed) uses the HP lost. [Polished Crystal](https://github.com/Rangi42/polishedcrystal/commit/f0dc1d1a686e40bc4a8c5bfd1b8c3721949c73f0) specifies half the calculated damage. | [Leech Seed](https://bulbapedia.bulbagarden.net/wiki/Leech_Seed_(move)#Effect), [HP transfer](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L10204-L10213) |
| [Recoil](../tests/battles/health/recoil.rs) | Take Down and Wild Charge cost 1/4 of the damage. Double-Edge, Flare Blitz, and Brave Bird cost 1/3. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L54), [Take Down](https://bulbapedia.bulbagarden.net/wiki/Take_Down_(move)#Effect), [Wild Charge](https://bulbapedia.bulbagarden.net/wiki/Wild_Charge_(move)#Effect), [Brave Bird](https://bulbapedia.bulbagarden.net/wiki/Brave_Bird_(move)#Effect) |
| [Substitute](../tests/battles/health/substitute.rs) | Use the HP loss of the substitute to calculate recoil or recovery. The target keeps its HP when the substitute breaks. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L57), [Damage limit](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18324-L18340) |
| [Reckless](../tests/battles/health/reckless.rs) | The power of an attack with recoil or crash damage increases by 20%. Struggle gets no increase. | [Reckless](https://bulbapedia.bulbagarden.net/wiki/Reckless_(Ability)#Effect) |
| [High Jump Kick](../tests/battles/health/crash.rs) | A miss, Protect, or a Ghost immunity costs half of maximum HP. Magic Guard prevents the loss. Rock Head permits the loss. | [High Jump Kick](https://bulbapedia.bulbagarden.net/wiki/High_Jump_Kick_(move)#Effect), [Rock Head](https://bulbapedia.bulbagarden.net/wiki/Rock_Head_(Ability)#Effect) |
| [Life Orb and Shell Bell](../tests/battles/health/after_damage.rs) | Apply recoil or recovery before the item. Life Orb costs 1/10 of maximum HP. Shell Bell restores 1/8 of the damage, with a minimum of 1 HP. | [Life Orb](https://bulbapedia.bulbagarden.net/wiki/Life_Orb#Effect), [Shell Bell](https://bulbapedia.bulbagarden.net/wiki/Shell_Bell#Effect) |
| [Recovery](../tests/battles/health/healing.rs) | In clear weather, each move restores half of maximum HP. The tests include a loss of 255 HP and a loss of 256 HP. | [Recover](https://bulbapedia.bulbagarden.net/wiki/Recover_(move)#Effect) |
| [Roost](../tests/battles/health/roost.rs) | A successful Roost removes the Flying type until the turn ends. A member with only the Flying type becomes Normal. | [Roost](https://bulbapedia.bulbagarden.net/wiki/Roost_(move)#Effect) |
| [Pain Split](../tests/battles/health/pain_split.rs) | Add the two current HP values. Divide the sum by two. Limit each result to the maximum HP of that member. | [Pain Split](https://bulbapedia.bulbagarden.net/wiki/Pain_Split_(move)#Effect) |
| [Belly Drum](../tests/battles/health/belly_drum.rs) | The user must have more HP than the cost. The move fails at +6 Attack. Contrary changes the result to −6 after a successful check. | [Belly Drum](https://bulbapedia.bulbagarden.net/wiki/Belly_Drum_(move)#Effect) |
| [Curse](../tests/battles/health/curse.rs) | Use the current type. A Ghost type pays half of maximum HP. The target loses 1/4 of maximum HP each turn. Other users change three stats. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L50), [Curse](https://bulbapedia.bulbagarden.net/wiki/Curse_(move)#Effect) |
| [Explosion](../tests/battles/health/explosion.rs) | The user faints even if the move misses. Active Damp on either side prevents the move. | [Explosion](https://bulbapedia.bulbagarden.net/wiki/Explosion_(move)#Effect), [Damp](https://pokemondb.net/ability/damp) |
| [Aftermath](../tests/battles/health/aftermath.rs) | A contact knockout costs the attacker 1/4 of maximum HP. Damp and Protective Pads prevent activation. Magic Guard prevents damage. | [Aftermath](https://bulbapedia.bulbagarden.net/wiki/Aftermath_(Ability)#Effect), [Protective Pads](https://bulbapedia.bulbagarden.net/wiki/Protective_Pads#Effect) |
| [Innards Out](../tests/battles/health/innards_out.rs) | Add the HP loss from all hits of the attack that causes the knockout. A burn cannot activate the ability. Magic Guard prevents the damage to the attacker. | [Innards Out](https://bulbapedia.bulbagarden.net/wiki/Innards_Out_(Ability)#Effect), [Total damage](https://github.com/smogon/pokemon-showdown/blob/master/data/abilities.ts#L2127-L2134) |
| [Destiny Bond](../tests/battles/health/destiny_bond.rs) | A direct knockout before the next action also removes the attacker. A second consecutive use fails. Indirect damage does not activate the bond. | [Destiny Bond](https://bulbapedia.bulbagarden.net/wiki/Destiny_Bond_(move)#Effect) |

See [Innards Out](https://wiki.pokemonwiki.com/wiki/とびだすなかみ) and [Magic Guard](https://wiki.pokemonwiki.com/wiki/マジックガード) for the rule on indirect damage.
The [Japanese article on Brave Bird](https://wiki.pokemonwiki.com/wiki/ブレイブバード) and [Pokémon Database](https://pokemondb.net/move/brave-bird) specify the recoil fraction.
See the results for [recoil](regressions.md#recoil-when-the-substitute-breaks) and [Curse](regressions.md#ghost-curse-against-a-substitute) with a substitute.

## Berry consumption and recovery

Use `cargo battle berries::` to run the [Berry tests](../tests/battles/berries.rs).
Each side has a separate battle.
The tests check the held item on the active Pokémon and in the party record.
For a damaging hit, compare `hp_after` and `hp_after_items`.
These values show the HP before and after the item check.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [HP recovery](../tests/battles/berries/recovery.rs) | Oran restores 10 HP. Sitrus restores one quarter of maximum HP. Figy restores one third. Recovery stops at maximum HP. | [Oran](https://bulbapedia.bulbagarden.net/wiki/Oran_Berry#Effect), [Sitrus](https://bulbapedia.bulbagarden.net/wiki/Sitrus_Berry#Effect), [Figy](https://bulbapedia.bulbagarden.net/wiki/Figy_Berry#Effect) |
| [Low HP](../tests/battles/berries/pinch.rs) | At one quarter of maximum HP, the Berry raises one stat. Gluttony changes the limit to one half. | [Liechi](https://bulbapedia.bulbagarden.net/wiki/Liechi_Berry#Effect), [Gluttony](https://bulbapedia.bulbagarden.net/wiki/Gluttony_(Ability)#Effect) |
| [Lansat and Starf](../tests/battles/berries/lansat_and_starf.rs) | Lansat increases the chance of a critical hit. Starf raises one available stat by two stages. | [Lansat](https://bulbapedia.bulbagarden.net/wiki/Lansat_Berry#Effect), [Starf](https://bulbapedia.bulbagarden.net/wiki/Starf_Berry#Effect) |
| [Status](../tests/battles/berries/conditions.rs) | A matching Berry cures the condition before the next action. A different Berry stays with the holder. Unnerve prevents the cure. | [Lum](https://bulbapedia.bulbagarden.net/wiki/Lum_Berry#Effect), [Unnerve](https://bulbapedia.bulbagarden.net/wiki/Unnerve_(Ability)#Effect) |
| [PP](../tests/battles/berries/leppa.rs) | Leppa restores up to 10 PP. Bug Bite and Cud Chew select the first move below its maximum PP. | [Leppa](https://bulbapedia.bulbagarden.net/wiki/Leppa_Berry#Effect), [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L151) |
| [Enigma](../tests/battles/berries/enigma.rs) | A super effective hit must leave the holder with at least 1 HP. Recovery is one quarter of maximum HP. | [Enigma](https://bulbapedia.bulbagarden.net/wiki/Enigma_Berry#Effect), [item use at 0 HP](https://github.com/smogon/pokemon-showdown/blob/master/sim/pokemon.ts#L1681-L1684) |
| [Jaboca and Rowap](../tests/battles/berries/retaliation.rs) | The attacker loses one eighth of maximum HP, even if the holder faints. Jaboca requires a physical hit. Rowap requires a special hit. | [Jaboca](https://bulbapedia.bulbagarden.net/wiki/Jaboca_Berry#Effect), [Rowap](https://bulbapedia.bulbagarden.net/wiki/Rowap_Berry#Effect), [Magic Guard](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L3104-L3109) |
| [Defense limits](failure-audit.md#berry-correction) | At +6 the holder keeps the Berry. With Contrary, the holder keeps the Berry at both limits. | [Kee](https://wiki.pokemonwiki.com/wiki/アッキのみ), [Maranga](https://wiki.pokemonwiki.com/wiki/タラプのみ), [Contrary](https://wiki.pokemonwiki.com/wiki/あまのじゃく) |
| [Kee and Maranga](../tests/battles/berries/defense.rs) | A physical hit raises Defense with Kee. A special hit raises Special Defense with Maranga. A move that gets the Sheer Force bonus prevents both effects. | [Kee](https://bulbapedia.bulbagarden.net/wiki/Kee_Berry#Effect), [Maranga](https://bulbapedia.bulbagarden.net/wiki/Maranga_Berry#Effect), [Sheer Force](https://bulbapedia.bulbagarden.net/wiki/Sheer_Force_(Ability)#Effect) |
| [Bug Bite](../tests/battles/berries/bug_bite.rs) | A direct hit lets the attacker use the target's Berry. The attacker can keep its own item. Sticky Hold protects a surviving target. | [Bug Bite](https://bulbapedia.bulbagarden.net/wiki/Bug_Bite_(move)#Effect), [Sticky Hold](https://bulbapedia.bulbagarden.net/wiki/Sticky_Hold_(Ability)#Effect) |
| [Cud Chew](../tests/battles/berries/cud_chew.rs) | The effect occurs once more at the end of the next turn. A switch cancels the second use. | [Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) |
| [Repeated effects](../tests/battles/berries/repeat_effects.rs) | If the user eats two Berries on one turn, only the last one can have a second effect. | [Cud Chew](https://bulbapedia.bulbagarden.net/wiki/Cud_Chew_(Ability)#Effect) |
| [End of Unnerve](../tests/battles/berries/unnerve.rs) | A switch or knockout ends the effect. Check HP, PP, status, and stat changes before the next action. | [Game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2156-L2172) |
| [Explosion](../tests/battles/berries/explosion.rs) | After Skill Swap gives Mew Unnerve, Explosion must still hit the target. A lower Speed stage changes which side moves first. | [Explosion](https://bulbapedia.bulbagarden.net/wiki/Explosion_(move)#Effect), [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/explosion.asm#L22-L35) |
| [Pickup](../tests/battles/berries/pickup.rs) | A free item slot permits Pickup on the turn of use. A wild opponent cannot take the player's item. | [Pickup](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#In_battle), [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L632), [wild battle rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L1459-L1499) |
| [Harvest](../tests/battles/berries/harvest.rs) | Sun guarantees recovery of a used Berry. Without sun, the chance is 50%. A faster Pickup can take the item first. | [Harvest](https://bulbapedia.bulbagarden.net/wiki/Harvest_(Ability)#Effect), [Pickup](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#Effect) |

### Game rules for Berries

The [item table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm#L192-L193) puts Berry Juice in the Berry pocket.
The [list for Unnerve](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/edible_berries.asm) excludes Berry Juice, Jaboca Berry, and Rowap Berry.
In this game, [Bug Bite](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/move_effects/bug_bite.asm#L1-L31) cannot take a Berry from a holder with Unnerve.
The [game](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3345-L3411) applies the damage from Jaboca Berry before Bug Bite can take it.

See the [regression report](regressions.md) for differences between the expected results and the reference game.

## Entry hazards

The [hazard tests](../tests/battles/hazards.rs) put each layer on the field with a move.
A switch then exposes the new member to the hazard.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Ground contact](../tests/battles/hazards/grounded.rs) | Levitate prevents damage from Spikes. An Iron Ball puts the holder on the ground. | [Spikes](https://bulbapedia.bulbagarden.net/wiki/Spikes_(move)), [Iron Ball](https://bulbapedia.bulbagarden.net/wiki/Iron_Ball) |
| [Heavy Boots](../tests/battles/hazards/boots.rs) | A grounded Poison type removes Toxic Spikes. An Air Balloon prevents removal. | [Toxic Spikes](https://bulbapedia.bulbagarden.net/wiki/Toxic_Spikes_(move)#Generations_V_onwards). [Field](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29) 624153, [boots](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ) 661709, [results](regressions.md#toxic-spikes-and-grounded-members) |
| [Synchronize](../tests/battles/hazards/synchronize.rs) | Direct poison can activate Synchronize. Toxic Spikes cannot activate it. | [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Generation_V_onward) |
| [Mold Breaker](../tests/battles/hazards/mold_breaker.rs) | A forced switch can bypass Levitate. A voluntary switch retains its protection. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L103), [Mold Breaker](https://bulbapedia.bulbagarden.net/wiki/Mold_Breaker_(Ability)) |
| [Rapid Spin](../tests/battles/hazards/rapid_spin.rs) | A hit clears the user's hazards and increases Speed. The test uses generation IX for Sheer Force. | [Rapid Spin](https://wiki.pokemonwiki.com/wiki/こうそくスピン) |

## Screens and status protection

The [screen tests](../tests/battles/screens.rs) use separate counters for Reflect, Light Screen, Safeguard, and Mist.
The test for each counter checks the side that has the effect.
A test for a move with a second effect also checks that the attack hits.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Damage](../tests/battles/screens/damage.rs) | Reflect doubles Defense for physical attacks. Light Screen doubles the defense value for special attacks. The game then adds 2 to the base damage. | [Reflect](https://bulbapedia.bulbagarden.net/wiki/Reflect_(move)#Generation_II), [Light Screen](https://bulbapedia.bulbagarden.net/wiki/Light_Screen_(move)#Generation_II) |
| [Move category](../tests/battles/screens/damage.rs) | The split option changes the applicable screen for Fire Punch, Swift, and Bite. Psystrike uses Defense, but Light Screen decreases its damage. | [Psystrike](https://bulbapedia.bulbagarden.net/wiki/Psystrike_(move)#Effect) |
| [Brick Break](../tests/battles/screens/brick_break.rs) | A hit removes both damage screens from the target side. A miss, Protect, or immunity keeps the screens. Safeguard stays in effect. | [Brick Break](https://bulbapedia.bulbagarden.net/wiki/Brick_Break_(move)#Effect), [Scrappy](https://bulbapedia.bulbagarden.net/wiki/Scrappy_(Ability)) |
| [Duration](../tests/battles/screens/duration.rs) | Screen Cleaner removes both damage screens from both sides. Haze keeps the screens. Each end message occurs on the last turn. | [Screen Cleaner](https://bulbapedia.bulbagarden.net/wiki/Screen_Cleaner_(Ability)), [Haze](https://bulbapedia.bulbagarden.net/wiki/Haze_(move)#Effect) |
| [Safeguard](../tests/battles/screens/safeguard.rs) | Safeguard prevents a new status or confusion from the other side. Infiltrator bypasses Safeguard. | [Safeguard](https://bulbapedia.bulbagarden.net/wiki/Safeguard_(move)#Generation_V_onwards), [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect) |
| [Other causes](../tests/battles/screens/indirect.rs) | Safeguard prevents status from contact, Synchronize, and one or two layers of Toxic Spikes. | [Contact and Synchronize](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L15568-L15585), [Toxic Spikes](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L19723-L19755) |
| [Timing](../tests/battles/screens/timing.rs) | The screen must start before the attack. Safeguard permits sleep from Rest and confusion from Outrage. Swagger can still increase Attack. | [Safeguard](https://bulbapedia.bulbagarden.net/wiki/Safeguard_(move)#Effect), [Swagger](https://bulbapedia.bulbagarden.net/wiki/Swagger_(move)#Effect) |
| [Mist](../tests/battles/screens/mist.rs) | Guard Spec. gives the player Mist. Mist prevents stat decreases from the other side. Infiltrator bypasses Mist. | [Guard Spec.](https://bulbapedia.bulbagarden.net/wiki/Guard_Spec.#Effect), [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect) |

## Status and action order

The [status tests](../tests/battles/status.rs) use separate battles for each side.
The tests check the status before and after the end of the turn.
A test can also check the action, PP, held item, or message.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Existing status](../tests/battles/status/existing.rs) | Only one major status can apply at a time. Confusion can occur with each major status. A Fire attack can thaw the target. | [Status conditions](https://bulbapedia.bulbagarden.net/wiki/Non-volatile_status_condition), [Freeze](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)#Effect) |
| [Sleep](../tests/battles/status/sleep.rs) | A normal sleep prevents one to three actions. Early Bird decreases the counter twice on each turn. The counter stops on the bench. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L60), [Early Bird](https://bulbapedia.bulbagarden.net/wiki/Early_Bird_(Ability)#Effect), [Sleep](https://bulbapedia.bulbagarden.net/wiki/Sleep_(status_condition)#Generation_VI_onwards) |
| [Rest](../tests/battles/status/rest.rs) | Rest restores all HP and replaces the previous status with sleep. Full HP prevents Rest. A Chesto Berry or Lum Berry cures sleep immediately. | [Rest](https://bulbapedia.bulbagarden.net/wiki/Rest_(move)#Effect), [Chesto Berry](https://bulbapedia.bulbagarden.net/wiki/Chesto_Berry#Effect) |
| [Sleep Talk](../tests/battles/status/sleep_talk.rs) | Sleep Talk uses its own PP. It can call a move that has no PP. Empty slots cannot change the selection. | [Sleep Talk](https://bulbapedia.bulbagarden.net/wiki/Sleep_Talk_(move)#Effect), [Selection](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L16851-L16867) |
| [Bad Dreams](../tests/battles/status/bad_dreams.rs) | A sleeping opponent loses 1/8 of maximum HP. Hydration and Shed Skin can cure sleep before this check. Magic Guard prevents this damage. | [Bad Dreams](https://bulbapedia.bulbagarden.net/wiki/Bad_Dreams_(Ability)#Effect), [Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) |
| [Confusion](../tests/battles/status/confusion.rs) | Confusion lasts one to four actions. Another use cannot reset the counter. The chance of damage to the user is one in three. | [Change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L766), [Counter](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L160-L192) |
| [Damage from confusion](../tests/battles/status/self_damage.rs) | The attack has 40 power. Use the Attack and Defense of the same member. Do not apply a random damage factor. | [Confusion](https://bulbapedia.bulbagarden.net/wiki/Confusion_(status_condition)#Effect) |
| [Survival](../tests/battles/status/survival.rs) | Sturdy and Focus Sash can prevent a knockout from confusion at full HP. Focus Band can also protect an injured member. | [Sturdy](https://bulbapedia.bulbagarden.net/wiki/Sturdy_(Ability)#Effect), [Focus Sash](https://bulbapedia.bulbagarden.net/wiki/Focus_Sash#Effect), [Focus Band](https://bulbapedia.bulbagarden.net/wiki/Focus_Band#Effect) |
| [Attraction](../tests/battles/status/attraction.rs) | The members must have opposite genders. Attraction can prevent half of the actions. A switch on either side ends the effect. | [Attract](https://bulbapedia.bulbagarden.net/wiki/Attract_(move)#Effect), [Destiny Knot](https://bulbapedia.bulbagarden.net/wiki/Destiny_Knot#Effect) |
| [Action checks](../tests/battles/status/order.rs) | A flinch prevents a confusion check. Damage from confusion prevents the attraction and paralysis checks. Attraction can prevent the paralysis check. | [Flinch](https://bulbapedia.bulbagarden.net/wiki/Flinch#Effect), [Confusion](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L177-L201), [Paralysis](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L33-L39) |
| [Flinches](../tests/battles/status/flinch.rs) | Shield Dust and Covert Cloak block additional flinches from held items and Stench. Steadfast increases Speed after a flinch. | [Shield Dust](https://bulbapedia.bulbagarden.net/wiki/Shield_Dust_(Ability)#Effect), [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect), [Steadfast](https://bulbapedia.bulbagarden.net/wiki/Steadfast_(Ability)#Effect) |
| [Recharge](../tests/battles/status/late_flinch.rs) | A slower attack cannot cause a flinch after the faster member acts. A hit with Hyper Beam or Giga Impact requires a recharge turn. | [Flinch](https://bulbapedia.bulbagarden.net/wiki/Flinch#Effect), [Recharge](https://bulbapedia.bulbagarden.net/wiki/Hyper_Beam_(move)#Generation_II) |
| [Poison Touch](../tests/battles/status/poison_touch.rs) | Shield Dust and Covert Cloak protect the target from Poison Touch. A move with no contact cannot activate this ability. | [Poison Touch](https://bulbapedia.bulbagarden.net/wiki/Poison_Touch_(Ability)#Effect), [Covert Cloak](https://bulbapedia.bulbagarden.net/wiki/Covert_Cloak#Effect) |
| [Contact](../tests/battles/status/contact.rs) | Protect Pads protect the attacker from Static, Flame Body, Effect Spore, and Poison Point. Shield Dust and Covert Cloak permit these effects on the attacker. | [Protective Pads](https://bulbapedia.bulbagarden.net/wiki/Protective_Pads#Effect), [Contact](https://bulbapedia.bulbagarden.net/wiki/Contact), [Poison Point](https://bulbapedia.bulbagarden.net/wiki/Poison_Point_(Ability)#Effect) |
| [Thaw](../tests/battles/status/thaw.rs) | Fire attacks thaw a frozen target. Scald can also thaw the target. Sheer Force removes this effect from Scald. | [Freeze](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)#Effect), [Thaw check](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L104-L120) |
| [Cures](../tests/battles/status/cures.rs) | Natural Cure removes the status on a switch. Heal Bell can cure a member with Soundproof on the bench. Shed Skin has a 30% chance to cure a status. | [Natural Cure](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)#Effect), [Heal Bell](https://bulbapedia.bulbagarden.net/wiki/Heal_Bell_(move)#Effect), [Shed Skin](https://bulbapedia.bulbagarden.net/wiki/Shed_Skin_(Ability)#Effect) |
| [Synchronize](../tests/battles/status/synchronize.rs) | Synchronize returns a status through a substitute. It acts before a Lum Berry. A held orb cannot activate Synchronize. | [Synchronize](https://bulbapedia.bulbagarden.net/wiki/Synchronize_(Ability)#Effect) |

The tests use the [Generation II rule for flinches](https://bulbapedia.bulbagarden.net/wiki/Flinch#Generation_II) during sleep and freeze.
A move such as Headbutt cannot cause a flinch in these conditions.
King’s Rock can still cause a flinch.

The [confusion table](https://bulbapedia.bulbagarden.net/wiki/Confusion_(status_condition)#Effect) gives different rules for different game versions.
The tests use the Generation II rule for the random damage factor.
They use the later rule that a burn does not decrease damage from confusion.
The [Synchronize tests](../tests/battles/status/synchronize/rolls.rs) use rolls 2 and 3 out of 10.
The return of a status must not depend on the chance for contact abilities.
See [Synchronize](https://wiki.pokemonwiki.com/wiki/シンクロ) 718809 and the [results with each roll](regressions.md#synchronize-and-the-random-check).

The [flinch tests](../tests/battles/status/flinch/target_item.rs) change the item that Eevee holds.
Shell Bell and Eviolite must not change the chance of a flinch.
See [King's Rock](https://wiki.pokemonwiki.com/wiki/おうじゃのしるし) 675606 and the [item results](regressions.md#flinching-and-the-target-item).

## Replacement effects

Use the [switch tests](../tests/battles/switches.rs) to check each side.
A test with a player prefix starts with the player as the subject.
A test with an opponent prefix reverses the teams and the actions.
Check the party slot before you compare HP.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [First replacement](../tests/battles/switches/opening.rs) | Intimidate can activate an Eject Pack before the first turn. Clear Body prevents the drop. | [Intimidate](https://bulbapedia.bulbagarden.net/wiki/Intimidate_(Ability)), [Eject Pack](https://bulbapedia.bulbagarden.net/wiki/Eject_Pack) |
| [Baton Pass](../tests/battles/switches/transfer.rs) | Curse, Leech Seed, Focus Energy, and the remaining substitute HP transfer. Own Tempo can remove confusion. | [Baton Pass](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)#Effects_passed), [Own Tempo](https://bulbapedia.bulbagarden.net/wiki/Own_Tempo_(Ability)) |
| [Temporary effects](../tests/battles/switches/temporary.rs) | Minimize transfers its Evasion change only. Ability boosts, attraction, and transformations end. | [Effects that end](https://bulbapedia.bulbagarden.net/wiki/Baton_Pass_(move)#Effects_not_passed), [Foresight](https://bulbapedia.bulbagarden.net/wiki/Foresight_(move)) |
| [Status](../tests/battles/switches/status.rs) | The reserve keeps its own status. Bad poison starts at one unit of damage. | [Bad poison](https://github.com/smogon/pokemon-showdown/blob/master/data/conditions.ts#L136-L160) |
| [Move history](../tests/battles/switches/history.rs) | A new member has no last move for Disable, Encore, or Sketch. | [Disable](https://bulbapedia.bulbagarden.net/wiki/Disable_(move)), [Encore](https://bulbapedia.bulbagarden.net/wiki/Encore_(move)), [Sketch](https://bulbapedia.bulbagarden.net/wiki/Sketch_(move)) |
| [Traps](../tests/battles/switches/traps.rs) | A switch by the source ends binding. Baton Pass by the target also ends binding. The target can transfer Mean Look. | [Mean Look](https://www.smogon.com/dex/sm/moves/mean-look/), [Escape prevention](https://bulbapedia.bulbagarden.net/wiki/Escape_prevention), [Binding](https://wiki.pokemonwiki.com/wiki/バインド), [comparison](passing-audit.md#binding-and-escape-prevention) |
| [Binding damage](../tests/battles/switches/binding.rs) | A new substitute releases the target. Infiltrator can start a trap behind an existing substitute. | [Substitute](https://github.com/smogon/pokemon-showdown/blob/master/data/moves.ts#L18302-L18312), [Wrap](https://www.smogon.com/dex/sm/moves/wrap/), [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L141) |
| [Pursuit](../tests/battles/switches/pursuit.rs) | Pursuit can intercept U-turn or Volt Switch. A faster Baton Pass exposes the replacement to normal damage. | [Pursuit](https://bulbapedia.bulbagarden.net/wiki/Pursuit_(move)#Effect), [U-turn](https://bulbapedia.bulbagarden.net/wiki/U-turn_(move)) |
| [Item activation](../tests/battles/switches/activation.rs) | A hit on a substitute must not activate the item. A direct hit can activate it if the holder survives. | [Red Card](https://bulbapedia.bulbagarden.net/wiki/Red_Card#Effect), [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect) |
| [Item order](../tests/battles/switches/precedence.rs) | The switch items take priority over the voluntary switch. The tests use Generation VII for the Eject Button. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L752), [Eject Button](https://bulbapedia.bulbagarden.net/wiki/Eject_Button#Effect), [Suction Cups](https://bulbapedia.bulbagarden.net/wiki/Suction_Cups_(Ability)) |
| [Eject Pack](../tests/battles/switches/pack.rs) | A stat decrease can activate the pack at a positive stage. White Herb requires a negative stage. | [Eject Pack](https://github.com/smogon/pokemon-showdown/blob/master/data/items.ts#L1712-L1727), [White Herb](https://bulbapedia.bulbagarden.net/wiki/White_Herb#Effect) |

The [tests for the other side](../tests/battles/switches/other_side.rs) keep the same member in battle.
A switch by the other trainer must not change its ability or cancel its Flash Fire bonus.
[Levitate](https://wiki.pokemonwiki.com/wiki/ふゆう) 736885 prevents damage from Earthquake in these tests.
See [Flash Fire](https://wiki.pokemonwiki.com/wiki/もらいび) 730491 and the results for [the other side](regressions.md#a-switch-changes-the-other-side) and [Baton Pass](regressions.md#baton-pass-and-the-transferred-effects).

## Trainer decisions and switches

Use [AI tests](../tests/battles/ai.rs) for a decision that the game makes.
Use a fixed opponent action to isolate the effect of a move.
The [class data](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/trainers/attributes.asm) specifies the available items and the decision rules.
The 149 classes in the [class list](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/trainer_constants.asm) are available to a test.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Move selection](../tests/battles/ai/choices.rs) | A move with zero PP is unavailable. With no usable move, the opponent uses Struggle. | [Struggle](https://bulbapedia.bulbagarden.net/wiki/Struggle_(move)), [Assault Vest](https://bulbapedia.bulbagarden.net/wiki/Assault_Vest) |
| [Status conditions](../tests/battles/ai/status.rs) | A trainer avoids Thunder Wave against an Electric type and Will-O-Wisp against a Fire type. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L177) |
| [Trainer medicine](../tests/battles/ai/medicine.rs) | The trainer uses one item in place of an attack. The HP increase must agree with the item description. | [Super Potion](https://www.polisheddex.app/items/superpotion), [Hyper Potion](https://www.polisheddex.app/items/hyperpotion) |
| [Opponent switches](../tests/battles/ai/reserves.rs) | With the same attack, the better reserve resists the last move. The reserve order must not change that choice. | [Type chart](https://pokemondb.net/type), [Parasect](https://www.polisheddex.app/pokemon/parasect), [Golem](https://www.polisheddex.app/pokemon/golem) |
| [Player switches](../tests/battles/switches/style.rs) | Set omits the prompt. Predict hides the next opponent. Switch gives its name. | [Game options](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L868), [switch rules](https://bulbapedia.bulbagarden.net/wiki/Switching) |
| [Fainted reserves](../tests/battles/bench.rs) | A member with zero HP cannot enter the battle. After Revive, the member can enter. | [Revive](https://www.polisheddex.app/items/revive) |

A trainer's Super Potion restores 60 HP. A Hyper Potion restores 120 HP. See [game change 35c52628](https://github.com/Rangi42/polishedcrystal/commit/35c5262809c13f791fc3d70756c0c6cba71b0e94).
See the results for [trainer switch choices](regressions.md#trainer-switch-choices).

## Game options

The [nature tests](../tests/battles/natures.rs) use the [nature table](https://pokemondb.net/mechanics/natures).
[Mew](https://www.polisheddex.app/pokemon/mew) has 100 for each base stat.
At level 50, its five stats other than HP are 120 with the default test data.
A nature can increase a stat to 132 and decrease a different stat to 108.
The second test for each nature disables this effect.

The [stat tests](../tests/battles/rules/stats.rs) use the [stat formula](https://bulbapedia.bulbagarden.net/wiki/Stat) at level 100.
The [game calculation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/mon_stats.asm) uses twice the DV plus one for the individual value.
The tests use different DVs and EVs for the six stats to detect an error in their order.

The [damage tests](../tests/battles/rules/split.rs) use different Attack and Special Attack values.
[Fire Punch](https://www.polisheddex.app/moves/firepunch) is physical and [Shadow Ball](https://www.polisheddex.app/moves/shadowball) is special.
The [category by type](https://bulbapedia.bulbagarden.net/wiki/Move_category) gives the opposite result for these moves.
Tackle and Flamethrower keep their categories.

The [affection tests](../tests/battles/rules/affection.rs) check [survival, status recovery, evasion, and critical hits](https://bulbapedia.bulbagarden.net/wiki/Affection).
The [game thresholds](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/battle/affection_thresholds.asm) use friendship values of 180, 220, and 255.
Each test sets the random value for one effect.
The controls include a value immediately outside the range for success.

## Experience and new moves

The [experience tests](../tests/battles/level/experience.rs) use level 5 [Magikarp](https://www.polisheddex.app/pokemon/magikarp).
Its base experience is 20.
With the default XP formula, a wild knockout gives 14 points.
The [trainer bonus](https://bulbapedia.bulbagarden.net/wiki/Experience) increases this amount to 21.
One [Exp. Share](https://www.polisheddex.app/items/expshare) on the bench gives its holder 10 points.

The [effort tests](../tests/battles/level/effort.rs) use the [modern limits](https://bulbapedia.bulbagarden.net/wiki/Effort_values).
They check the last available point and the first point above each limit.
The maximum is 252 points for one stat and 510 points for one member.

The [new move tests](../tests/battles/level/learn.rs) use [Squirtle](https://www.polisheddex.app/pokemon/squirtle) and [Bulbasaur](https://www.polisheddex.app/pokemon/bulbasaur).
Squirtle can learn Water Gun at level 7.
Bulbasaur can learn PoisonPowder and Sleep Powder at level 13.
The tests check both offers, the selected slots, and the PP of each move.

## Battle results

The [exit tests](../tests/battles/exit.rs) check the party after each result.
The [map script](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/overworld/scripting.asm#L1260-L1292) selects the next operation.
The test stops before the game loads a map.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Escape](../tests/battles/exit/escape.rs) | A failed Speed check costs one turn. A trap permits another choice. | [Escape](https://bulbapedia.bulbagarden.net/wiki/Escape), [Mean Look](https://bulbapedia.bulbagarden.net/wiki/Mean_Look_(move)) |
| [Forfeit](../tests/battles/exit/forfeit.rs) | A trainer forfeit gives a loss. If the player declines, the same turn continues. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L906) |
| [Capture](../tests/battles/exit/rewards.rs) | A capture can give experience and permit evolution. Escape gives no experience. | [Game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L38) |
| [Natural Cure](../tests/battles/exit/rewards.rs) | The active member loses its burn after victory or capture. Illuminate has no such effect. | [Natural Cure](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)) |
| [Item transfers](../tests/battles/exit/restoration.rs) | Thief can put a wild item into the last available Bag slot. A full pocket prevents the transfer. | [Game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L244), [Thief](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)) |
| [Item restoration](../tests/battles/exit/restoration.rs) | A lost Metal Coat returns. A berry that the holder ate stays absent. | [Item backup](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L287-L323), [berry rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3183-L3201) |

### Post-battle abilities

Run `cargo battle post_battle::` for the [post-battle checks](../tests/battles/post_battle.rs).
The [map script](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/overworld/scripting.asm#L1262-L1295) starts the ability checks after a victory or capture.
The [outcome tests](../tests/battles/post_battle/outcomes.rs) also check an escape, a wild opponent that flees, a forfeit, and a defeat.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Pickup](../tests/battles/post_battle/pickup.rs) | The chance is 10%. The level and item roll select the reward. Two of the 100 rolls select the rare table. | [Pickup](https://bulbapedia.bulbagarden.net/wiki/Pickup_(Ability)#Outside_of_battle), [game tables](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/pickup_items.asm) |
| [Honey Gather](../tests/battles/post_battle/honey_gather.rs) | The chance starts at 5% and increases by five percentage points each ten levels. | [Honey Gather](https://bulbapedia.bulbagarden.net/wiki/Honey_Gather_(Ability)#Outside_of_battle), [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2343-L2349) |
| [Party order](../tests/battles/post_battle/party.rs) | Each eligible member gets a separate check. A level increase can change the reward. | [Party checks](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2297-L2378) |
| [Natural Cure](../tests/battles/post_battle/natural_cure.rs) | In this game, Natural Cure checks each party member after victory. It removes a status condition without restoring HP. | [Generations IV to VII](https://bulbapedia.bulbagarden.net/wiki/Natural_Cure_(Ability)#Generations_IV_to_VII), [party rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2297-L2334) |

The [Egg checks](../tests/battles/post_battle/eggs.rs) compare an Egg with a fainted member of the same species.
Both have zero HP. Only the hatched member can get a reward.
The [Egg flag](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L925-L950) is separate from HP.

Polished Crystal [uses a free bag slot](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L2380-L2388) if the member already holds an item.
The [capacity tests](../tests/battles/post_battle/destinations.rs) check the offered item, the quantity in the bag, and the message.
See the [test instructions](tests.md#post-battle-rewards) for the controls.
See [Honey Gather at the level limits](regressions.md#honey-gather-at-the-level-limits) for the failed checks.

### Knockouts and replacements

The [knockout tests](../tests/battles/faints.rs) check the result and the order of the messages.
If only one team has an available member, that team wins.
If both teams have available members, the game can request two replacements.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Double knockout](../tests/battles/faints/double.rs) | An ordinary draw is a loss for the player. In the Battle Tower, the first side to faint loses. | [Game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L774-L842) |
| [Liquid Ooze](../tests/battles/faints/double.rs) | With Giga Drain, the attacker faints first. With Leech Seed, the target faints first. | [Liquid Ooze](https://bulbapedia.bulbagarden.net/wiki/Liquid_Ooze_(Ability)#Effect) |
| [Contact damage](../tests/battles/faints/double.rs) | The attacker faints first after Iron Barbs, Aftermath, or Rocky Helmet. The tests use the Generation VI rule for Rocky Helmet. | [Iron Barbs](https://bulbapedia.bulbagarden.net/wiki/Iron_Barbs_(Ability)#Effect), [Rocky Helmet](https://bulbapedia.bulbagarden.net/wiki/Rocky_Helmet#Effect), [Game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1757-L1770) |
| [Wild encounter](../tests/battles/faints/wild.rs) | The player can try to escape after a knockout. Escape can fail. | [Choice](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L2477-L2490), [Speed check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L4838-L4900) |
| [Replacements](../tests/battles/faints/replacement.rs) | Both replacements enter before Intimidate applies. The slower weather ability sets the final weather. | [Entry sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L105-L192) |
| [Spikes](../tests/battles/faints/spikes.rs) | A knockout from Spikes can cause another replacement. A fainted Vulpix cannot start sun. | [Spikes](https://bulbapedia.bulbagarden.net/wiki/Spikes_(move)), [replacement loop](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L78-L192) |
| [Perish Song](../tests/battles/faints/perish.rs) | The count decreases to 0. Baton Pass transfers the count to a member with Soundproof. An ordinary switch removes the count. | [Perish Song](https://bulbapedia.bulbagarden.net/wiki/Perish_Song_(move)#Effect) |

## Link battles

The [link tests](../tests/battles/link.rs) run a game on each of two emulators.
Each game has a local party, a copy of the other party and its own cartridge memory.
The expected result for one trainer must agree with the result for the other trainer.
A win on one console requires a loss on the other.
A draw requires a draw on both consoles.

The numbers after the Japanese Pokémon Wiki links identify the article revisions in the [archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601).
[通信ケーブル](https://wiki.pokemonwiki.com/wiki/通信ケーブル) 668704 describes the cable.
[通信対戦](https://wiki.pokemonwiki.com/wiki/通信対戦) 683413 specifies the Set style, the restriction on Bag items and the option to forfeit.
The [Colosseum code](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L226-L275) disables switch offers before the battle.
It restores the options and loads the original party after the battle.
The tests start after both trainers enter the Colosseum.
The [Cable Club](#cable-club) and [Trade Center](#link-trades) have separate tests. The tests do not use physical hardware.

### Transfers and results

| Tests | Expected result | Game reference |
| --- | --- | --- |
| [Parties](../tests/battles/link/parties.rs) | The other console receives the trainer ID and the six party records. The value `0xfe` in a record survives the transfer. | [Party data](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L437-L471), [list of byte positions](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L364-L435), [receiver](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L33-L113) |
| [Actions](../tests/battles/link/choices.rs) | A move sends its slot number minus one. A switch sends its slot number plus three. Struggle sends 13. Forfeit sends 14. | [Action codes](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L360-L376), [battle header](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/serial.asm#L92-L142), [exchange](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L5868-L5937) |
| [Random values](../tests/battles/link/random.rs) | Each console uses the same ten initial bytes. After nine values, both games replace each byte `x` with `(5 × x + 1) mod 256`. The next value comes from the first position. | [Control bytes](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/serial_constants.asm#L8-L37), [copy to the second console](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L580-L599), [update](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L6361-L6422) |
| [Turns](../tests/battles/link/turns.rs) | At equal priority and Speed, an even byte selects the trainer with the internal clock. An odd byte selects the other trainer. Each side sees the same hit from a different position. | [Speed check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/home/battle.asm#L809-L862), [moves and turns](#moves-and-turns) |
| [Switches](../tests/battles/link/switches.rs) | A replacement requires another exchange. The second game must receive the selected slot. A member that survives a hit stays in battle. | [Replacement selection](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1031-L1078) |
| [Results](../tests/battles/link/results.rs) | A single forfeit gives a loss. Two forfeits give a draw. The game changes the total and the record for the other trainer once. The party gets its initial HP, PP and held items back. | [Result screen](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8196-L8233), [trainer record](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8461-L8484), [counter](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8629-L8648), [party recovery](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L261-L275) |

The [first save](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/menus/save.asm#L227-L242) sets the save flag and clears the link counters.
Each test uses new cartridge memory.
The [record screen](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8344-L8373) shows zero values if the save flag is clear.
The tests compare the values in cartridge memory.
The failure images show both displays.
The [entry tests](../tests/battles/link/entry.rs) read both copies of Koffing before the first move.
If Koffing has Levitate, Earthquake must do no damage on either console.
See the [entry results](regressions.md#levitate-at-the-start-of-a-link-battle) and the [ability comparisons](regressions.md#ability-records-on-the-two-consoles).

### When both final Pokémon faint

The [tests for two knockouts](../tests/battles/link/simultaneous.rs) change the clock role in each pair of tests.
The trainer whose last Pokémon faints first loses the battle.
See [ひんし](https://wiki.pokemonwiki.com/wiki/ひんし) 723198 and the [game decision](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L776-L841).
The order depends on the cause.

| Cause | Trainer who must lose | Reference |
| --- | --- | --- |
| Explosion | The user. This rule applies from Generation V. | [だいばくはつ](https://wiki.pokemonwiki.com/wiki/だいばくはつ) 689547 |
| Destiny Bond | The user of Destiny Bond. | [みちづれ](https://wiki.pokemonwiki.com/wiki/みちづれ) 689855 |
| Double-Edge or Struggle | The target of the attack. The recoil occurs after the hit. | [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353, [わるあがき](https://wiki.pokemonwiki.com/wiki/わるあがき) 738144 |
| Life Orb | The target of the attack. The item removes HP after the hit. | [いのちのたま](https://wiki.pokemonwiki.com/wiki/いのちのたま) 673268 |
| Rocky Helmet | The attacker. The holder loses from Sun and Moon version 1.1 in the standard games. | [ゴツゴツメット](https://wiki.pokemonwiki.com/wiki/ゴツゴツメット) 722167, [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3391-L3408) |
| Iron Barbs | The attacker. The Pokémon with the ability loses from Generation VII in the standard games. | [てつのトゲ](https://wiki.pokemonwiki.com/wiki/てつのトゲ) 679198, [さめはだ](https://wiki.pokemonwiki.com/wiki/さめはだ) 718399, [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L733-L745) |
| Aftermath | The attacker. The Pokémon with Aftermath loses from Generation VII in the standard games. | [ゆうばく](https://wiki.pokemonwiki.com/wiki/ゆうばく) 680133, [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/abilities.asm#L594-L609) |
| Liquid Ooze | The attacker. The Pokémon with Liquid Ooze loses from Generation VII in the standard games. | [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102, [game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L5191-L5208) |

For the last four causes, Polished Crystal explicitly [puts the attacker first](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L1757-L1772) in the order of the two knockouts.
The tests use that rule.
First check that both Pokémon have 0 HP on both consoles. See the [HP differences](regressions.md#link-knockouts-with-damage-from-an-ability).
Then check the [battle results](regressions.md#link-results-after-two-final-knockouts). In these failures, one console records a win and the other records a draw.

## Cable Club

The [entry tests](../tests/battles/link/club.rs) use the [room requests](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1850-L1863) and the [compatibility checks](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L2135-L2388).
The two trainers must select the same room.
The [change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L19) specifies protocol 5.
The [game IDs and protocol limits](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/serial_constants.asm#L46-L75) permit a trade between the standard and Faithful builds.
The Colosseum requires the same game ID and protocol.
The Trade Center requires each game to support the minimum trade version of the other game.
The tests use a copy of a connected console to check other version numbers.

The [option checks](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/ram_constants.asm#L114-L128) apply to link battles.
Both trainers must use the same settings for abilities, natures, perfect DVs, the move split, and effort.
The timing of evolution can differ.
The Trade Center accepts differences in these options.

[Mail](https://wiki.pokemonwiki.com/wiki/メール) 739285 can travel with a member in a retail trade.
The [Polished Crystal restriction](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L243) prevents Mail from entering the Trade Center.
The [receptionist](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/maps/PokeCenter2F.asm#L77-L117) checks the [full party](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L2821-L2840) before the connection.
An ordinary item in slot 6 must pass this check.
See the [corrections for trainer IDs and Mail](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L155).

## Link trades

The [trade tests](../tests/battles/link/trade.rs) use two emulators with separate cartridge memory.
The Japanese article numbers below refer to the same [archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601) as the link battle tests.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Parties](../tests/battles/link/trade/parties.rs) | Each console receives all occupied slots. The transfer preserves `0xfe` in a trainer ID or DV. The received member goes to the end of the party. | [Trainer IDs](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L155), [party transfer](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L364-L471), [new party member](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L448-L512) |
| [Summaries](../tests/battles/link/trade/summary.rs) | Show the selected member. Use the length of the selected party to find the last slot. Opening a summary sends no offer. | [Partner selection](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L748-L829), [failures with different party sizes](regressions.md#trade-summaries-with-unequal-party-sizes) |
| [Eligibility](../tests/battles/link/trade/eligibility.rs) | Each trainer must keep at least one member that can battle. An Egg or a fainted member cannot meet this condition. One HP is sufficient. | [Party check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1121-L1250) |
| [Confirmation](../tests/battles/link/trade/confirmation.rs) | Both trainers must accept. If either trainer cancels, both keep the original parties and saves. | [Confirmation](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1308-L1428) |
| [Records](../tests/battles/link/trade/records.rs) | Keep the original trainer, nickname, moves, PP, and stat data. Set friendship to 70. For an Egg, keep the hatch cycles and do not register the species. Check both saves. | [通信交換](https://wiki.pokemonwiki.com/wiki/通信交換) 723736, [なつき度](https://wiki.pokemonwiki.com/wiki/なつき度) 736873, [Egg check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/move_mon.asm#L500-L512), [save procedure](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/menus/save.asm#L36-L46) |
| [Repeated trades](../tests/battles/link/trade/sessions.rs) | A new offer uses the current party. Both trainers must agree to leave. The completion value is 0 for an ordinary trade, 1 for Mew, and 2 for Celebi. Mew has priority. | [Exchange and completion](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/link/link.asm#L1429-L1687) |

### Trade evolution

The [evolution tests](../tests/battles/link/trade/evolution.rs) cover all 17 `EVOLVE_TRADE` entries in the [evolution table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm).
The [game guide](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L15-L21) gives the evolution methods.
For a direct trade evolution, do not give the member a Linking Cord.
For each control, give the member an Everstone.
The [Everstone article](https://wiki.pokemonwiki.com/wiki/かわらずのいし) 739236 gives a Kadabra exception from generation IV.
These tests use the generation II rule for Kadabra. See the [trade check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L153-L168).

For an evolution that needs a held item, repeat the trade without the item.
For example, [Metal Coat](https://wiki.pokemonwiki.com/wiki/メタルコート) 713566 applies to Onix and Scyther.
After evolution, check the species, form, and [removal of the item](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L296-L302).
Load the saved party and check the same fields.
A cancellation must leave the item with the original member.

## Effects at the end of the turn

Use the `before_residual` snapshot to exclude damage from the moves.
Compare this snapshot with `after` to check the effects at the end of the turn.
The [sequence tests](../tests/battles/end_turn/order.rs) also check the order of the messages.
The [game routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L1-L74) checks for knockouts between groups of effects.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Poison](../tests/battles/end_turn/poison.rs) | Bad poison starts at 1/16 of maximum HP. The counter increases to 15. | [Poison](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)#Effect) |
| [Poison Heal](../tests/battles/end_turn/poison.rs) | The counter increases even at full HP. Recovery stays at 1/8 of maximum HP. | [Poison Heal](https://bulbapedia.bulbagarden.net/wiki/Poison_Heal_(Ability)#Effect) |
| [Black Sludge](../tests/battles/end_turn/black_sludge.rs) | Magic Guard prevents damage to the holder. | [Black Sludge](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge#Effect) |
| [Traps](../tests/battles/end_turn/trapping.rs) | Magic Guard prevents damage after the hit. The trap still ends. | [Magic Guard](https://bulbapedia.bulbagarden.net/wiki/Magic_Guard_(Ability)#Effect) |
| [Trap damage](../tests/battles/end_turn/trap_damage.rs) | The damage after the hit is 1/8 of maximum HP per turn. Grip Claw gives seven damage turns. The next turn releases the target. | [Wrap](https://www.psypokes.com/dex/techdex/035), [Grip Claw](https://bulbapedia.bulbagarden.net/wiki/Grip_Claw#Effect) |
| [Binding Band](../tests/battles/items/binding_band.rs) | The item changes the damage fraction to 1/6. The current HP cannot change the fraction. | [Binding](https://wiki.pokemonwiki.com/wiki/バインド) 690285, [Binding Band](https://wiki.pokemonwiki.com/wiki/しめつけバンド) 608879, [game change ffe923da](https://github.com/Rangi42/polishedcrystal/commit/ffe923dad02d080511c165179de12895c32054bc) |
| [Orbs](../tests/battles/end_turn/orbs.rs) | The status starts after the first turn. Damage starts after the second turn. | [Flame Orb](https://bulbapedia.bulbagarden.net/wiki/Flame_Orb#Effect), [Toxic Orb](https://bulbapedia.bulbagarden.net/wiki/Toxic_Orb#Effect) |
| [Screens](../tests/battles/end_turn/timers.rs) | Light Clay increases the duration of Reflect and Light Screen from five turns to eight. Safeguard lasts five turns. | [Light Clay](https://bulbapedia.bulbagarden.net/wiki/Light_Clay#Effect), [Safeguard](https://bulbapedia.bulbagarden.net/wiki/Safeguard_(move)#Effect) |
| [Trick Room](../tests/battles/end_turn/timers.rs) | Normal Speed order returns on turn 6. | [Trick Room](https://bulbapedia.bulbagarden.net/wiki/Trick_Room_(move)#Effect) |

## Special wild battles

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Escape rolls](../tests/battles/wild/speed.rs) | A roll at the limit succeeds. The next consecutive attempt adds 30. | [Crystal escape code](https://github.com/pret/pokecrystal/blob/master/engine/battle/core.asm#L3590-L3648) |
| [Roaming opponents](../tests/battles/wild/roaming.rs) | A trap or sleep can prevent escape. Damage remains after escape. | [Roaming Pokémon](https://bulbapedia.bulbagarden.net/wiki/Roaming_Pok%C3%A9mon#Generation_II) |
| [Unidentified ghosts](../tests/battles/wild/ghost.rs) | The player cannot attack. A visible Gastly can attack and receive attacks. | [Pokémon Tower](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_Tower) |
| [Roar and Teleport](../tests/battles/wild/restrictions.rs) | Roar removes the target. Teleport removes the user. Special battle rules can prevent both effects. | [Roar](https://bulbapedia.bulbagarden.net/wiki/Roar_(move)), [Teleport](https://bulbapedia.bulbagarden.net/wiki/Teleport_(move)), [battle types](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/battle_constants.asm#L151-L155) |
| [Contest](../tests/battles/contest.rs) | Only one member enters. The Pokédex records both catches. The player keeps one entry. | [Bug-Catching Contest](https://bulbapedia.bulbagarden.net/wiki/Bug-Catching_Contest) |
| [Safari](../tests/battles/safari.rs) | Bait reduces the rate. A rock increases the rate. The timers change the escape limit. | [Generation I Safari rules](https://bulbapedia.bulbagarden.net/wiki/Kanto_Safari_Zone#Generation_I) |

The [general escape guide](https://bulbapedia.bulbagarden.net/wiki/Escape) includes the current attempt in the bonus.
The Crystal code adds the bonus after a failure.
The tests use the Crystal rule.
For Speed values of 50 and 150, the first limit is 43.
The second limit is 73.

The [Polished Crystal record](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8389-L8419) also stores status.
Bad poison becomes ordinary poison.
The [game ball table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L223-L233) gives the Safari Ball a factor of 2.
The Park Ball has a factor of 1.5.

## Types, status, and abilities

The [type tests](../tests/battles/type_chart.rs) use the [Generation VI type chart](https://pokemondb.net/type).
Each of the 324 pairs has a standard test and an [inverse test](https://bulbapedia.bulbagarden.net/wiki/Inverse_Battle).
Each chart has four more tests for the combined effect of two types.
In an inverse battle, a resistance or immunity becomes a weakness.
A weakness becomes a resistance.
A neutral matchup stays neutral.

These tests call `BattleCheckTypeMatchup` in the emulator.
They do not display a battle.
The [immunity tests](../tests/battles/immunities.rs) also check damage and status in complete turns.
The [inverse battles](../tests/battles/rules/inverse.rs) check the effect of a type change on moves, items, and abilities.
For example, Earthquake can hit a Flying type.
Levitate and Air Balloon still prevent the hit.
A Flying type still avoids Spikes.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Action limits](../tests/battles/status.rs) | Confusion can cause damage to the user instead of a move. Sleep can prevent a move. A burn decreases physical damage. | [Confusion](https://bulbapedia.bulbagarden.net/wiki/Confusion_(status_condition)), [Sleep](https://bulbapedia.bulbagarden.net/wiki/Sleep_(status_condition)), [Burn](https://bulbapedia.bulbagarden.net/wiki/Burn_(status_condition)) |
| [Speed](../tests/battles/order.rs) | Paralysis decreases Speed by half. A burn does not change Speed. | [Paralysis](https://bulbapedia.bulbagarden.net/wiki/Paralysis_(status_condition)) |
| [End of a turn](../tests/battles/end_turn.rs) | Leftovers restores HP before damage from a burn. Poison damage precedes burn damage. A final knockout stops subsequent effects. | [Game sequence](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/endturn.asm#L4-L32) |
| [Status](../tests/battles/status.rs) | Poison removes 1/8 of maximum HP each turn. A burn removes 1/16. The damage from bad poison increases. | [Poison](https://bulbapedia.bulbagarden.net/wiki/Poison_(status_condition)), [Burn](https://bulbapedia.bulbagarden.net/wiki/Burn_(status_condition)) |
| [Random values](../tests/battles/rng.rs) | Thunder Wave has 90% accuracy. Paralysis prevents an action in 25% of attempts. | [Thunder Wave](https://pokemondb.net/move/thunder-wave) |
| [Abilities](../tests/battles/abilities.rs) | Each pair changes one ability. For example, water damage becomes a gain in HP with Water Absorb. | [Water Absorb](https://pokemondb.net/ability/water-absorb), [Volt Absorb](https://pokemondb.net/ability/volt-absorb), [Flash Fire](https://pokemondb.net/ability/flash-fire) |
| [Ability limits](../tests/battles/abilities.rs) | Mold Breaker permits a Ground move to hit a target with Levitate. | [Levitate](https://pokemondb.net/ability/levitate), [Mold Breaker](https://pokemondb.net/ability/mold-breaker) |
| [Status prevention](../tests/battles/abilities.rs) | Vital Spirit prevents sleep. Own Tempo prevents confusion. | [Vital Spirit](https://pokemondb.net/ability/vital-spirit), [Own Tempo](https://pokemondb.net/ability/own-tempo) |
| [Stat changes](../tests/battles/abilities.rs) | Clear Body prevents a decrease from Intimidate. Contrary changes a decrease to an increase. | [Clear Body](https://pokemondb.net/ability/clear-body), [Contrary](https://pokemondb.net/ability/contrary) |

### Ability controls

The [ability index](abilities.md) links to the tests for each ability.
Use [PolishedDex](https://www.polisheddex.app/abilities) to check game changes and the abilities for a species.
Use the [standard ability list](https://pokemondb.net/ability) to compare the rules.
Refer to the [separate tests](regressions.md) for the differences.

| Ability | Rule and control | Reference |
| --- | --- | --- |
| Chlorophyll | Sun doubles Speed. The time of day alone does not change Speed. | [Chlorophyll](https://pokemondb.net/ability/chlorophyll) |
| Cursed Body | Count the turn that causes the effect as the first turn. | [Cursed Body](https://bulbapedia.bulbagarden.net/wiki/Cursed_Body_(Ability)) |
| Honey Gather | The level changes the probability of a new item after victory. | [Honey Gather](https://bulbapedia.bulbagarden.net/wiki/Honey_Gather_(Ability)) |
| Berserk | A hit must decrease HP from above half to half or less. | [Berserk](https://www.polisheddex.app/abilities/berserk) |
| Technician | A move with power 60 gets the increase. A move with power 80 does not. | [Technician](https://pokemondb.net/ability/technician) |
| Fluffy | Contact decreases damage. Fire increases damage. A Fire move with contact has both effects. | [Fluffy](https://pokemondb.net/ability/fluffy) |
| Infiltrator | The attack can hit a member behind a substitute. | [Infiltrator](https://pokemondb.net/ability/infiltrator) |
| Sniper | The damage increase applies only to critical hits. | [Sniper](https://www.polisheddex.app/abilities/sniper) |

## Battle Tower

The [Tower tests](../tests/battles/rules/tower.rs) check the [item restriction](https://bulbapedia.bulbagarden.net/wiki/Battle_Tower_(Generation_II)) for both trainers.
The [game entry routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/events/battle_tower/battle_tower.asm) selects the Set style.
The tests start after team selection.
The controls use the same teams in standard battles.
They check XP, EVs, the trainer prize, switch offers, affection, and map weather.

## Map weather

The [map tests](../tests/battles/rules/weather.rs) use [local conditions](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L8874-L8928) and the [daily schedule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/events/overcast.asm).
The tests assume that the Slowpoke have returned to Azalea Town and that the lake is open to civilians.
On Route 33, rain starts on Sunday, Tuesday, Thursday, and Saturday.
At the Lake of Rage, rain starts on the other three days.
The tests check all seven days at both locations.

The game starts a [sandstorm](https://bulbapedia.bulbagarden.net/wiki/Sandstorm_(weather_condition)) on the south part of Rugged Road.
It starts [hail](https://bulbapedia.bulbagarden.net/wiki/Hail_(weather_condition)) on the peak of Mt. Silver and inside Snowtop Mountain.
The tests use nearby maps for controls.
Map weather has no time limit.
A different weather move can replace it.

## Weather in battle

The [weather tests](../tests/battles/weather.rs) use a separate battle for each condition.
Use `t.hits[0].damage()` for the HP that an attack removes.
Use `t.before_residual` to check HP before the weather can change it.
Use `t.after` to check HP after the weather effect.

| Test group | Expected result | Reference |
| --- | --- | --- |
| [Duration](../tests/battles/weather/duration.rs) | A move or an ability starts five turns of weather. The applicable rock increases the duration to eight turns. The same weather cannot start again before it ends. | [Heat Rock](https://bulbapedia.bulbagarden.net/wiki/Heat_Rock), [Damp Rock](https://bulbapedia.bulbagarden.net/wiki/Damp_Rock), [Smooth Rock](https://bulbapedia.bulbagarden.net/wiki/Smooth_Rock), [Icy Rock](https://bulbapedia.bulbagarden.net/wiki/Icy_Rock) |
| [Order](../tests/battles/weather/order.rs) | The slower ability sets the final weather on entry. For moves, the last move sets the weather. Trick Room reverses the order of these moves. | [Drizzle](https://bulbapedia.bulbagarden.net/wiki/Drizzle_(Ability)#Effect), [Sand Stream](https://bulbapedia.bulbagarden.net/wiki/Sand_Stream_(Ability)#Effect) |
| [Changes](../tests/battles/weather/transition.rs) | If hail or sand removes the last HP from Koffing, Neutralizing Gas ends. The next weather cannot cause a second loss of HP. | [Polished Crystal change](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L141) |
| [Damage](../tests/battles/weather/damage.rs) | Hail and sand remove 1/16 of maximum HP. The minimum is 1 HP. Dig prevents damage. Skill Swap isolates the effect of an ability from type immunity. | [Hail](https://bulbapedia.bulbagarden.net/wiki/Hail_(weather_condition)), [Sand](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L56), [Dig](https://bulbapedia.bulbagarden.net/wiki/Dig_(move)#Effect), [Safety Goggles](https://bulbapedia.bulbagarden.net/wiki/Safety_Goggles) |
| [Power](../tests/battles/weather/power.rs) | Sun increases Fire damage by 50 percent and halves Water damage. Rain reverses these effects. Dragon Claw gives the same damage in both conditions. | [Weather](https://bulbapedia.bulbagarden.net/wiki/Weather#In_battle) |
| [Defense](../tests/battles/weather/defense.rs) | Sand increases Special Defense by 50 percent for Rock types. Hail increases Defense by 50 percent for Ice types. Psystrike uses Defense. | [Sand](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#L68), [Hail](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L676), [Defense bonus](https://bulbapedia.bulbagarden.net/wiki/Snow#Effects) |
| [Attack bonuses](../tests/battles/weather/boosts.rs) | Sand Force gives a 30 percent bonus to Rock, Ground, and Steel moves. Solar Power increases Special Attack by 50 percent in sun. | [Sand Force](https://bulbapedia.bulbagarden.net/wiki/Sand_Force_(Ability)), [Solar Power](https://bulbapedia.bulbagarden.net/wiki/Solar_Power_(Ability)) |
| [Cloud Nine](../tests/battles/weather/cloud_nine.rs) | Weather effects stop. The timer continues. When Golduck leaves, the weather effects can start again. Damp has no such effect. | [Cloud Nine](https://bulbapedia.bulbagarden.net/wiki/Cloud_Nine_(Ability)#Effect) |
| [Mega Sol](../tests/battles/weather/mega_sol.rs) | The moves of Meganium use the rules for sunlight. The moves of the other side use the actual weather. | [Polished Crystal change](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L104), [Mega Sol](https://bulbapedia.bulbagarden.net/wiki/Mega_Sol_(Ability)#Effect) |
| [Solar Beam](../tests/battles/weather/solar_beam.rs) | Sun removes the charge turn and saves the Power Herb. Rain, sand, and hail decrease base power to 60. | [Solar Beam](https://bulbapedia.bulbagarden.net/wiki/Solar_Beam_(move)#Effect), [Results](regressions.md#solar-beam-in-adverse-weather) |
| [Leaf Guard](../tests/battles/weather/leaf_guard.rs) | Sun prevents a new status from moves and held items. Rest fails. An existing burn stays. | [Leaf Guard](https://bulbapedia.bulbagarden.net/wiki/Leaf_Guard_(Ability)#Effect) |
| [Freeze](../tests/battles/weather/freeze.rs) | Sunlight prevents a new freeze. The usual thaw check still applies to a frozen target. | [Freeze](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)#Effect) |

## Items and field conditions

The [held item index](items.md) includes 136 items with an effect code in the [item table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm).
The experience routine also uses the item ID for Exp. Share.
The [evolution tests](#evolution-items) include items that have no effect code in that table.

Use the [Polished Crystal item list](https://www.polisheddex.app/items) for the game descriptions.
The [Macho Brace](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace#Effect) and the six [Power items](https://bulbapedia.bulbagarden.net/wiki/Power_item#Effect) decrease Speed by half.
The Cleanse Tag tests call the encounter routine with a specified rate.
The Smoke Ball tests use the Run command in a wild battle.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Magnet](../tests/battles/items/magnet.rs) and the other type items | The item adds 20% to the power of a move of the applicable type. Other types get no increase. | [Type items](https://bulbapedia.bulbagarden.net/wiki/Type-enhancing_item) |
| [Assault Vest](../tests/battles/items/assault_vest.rs) | The vest decreases special damage. It prevents the selection of a status move. | [Assault Vest](https://pokemondb.net/item/assault-vest) |
| [Power Anklet](../tests/battles/items/power_anklet.rs) and [Macho Brace](../tests/battles/items/macho_brace.rs) | Magikarp gives one Speed effort value. The anklet adds eight. The brace doubles the base value. Both items must decrease Speed by half. | [Magikarp](https://www.polisheddex.app/pokemon/magikarp), [Power items](https://bulbapedia.bulbagarden.net/wiki/Power_item), [Macho Brace](https://bulbapedia.bulbagarden.net/wiki/Macho_Brace) |
| [Exp. Share](../tests/battles/items/exp_share.rs) and [Lucky Egg](../tests/battles/items/lucky_egg.rs) | Exp. Share gives experience to an inactive holder. Lucky Egg increases the experience of the active holder. | [Exp. Share](https://pokemondb.net/item/exp-share), [Lucky Egg](https://pokemondb.net/item/lucky-egg) |
| [Amulet Coin](../tests/battles/items/amulet_coin.rs) | An active holder doubles the prize after a trainer battle. An inactive holder gives no increase. | [Amulet Coin](https://pokemondb.net/item/amulet-coin) |
| [Soothe Bell](../tests/battles/items/soothe_bell.rs) | The bell increases the friendship gain at a new level. The maximum value stays at 255. | [Soothe Bell](https://pokemondb.net/item/soothe-bell) |
| [Smoke Ball](../tests/battles/items/smoke_ball.rs) and [Run](../tests/battles/wild.rs) | A slow holder can escape on a roll that prevents escape without the item. | [Smoke Ball](https://pokemondb.net/item/smoke-ball), [Escape](https://bulbapedia.bulbagarden.net/wiki/Escape) |
| [Flower Mail](../tests/battles/items/flower_mail.rs) and the other Mail items | Thief and Trick cannot transfer Mail. Both can transfer a Metal Coat. | [Mail](https://bulbapedia.bulbagarden.net/wiki/Mail) |
| [Pomeg Berry](../tests/battles/items/pomeg_berry.rs) and the other effort value Berries | Bug Bite leaves the Berry in place. Knock Off removes it. | [Game item table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm) |
| [Oran](../tests/battles/items/oran_berry.rs), [Leppa](../tests/battles/items/leppa_berry.rs), and [Sitrus](../tests/battles/items/sitrus_berry.rs) Berries | Oran Berry restores 10 HP. Leppa Berry restores 10 PP at zero PP. Sitrus Berry restores 1/4 of maximum HP. | [Oran Berry](https://pokemondb.net/item/oran-berry), [Leppa Berry](https://pokemondb.net/item/leppa-berry), [game features](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FEATURES.md#battle-mechanics) |
| [Focus Sash](../tests/battles/items/focus_sash.rs) and [Air Balloon](../tests/battles/items/air_balloon.rs) | Focus Sash needs full HP. Air Balloon loses its effect after a direct hit. | [Focus Sash](https://pokemondb.net/item/focus-sash), [Air Balloon](https://pokemondb.net/item/air-balloon) |
| [Black Sludge](../tests/battles/items/black_sludge.rs) and [Leftovers](../tests/battles/items/leftovers.rs) | Black Sludge restores HP for a Poison type. Other types can lose HP. | [Black Sludge](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge), [Leftovers](https://bulbapedia.bulbagarden.net/wiki/Leftovers) |
| [Spikes](../tests/battles/moves/spikes.rs), [Toxic Spikes](../tests/battles/moves/toxic_spikes.rs) | A change of member activates Spikes for a target on the ground. The number of layers changes the effect. | [Spikes](https://pokemondb.net/move/spikes), [Toxic Spikes](https://pokemondb.net/move/toxic-spikes), [Rapid Spin](https://pokemondb.net/move/rapid-spin) |
| [Reflect](../tests/battles/moves/reflect.rs), [Light Screen](../tests/battles/moves/light_screen.rs) | Reflect and Light Screen last five turns. Light Clay increases the duration to eight turns. | [Reflect](https://pokemondb.net/move/reflect), [Light Screen](https://pokemondb.net/move/light-screen) |
| [Rain Dance](../tests/battles/moves/rain_dance.rs), [Sunny Day](../tests/battles/moves/sunny_day.rs) | Weather moves have a five-turn limit. The correct rock extends the effect. Some types prevent weather damage. | [Rain Dance](https://pokemondb.net/move/rain-dance), [Sunny Day](https://pokemondb.net/move/sunny-day), [Hail](https://pokemondb.net/move/hail), [Sandstorm](https://pokemondb.net/move/sandstorm) |

### Mail and Knock Off

In [generations III through V](https://bulbapedia.bulbagarden.net/wiki/Mail), Knock Off can remove Mail.
The [item loss routine](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1460-L1479) in Polished Crystal gives Mail special protection.
The tests use this game rule for Knock Off.
The control checks that Knock Off removes a Metal Coat.

## Item ownership

Use `cargo battle ownership::` to check which Pokémon keeps an item.
The [tests](../tests/battles/ownership.rs) check the active Pokémon and its party record.
A wild opponent has no Trainer party record.
The tests for each side start separate battles.

| Tests | Expected result | Reference |
| --- | --- | --- |
| [Trick](../tests/battles/ownership/trick.rs) | Trick exchanges identical items. Sticky Hold protects even an empty target slot. | [Trick](https://bulbapedia.bulbagarden.net/wiki/Trick_(move)#Effect), [Sticky Hold](https://bulbapedia.bulbagarden.net/wiki/Sticky_Hold_(Ability)#In_battle) |
| [Thief](../tests/battles/ownership/thief.rs) | A knockout ends Sticky Hold. The attacker must survive damage from contact to take the item. | [Thief](https://bulbapedia.bulbagarden.net/wiki/Thief_(move)#Generation_V) |
| [Knock Off](../tests/battles/ownership/knock_off.rs) | Sticky Hold protects the item. It does not prevent the damage increase. | [Knock Off](https://bulbapedia.bulbagarden.net/wiki/Knock_Off_(move)#Effect) |
| [Pickpocket](../tests/battles/ownership/pickpocket.rs) | Pickpocket needs contact and an empty slot in a Trainer battle. It can take back an item after Thief. | [Pickpocket](https://bulbapedia.bulbagarden.net/wiki/Pickpocket_(Ability)#In_battle) |
| [Substitute](../tests/battles/ownership/substitute.rs) | A hit on a substitute cannot transfer an item. This rule also applies if the hit breaks the substitute. | [Substitute](https://bulbapedia.bulbagarden.net/wiki/Substitute_(move)#Effect), [Infiltrator](https://bulbapedia.bulbagarden.net/wiki/Infiltrator_(Ability)#Effect) |
| [Unburden](../tests/battles/ownership/unburden.rs) | Item loss doubles Speed. Receipt of a replacement item ends the effect. | [Unburden](https://bulbapedia.bulbagarden.net/wiki/Unburden_(Ability)#Effect) |
| [Armor Suit](../tests/battles/ownership/armor_suit.rs) | If either Pokémon is Mewtwo, the item must stay with its holder. | [Game rule](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L1458-L1468) |

### Item use after a transfer

The [Trick](../tests/battles/ownership/trick.rs) and [Thief](../tests/battles/ownership/thief.rs) tests check the next action after a transfer.
For example, Snorlax has 117 of 235 HP.
A Sitrus Berry adds 58 HP before Belly Drum.
Belly Drum then costs 117 HP and leaves 58 HP.

The tests use the order of events in [Pokémon Showdown](https://github.com/smogon/pokemon-showdown/tree/master/sim) as an independent reference.
The comparison used [@pkmn/sim 0.11.3](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3) for generations VI through IX.
The Rust tests use only the game and the emulator.
See [Trick](regressions.md#berry-use-after-trick) and [Thief](regressions.md#berry-use-during-thief) for the results on the reference game.

### Wild items and the bag

The [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L244) gives a special rule for Thief and Pickpocket.
If the user already holds an item, the bag can receive the wild item.
The [pocket tests](../tests/battles/ownership/wild.rs) check the last free slot and the quantity limit of 99.
The [pocket limits](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/item_data_constants.asm#L43-L46) apply separately.

The [capture tests](../tests/battles/ownership/capture.rs) check the item on the new member in the party or the box.
They also check the original holder and the bag.
The [restoration tests](../tests/battles/ownership/restoration.rs) check each party slot after an escape or a forfeit.
The game [restores Focus Sash](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L3183-L3200) even if the user later takes a Berry and eats it.

## Bag items

The [Bag index](bag.md) includes the 85 items with a Use command in the battle menu.
The last column of the [item table](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/attributes.asm) specifies this command.
The [held item tests](items.md) check a different use of some of these items.
For example, the player can select an Oran Berry in the Bag before the holder would use it.

The [inventory tests](../tests/battles/inventory.rs) check the pocket quantities and the active member.
Each item test uses the game effect routine.
After a refusal, the quantity must stay the same.
The player must have another choice in the same turn.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Potion](../tests/battles/bag/potion.rs), [Super Potion](../tests/battles/bag/super_potion.rs), [Hyper Potion](../tests/battles/bag/hyper_potion.rs) | These items restore 20, 60, and 120 HP. A member at full HP cannot use them. | [Potion](https://pokemondb.net/item/potion), [Super Potion](https://pokemondb.net/item/super-potion), [Hyper Potion](https://pokemondb.net/item/hyper-potion) |
| [Max Potion](../tests/battles/bag/max_potion.rs) and [Full Restore](../tests/battles/bag/full_restore.rs) | Both restore all HP. Only Full Restore also cures a burn. | [Max Potion](https://pokemondb.net/item/max-potion), [Full Restore](https://pokemondb.net/item/full-restore) |
| [Antidote](../tests/battles/bag/antidote.rs) and [Full Heal](../tests/battles/bag/full_heal.rs) | An Antidote cures both types of poison. Full Heal also cures other status conditions. | [Antidote](https://pokemondb.net/item/antidote), [Full Heal](https://pokemondb.net/item/full-heal) |
| [Revive](../tests/battles/bag/revive.rs) and [Max Revive](../tests/battles/bag/max_revive.rs) | Revive restores half of maximum HP after a knockout. Max Revive restores all HP. Both require a member that fainted. | [Revive](https://pokemondb.net/item/revive), [Max Revive](https://pokemondb.net/item/max-revive) |
| [Energy Root](../tests/battles/bag/energy_root.rs) and [Heal Powder](../tests/battles/bag/heal_powder.rs) | Bitter medicine decreases friendship. A Potion and Full Heal keep the original value. | [Energy Root](https://pokemondb.net/item/energy-root), [Heal Powder](https://pokemondb.net/item/heal-powder) |
| [Ether](../tests/battles/bag/ether.rs) and [Elixir](../tests/battles/bag/elixir.rs) | An Ether restores 10 PP to one move. An Elixir restores 10 PP to each move. Neither can exceed maximum PP. | [Ether](https://pokemondb.net/item/ether), [Elixir](https://pokemondb.net/item/elixir) |
| [X Attack](../tests/battles/bag/x_attack.rs) and [X Accuracy](../tests/battles/bag/x_accuracy.rs) | Each item increases one stat by two stages. Other stats stay the same. | [X Attack](https://pokemondb.net/item/x-attack), [X Accuracy](https://pokemondb.net/item/x-accuracy) |
| [Liechi Berry](../tests/battles/bag/liechi_berry.rs) and 12 other Berries | The Bag permits the selection. The game refuses the item. An Oran Berry works on the same target. | [Effect list](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/effects.asm#L83-L95) |

### Capture rates

The [capture tests](../tests/battles/capture.rs) check the outcome and the party record.
The [rate tests](../tests/battles/support/capture.rs) read `wFinalCatchRate` before the game checks for a critical capture.
This value is an input to the shake checks.
It is not a percentage.
At full HP, a healthy [Eevee](https://www.polisheddex.app/pokemon/eevee) has a base catch rate of 45 and a usual modified rate of 15.

The [HP and status tests](../tests/battles/capture/rate.rs) use the [capture formula](https://www.dragonflycave.com/mechanics/gen-vi-vii-capturing).
For a Poké Ball, multiply the base rate by `(3 × maximum HP − 2 × current HP) / (3 × maximum HP)`.
Multiply this result by 2.5 for sleep or freeze.
Use 1.5 for burn, poison, or paralysis.
Round down to an integer.
The game limits the result to the range from 1 to 255.

The [shake tests](../tests/battles/capture/shakes.rs) use [Magikarp](https://www.polisheddex.app/pokemon/magikarp) with full HP.
Its base rate is 255 and its modified rate is 85.
The [game formula](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle_anims/pokeball_wobble.asm) gives a limit of 208 for each shake.
The tests compare rolls of 207 and 208.
They also check each message when the target escapes.

The [critical capture tests](../tests/battles/capture/critical.rs) use one [shake check](https://bulbapedia.bulbagarden.net/wiki/Catch_rate#Critical_capture) for a critical capture and four for a normal capture.
The [game thresholds](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L127-L185) use lower species counts than the standard games.
The tests check both sides of the five limits and the effect of the [Catch Charm](https://www.polisheddex.app/items/catchcharm).
Use the final rate for the critical capture check. See [game change b9f0bc5b](https://github.com/Rangi42/polishedcrystal/commit/b9f0bc5b9887bc0ff56714a2def9d98f096650fa).
See the [maximum HP results](regressions.md#maximum-hp-in-the-catch-rate) for the separate division problem.

The [storage tests](../tests/battles/capture/storage.rs) check the [transfer to a PC box](https://bulbapedia.bulbagarden.net/wiki/Caught_Pok%C3%A9mon).
With a full party, the [box](https://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_Storage_System) restores HP and PP and removes status conditions.
With one party slot free, the new member keeps its HP, PP, and status.
Both records keep the held item.
The [Pokédex tests](../tests/battles/capture/pokedex.rs) check the seen and caught flags for each form.

Use the [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L770-L771) for the Timer Ball and Nest Ball formulas.
[PolishedDex](https://www.polisheddex.app/tools/catchrate) gives the general effects of HP and status.
See the [Level Ball results](regressions.md#level-ball) for targets at level 64 and above.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Dusk Ball](../tests/battles/bag/dusk_ball.rs) | Night and evening give three times the rate outdoors. Daylight gives no increase outdoors. | [Dusk Ball](https://www.polisheddex.app/items/duskball) |
| [Love Ball](../tests/battles/bag/love_ball.rs) | Members of the same species with opposite sexes give eight times the rate. | [Love Ball](https://www.polisheddex.app/items/loveball) |
| [Level Ball](../tests/battles/bag/level_ball.rs) | A higher level doubles the rate. At twice and four times the target level, the multipliers are four and eight. Equality gives no bonus. | [Generation VII rule](https://wiki.pokemonwiki.com/wiki/レベルボール) 730088, [game description](https://www.polisheddex.app/items/levelball) |
| [Timer Ball](../tests/battles/bag/timer_ball.rs) | The rate reaches four times the initial value after ten turns. The rate must stay at that limit. | [Timer Ball](https://www.polisheddex.app/items/timerball) |
| [Lure Ball](../tests/battles/bag/lure_ball.rs) | The standard build gives five times the rate for fishing. Surf and land give no increase. | [Rule for each build](#lure-ball-in-each-build) |
| [Quick Ball](../tests/battles/bag/quick_ball.rs) | The first turn gives five times the usual rate. The next turn gives no increase. | [Quick Ball](https://www.polisheddex.app/items/quickball) |
| [Fast Ball](../tests/battles/bag/fast_ball.rs) | A base Speed of 100 or more gives four times the usual rate. | [Fast Ball](https://www.polisheddex.app/items/fastball), [Mew](https://www.polisheddex.app/pokemon/mew) |
| [Moon Ball](../tests/battles/bag/moon_ball.rs) | Clefairy and Eevee can evolve with a Moon Stone. Squirtle cannot. | [Moon Ball](https://www.polisheddex.app/items/moonball), [Eevee](https://www.polisheddex.app/pokemon/eevee) |
| [Dive Ball](../tests/battles/bag/dive_ball.rs) and [Net Ball](../tests/battles/bag/net_ball.rs) | Surf and a rod give the Dive Ball bonus. The Net Ball bonus requires a Water or Bug type. | [Dive Ball](https://www.polisheddex.app/items/diveball), [Net Ball](https://www.polisheddex.app/items/netball) |
| [Repeat Ball](../tests/battles/bag/repeat_ball.rs) | A previous capture increases the rate. The first capture gets no increase. | [Repeat Ball](https://www.polisheddex.app/items/repeatball) |
| [Dream Ball](../tests/battles/bag/dream_ball.rs) | Sleep gives an extra multiplier of four. Freeze gives only the usual status increase. | [Dream Ball](https://www.polisheddex.app/items/dreamball) |
| [Heavy Ball](../tests/battles/bag/heavy_ball.rs) | The rate increases for Snorlax and decreases for Eevee. A failed throw must preserve the original rate. | [Heavy Ball](https://www.polisheddex.app/items/heavyball), [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L142) |
| [Friend Ball](../tests/battles/bag/friend_ball.rs) and [Heal Ball](../tests/battles/bag/heal_ball.rs) | Friend Ball sets friendship to 150. Heal Ball restores HP and PP and cures status. | [Friend Ball](https://bulbapedia.bulbagarden.net/wiki/Friend_Ball), [Heal Ball](https://bulbapedia.bulbagarden.net/wiki/Heal_Ball) |

### Lure Ball in each build

[Game change 81ab797b](https://github.com/Rangi42/polishedcrystal/commit/81ab797b2666960e69c69372706384b0d0502d0b) specifies a different multiplier for the two builds.
The [rod check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/items/poke_balls.asm#L296-L307) selects this multiplier at assembly time.
[PolishedDex](https://www.polisheddex.app/items/lureball) gives four. This value applies to Faithful.
The [Japanese Lure Ball article](https://wiki.pokemonwiki.com/wiki/ルアーボール), revision 674364, gives five for generation VII and four for generation VIII.

I checked both builds of [1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0) with an Eevee at full HP.
The initial modified rate is 15. Each check uses a real throw.

| Build | Encounter | Expected rate | Actual rate |
| --- | --- | ---: | ---: |
| Standard | Fishing | 75 | 75 |
| Faithful | Fishing | 60 | 60 |
| Both | Surf | 15 | 15 |
| Both | Land | 15 | 15 |

Use `cargo battle bag::lure_ball::` for the standard build. The full suite uses this build.

## Evolution during and after battle

The [battle option](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L120) lets a member evolve during a battle.
The [timing tests](../tests/battles/evolution.rs) give the player one level on the first knockout.
The opponent has one more member.
The tests compare the active member with its party record before the next turn.
With evolution after battle, the tests examine the party after victory.
The final knockout and a wild battle use the [check at battle exit](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/core.asm#L6762-L6781).

### Cancel an evolution

The B button can stop an evolution after a level increase.
This rule includes evolution with a held item.
See [進化キャンセル](https://wiki.pokemonwiki.com/wiki/進化キャンセル) 633948 and the [button check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/movie/evolution_animation.asm#L328-L347).
The [cancellation tests](../tests/battles/evolution/cancellation.rs) press B during the animation for the specified party slot.
Onix keeps its level and its Metal Coat.
If the player lets Onix evolve, Steelix learns [Iron Tail](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L214).
Two members can gain a level on the same turn.
The tests cancel the first evolution, the second evolution, both evolutions, or neither evolution.

### Critical hits and evolution

Galarian Farfetch'd must make three critical hits in one battle that can give XP.
Each critical hit counts separately. Two kicks on the same turn can contribute two hits.
An ordinary hit or a switch does not reset the count.
Farfetch'd must have HP when the battle ends.
The usual form of Farfetch'd cannot evolve.
See [カモネギ](https://wiki.pokemonwiki.com/wiki/カモネギ) 737601, [ネギガナイト](https://wiki.pokemonwiki.com/wiki/ネギガナイト) 695613, and [the evolution conditions](https://bulbapedia.bulbagarden.net/wiki/Farfetch%27d_%28Pok%C3%A9mon%29#Evolution).

The [critical hit tests](../tests/battles/evolution/critical_hits.rs) check each hit before they examine the result.
Two members must have [separate counts](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/battle/effect_commands.asm#L2958-L2979).
Two critical hits from one member and one from another cannot cause evolution.
Three hits can cause evolution without a level increase.
A level increase on the third hit also permits the [check during battle](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L337-L351).
Sirfetch'd learns [Counter](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L287) and keeps a Leek.
A Revive can restore HP before victory. The first two critical hits still count.
See the [results at zero HP](regressions.md#farfetchd-at-zero-hp).

The [other species](../tests/battles/evolution/critical_trigger.rs) must gain a level for their evolution method.
Give each member two critical hits and one ordinary hit. Then repeat with three critical hits.
In a separate battle, let the third hit give one level.
Check the level, species and held item again after victory.
See the [results without a level](regressions.md#three-critical-hits-without-a-level).

One level must give only one evolution.
For example, [Bulbasaur](https://wiki.pokemonwiki.com/wiki/フシギダネ) 737777 can become [Ivysaur](https://wiki.pokemonwiki.com/wiki/フシギソウ) 737779 at level 32.
Ivysaur must gain another level to become Venusaur.
For the Polished Crystal option, the tests also check that B stops the evolution for that event.
See the [results with a level](regressions.md#a-level-on-the-third-critical-hit).

### Everstone

A member that holds Everstone must keep its species.
See the [item description](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/items/descriptions.asm#L696-L698) and [かわらずのいし](https://wiki.pokemonwiki.com/wiki/かわらずのいし) 739236.
The [tests by method](../tests/battles/evolution/everstone.rs) use Leftovers for the control.
The tests cover level, stats, friendship, party members, location and known moves.
The critical hit tests also check Everstone.
See the [results for each method](regressions.md#everstone-and-the-evolution-method).

### Known moves

The [move tests](../tests/battles/evolution/move_requirement.rs) replace the necessary move with Splash for the control.
A member can learn the move on the same level that permits evolution.
A move in slot four counts. A move on a different member has no effect.
See [進化](https://wiki.pokemonwiki.com/wiki/進化) 736226.

| Member | Necessary move | Reference |
| --- | --- | --- |
| Yanma, Tangela, Piloswine | AncientPower | [Game FAQ](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L151) |
| Aipom, Primeape, Girafarig | Double Slap, Outrage, Zen Headbutt, respectively | [Game changes](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L392-L396) |
| Lickitung | Rollout | [ベロリンガ](https://wiki.pokemonwiki.com/wiki/ベロリンガ) 739018, [evolution data](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L2392) |
| Bonsly | Rock Throw | [Game change](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L391). The standard games use Mimic. See [ウソハチ](https://wiki.pokemonwiki.com/wiki/ウソハチ) 737811. |

Bonsly can learn [Rock Throw at level 15](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L5315-L5321).
If the player accepts, Sudowoodo then offers [Stone Edge](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evolution_moves.asm#L187).
If the player refuses Rock Throw, Bonsly stays in the party.

### Locations

The [location tests](../tests/battles/evolution/locations.rs) check maps inside and outside the specified location.
The [game change log](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/CHANGELOG.md#L399-L405) gives the locations for these species.

| Member | Location and result | Control |
| --- | --- | --- |
| Eevee | Ilex Forest gives Leafeon. Ice Path gives Glaceon. These locations have priority over friendship. | The [gate outside the forest](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L321) permits Espeon. Rock Tunnel permits Umbreon. See [イーブイ](https://wiki.pokemonwiki.com/wiki/イーブイ) 737829. |
| Magneton | The inside of Magnet Tunnel and [1F and 5F of Dim Cave](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L642-L646) give Magnezone. | The [two entrances](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/maps/maps.asm#L291-L330) and Rock Tunnel have no effect. |
| Mime Jr. | Ice Path gives Galarian Mr. Mime before level 30 and at level 30. | Route 29 gives the usual form at level 30. Level 29 has no effect there. |
| Stantler | Rugged Road, Snowtop Mountain, Sinjoh Ruins and Mystri Stage give Wyrdeer. | The gate to Rugged Road has no effect. |
| Ursaring | Sinjoh Ruins and Mystri Stage give Ursaluna. | A level in Murky Swamp has no effect. |

The [Magneton change](https://github.com/Rangi42/polishedcrystal/commit/33d589b6de076873b86f63179ad2a232f363a4f0) replaces Rock Tunnel with Dim Cave.
The [FAQ](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L155) still lists Rock Tunnel.
The [Bloodmoon change](https://github.com/Rangi42/polishedcrystal/commit/9b866797162391a0f8366a1a1ada2e3f0ab3e792) removed the evolution in Murky Swamp.
A [separate event](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/maps/MurkySwamp.asm#L193-L211) gives the Bloodmoon form.

### Friendship and time

The [friendship tests](../tests/battles/evolution/friendship.rs) start at 157 or 158.
A level adds [two points](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/events/happiness_changes.asm#L1-L6).
The final values are 159 and 160.
The [threshold](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/constants/pokemon_data_constants.asm#L419-L426) is 160, as in Generation VIII.
Earlier generations use 220. See [なかよし度](https://wiki.pokemonwiki.com/wiki/なかよし度) 732099 and [なつき度](https://wiki.pokemonwiki.com/wiki/なつき度) 736873.
The tests include eight species that can evolve at any time of day.
Spiky-eared Pichu cannot evolve. See [ピチュー](https://wiki.pokemonwiki.com/wiki/ピチュー) 718199.
[Eevee](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/data/pokemon/evos_attacks.asm#L2896-L2899) evolves into Espeon in the morning or during the day.
In the evening or at night, it evolves into Umbreon.

### Party order

[Mantyke](../tests/battles/evolution/party.rs) needs a Remoraid in its party when the game checks its evolution.
Remoraid stays in the party.
If Remoraid evolves first, Octillery cannot meet the condition.
If the player cancels that evolution, Mantyke can evolve.
See [タマンタ](https://wiki.pokemonwiki.com/wiki/タマンタ) 711080 and [テッポウオ](https://wiki.pokemonwiki.com/wiki/テッポウオ) 714601.

The [game check](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L244-L280) uses the species in the party record.
The tests include a fainted Remoraid and a Remoraid Egg.
The controls use a fainted Octillery and a Magikarp Egg.
The [Platinum evolution check](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/pokemon.c#L3676-L3682) provides a comparison for these cases.
Its [party check](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/party.c#L128-L138) reads the species without an HP check.
The [species field](https://github.com/pret/pokeplatinum/blob/458f65910f3e7a7dc0b3aca3b28c2086ca1b5b96/src/pokemon.c#L811-L829) is separate from the Egg marker.
This comparison uses source code. It does not include a cartridge test.

### Tyrogue

[Tyrogue](../tests/battles/evolution/tyrogue.rs) can evolve at level 20.
Higher Attack gives Hitmonlee. Higher Defense gives Hitmonchan. Equal stats give Hitmontop.
See [バルキー](https://wiki.pokemonwiki.com/wiki/バルキー) 737748.
The [game option](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#L114) changes the comparison when effort values are off.
The game then compares the [individual values](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/engine/pokemon/evolve.asm#L125-L151) for Attack and Defense.
Values of 14 and 13 can give equal displayed stats at level 20.
The tests also change the nature and the effort values independently.

## Evolution items

The [game FAQ](https://github.com/Rangi42/polishedcrystal/blob/1df8af2c15eabd35ef7330c1211baa8c8a82eff0/FAQ.md#how-do-i-evolve-my-pokémon) gives the rules for evolution with an item.
The [PolishedDex item guide](https://www.polisheddex.app/guides/evolution-items) gives the species, the item, and the time of day.
A successful evolution uses the necessary item. If the conditions are incorrect, the member keeps the item.

| Test group | Check |
| --- | --- |
| [Evolution time](../tests/battles/evolution.rs) | [Bulbasaur](https://www.polisheddex.app/pokemon/bulbasaur) can evolve at level 16. [Everstone](https://www.polisheddex.app/items/everstone) prevents this change. |
| [Evolution messages](../tests/battles/evolution/messages.rs) | The game announces an evolution before the next opponent or after victory. The announcement occurs only once. |
| [Held items](../tests/battles/evolution/held.rs) | The item can select the species or form. The test for each item also has a control without the item. |
| [Item consumption](../tests/battles/evolution/consumption.rs) | The party, the active member, and the item backup must agree after the game uses an item. A different item must stay in its correct slot. |

### Known difference in the reference game

[Issue 1784](https://github.com/Rangi42/polishedcrystal/issues/1784) affects evolution during battle.
At [revision 1df8af2c](https://github.com/Rangi42/polishedcrystal/commit/1df8af2c15eabd35ef7330c1211baa8c8a82eff0), Seadra evolves into Kingdra during battle.
The active member keeps the Dragon Scale. After victory, the party record also has the Dragon Scale.
If evolution occurs after battle, the party record has no item.

The expected result stays the same for both options.
The tests for this defect have an explicit `ignore` attribute.
The usual `cargo battle` command lists them as ignored.
Use `cargo regressions evolution::` for all separate evolution tests. Failures are expected on the reference game.

### Check the proposed correction

The manual [GitHub workflow](../.github/workflows/test.yml) checks the reference game and [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) in separate jobs.
The PR job runs the usual evolution tests and the separate tests for issue 1784.
The Everstone, zero HP and critical hit comparisons have separate causes.
Select **Run workflow** to run both checks. A push starts only the Rust and documentation job.

The [item comparison](regressions.md#held-items-after-evolution) also uses the current game with the PR file for evolution.
The game identifiers match the reference list at this revision.
Use a separate directory for the game build.

1. Make a game build from the [PR revision](https://github.com/Rangi42/polishedcrystal/commit/84b7076c6ef7898f326efc40a53e0888aa170e38).

   ```sh
   bash scripts/build-rom.sh .local/polishedcrystal 84b7076c6ef7898f326efc40a53e0888aa170e38
   ```

2. Check the list of identifiers for that revision.

   ```sh
   cargo run --locked --bin sync_ids -- .local/polishedcrystal --check
   ```

3. Run the usual evolution tests and all separate checks of the item correction.

   ```sh
   cargo battle evolution::
   cargo regressions evolution::consumption:: evolution::held:: evolution::during_battle_
   ```
