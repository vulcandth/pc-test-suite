# Battle rules and test coverage

## Source of the expected result

Use the [Polished Crystal features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#battle-mechanics) and the [game FAQ](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FAQ.md) first.
The [change log](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md) gives changes to some rules.
The game uses rules from more than one generation.

The tables below give independent references for specific results.
A reference to a standard game applies only to the specified rule.
The game code gives the addresses, the data formats, and the points at which the emulator stops.

## Moves and turns

The [message tests](../tests/battles/messages.rs) check the names, the results, and the order of the messages.
The [game text](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/text/battle.asm) gives the English words and punctuation.
The test for each message has a fixed expected result.
The test software reads the actual text after the game inserts the names and numbers.

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Actions](../tests/battles/actions.rs) | A faster member acts first at equal priority. Quick Attack can change that order. | [Quick Attack](https://pokemondb.net/move/quick-attack), [Trick Room](https://pokemondb.net/move/trick-room) |
| [Damage](../tests/battles/damage.rs) | Dragon Rage removes 40 HP. Seismic Toss and Night Shade use the level of the attacker. | [Dragon Rage](https://pokemondb.net/move/dragon-rage), [Seismic Toss](https://pokemondb.net/move/seismic-toss), [Night Shade](https://pokemondb.net/move/night-shade) |
| [HP limits](../tests/battles/damage.rs) | False Swipe leaves at least 1 HP. Super Fang uses the current HP. | [False Swipe](https://pokemondb.net/move/false-swipe), [Super Fang](https://pokemondb.net/move/super-fang) |
| [Protection](../tests/battles/damage.rs) | Protect stops a direct hit. Endure lets a member survive a lethal hit. | [Protect](https://pokemondb.net/move/protect), [Endure](https://pokemondb.net/move/endure) |
| [Two-turn moves](../tests/battles/locked_moves.rs) | Dig prevents a hit from Tackle. Earthquake can hit the same target underground. | [Dig](https://pokemondb.net/move/dig), [Earthquake](https://pokemondb.net/move/earthquake), [Fly](https://pokemondb.net/move/fly) |
| [Charge and recharge](../tests/battles/locked_moves.rs) | Solar Beam needs no charge in sunlight. Hyper Beam needs a recharge after a hit. | [Solar Beam](https://pokemondb.net/move/solar-beam), [Hyper Beam](https://pokemondb.net/move/hyper-beam) |
| [Stat stages](../tests/battles/stats.rs) | Growth increases Attack and Special Attack by one stage each. In sunlight, the increase is two stages. | [Growth](https://pokemondb.net/move/growth), [Calm Mind](https://pokemondb.net/move/calm-mind), [Agility](https://pokemondb.net/move/agility), [Haze](https://pokemondb.net/move/haze) |
| [Move limits](../tests/battles/restrictions.rs) | Disable blocks a move. Encore makes the member repeat a move. | [Disable](https://pokemondb.net/move/disable), [Encore](https://pokemondb.net/move/encore), [Mental Herb](https://bulbapedia.bulbagarden.net/wiki/Mental_Herb) |
| [Replacement](../tests/battles/pivots.rs) | Volt Switch needs a hit. Baton Pass transfers a stat change to the replacement. | [Volt Switch](https://pokemondb.net/move/volt-switch), [U-turn](https://pokemondb.net/move/u-turn), [Baton Pass](https://pokemondb.net/move/baton-pass) |
| [Substitute](../tests/battles/substitute.rs) | A substitute can take damage in place of the member. | [Substitute](https://bulbapedia.bulbagarden.net/wiki/Substitute_(move)) |
| [Leech Seed](../tests/battles/leech_seed.rs) | The effect stays when the user leaves. Rapid Spin removes it. | [Leech Seed](https://pokemondb.net/move/leech-seed), [Rapid Spin](https://pokemondb.net/move/rapid-spin) |
| [Freeze](../tests/battles/freeze.rs) | Scald can remove freeze. A different Water move does not have this effect. | [Freeze](https://bulbapedia.bulbagarden.net/wiki/Freeze_(status_condition)), [Scald](https://pokemondb.net/move/scald) |

## Types, status, and abilities

The [type tests](../tests/battles/type_chart.rs) use the [Generation VI type chart](https://pokemondb.net/type).
Each of the 324 pairs has a separate test.
Four more tests check the combined effect of two types.

These tests call `BattleCheckTypeMatchup` in the emulator.
They do not display a battle.
The [immunity tests](../tests/battles/immunities.rs) also check damage and status in complete turns.

| Tests | Rule and control | Reference |
| --- | --- | --- |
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

## Items and field conditions

| Tests | Rule and control | Reference |
| --- | --- | --- |
| [Berries](../tests/battles/items.rs) | Oran Berry restores 10 HP. Leppa Berry restores 10 PP at zero PP. Sitrus Berry restores 1/4 of maximum HP. | [Oran Berry](https://pokemondb.net/item/oran-berry), [Leppa Berry](https://pokemondb.net/item/leppa-berry), [game features](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#battle-mechanics) |
| [Item limits](../tests/battles/items.rs) | Focus Sash needs full HP. Air Balloon loses its effect after a direct hit. | [Focus Sash](https://pokemondb.net/item/focus-sash), [Air Balloon](https://pokemondb.net/item/air-balloon) |
| [Recovery](../tests/battles/items.rs) | Black Sludge restores HP for a Poison type. Other types can lose HP. | [Black Sludge](https://bulbapedia.bulbagarden.net/wiki/Black_Sludge), [Leftovers](https://bulbapedia.bulbagarden.net/wiki/Leftovers) |
| [Entry hazards](../tests/battles/field.rs) | A change of member activates Spikes for a target on the ground. The number of layers changes the effect. | [Spikes](https://pokemondb.net/move/spikes), [Toxic Spikes](https://pokemondb.net/move/toxic-spikes), [Rapid Spin](https://pokemondb.net/move/rapid-spin) |
| [Screens](../tests/battles/field.rs) | Reflect and Light Screen last five turns. Light Clay increases the duration to eight turns. | [Reflect](https://pokemondb.net/move/reflect), [Light Screen](https://pokemondb.net/move/light-screen) |
| [Weather](../tests/battles/weather.rs) | Weather moves have a five-turn limit. The correct rock extends the effect. Some types prevent weather damage. | [Rain Dance](https://pokemondb.net/move/rain-dance), [Sunny Day](https://pokemondb.net/move/sunny-day), [Hail](https://pokemondb.net/move/hail), [Sandstorm](https://pokemondb.net/move/sandstorm) |

## Evolution items

The [game FAQ](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FAQ.md#how-do-i-evolve-my-pokémon) gives the rules for evolution with an item.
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
At [revision 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194), Seadra evolves into Kingdra during battle.
The active member keeps the Dragon Scale. After victory, the party record also has the Dragon Scale.
If evolution occurs after battle, the party record has no item.

The expected result stays the same for both options.
The tests for this defect have an explicit `ignore` attribute.
The usual `cargo battle` command lists them as ignored.
Use `cargo regressions evolution::` for these tests. Failures are expected on the reference game.

### Check the proposed correction

The [GitHub workflow](../.github/workflows/test.yml) checks the reference game and [PR 1785](https://github.com/Rangi42/polishedcrystal/pull/1785) in separate jobs.
The PR job includes the tests for the known defect.
A failure in either job causes the workflow to fail.

The PR revision has different ability identifiers.
Use a separate checkout of the test suite for this procedure.

1. Make a game build from the [PR revision](https://github.com/Rangi42/polishedcrystal/commit/d9aaae81a675fd27cf9c5096203c7cd4451ff4cd).

   ```sh
   bash scripts/build-rom.sh .local/polishedcrystal d9aaae81a675fd27cf9c5096203c7cd4451ff4cd
   ```

2. Make the list of identifiers for that revision.

   ```sh
   cargo run --locked --bin sync_ids -- .local/polishedcrystal
   ```

3. Start all evolution tests.

   ```sh
   cargo battle evolution:: -- --include-ignored
   ```
