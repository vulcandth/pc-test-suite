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
| [Weak Armor](regressions.md#weak-armor) | [SV entry 30](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A31:I31) | The ability activates if at least one applicable stat can change. This supports activation after Tackle. |
| [Bad poison](regressions.md#magic-guard-and-bad-poison) | [SV entry 354](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A355:I355) | The count increases even when Magic Guard prevents HP loss. |
| [Sturdy and Focus Sash](regressions.md#sturdy-and-focus-items) | [SV entry 225](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A226:I226) | Sturdy has priority over Focus Sash. The entry does not specify Focus Band. |
| [Berserk](regressions.md#berserk-after-the-last-hit) | [SV entry 71](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A72:I72), [Champions entry 431](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A432:I432), [Champions entry 432](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A433:I433) | Check Sitrus Berry before Berserk after the last hit. The entry does not test Oran Berry. |
| [Confusion damage](regressions.md#survival-after-confusion-damage) | [SV entry 226](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A227:I227) | Confusion damage can activate Focus Sash. This entry does not test Sturdy or Focus Band. |
| [Draining moves](regressions.md#magic-guard-against-liquid-ooze) | [SV entry 139](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A140:I140) | Liquid Ooze prevents recovery. Magic Guard prevents the HP loss. |
| [Leech Seed](regressions.md#leech-seed) | [SV entry 140](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A141:I141) | The recipient with Magic Guard has no HP change against Liquid Ooze. The entry does not specify the usual recovery amount. |

## Limits of the evidence

| Subject | Cartridge test | What to check |
| --- | --- | --- |
| [Magic Bounce](regressions.md#magic-bounce) | [SV entry 113](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A114:I114), [SV entry 115](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A116:I116) | Growl can return to its user. Protect can prevent a return. Neither test gives the PP cost or English text. |
| [Rapid Spin](regressions.md#sheer-force-and-rapid-spin) | [SwSh / SV entry 29](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A30:I30), [SV entry 33](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A34:I34) | These entries specify effect order. Neither tests hazard removal with Sheer Force. |
| [Prankster](regressions.md#prankster-and-soundproof) | [SV entry 49](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A50:I50), [SV entry 187](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A188:I188) | The tests cover Dark types and Good as Gold. Neither uses Soundproof. |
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

## Tests to make with the same conditions

The cartridge list also gives cases that need the same moves, abilities, and items in each test.

| Subject | Cartridge test | Conditions |
| --- | --- | --- |
| Future Sight | [SV entry 393](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A394:I394), [SV entry 413](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A414:I414) | Check Moxie, Red Card, and Life Orb separately when the delayed attack hits. |
| Berry use with Mold Breaker | [SV entry 491](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A492:I492) | Check the direction of the Defense change from Kee Berry on a target with Contrary. |
| Item use after theft | [SV entry 176](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A177:I177) | Check Life Orb damage to the new holder on the turn of theft. |
| Magic Bounce | [SV entry 207](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A208:I208), [SV entry 310](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A311:I311) | Compare the effects of Fly and Protect. Use separate tests for Growl and entry hazards. |
| Leech Seed | [SV entry 397](https://docs.google.com/spreadsheets/d/13eJX1ldRl-K-IsGX7q_tMSlYXzeE4ZPtcCqlf_B7bkQ/edit#gid=0&range=A398:I398) | Check separate messages for an existing seed and a Grass target. |
