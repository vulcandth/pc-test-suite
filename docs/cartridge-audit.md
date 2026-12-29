# Cartridge test results

The [Battle Mechanics Mega List](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0) lists tests by Linathan and other contributors.
The review used the version from 23 December 2026.
The [notes](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=836431823) explain changes between games and identify corrections.
The [terms](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=1420058923) define the order of slots and stats.

The review found 525 entries with a test result.
Each link below opens one row. Use the entry number to find the test if the row moves.
Column C identifies the game. Column E gives credit. Columns F to I contain notes and links to evidence.
These are reported results. This review did not repeat the cartridge tests or verify each recording.

SV means Scarlet and Violet. SwSh means Sword and Shield. USUM means Ultra Sun and Ultra Moon.
Champions has separate rules. Apply the [Polished Crystal rules](mechanics.md#source-of-the-expected-result) first.

## Evidence for failed checks

The [failure audit](failure-audit.md) identifies the rule for each group.
The [regression report](regressions.md) gives the expected and actual results on the reference game.
The entries below support only the specified checks in each group.

| Failed group | Cartridge test | Result and limit |
| --- | --- | --- |
| [Weak Armor](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#weak-armor) | [SV entry 30](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A31:I31) | The ability activates if at least one applicable stat can change. This supports activation after Tackle. |
| [Bad poison](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#magic-guard-and-bad-poison) | [SV entry 354](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A355:I355) | The count increases even when Magic Guard prevents HP loss. |
| [Sturdy and Focus Sash](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#sturdy-and-focus-items) | [SV entry 225](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A226:I226) | Sturdy has priority over Focus Sash. The entry does not specify Focus Band. |
| [Berserk](regressions.md#berserk-after-the-last-hit) | [SV entry 71](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A72:I72), [Champions entry 431](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A432:I432), [Champions entry 432](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A433:I433) | Check Sitrus Berry before Berserk after the last hit. The entry does not test Oran Berry. |
| [Confusion damage](regressions.md#survival-after-confusion-damage) | [SV entry 226](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A227:I227) | Confusion damage can activate Focus Sash. This entry does not test Sturdy or Focus Band. |
| [Draining moves](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#magic-guard-against-liquid-ooze) | [SV entry 139](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A140:I140) | Liquid Ooze prevents recovery. Magic Guard prevents the HP loss. |
| [Leech Seed](regressions.md#leech-seed) | [SV entry 140](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A141:I141) | The recipient with Magic Guard has no HP change against Liquid Ooze. The entry does not specify the usual recovery amount. |

## Limits of the evidence

| Subject | Cartridge test | What to check |
| --- | --- | --- |
| [Magic Bounce](regressions.md#magic-bounce) | [SV entry 113](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A114:I114), [SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116) | Growl can return to its user. Protect can prevent a return. Neither test gives the PP cost or English text. |
| [Rapid Spin](https://github.com/vulcandth/pc-test-suite/blob/a12a7c8225b3ffe8462664f0b857792dd03f8fc2/docs/regressions.md#sheer-force-and-rapid-spin) | [SwSh / SV entry 29](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A30:I30), [SV entry 33](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A34:I34) | These entries specify effect order. Neither tests hazard removal with Sheer Force. |
| [Prankster](https://github.com/vulcandth/pc-test-suite/blob/db2da9d97877a6043e47b79c656a3b3c9948d0ab/docs/regressions.md#prankster-and-soundproof) | [SV entry 49](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A50:I50), [SV entry 187](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A188:I188) | The tests cover Dark types and Good as Gold. Neither uses Soundproof. |
| [Eject Button](regressions.md#eject-button-after-a-switch-move) | [Champions entry 471](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A472:I472) | Champions allows both switches after U-turn. The suite uses the earlier rule for the attacker. |
| [Suction Cups](regressions.md#suction-cups-and-the-eject-button) | [SV entry 202](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A203:I203) | The entry uses Dragon Tail. Check which side has Suction Cups before you compare the two results. |
| [Unnerve](regressions.md#explosion-after-unnerve-ends) | [SV entry 3](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A4:I4), [Champions entry 433](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A434:I434) | In SV, a holder at zero HP can use a Berry when Unnerve ends. Champions prevents this. Neither result permits a missed damage step. |
| [Trick](regressions.md#berry-use-after-trick) | [SV entry 288](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A289:I289) | If both status Berries can activate, the user’s Berry activates first. This does not specify the recovery amount for a Sitrus Berry. |
| [Counter](regressions.md#counter-and-mirror-coat) | [SV entry 58](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A59:I59), [SV entry 271](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A272:I272) | The False Swipe case concerns a real target. It does not establish a return after damage to a substitute. |
| [Gyro Ball](regressions.md#gyro-ball-power) | No matching entry | Use the formula and the two damage checks in the report. |

## Controls and passing checks

| Tests | Cartridge test | Scope |
| --- | --- | --- |
| [Synchronize](../tests/battles/status/synchronize.rs) | [SV entry 79](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A80:I80), [SV entry 85](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A86:I86) | Synchronize can return paralysis before a Berry cures it. The cartridge setup uses Nuzzle and Poison Touch. |
| [Counter](../tests/battles/counterattacks/categories.rs) | [SV entry 271](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A272:I272) | False Swipe against a target at one HP can cause no HP loss. Counter still returns one HP. |
| [Thief](../tests/battles/ownership/thief.rs) | [SV entry 129](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A130:I130) | Sticky Hold protects a survivor. Thief can take the item after a knockout. |
| [Leech Seed](../tests/battles/moves/leech_seed.rs) | [SV entry 57](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A58:I58) | The position of the recipient matters when the original user leaves. |
| [Sleep Talk](../tests/battles/moves/sleep_talk.rs) | [SV entry 279](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A280:I280), [SV entry 345](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A346:I346) | Some restrictions allow a call. Two-turn attacks do not qualify. These results cannot justify selection of an empty slot. |
| [Berry use](../tests/battles/berries.rs) | [SV entry 83](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A84:I84), [SV entry 85](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A86:I86), [SV entry 121](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A122:I122) | Check Sitrus and Lum after the applicable hit. Check Kee after the last hit. |
| [Knock Off](../tests/battles/ownership/knock_off.rs) | [Champions entry 375](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A376:I376), [Champions entry 376](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A377:I377) | Champions removes Sitrus before recovery. The item stays if the attack hits a substitute. The notes give the same result for SV. |
| [Toxic](../tests/battles/moves/toxic.rs) | [USUM entry 317](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A318:I318) | The user’s type determines if the accuracy check is necessary. |
| [Magnitude](../tests/battles/moves/magnitude.rs) | [USUM entry 220](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A221:I221) | The level message precedes the accuracy check. The power tests check the level and damage only. |

## Checks of the cartridge results

The [reference game](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194) passed 132 of the 144 checks in the table.
Each count includes both sides. The last column gives the limits of each comparison.
A difference from one game does not establish a fault.

| Tests | Passed | Different | Evidence and result |
| --- | ---: | ---: | --- |
| [Future Sight](../tests/battles/end_turn/future_sight.rs) | 54 | 2 | [USUM entry 316](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A317:I317), [SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394), [Champions entry 412](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A413:I413), [SV entry 413](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A414:I414). The damage uses the stats at impact. Red Card stays with the target. Life Orb costs HP if the original user is on the field. Shell Bell gives no recovery. See the [Moxie comparison](regressions.md#moxie-after-future-sight). |
| [Mold Breaker and Contrary](../tests/battles/berries/mold_breaker.rs) | 20 | 0 | [SV entry 491](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A492:I492). Shuckle takes the place of Serperior. Bulldoze decreases Speed. Kee Berry increases Defense. Icy Wind and Maranga Berry give a separate check of the same rule for special attacks. |
| [Thief and Life Orb](../tests/battles/ownership/life_orb.rs) | 14 | 0 | [SV entry 176](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A177:I177). A stolen Life Orb costs the new holder HP before the next action. The item does not increase the damage from that use of Thief. |
| [Magic Bounce](../tests/battles/protection/magic_bounce.rs) | 22 | 4 | [SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116), [SV entry 207](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A208:I208), [SV entry 310](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A311:I311). Fly prevents reflection. Protect stops Growl. Magic Bounce activates against Spikes with or without Protect. The [layer on the other side](regressions.md#magic-bounce-and-spikes) is missing. |
| [Leech Seed messages](../tests/battles/messages/leech_seed.rs) | 4 | 2 | [SV entry 397](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A398:I398). The first use and the Grass immunity agree. A [second use](regressions.md#a-second-leech-seed-message) gives the evasion message. |
| [Synchronize messages](../tests/battles/messages/synchronize.rs) | 6 | 0 | [SV entry 79](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A80:I80). The tests use Glare to isolate paralysis. The return of paralysis precedes Lum Berry. The attacker uses Cheri Berry first if it has one. These tests do not include Nuzzle or Poison Touch. |
| [Life Orb damage](../tests/battles/damage/life_orb.rs) | 12 | 4 | The [standard calculation](https://wiki.pokemonwiki.com/wiki/ダメージ) gives a [different result at the maximum roll](regressions.md#life-orb-damage-at-the-maximum-roll). This check uses the formula in revision 731294. It does not use a cartridge entry. |

### Who gets credit for Future Sight

[SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394) reports no Moxie activation in Scarlet and Violet.
The entry does not say if the original attacker stayed on the field.
The [Sword and Shield discussion](https://www.smogon.com/forums/threads/sword-shield-battle-mechanics-research.3655528/page-57) and [Japanese wiki](https://wiki.pokemonwiki.com/wiki/みらいよち) revision 710139 distinguish the two cases.
The tests check each case separately.
Polished Crystal gives the boost to the active attacker.
It does not give the boost to a replacement, even if the replacement has the same species and ability.
Only the two comparisons with the Scarlet and Violet result for an active attacker are separate tests.

The game has specific changes for [the attacker on the bench](https://github.com/Rangi42/polishedcrystal/commit/3e28d294249a97a2ad0971a40163d4316bb87733), [Red Card and Eject Button](https://github.com/Rangi42/polishedcrystal/commit/8fe5eb238d752652cbd95bdf54981d3456e6e14e) and [Shell Bell](https://github.com/Rangi42/polishedcrystal/commit/98e864b51252ab96b18dbc7bfbd001beb35b63c3).
The [test of a returning user](../tests/battles/end_turn/future_sight.rs) checks Life Orb after the original user leaves the field and returns.

### Additional checks

The [Mold Breaker article](https://wiki.pokemonwiki.com/wiki/かたやぶり) revision 735582 includes the effects of items after a hit.
The [Life Orb article](https://wiki.pokemonwiki.com/wiki/いのちのたま) revision 673268 distinguishes theft from the damage bonus.
The [Synchronize article](https://wiki.pokemonwiki.com/wiki/シンクロ) revision 718809 specifies the order of the two Berries.
[Game commit 659066bd](https://github.com/Rangi42/polishedcrystal/commit/659066bd1dd2fbd3546c08552048a5aac74e4108) specifies what happens during Fly.

## Transform and Sketch

These comparisons use the [copy tests](mechanics.md#moves-and-abilities-that-copy-a-target) on [game 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194).
The table gives only the conditions that each entry identifies.
The control results appear in the last column.

| Cartridge entry | Expected result | Actual result and control |
| --- | --- | --- |
| [SV entry 282](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A283:I283) | Eviolite uses the species before Transform. | [Eevee](../tests/battles/copying/defense_and_speed.rs) keeps both defense bonuses when it copies Machamp. Ditto gets neither bonus when it copies Machop. |
| [SV entry 426](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A427:I427) | [Red Card](https://wiki.pokemonwiki.com/wiki/レッドカード) removes the attacker before Sketch can copy its move. | [Smeargle](../tests/battles/copying/sketch.rs) keeps Sketch. Without Red Card, Smeargle learns Tackle. |
| [Champions entry 495](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A496:I496) | An active Flash Fire state continues after Transform. | [Mew](../tests/battles/copying/flash_fire.rs) keeps the bonus when it copies Flash Fire. If Ember did not activate the ability, Mew gets no bonus. |

The Champions entry does not identify the ability after Transform.
The [Guts comparison](regressions.md#flash-fire-after-a-change-of-ability) tests an additional condition.
The entry does not establish the result for that condition.

## Pay Day and Sheer Force

[SwSh entry 35](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A36:I36) reports that Sheer Force has no effect on Pay Day.
See [ちからずく](https://wiki.pokemonwiki.com/wiki/ちからずく), revision 692303.
The [tests](../tests/battles/pay_day/coins.rs) use level 50 Krabby on each side.
One pair checks damage at power 40. A second pair checks for ¥250.
All four checks pass with Sheer Force.
The four controls with Hyper Cutter also pass.

## Magnitude and Defense Curl

| Cartridge result | Test condition | Expected and actual result in Polished Crystal |
| --- | --- | --- |
| [USUM entry 220](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A221:I221) | [Magnitude](../tests/battles/power/magnitude.rs) misses, hits a Flying type or hits a resistant target. | The level appears before the message about the miss, immunity or resistance. |
| [USUM entry 231](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A232:I232) | Koffing has Levitate. | The level appears before the name of the ability. Koffing takes no damage. With Stench, Koffing takes damage. |
| [SV entry 260](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A261:I261) | [Eevee](../tests/battles/locks/rollout.rs) uses Defense Curl when Defense is at +6. | Defense stays at +6. Rollout does twice the damage. Barrier at +6 gives no bonus. |

These checks pass on each side.
The Magnitude checks compare the order of the messages.
The [game script](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/moves/effects.asm) checks accuracy before it selects the level.
The message order alone cannot establish when the cartridge makes the accuracy check.
