# Check of abilities, moves and items

This part of the [passing test audit](passing-audit.md) covers 1,966 checks in 637 test modules.
It uses [Polished Crystal 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194) with the Faithful option off.
The counts exclude the separate tests at the start of the review.
Use the [failure audit](failure-audit.md) for the original failures.
Use the [regression report](regressions.md) for the current failures.

| Group | Modules | Checks |
| --- | ---: | ---: |
| [Abilities](#abilities) | 160 | 394 |
| [Moves](#moves) | 255 | 823 |
| [Held items](#held-items) | 137 | 504 |
| [Bag items](#bag-items) | 85 | 245 |

Use the first column to open a test file.
The last column gives the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) article and its revision in the [1 June 2025 archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601).
The link opens the current article.
The review compared the rule for each group of related cases.
A match does not verify every internal value or every possible combination.

| Finding | Modules | Meaning |
| --- | ---: | --- |
| Match | 490 | The wiki supports the effect in the specified conditions. |
| Version | 77 | Check the game version before you use the rule. |
| Game | 61 | The result depends on a Polished Crystal change, item, or data value. |
| Action | 6 | The test checks if the test software permits an action. It does not use the game menu. |
| Partial | 2 | The result alone cannot show the exact timing or calculation step. |
| Revision | 1 | The test needed different conditions to detect a difference. |

## Rules for the comparison

Use the [battle rules](mechanics.md) for the formulas, setup, and additional references.
A negative control changes one condition, such as the type, the item, or the ability.
Some tests use the values on opposite sides of a limit.
A roll starts at zero. For a 30% chance, 29 succeeds and 30 fails in a range of 100.
A single pair of rolls cannot verify the distribution of random values.

The wiki specifies the main effect. The [game text](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/text/battle.asm) gives the English text.
The [type rules](https://wiki.pokemonwiki.com/wiki/相性) gives standard type interactions.
The [protection rules](https://wiki.pokemonwiki.com/wiki/まもる_%28状態変化%29) apply to ordinary attacks.
The [PP rules](https://wiki.pokemonwiki.com/wiki/PP) apply to move use.
A [capture](https://wiki.pokemonwiki.com/wiki/捕獲処理) factor changes a calculation. A factor of two does not guarantee twice the chance of success.

## Cases that need care

- [Gyro Ball](regressions.md#gyro-ball-power) needs one extra point of power before the limit of 150.
  The original Attack value hid two incorrect expectations.
  An Attack DV of 14 exposes both differences. A DV of 15 supplies the controls.
- The [Life Orb tests](../tests/battles/items/life_orb.rs) give the same HP loss for two different calculation methods.
  The [game](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/effect_commands.asm#L4376-L4403) applies the bonus before it adds two to the damage.
  The [standard formula](https://wiki.pokemonwiki.com/wiki/ダメージ) applies the bonus later.
  The results support the bonus only for the selected stats.
  The [additional damage tests](regressions.md#life-orb-damage-at-the-maximum-roll) distinguish the two calculations.
- The [Synchronize tests](../tests/battles/abilities/synchronize.rs) check the final status.
  The [other tests](../tests/battles/status/synchronize.rs) check the reflected status and the loss of Lum Berry.
  These final values alone do not prove the exact order of the two events.
  The [additional message tests](../tests/battles/messages/synchronize.rs) check that order.
  See the [cartridge test](cartridge-audit.md#controls-and-passing-checks).
- [Run Away](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L527) permits a switch when the opponent has Arena Trap.
  [Mega Sol](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L104) changes the moves that use sunlight.
  The Solar Beam article covers the move itself. The game change specifies the ability.
- [Fresh Snack](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L430) uses the recovery effect of two moves.
  [HealingLight and Fury Strikes](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L793-L794) also use different names in this game.
  The cited articles describe the applicable effects only.
- [Strength](https://www.polisheddex.app/moves/strength) has the Fighting type.
  [Supersonic](https://www.polisheddex.app/moves/supersonic) and [Whirlpool](https://www.polisheddex.app/moves/whirlpool) have higher accuracy.
  [X-Scissor](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L124) has an extra critical stage.
  The game specifies [Cut and Hidden Power](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/FEATURES.md#L211-L217) and changes [the eligible species for Moon Ball](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md#L143).
- The [Mail rule](mechanics.md#mail-and-knock-off) differs from the standard rule for Knock Off.
  The [game item table](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/data/items/attributes.asm#L154-L165) also gives six Berries a specific exception for Bug Bite.
  The [wiki](https://wiki.pokemonwiki.com/wiki/むしくい) permits consumption of these Berries without an effect.
  The [game](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/engine/battle/move_effects/bug_bite.asm#L14-L21) prevents consumption.
- Some Berries have an effect only when a Pokémon holds them.
  The [Bag tests](mechanics.md#bag-items) check a refusal and a successful use of an Oran Berry on the same turn.
  They also check the item quantities.

## Abilities

The review covers 160 modules and 394 checks.

### Abilities A to C

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`adaptability`](../tests/battles/abilities/adaptability.rs) | 2 | Match | Only a move that matches the user’s type gets this bonus. | [てきおうりょく](https://wiki.pokemonwiki.com/wiki/てきおうりょく) 718802 |
| [`aftermath`](../tests/battles/abilities/aftermath.rs) | 2 | Match | A knockout from contact costs the attacker one quarter of its maximum HP. | [ゆうばく](https://wiki.pokemonwiki.com/wiki/ゆうばく) 680133 |
| [`analytic`](../tests/battles/abilities/analytic.rs) | 2 | Match | The user gets the damage bonus when it acts last. | [アナライズ](https://wiki.pokemonwiki.com/wiki/アナライズ) 694703 |
| [`anger_point`](../tests/battles/abilities/anger_point.rs) | 2 | Match | A critical hit raises Attack to the maximum stage. | [いかりのつぼ](https://wiki.pokemonwiki.com/wiki/いかりのつぼ) 678137 |
| [`anticipation`](../tests/battles/abilities/anticipation.rs) | 2 | Match | The warning identifies a risk from a super effective attack. | [きけんよち](https://wiki.pokemonwiki.com/wiki/きけんよち) 718807 |
| [`arena_trap`](../tests/battles/abilities/arena_trap.rs) | 3 | Action | The action check blocks a grounded target. A Flying type can switch. | [ありじごく](https://wiki.pokemonwiki.com/wiki/ありじごく) 679482 |
| [`armor_tail`](../tests/battles/abilities/armor_tail.rs) | 2 | Match | The target blocks Quick Attack because this attack has positive priority. | [テイルアーマー](https://wiki.pokemonwiki.com/wiki/テイルアーマー) 679221 |
| [`bad_dreams`](../tests/battles/abilities/bad_dreams.rs) | 2 | Match | A sleeping opponent loses one eighth of its maximum HP at the end of the turn. | [ナイトメア](https://wiki.pokemonwiki.com/wiki/ナイトメア) 730929 |
| [`battle_armor`](../tests/battles/abilities/battle_armor.rs) | 2 | Match | The target prevents a critical hit. | [カブトアーマー](https://wiki.pokemonwiki.com/wiki/カブトアーマー) 736886 |
| [`berserk`](../tests/battles/abilities/berserk.rs) | 3 | Match | A hit must decrease HP from above half to half or less. | [ぎゃくじょう](https://wiki.pokemonwiki.com/wiki/ぎゃくじょう) 678426 |
| [`big_pecks`](../tests/battles/abilities/big_pecks.rs) | 2 | Match | Leer cannot decrease Defense. | [はとむね](https://wiki.pokemonwiki.com/wiki/はとむね) 687411 |
| [`blaze`](../tests/battles/abilities/blaze.rs) | 3 | Match | The Fire bonus applies at one third of maximum HP. It stops one HP above this limit. | [もうか](https://wiki.pokemonwiki.com/wiki/もうか) 718668 |
| [`bulletproof`](../tests/battles/abilities/bulletproof.rs) | 2 | Match | The list of blocked moves includes Aura Sphere. | [ぼうだん](https://wiki.pokemonwiki.com/wiki/ぼうだん) 680116 |
| [`chlorophyll`](../tests/battles/abilities/chlorophyll.rs) | 14 | Match | Sunlight doubles Speed. The time of day alone does not change Speed. | [ようりょくそ](https://wiki.pokemonwiki.com/wiki/ようりょくそ) 648833 |
| [`clear_body`](../tests/battles/abilities/clear_body.rs) | 2 | Match | Intimidate cannot decrease Attack. | [クリアボディ](https://wiki.pokemonwiki.com/wiki/クリアボディ) 718810 |
| [`cloud_nine`](../tests/battles/abilities/cloud_nine.rs) | 2 | Match | The effect of sunlight stops. Chlorophyll gives no Speed bonus. | [ノーてんき](https://wiki.pokemonwiki.com/wiki/ノーてんき) 676289 |
| [`competitive`](../tests/battles/abilities/competitive.rs) | 2 | Match | A decrease from Leer raises Special Attack by two stages. | [かちき](https://wiki.pokemonwiki.com/wiki/かちき) 677512 |
| [`compound_eyes`](../tests/battles/abilities/compound_eyes.rs) | 2 | Match | The same accuracy value can give a hit with this ability and a miss without it. | [ふくがん](https://wiki.pokemonwiki.com/wiki/ふくがん) 687742 |
| [`contrary`](../tests/battles/abilities/contrary.rs) | 2 | Match | Growl raises Attack by one stage. | [あまのじゃく](https://wiki.pokemonwiki.com/wiki/あまのじゃく) 697426 |
| [`corrosion`](../tests/battles/abilities/corrosion.rs) | 2 | Match | Toxic can poison a Steel type. | [ふしょく](https://wiki.pokemonwiki.com/wiki/ふしょく) 680058 |
| [`cud_chew`](../tests/battles/abilities/cud_chew.rs) | 6 | Match | The same Berry has a second effect at the end of the next turn. | [はんすう](https://wiki.pokemonwiki.com/wiki/はんすう) 679018, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858, [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) 736862 |
| [`cursed_body`](../tests/battles/abilities/cursed_body.rs) | 4 | Match | The chance is 30%. The four turns include the hit. The next three choices stay blocked. | [のろわれボディ](https://wiki.pokemonwiki.com/wiki/のろわれボディ) 736156, [かなしばり (状態変化)](https://wiki.pokemonwiki.com/wiki/かなしばり_%28状態変化%29) 698328 |
| [`cute_charm`](../tests/battles/abilities/cute_charm.rs) | 2 | Version | Contact between opposite sexes has a 30% chance to cause attraction from generation IV. | [メロメロボディ](https://wiki.pokemonwiki.com/wiki/メロメロボディ) 680131 |

### Abilities D to F

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`damp`](../tests/battles/abilities/damp.rs) | 2 | Match | Explosion fails while this ability is active. | [しめりけ](https://wiki.pokemonwiki.com/wiki/しめりけ) 687051 |
| [`defiant`](../tests/battles/abilities/defiant.rs) | 2 | Match | Leer causes a two-stage increase in Attack. | [まけんき](https://wiki.pokemonwiki.com/wiki/まけんき) 688815 |
| [`download`](../tests/battles/abilities/download.rs) | 6 | Match | Lower Defense gives an Attack increase. Equal defenses give a Special Attack increase. | [ダウンロード](https://wiki.pokemonwiki.com/wiki/ダウンロード) 680081 |
| [`drizzle`](../tests/battles/abilities/drizzle.rs) | 2 | Match | The ability starts rain on entry. | [あめふらし](https://wiki.pokemonwiki.com/wiki/あめふらし) 735555 |
| [`drought`](../tests/battles/abilities/drought.rs) | 2 | Match | The ability starts sunlight on entry. | [ひでり](https://wiki.pokemonwiki.com/wiki/ひでり) 732797 |
| [`dry_skin`](../tests/battles/abilities/dry_skin.rs) | 4 | Match | Rain restores one eighth of maximum HP. Sunlight removes the same amount. | [かんそうはだ](https://wiki.pokemonwiki.com/wiki/かんそうはだ) 677669 |
| [`early_bird`](../tests/battles/abilities/early_bird.rs) | 2 | Match | Each sleep check removes two sleep turns. | [はやおき](https://wiki.pokemonwiki.com/wiki/はやおき) 648830 |
| [`effect_spore`](../tests/battles/abilities/effect_spore.rs) | 2 | Match | Contact can cause poison or leave the attacker healthy. | [ほうし](https://wiki.pokemonwiki.com/wiki/ほうし) 733459 |
| [`filter`](../tests/battles/abilities/filter.rs) | 2 | Match | The ability decreases super effective damage. It has no effect on neutral damage. | [フィルター](https://wiki.pokemonwiki.com/wiki/フィルター) 678161 |
| [`flame_body`](../tests/battles/abilities/flame_body.rs) | 2 | Version | Contact has a 30% chance to cause a burn from generation IV. | [ほのおのからだ](https://wiki.pokemonwiki.com/wiki/ほのおのからだ) 718681 |
| [`flash_fire`](../tests/battles/abilities/flash_fire.rs) | 2 | Match | An incoming Fire attack causes no damage. | [もらいび](https://wiki.pokemonwiki.com/wiki/もらいび) 730491 |
| [`fluffy`](../tests/battles/abilities/fluffy.rs) | 4 | Match | The contact reduction and the Fire increase cancel each other. | [もふもふ](https://wiki.pokemonwiki.com/wiki/もふもふ) 680132 |
| [`forewarn`](../tests/battles/abilities/forewarn.rs) | 2 | Match | The ability identifies the move with the higher power in this pair. | [よちむ](https://wiki.pokemonwiki.com/wiki/よちむ) 662015 |
| [`frisk`](../tests/battles/abilities/frisk.rs) | 2 | Match | The message identifies the held item on entry. | [おみとおし](https://wiki.pokemonwiki.com/wiki/おみとおし) 677463 |
| [`fur_coat`](../tests/battles/abilities/fur_coat.rs) | 2 | Match | Higher Defense decreases physical damage in this pair. Special damage stays the same. | [ファーコート](https://wiki.pokemonwiki.com/wiki/ファーコート) 679422 |

### Abilities G to I

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`galvanize`](../tests/battles/abilities/galvanize.rs) | 2 | Match | The Normal attack becomes Electric. The Ground target takes no damage. | [エレキスキン](https://wiki.pokemonwiki.com/wiki/エレキスキン) 677428 |
| [`gluttony`](../tests/battles/abilities/gluttony.rs) | 2 | Match | The holder can use a pinch Berry between one quarter and half of maximum HP. | [くいしんぼう](https://wiki.pokemonwiki.com/wiki/くいしんぼう) 718816 |
| [`gorilla_tactics`](../tests/battles/abilities/gorilla_tactics.rs) | 3 | Action | The action check permits only the first selected move. | [ごりむちゅう](https://wiki.pokemonwiki.com/wiki/ごりむちゅう) 679075 |
| [`guts`](../tests/battles/abilities/guts.rs) | 3 | Match | Poison increases physical damage. It does not increase special damage. | [こんじょう](https://wiki.pokemonwiki.com/wiki/こんじょう) 718783 |
| [`harvest`](../tests/battles/abilities/harvest.rs) | 2 | Match | Sunlight makes recovery of the used Berry certain. | [しゅうかく](https://wiki.pokemonwiki.com/wiki/しゅうかく) 679016 |
| [`honey_gather`](../tests/battles/abilities/honey_gather.rs) | 4 | Match | At level 50, five of the 20 values give Honey. | [みつあつめ](https://wiki.pokemonwiki.com/wiki/みつあつめ) 694013 |
| [`huge_power`](../tests/battles/abilities/huge_power.rs) | 2 | Match | The Attack increase changes physical damage. | [ちからもち](https://wiki.pokemonwiki.com/wiki/ちからもち) 718780 |
| [`hustle`](../tests/battles/abilities/hustle.rs) | 2 | Match | A physical move with 100% accuracy misses at an accuracy value of 80. | [はりきり](https://wiki.pokemonwiki.com/wiki/はりきり) 726390 |
| [`hydration`](../tests/battles/abilities/hydration.rs) | 2 | Match | Rain cures the burn at the end of the turn. | [うるおいボディ](https://wiki.pokemonwiki.com/wiki/うるおいボディ) 676287 |
| [`hyper_cutter`](../tests/battles/abilities/hyper_cutter.rs) | 2 | Match | The opponent cannot decrease Attack with Growl. | [かいりきバサミ](https://wiki.pokemonwiki.com/wiki/かいりきバサミ) 737898 |
| [`ice_body`](../tests/battles/abilities/ice_body.rs) | 2 | Match | Hail restores one sixteenth of maximum HP. | [アイスボディ](https://wiki.pokemonwiki.com/wiki/アイスボディ) 677666 |
| [`illuminate`](../tests/battles/abilities/illuminate.rs) | 2 | Version | Generation IX adds protection against a decrease in accuracy. | [はっこう](https://wiki.pokemonwiki.com/wiki/はっこう) 704801 |
| [`immunity`](../tests/battles/abilities/immunity.rs) | 2 | Match | Toxic cannot cause bad poison. | [めんえき](https://wiki.pokemonwiki.com/wiki/めんえき) 680053 |
| [`imposter`](../tests/battles/abilities/imposter.rs) | 2 | Match | Ditto transforms on entry. | [かわりもの](https://wiki.pokemonwiki.com/wiki/かわりもの) 686687 |
| [`infiltrator`](../tests/battles/abilities/infiltrator.rs) | 2 | Version | From generation VI, Tackle can hit the target behind a substitute. | [すりぬけ](https://wiki.pokemonwiki.com/wiki/すりぬけ) 718811 |
| [`innards_out`](../tests/battles/abilities/innards_out.rs) | 2 | Match | The effect requires a knockout. The positive checks are in the regression report. | [とびだすなかみ](https://wiki.pokemonwiki.com/wiki/とびだすなかみ) 653244 |
| [`inner_focus`](../tests/battles/abilities/inner_focus.rs) | 2 | Match | The user can act after the same hit that causes a flinch in the control. | [せいしんりょく](https://wiki.pokemonwiki.com/wiki/せいしんりょく) 721572 |
| [`insomnia`](../tests/battles/abilities/insomnia.rs) | 2 | Match | Spore cannot cause sleep. | [ふみん](https://wiki.pokemonwiki.com/wiki/ふみん) 697536 |
| [`intimidate`](../tests/battles/abilities/intimidate.rs) | 4 | Match | The ability decreases the opponent’s Attack by one stage on entry. | [いかく](https://wiki.pokemonwiki.com/wiki/いかく) 735557 |
| [`iron_barbs`](../tests/battles/abilities/iron_barbs.rs) | 2 | Match | Contact costs the attacker one eighth of its maximum HP. | [てつのトゲ](https://wiki.pokemonwiki.com/wiki/てつのトゲ) 679198 |
| [`iron_fist`](../tests/battles/abilities/iron_fist.rs) | 2 | Match | Fire Punch gets the bonus. Tackle does not. | [てつのこぶし](https://wiki.pokemonwiki.com/wiki/てつのこぶし) 679426 |

### Abilities J to L

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`justified`](../tests/battles/abilities/justified.rs) | 2 | Match | Damage from a Dark attack raises Attack. | [せいぎのこころ](https://wiki.pokemonwiki.com/wiki/せいぎのこころ) 709879 |
| [`keen_eye`](../tests/battles/abilities/keen_eye.rs) | 2 | Match | Smokescreen cannot decrease accuracy. | [するどいめ](https://wiki.pokemonwiki.com/wiki/するどいめ) 697065 |
| [`leaf_guard`](../tests/battles/abilities/leaf_guard.rs) | 2 | Match | Sunlight prevents paralysis in this test. | [リーフガード](https://wiki.pokemonwiki.com/wiki/リーフガード) 680210 |
| [`levitate`](../tests/battles/abilities/levitate.rs) | 2 | Match | Earthquake cannot hit the target. | [ふゆう](https://wiki.pokemonwiki.com/wiki/ふゆう) 736885 |
| [`lightning_rod`](../tests/battles/abilities/lightning_rod.rs) | 4 | Version | From generation V, the Electric move raises Special Attack and causes no damage. | [ひらいしん](https://wiki.pokemonwiki.com/wiki/ひらいしん) 725931 |
| [`light_metal`](../tests/battles/abilities/light_metal.rs) | 2 | Match | Lower weight decreases Low Kick damage in this test. It does not change Tackle damage. | [ライトメタル](https://wiki.pokemonwiki.com/wiki/ライトメタル) 693715, [けたぐり](https://wiki.pokemonwiki.com/wiki/けたぐり) 711286 |
| [`limber`](../tests/battles/abilities/limber.rs) | 2 | Match | Glare cannot cause paralysis. | [じゅうなん](https://wiki.pokemonwiki.com/wiki/じゅうなん) 690550 |
| [`liquid_ooze`](../tests/battles/abilities/liquid_ooze.rs) | 2 | Match | Absorb causes damage to its user in place of recovery. | [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |

### Abilities M to O

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`magic_bounce`](../tests/battles/abilities/magic_bounce.rs) | 6 | Match | Growl does not lower the target’s Attack. Tackle can still hit. | [マジックミラー](https://wiki.pokemonwiki.com/wiki/マジックミラー) 718856, [マジックコート (状態変化)](https://wiki.pokemonwiki.com/wiki/マジックコート_%28状態変化%29) 617134 |
| [`magic_guard`](../tests/battles/abilities/magic_guard.rs) | 2 | Match | Poison causes no HP loss. | [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [`magma_armor`](../tests/battles/abilities/magma_armor.rs) | 2 | Match | The ability cures an existing freeze. | [マグマのよろい](https://wiki.pokemonwiki.com/wiki/マグマのよろい) 680121 |
| [`magnet_pull`](../tests/battles/abilities/magnet_pull.rs) | 3 | Action | The action check blocks the switch for a Steel type. | [じりょく](https://wiki.pokemonwiki.com/wiki/じりょく) 675987 |
| [`marvel_scale`](../tests/battles/abilities/marvel_scale.rs) | 3 | Match | Poison increases Defense. Only physical damage changes in this pair. | [ふしぎなうろこ](https://wiki.pokemonwiki.com/wiki/ふしぎなうろこ) 718786 |
| [`mega_launcher`](../tests/battles/abilities/mega_launcher.rs) | 2 | Match | Water Pulse gets the power bonus. Water Gun does not. | [メガランチャー](https://wiki.pokemonwiki.com/wiki/メガランチャー) 677550 |
| [`mega_sol`](../tests/battles/abilities/mega_sol.rs) | 2 | Game | Polished Crystal gives Solar Beam the sunlight effect in clear weather. | [ソーラービーム](https://wiki.pokemonwiki.com/wiki/ソーラービーム) 709626 |
| [`minds_eye`](../tests/battles/abilities/minds_eye.rs) | 2 | Match | A Normal attack can hit the Ghost target. | [しんがん](https://wiki.pokemonwiki.com/wiki/しんがん) 678143 |
| [`mold_breaker`](../tests/battles/abilities/mold_breaker.rs) | 2 | Match | Earthquake can hit a target with Levitate. | [かたやぶり](https://wiki.pokemonwiki.com/wiki/かたやぶり) 735582 |
| [`moody`](../tests/battles/abilities/moody.rs) | 4 | Match | At the end of the turn, one stat increases two stages. Another stat decreases one stage. | [ムラっけ](https://wiki.pokemonwiki.com/wiki/ムラっけ) 697811 |
| [`motor_drive`](../tests/battles/abilities/motor_drive.rs) | 4 | Match | ThunderShock raises Speed and causes no damage. | [でんきエンジン](https://wiki.pokemonwiki.com/wiki/でんきエンジン) 678040 |
| [`moxie`](../tests/battles/abilities/moxie.rs) | 2 | Match | A knockout from an attack raises Attack. | [じしんかじょう](https://wiki.pokemonwiki.com/wiki/じしんかじょう) 718676 |
| [`multiscale`](../tests/battles/abilities/multiscale.rs) | 2 | Match | The damage reduction requires full HP. | [マルチスケイル](https://wiki.pokemonwiki.com/wiki/マルチスケイル) 718405 |
| [`natural_cure`](../tests/battles/abilities/natural_cure.rs) | 2 | Match | A switch cures the burn. | [しぜんかいふく](https://wiki.pokemonwiki.com/wiki/しぜんかいふく) 718820 |
| [`neutralizing_gas`](../tests/battles/abilities/neutralizing_gas.rs) | 2 | Match | Intimidate has no effect on entry. | [かがくへんかガス](https://wiki.pokemonwiki.com/wiki/かがくへんかガス) 662392 |
| [`no_guard`](../tests/battles/abilities/no_guard.rs) | 2 | Match | Hypnosis hits at a value that normally gives a miss. | [ノーガード](https://wiki.pokemonwiki.com/wiki/ノーガード) 718787 |
| [`oblivious`](../tests/battles/abilities/oblivious.rs) | 2 | Match | Attract cannot cause attraction. | [どんかん](https://wiki.pokemonwiki.com/wiki/どんかん) 718815 |
| [`overcoat`](../tests/battles/abilities/overcoat.rs) | 4 | Version | The target takes no sand damage. From generation VI, it also blocks Spore. | [ぼうじん](https://wiki.pokemonwiki.com/wiki/ぼうじん) 729176 |
| [`overgrow`](../tests/battles/abilities/overgrow.rs) | 3 | Match | The Grass bonus applies at one third of maximum HP. It stops one HP above this limit. | [しんりょく](https://wiki.pokemonwiki.com/wiki/しんりょく) 727879 |
| [`own_tempo`](../tests/battles/abilities/own_tempo.rs) | 2 | Match | Confuse Ray cannot cause confusion. | [マイペース](https://wiki.pokemonwiki.com/wiki/マイペース) 697323 |

### Abilities P to R

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`parental_bond`](../tests/battles/abilities/parental_bond.rs) | 2 | Match | The second Seismic Toss hit does the same fixed damage as the first hit. | [おやこあい](https://wiki.pokemonwiki.com/wiki/おやこあい) 677505 |
| [`pastel_veil`](../tests/battles/abilities/pastel_veil.rs) | 2 | Match | Toxic cannot cause bad poison. | [パステルベール](https://wiki.pokemonwiki.com/wiki/パステルベール) 721509 |
| [`perish_body`](../tests/battles/abilities/perish_body.rs) | 2 | Match | Contact starts the attacker’s count at three. | [ほろびのボディ](https://wiki.pokemonwiki.com/wiki/ほろびのボディ) 680118 |
| [`pickpocket`](../tests/battles/abilities/pickpocket.rs) | 2 | Match | The target with an empty item slot takes the attacker’s item after contact. | [わるいてぐせ](https://wiki.pokemonwiki.com/wiki/わるいてぐせ) 648835 |
| [`pickup`](../tests/battles/abilities/pickup.rs) | 2 | Version | From generation V, the user can collect the Berry that the opponent used in this turn. | [ものひろい](https://wiki.pokemonwiki.com/wiki/ものひろい) 696195 |
| [`pixilate`](../tests/battles/abilities/pixilate.rs) | 2 | Match | Tackle becomes Fairy and can hit the Ghost target. | [フェアリースキン](https://wiki.pokemonwiki.com/wiki/フェアリースキン) 718803 |
| [`poison_heal`](../tests/battles/abilities/poison_heal.rs) | 2 | Match | Poison restores one eighth of maximum HP. | [ポイズンヒール](https://wiki.pokemonwiki.com/wiki/ポイズンヒール) 680103 |
| [`poison_point`](../tests/battles/abilities/poison_point.rs) | 2 | Version | From generation IV, contact has a 30% chance to poison the attacker. | [どくのトゲ](https://wiki.pokemonwiki.com/wiki/どくのトゲ) 691004 |
| [`poison_touch`](../tests/battles/abilities/poison_touch.rs) | 2 | Match | Contact has a 30% chance to poison the target. | [どくしゅ](https://wiki.pokemonwiki.com/wiki/どくしゅ) 679438 |
| [`prankster`](../tests/battles/abilities/prankster.rs) | 2 | Match | The status move gets one more level of priority. | [いたずらごころ](https://wiki.pokemonwiki.com/wiki/いたずらごころ) 697197 |
| [`pressure`](../tests/battles/abilities/pressure.rs) | 2 | Match | An attack against the holder costs one additional PP. | [プレッシャー](https://wiki.pokemonwiki.com/wiki/プレッシャー) 718665 |
| [`quick_draw`](../tests/battles/abilities/quick_draw.rs) | 2 | Match | The attack has a 30% chance to occur first in its priority group. | [クイックドロウ](https://wiki.pokemonwiki.com/wiki/クイックドロウ) 679022 |
| [`quick_feet`](../tests/battles/abilities/quick_feet.rs) | 4 | Version | Poison and paralysis increase Speed by 50%. Without this ability, paralysis halves Speed from generation VII. | [はやあし](https://wiki.pokemonwiki.com/wiki/はやあし) 699373, [まひ](https://wiki.pokemonwiki.com/wiki/まひ) 674635 |
| [`rain_dish`](../tests/battles/abilities/rain_dish.rs) | 2 | Match | Rain restores one sixteenth of maximum HP. | [あめうけざら](https://wiki.pokemonwiki.com/wiki/あめうけざら) 677667 |
| [`rattled`](../tests/battles/abilities/rattled.rs) | 2 | Match | Damage from a Dark attack raises Speed. | [びびり](https://wiki.pokemonwiki.com/wiki/びびり) 718792 |
| [`reckless`](../tests/battles/abilities/reckless.rs) | 2 | Match | The specified recoil move gets a power bonus. | [すてみ](https://wiki.pokemonwiki.com/wiki/すてみ) 678473 |
| [`regenerator`](../tests/battles/abilities/regenerator.rs) | 2 | Match | A switch restores one third of maximum HP. | [さいせいりょく](https://wiki.pokemonwiki.com/wiki/さいせいりょく) 718859 |
| [`rivalry`](../tests/battles/abilities/rivalry.rs) | 2 | Match | The same sex increases damage. The opposite sex decreases damage. | [とうそうしん](https://wiki.pokemonwiki.com/wiki/とうそうしん) 679433 |
| [`rock_head`](../tests/battles/abilities/rock_head.rs) | 2 | Match | Double-Edge causes no recoil. | [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565 |
| [`run_away`](../tests/battles/abilities/run_away.rs) | 2 | Game | Polished Crystal permits a switch out of Arena Trap. This check uses the action validator. | [にげあし](https://wiki.pokemonwiki.com/wiki/にげあし) 718808 |

### Abilities S to U

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`sand_force`](../tests/battles/abilities/sand_force.rs) | 3 | Match | The sandstorm increases Ground damage. It gives no bonus to a Normal attack. | [すなのちから](https://wiki.pokemonwiki.com/wiki/すなのちから) 679339 |
| [`sand_rush`](../tests/battles/abilities/sand_rush.rs) | 2 | Match | A sandstorm doubles Speed. | [すなかき](https://wiki.pokemonwiki.com/wiki/すなかき) 679284 |
| [`sand_stream`](../tests/battles/abilities/sand_stream.rs) | 2 | Match | The ability starts a sandstorm on entry. | [すなおこし](https://wiki.pokemonwiki.com/wiki/すなおこし) 718788 |
| [`sand_veil`](../tests/battles/abilities/sand_veil.rs) | 3 | Match | A sandstorm decreases the accuracy of the incoming move. | [すながくれ](https://wiki.pokemonwiki.com/wiki/すながくれ) 644406 |
| [`sap_sipper`](../tests/battles/abilities/sap_sipper.rs) | 4 | Match | Vine Whip raises Attack and causes no damage. | [そうしょく](https://wiki.pokemonwiki.com/wiki/そうしょく) 695811 |
| [`scrappy`](../tests/battles/abilities/scrappy.rs) | 2 | Match | Tackle can hit the Ghost target. | [きもったま](https://wiki.pokemonwiki.com/wiki/きもったま) 678142 |
| [`screen_cleaner`](../tests/battles/abilities/screen_cleaner.rs) | 2 | Match | Entry removes Reflect. | [バリアフリー](https://wiki.pokemonwiki.com/wiki/バリアフリー) 679535 |
| [`serene_grace`](../tests/battles/abilities/serene_grace.rs) | 2 | Match | The chance of a flinch from Bite doubles to 60%. | [てんのめぐみ](https://wiki.pokemonwiki.com/wiki/てんのめぐみ) 690542, [かみつく](https://wiki.pokemonwiki.com/wiki/かみつく) 718974 |
| [`shadow_tag`](../tests/battles/abilities/shadow_tag.rs) | 3 | Action | The action check blocks the switch. The Ghost type can switch from generation VI. | [かげふみ](https://wiki.pokemonwiki.com/wiki/かげふみ) 735580 |
| [`sharpness`](../tests/battles/abilities/sharpness.rs) | 2 | Match | X-Scissor gets the bonus. Tackle does not. | [きれあじ](https://wiki.pokemonwiki.com/wiki/きれあじ) 678399 |
| [`shed_skin`](../tests/battles/abilities/shed_skin.rs) | 2 | Version | The chance to cure a burn is 30% from generation IV. | [だっぴ](https://wiki.pokemonwiki.com/wiki/だっぴ) 676286 |
| [`sheer_force`](../tests/battles/abilities/sheer_force.rs) | 2 | Match | Mud-Slap loses its accuracy effect. | [ちからずく](https://wiki.pokemonwiki.com/wiki/ちからずく) 692303 |
| [`shell_armor`](../tests/battles/abilities/shell_armor.rs) | 2 | Match | The ability prevents a critical hit. | [シェルアーマー](https://wiki.pokemonwiki.com/wiki/シェルアーマー) 718855 |
| [`shield_dust`](../tests/battles/abilities/shield_dust.rs) | 2 | Match | Mud-Slap cannot decrease the target’s accuracy. | [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`skill_link`](../tests/battles/abilities/skill_link.rs) | 2 | Match | Icicle Spear hits five times. | [スキルリンク](https://wiki.pokemonwiki.com/wiki/スキルリンク) 679286, [つららばり](https://wiki.pokemonwiki.com/wiki/つららばり) 728650 |
| [`slush_rush`](../tests/battles/abilities/slush_rush.rs) | 2 | Match | Hail doubles Speed. | [ゆきかき](https://wiki.pokemonwiki.com/wiki/ゆきかき) 679285 |
| [`sniper`](../tests/battles/abilities/sniper.rs) | 2 | Match | The bonus requires a critical hit. | [スナイパー](https://wiki.pokemonwiki.com/wiki/スナイパー) 718661 |
| [`snow_cloak`](../tests/battles/abilities/snow_cloak.rs) | 3 | Match | Hail decreases the accuracy of the incoming move. | [ゆきがくれ](https://wiki.pokemonwiki.com/wiki/ゆきがくれ) 718857 |
| [`snow_warning`](../tests/battles/abilities/snow_warning.rs) | 2 | Version | Entry starts hail in generations IV through VIII. Generation IX uses snow. | [ゆきふらし](https://wiki.pokemonwiki.com/wiki/ゆきふらし) 718794 |
| [`solar_power`](../tests/battles/abilities/solar_power.rs) | 2 | Match | Sunlight costs one eighth of maximum HP. | [サンパワー](https://wiki.pokemonwiki.com/wiki/サンパワー) 679206 |
| [`solid_rock`](../tests/battles/abilities/solid_rock.rs) | 2 | Match | The ability decreases super effective damage. It has no effect on neutral damage. | [ハードロック](https://wiki.pokemonwiki.com/wiki/ハードロック) 678160 |
| [`soundproof`](../tests/battles/abilities/soundproof.rs) | 4 | Match | The target blocks Growl and Hyper Voice. | [ぼうおん](https://wiki.pokemonwiki.com/wiki/ぼうおん) 730446 |
| [`speed_boost`](../tests/battles/abilities/speed_boost.rs) | 2 | Match | Speed increases one stage at the end of the turn after the user selects an action. | [かそく](https://wiki.pokemonwiki.com/wiki/かそく) 735732 |
| [`static`](../tests/battles/abilities/static.rs) | 2 | Version | Contact has a 30% chance to cause paralysis from generation IV. | [せいでんき](https://wiki.pokemonwiki.com/wiki/せいでんき) 718396 |
| [`steadfast`](../tests/battles/abilities/steadfast.rs) | 3 | Match | A flinch raises Speed. A hit alone is insufficient. | [ふくつのこころ](https://wiki.pokemonwiki.com/wiki/ふくつのこころ) 718400 |
| [`steely_spirit`](../tests/battles/abilities/steely_spirit.rs) | 2 | Match | The ability increases Steel damage. It has no effect on Normal damage. | [はがねのせいしん](https://wiki.pokemonwiki.com/wiki/はがねのせいしん) 679522 |
| [`stench`](../tests/battles/abilities/stench.rs) | 2 | Version | From generation V, Tackle has a 10% chance to cause a flinch. | [あくしゅう](https://wiki.pokemonwiki.com/wiki/あくしゅう) 679047 |
| [`sticky_hold`](../tests/battles/abilities/sticky_hold.rs) | 2 | Match | Thief cannot take Leftovers. | [ねんちゃく](https://wiki.pokemonwiki.com/wiki/ねんちゃく) 729177 |
| [`sturdy`](../tests/battles/abilities/sturdy.rs) | 2 | Version | From generation V, a single hit from full HP leaves at least one HP. | [がんじょう](https://wiki.pokemonwiki.com/wiki/がんじょう) 718817 |
| [`suction_cups`](../tests/battles/abilities/suction_cups.rs) | 2 | Match | Roar cannot cause a switch. | [きゅうばん](https://wiki.pokemonwiki.com/wiki/きゅうばん) 694414 |
| [`super_luck`](../tests/battles/abilities/super_luck.rs) | 2 | Match | One extra critical stage gives three successful values in 24. | [きょううん](https://wiki.pokemonwiki.com/wiki/きょううん) 737818, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`swarm`](../tests/battles/abilities/swarm.rs) | 3 | Match | The Bug bonus applies at one third of maximum HP. It stops one HP above this limit. | [むしのしらせ](https://wiki.pokemonwiki.com/wiki/むしのしらせ) 693566 |
| [`swift_swim`](../tests/battles/abilities/swift_swim.rs) | 4 | Match | Rain doubles Speed. | [すいすい](https://wiki.pokemonwiki.com/wiki/すいすい) 718657 |
| [`synchronize`](../tests/battles/abilities/synchronize.rs) | 2 | Partial | Glare also paralyzes the attacker. These two tests check the result only. | [シンクロ](https://wiki.pokemonwiki.com/wiki/シンクロ) 718809 |
| [`tangled_feet`](../tests/battles/abilities/tangled_feet.rs) | 3 | Match | Confusion halves the accuracy of the incoming move. | [ちどりあし](https://wiki.pokemonwiki.com/wiki/ちどりあし) 679425 |
| [`tangling_hair`](../tests/battles/abilities/tangling_hair.rs) | 2 | Match | Contact decreases the attacker’s Speed. | [カーリーヘアー](https://wiki.pokemonwiki.com/wiki/カーリーヘアー) 677476 |
| [`technician`](../tests/battles/abilities/technician.rs) | 2 | Match | Power 60 qualifies for the bonus. Higher power does not. | [テクニシャン](https://wiki.pokemonwiki.com/wiki/テクニシャン) 718789 |
| [`thick_fat`](../tests/battles/abilities/thick_fat.rs) | 3 | Match | Fire and Ice attacks cause less damage. Water damage stays the same. | [あついしぼう](https://wiki.pokemonwiki.com/wiki/あついしぼう) 736884 |
| [`tinted_lens`](../tests/battles/abilities/tinted_lens.rs) | 2 | Match | A resisted attack gets the damage bonus. A neutral attack does not. | [いろめがね](https://wiki.pokemonwiki.com/wiki/いろめがね) 678140 |
| [`torrent`](../tests/battles/abilities/torrent.rs) | 3 | Match | The Water bonus applies at one third of maximum HP. It stops one HP above this limit. | [げきりゅう](https://wiki.pokemonwiki.com/wiki/げきりゅう) 678361 |
| [`tough_claws`](../tests/battles/abilities/tough_claws.rs) | 2 | Match | The power bonus requires contact. | [かたいツメ](https://wiki.pokemonwiki.com/wiki/かたいツメ) 678269 |
| [`trace`](../tests/battles/abilities/trace.rs) | 2 | Match | The user copies the specified opposing ability on entry. | [トレース](https://wiki.pokemonwiki.com/wiki/トレース) 710808 |
| [`unaware`](../tests/battles/abilities/unaware.rs) | 2 | Match | The target ignores the Attack increase from Swords Dance. | [てんねん](https://wiki.pokemonwiki.com/wiki/てんねん) 654001 |
| [`unburden`](../tests/battles/abilities/unburden.rs) | 3 | Match | Berry use doubles Speed. An empty slot on entry gives no bonus. | [かるわざ](https://wiki.pokemonwiki.com/wiki/かるわざ) 690650 |
| [`unnerve`](../tests/battles/abilities/unnerve.rs) | 2 | Match | The opponent cannot use its Berry. | [きんちょうかん](https://wiki.pokemonwiki.com/wiki/きんちょうかん) 694316 |

### Abilities V to X

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`vital_spirit`](../tests/battles/abilities/vital_spirit.rs) | 2 | Match | Spore cannot cause sleep. | [やるき](https://wiki.pokemonwiki.com/wiki/やるき) 695393 |
| [`volt_absorb`](../tests/battles/abilities/volt_absorb.rs) | 2 | Match | ThunderShock restores one quarter of maximum HP. | [ちくでん](https://wiki.pokemonwiki.com/wiki/ちくでん) 718863 |
| [`water_absorb`](../tests/battles/abilities/water_absorb.rs) | 4 | Match | Water Gun restores one quarter of maximum HP. | [ちょすい](https://wiki.pokemonwiki.com/wiki/ちょすい) 706622 |
| [`water_veil`](../tests/battles/abilities/water_veil.rs) | 2 | Match | Will-O-Wisp cannot cause a burn. | [みずのベール](https://wiki.pokemonwiki.com/wiki/みずのベール) 680125 |
| [`weak_armor`](../tests/battles/abilities/weak_armor.rs) | 4 | Match | Special damage does not activate the ability. The physical cases are in the regression report. | [くだけるよろい](https://wiki.pokemonwiki.com/wiki/くだけるよろい) 718682 |
| [`white_smoke`](../tests/battles/abilities/white_smoke.rs) | 2 | Match | Growl cannot decrease Attack. | [しろいけむり](https://wiki.pokemonwiki.com/wiki/しろいけむり) 679050 |
| [`wind_rider`](../tests/battles/abilities/wind_rider.rs) | 4 | Match | Gust raises Attack and causes no damage. | [かぜのり](https://wiki.pokemonwiki.com/wiki/かぜのり) 678178 |
| [`wonder_skin`](../tests/battles/abilities/wonder_skin.rs) | 2 | Match | Glare misses at an accuracy value of 50. | [ミラクルスキン](https://wiki.pokemonwiki.com/wiki/ミラクルスキン) 687178 |

## Moves

The review covers 255 modules and 823 checks.

### Moves A to C

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`absorb`](../tests/battles/moves/absorb.rs) | 2 | Match | The user recovers half the damage. Liquid Ooze reverses the effect. | [すいとる](https://wiki.pokemonwiki.com/wiki/すいとる) 699432, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`acid`](../tests/battles/moves/acid.rs) | 2 | Version | From generation IV, the 10% decrease applies to Special Defense. | [ようかいえき](https://wiki.pokemonwiki.com/wiki/ようかいえき) 718161 |
| [`acrobatics`](../tests/battles/moves/acrobatics.rs) | 2 | Game | An empty item slot doubles damage in the game description. The wiki doubles power. | [アクロバット](https://wiki.pokemonwiki.com/wiki/アクロバット) 728962, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`aerial_ace`](../tests/battles/moves/aerial_ace.rs) | 2 | Match | The attack ignores increased evasion. | [つばめがえし](https://wiki.pokemonwiki.com/wiki/つばめがえし) 706270 |
| [`aeroblast`](../tests/battles/moves/aeroblast.rs) | 6 | Match | Power is 100. Accuracy is 95%. The critical stage increases by one. | [エアロブラスト](https://wiki.pokemonwiki.com/wiki/エアロブラスト) 730238, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`agility`](../tests/battles/moves/agility.rs) | 2 | Match | Speed increases by two stages. | [こうそくいどう](https://wiki.pokemonwiki.com/wiki/こうそくいどう) 726029 |
| [`air_slash`](../tests/battles/moves/air_slash.rs) | 2 | Match | The chance of a flinch is 30%. | [エアスラッシュ](https://wiki.pokemonwiki.com/wiki/エアスラッシュ) 735062 |
| [`amnesia`](../tests/battles/moves/amnesia.rs) | 2 | Version | From generation II, Special Defense increases by two stages. | [ドわすれ](https://wiki.pokemonwiki.com/wiki/ドわすれ) 685971 |
| [`ancientpower`](../tests/battles/moves/ancientpower.rs) | 2 | Match | The chance to increase all five stats is 10%. | [げんしのちから](https://wiki.pokemonwiki.com/wiki/げんしのちから) 734928 |
| [`aqua_jet`](../tests/battles/moves/aqua_jet.rs) | 2 | Match | Positive priority takes precedence over Speed. | [アクアジェット](https://wiki.pokemonwiki.com/wiki/アクアジェット) 734958 |
| [`aqua_tail`](../tests/battles/moves/aqua_tail.rs) | 4 | Match | Physical power is 90. Accuracy is 90%. | [アクアテール](https://wiki.pokemonwiki.com/wiki/アクアテール) 719420 |
| [`astonish`](../tests/battles/moves/astonish.rs) | 2 | Match | The chance of a flinch is 30%. | [おどろかす](https://wiki.pokemonwiki.com/wiki/おどろかす) 734905 |
| [`attract`](../tests/battles/moves/attract.rs) | 2 | Match | The two Pokémon must have opposite sexes. | [メロメロ](https://wiki.pokemonwiki.com/wiki/メロメロ) 686165 |
| [`aura_sphere`](../tests/battles/moves/aura_sphere.rs) | 2 | Match | The attack ignores increased evasion. | [はどうだん](https://wiki.pokemonwiki.com/wiki/はどうだん) 710220 |
| [`aurora_beam`](../tests/battles/moves/aurora_beam.rs) | 2 | Match | The chance to decrease Attack is 10%. | [オーロラビーム](https://wiki.pokemonwiki.com/wiki/オーロラビーム) 710112 |
| [`avalanche`](../tests/battles/moves/avalanche.rs) | 2 | Game | A previous hit from the target doubles damage in the description. The wiki doubles power. | [ゆきなだれ](https://wiki.pokemonwiki.com/wiki/ゆきなだれ) 710118, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`barrier`](../tests/battles/moves/barrier.rs) | 2 | Match | Defense increases by two stages. | [バリアー](https://wiki.pokemonwiki.com/wiki/バリアー) 692691 |
| [`baton_pass`](../tests/battles/moves/baton_pass.rs) | 4 | Match | The replacement keeps the Attack increase and the substitute. | [バトンタッチ](https://wiki.pokemonwiki.com/wiki/バトンタッチ) 690572 |
| [`belly_drum`](../tests/battles/moves/belly_drum.rs) | 4 | Match | The user must have more than half its maximum HP to maximize Attack. | [はらだいこ](https://wiki.pokemonwiki.com/wiki/はらだいこ) 686028 |
| [`bite`](../tests/battles/moves/bite.rs) | 2 | Match | The chance of a flinch is 30%. | [かみつく](https://wiki.pokemonwiki.com/wiki/かみつく) 718974 |
| [`blizzard`](../tests/battles/moves/blizzard.rs) | 2 | Match | The chance to freeze the target is 10%. | [ふぶき](https://wiki.pokemonwiki.com/wiki/ふぶき) 734927 |
| [`body_slam`](../tests/battles/moves/body_slam.rs) | 2 | Match | The chance of paralysis is 30%. | [のしかかり](https://wiki.pokemonwiki.com/wiki/のしかかり) 734952 |
| [`bonemerang`](../tests/battles/moves/bonemerang.rs) | 2 | Match | Two hits occur against a target without immunity. | [ホネブーメラン](https://wiki.pokemonwiki.com/wiki/ホネブーメラン) 686051 |
| [`brave_bird`](../tests/battles/moves/brave_bird.rs) | 2 | Match | The user loses HP without Rock Head. See the separate test for the amount. | [ブレイブバード](https://wiki.pokemonwiki.com/wiki/ブレイブバード) 725156, [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565 |
| [`brick_break`](../tests/battles/moves/brick_break.rs) | 4 | Match | The attack removes Reflect and Light Screen. | [かわらわり](https://wiki.pokemonwiki.com/wiki/かわらわり) 734938 |
| [`bubble_beam`](../tests/battles/moves/bubble_beam.rs) | 2 | Match | The chance to decrease Speed is 10%. | [バブルこうせん](https://wiki.pokemonwiki.com/wiki/バブルこうせん) 715324 |
| [`bug_bite`](../tests/battles/moves/bug_bite.rs) | 4 | Match | The attacker uses the target’s Oran Berry. Other items stay with the target. | [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`bug_buzz`](../tests/battles/moves/bug_buzz.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [むしのさざめき](https://wiki.pokemonwiki.com/wiki/むしのさざめき) 734948 |
| [`bulk_up`](../tests/battles/moves/bulk_up.rs) | 4 | Match | Attack and Defense each increase by one stage. | [ビルドアップ](https://wiki.pokemonwiki.com/wiki/ビルドアップ) 732903 |
| [`bulldoze`](../tests/battles/moves/bulldoze.rs) | 2 | Match | A hit decreases Speed unless Shield Dust blocks the effect. | [じならし](https://wiki.pokemonwiki.com/wiki/じならし) 734919, [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`bullet_punch`](../tests/battles/moves/bullet_punch.rs) | 2 | Match | Positive priority takes precedence over Speed. | [バレットパンチ](https://wiki.pokemonwiki.com/wiki/バレットパンチ) 720975 |
| [`calm_mind`](../tests/battles/moves/calm_mind.rs) | 4 | Match | Special Attack and Special Defense each increase by one stage. | [めいそう](https://wiki.pokemonwiki.com/wiki/めいそう) 725925 |
| [`charm`](../tests/battles/moves/charm.rs) | 3 | Match | Attack decreases by two stages down to the lower limit. Clear Amulet prevents the decrease. | [あまえる](https://wiki.pokemonwiki.com/wiki/あまえる) 735058, [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407, [ランク補正](https://wiki.pokemonwiki.com/wiki/ランク補正) 668708 |
| [`close_combat`](../tests/battles/moves/close_combat.rs) | 4 | Match | A successful hit decreases both defenses of the user. | [インファイト](https://wiki.pokemonwiki.com/wiki/インファイト) 734957 |
| [`confuse_ray`](../tests/battles/moves/confuse_ray.rs) | 2 | Match | The move causes confusion unless Own Tempo prevents it. | [あやしいひかり](https://wiki.pokemonwiki.com/wiki/あやしいひかり) 731471, [マイペース](https://wiki.pokemonwiki.com/wiki/マイペース) 697323 |
| [`confusion`](../tests/battles/moves/confusion.rs) | 2 | Match | The chance of confusion is 10%. | [ねんりき](https://wiki.pokemonwiki.com/wiki/ねんりき) 721505 |
| [`conversion`](../tests/battles/moves/conversion.rs) | 4 | Version | Generations II through V choose a different type from the known moves. Later games use the first move. | [テクスチャー](https://wiki.pokemonwiki.com/wiki/テクスチャー) 685948 |
| [`counter`](../tests/battles/moves/counter.rs) | 3 | Match | Only physical damage qualifies in this pair. The move returns twice that damage. | [カウンター](https://wiki.pokemonwiki.com/wiki/カウンター) 734937 |
| [`crabhammer`](../tests/battles/moves/crabhammer.rs) | 6 | Game | Power is 100. Polished Crystal specifies 95% accuracy. The wiki gives 90%. | [クラブハンマー](https://wiki.pokemonwiki.com/wiki/クラブハンマー) 710185, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`cross_chop`](../tests/battles/moves/cross_chop.rs) | 6 | Match | Power is 100. Accuracy is 80%. The critical stage increases by one. | [クロスチョップ](https://wiki.pokemonwiki.com/wiki/クロスチョップ) 720072, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`crunch`](../tests/battles/moves/crunch.rs) | 2 | Version | From generation IV, the 20% decrease applies to Defense. | [かみくだく](https://wiki.pokemonwiki.com/wiki/かみくだく) 734949 |
| [`curse`](../tests/battles/moves/curse.rs) | 10 | Match | A Ghost pays half its HP limit to curse the target. A Normal user changes its own stats. | [のろい](https://wiki.pokemonwiki.com/wiki/のろい) 685994, [のろい (状態変化)](https://wiki.pokemonwiki.com/wiki/のろい_%28状態変化%29) 614451 |
| [`cut`](../tests/battles/moves/cut.rs) | 5 | Game | Polished Crystal makes Cut a Steel attack with power 60. | [いあいぎり](https://wiki.pokemonwiki.com/wiki/いあいぎり) 687905 |

### Moves D to F

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`dark_pulse`](../tests/battles/moves/dark_pulse.rs) | 2 | Match | The chance of a flinch is 20%. | [あくのはどう](https://wiki.pokemonwiki.com/wiki/あくのはどう) 718121 |
| [`dazzlingleam`](../tests/battles/moves/dazzlingleam.rs) | 5 | Match | Special power is 80. The Fairy attack is super effective against a Dragon. | [マジカルシャイン](https://wiki.pokemonwiki.com/wiki/マジカルシャイン) 728666, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`defense_curl`](../tests/battles/moves/defense_curl.rs) | 2 | Match | Defense increases by one stage. | [まるくなる](https://wiki.pokemonwiki.com/wiki/まるくなる) 697550 |
| [`destiny_bond`](../tests/battles/moves/destiny_bond.rs) | 2 | Match | The direct knockout also causes the attacker to faint. | [みちづれ](https://wiki.pokemonwiki.com/wiki/みちづれ) 689855 |
| [`dig`](../tests/battles/moves/dig.rs) | 6 | Match | The user goes underground and attacks on the next turn. Earthquake can hit it underground. | [あなをほる](https://wiki.pokemonwiki.com/wiki/あなをほる) 732389, [あなをほる (状態変化)](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29) 614563 |
| [`disable`](../tests/battles/moves/disable.rs) | 10 | Version | The game specifies four turns. Failure at zero PP matches generations II through IV only. | [かなしばり](https://wiki.pokemonwiki.com/wiki/かなしばり) 715284, [かなしばり (状態変化)](https://wiki.pokemonwiki.com/wiki/かなしばり_%28状態変化%29) 698328, [メンタルハーブ](https://wiki.pokemonwiki.com/wiki/メンタルハーブ) 628483 |
| [`disarm_voice`](../tests/battles/moves/disarm_voice.rs) | 2 | Match | The attack ignores increased evasion. | [チャームボイス](https://wiki.pokemonwiki.com/wiki/チャームボイス) 720453 |
| [`dizzy_punch`](../tests/battles/moves/dizzy_punch.rs) | 2 | Match | The chance of confusion is 20%. | [ピヨピヨパンチ](https://wiki.pokemonwiki.com/wiki/ピヨピヨパンチ) 686035 |
| [`double_edge`](../tests/battles/moves/double_edge.rs) | 2 | Version | The test uses the generation IV fraction of one third. Later games round 33% to the nearest HP. | [すてみタックル](https://wiki.pokemonwiki.com/wiki/すてみタックル) 685914, [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353, [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565 |
| [`double_kick`](../tests/battles/moves/double_kick.rs) | 2 | Match | Two hits occur against a target without immunity. | [にどげり](https://wiki.pokemonwiki.com/wiki/にどげり) 734956 |
| [`double_slap`](../tests/battles/moves/double_slap.rs) | 4 | Match | The move hits two to five times and uses PP once. | [おうふくビンタ](https://wiki.pokemonwiki.com/wiki/おうふくビンタ) 686858 |
| [`double_team`](../tests/battles/moves/double_team.rs) | 2 | Match | Evasion increases by one stage. | [かげぶんしん](https://wiki.pokemonwiki.com/wiki/かげぶんしん) 733562 |
| [`dragonbreath`](../tests/battles/moves/dragonbreath.rs) | 2 | Match | The chance of paralysis is 30%. | [りゅうのいぶき](https://wiki.pokemonwiki.com/wiki/りゅうのいぶき) 734908 |
| [`dragon_claw`](../tests/battles/moves/dragon_claw.rs) | 3 | Match | Physical power is 80. Protect blocks the attack. | [ドラゴンクロー](https://wiki.pokemonwiki.com/wiki/ドラゴンクロー) 724260 |
| [`dragon_dance`](../tests/battles/moves/dragon_dance.rs) | 4 | Match | Attack and Speed each increase by one stage. | [りゅうのまい](https://wiki.pokemonwiki.com/wiki/りゅうのまい) 709408 |
| [`dragon_pulse`](../tests/battles/moves/dragon_pulse.rs) | 3 | Match | Special power is 85. Protect blocks the attack. | [りゅうのはどう](https://wiki.pokemonwiki.com/wiki/りゅうのはどう) 736452 |
| [`dragon_rage`](../tests/battles/moves/dragon_rage.rs) | 2 | Match | Damage is 40 HP. The Fairy target takes no damage. | [りゅうのいかり](https://wiki.pokemonwiki.com/wiki/りゅうのいかり) 686173, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`draining_kiss`](../tests/battles/moves/draining_kiss.rs) | 2 | Match | The user recovers three quarters of the damage. Liquid Ooze reverses recovery. | [ドレインキッス](https://wiki.pokemonwiki.com/wiki/ドレインキッス) 709475, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`drain_punch`](../tests/battles/moves/drain_punch.rs) | 2 | Match | The user recovers half the damage. Liquid Ooze reverses recovery. | [ドレインパンチ](https://wiki.pokemonwiki.com/wiki/ドレインパンチ) 720704, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`dream_eater`](../tests/battles/moves/dream_eater.rs) | 3 | Match | The target must be asleep for damage and recovery. | [ゆめくい](https://wiki.pokemonwiki.com/wiki/ゆめくい) 722791 |
| [`drill_peck`](../tests/battles/moves/drill_peck.rs) | 3 | Match | Physical power is 80. Protect blocks the attack. | [ドリルくちばし](https://wiki.pokemonwiki.com/wiki/ドリルくちばし) 726362 |
| [`dynamicpunch`](../tests/battles/moves/dynamicpunch.rs) | 2 | Match | A hit causes confusion unless Shield Dust blocks the effect. | [ばくれつパンチ](https://wiki.pokemonwiki.com/wiki/ばくれつパンチ) 734939, [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`earthquake`](../tests/battles/moves/earthquake.rs) | 2 | Version | The attack doubles damage against Dig in generation II and from generation V. | [じしん](https://wiki.pokemonwiki.com/wiki/じしん) 734953, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`earth_power`](../tests/battles/moves/earth_power.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [だいちのちから](https://wiki.pokemonwiki.com/wiki/だいちのちから) 710183 |
| [`ember`](../tests/battles/moves/ember.rs) | 2 | Match | The chance of a burn is 10%. | [ひのこ](https://wiki.pokemonwiki.com/wiki/ひのこ) 734946 |
| [`encore`](../tests/battles/moves/encore.rs) | 9 | Match | The last move needs PP. The effect forces three repeats. Mental Herb removes the effect. | [アンコール](https://wiki.pokemonwiki.com/wiki/アンコール) 726307, [アンコール (状態変化)](https://wiki.pokemonwiki.com/wiki/アンコール_%28状態変化%29) 622293, [メンタルハーブ](https://wiki.pokemonwiki.com/wiki/メンタルハーブ) 628483 |
| [`endure`](../tests/battles/moves/endure.rs) | 2 | Match | A hit that can cause a knockout leaves one HP. | [こらえる](https://wiki.pokemonwiki.com/wiki/こらえる) 685868 |
| [`energy_ball`](../tests/battles/moves/energy_ball.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [エナジーボール](https://wiki.pokemonwiki.com/wiki/エナジーボール) 735063 |
| [`explosion`](../tests/battles/moves/explosion.rs) | 4 | Match | The user faints unless Damp prevents the attack. | [だいばくはつ](https://wiki.pokemonwiki.com/wiki/だいばくはつ) 689547, [しめりけ](https://wiki.pokemonwiki.com/wiki/しめりけ) 687051 |
| [`extrasensory`](../tests/battles/moves/extrasensory.rs) | 2 | Match | The chance of a flinch is 10%. | [じんつうりき](https://wiki.pokemonwiki.com/wiki/じんつうりき) 717380 |
| [`extremespeed`](../tests/battles/moves/extremespeed.rs) | 2 | Version | From generation V, this attack has higher priority than Quick Attack. | [しんそく](https://wiki.pokemonwiki.com/wiki/しんそく) 685896 |
| [`facade`](../tests/battles/moves/facade.rs) | 3 | Game | The description doubles damage for poison or burn. A burn does not decrease the result. | [からげんき](https://wiki.pokemonwiki.com/wiki/からげんき) 693347, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`false_swipe`](../tests/battles/moves/false_swipe.rs) | 2 | Match | A hit that can cause a knockout leaves the target with one HP. | [みねうち](https://wiki.pokemonwiki.com/wiki/みねうち) 686135 |
| [`feint_attack`](../tests/battles/moves/feint_attack.rs) | 2 | Match | The attack ignores increased evasion. | [だましうち](https://wiki.pokemonwiki.com/wiki/だましうち) 711332 |
| [`fire_blast`](../tests/battles/moves/fire_blast.rs) | 2 | Match | The chance of a burn is 10%. | [だいもんじ](https://wiki.pokemonwiki.com/wiki/だいもんじ) 720355 |
| [`fire_punch`](../tests/battles/moves/fire_punch.rs) | 2 | Match | The chance of a burn is 10%. | [ほのおのパンチ](https://wiki.pokemonwiki.com/wiki/ほのおのパンチ) 718643 |
| [`fire_spin`](../tests/battles/moves/fire_spin.rs) | 5 | Game | The game specifies 90% accuracy. The trap costs one eighth of maximum HP per damage event. | [ほのおのうず](https://wiki.pokemonwiki.com/wiki/ほのおのうず) 725957, [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285 |
| [`flamethrower`](../tests/battles/moves/flamethrower.rs) | 2 | Match | The chance of a burn is 10%. | [かえんほうしゃ](https://wiki.pokemonwiki.com/wiki/かえんほうしゃ) 732904 |
| [`flame_charge`](../tests/battles/moves/flame_charge.rs) | 2 | Match | A hit increases Speed. Sheer Force removes the increase. | [ニトロチャージ](https://wiki.pokemonwiki.com/wiki/ニトロチャージ) 734959, [ちからずく](https://wiki.pokemonwiki.com/wiki/ちからずく) 692303 |
| [`flare_blitz`](../tests/battles/moves/flare_blitz.rs) | 4 | Version | The chance of a burn is 10%. The test uses the generation IV recoil fraction. | [フレアドライブ](https://wiki.pokemonwiki.com/wiki/フレアドライブ) 711743, [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353, [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565 |
| [`flash`](../tests/battles/moves/flash.rs) | 2 | Match | Accuracy decreases by one stage unless Keen Eye prevents the decrease. | [フラッシュ](https://wiki.pokemonwiki.com/wiki/フラッシュ) 692480, [するどいめ](https://wiki.pokemonwiki.com/wiki/するどいめ) 697065 |
| [`flash_cannon`](../tests/battles/moves/flash_cannon.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [ラスターカノン](https://wiki.pokemonwiki.com/wiki/ラスターカノン) 736460 |
| [`fly`](../tests/battles/moves/fly.rs) | 4 | Match | The user attacks on turn two. Gust can hit the user on turn one. | [そらをとぶ](https://wiki.pokemonwiki.com/wiki/そらをとぶ) 739335, [そらをとぶ (状態変化)](https://wiki.pokemonwiki.com/wiki/そらをとぶ_%28状態変化%29) 614564 |
| [`focus_blast`](../tests/battles/moves/focus_blast.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [きあいだま](https://wiki.pokemonwiki.com/wiki/きあいだま) 734930 |
| [`focus_energy`](../tests/battles/moves/focus_energy.rs) | 3 | Match | Two extra critical stages give a 50% chance of a critical hit. | [きあいだめ](https://wiki.pokemonwiki.com/wiki/きあいだめ) 691133, [きゅうしょアップ](https://wiki.pokemonwiki.com/wiki/きゅうしょアップ) 690286, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`foresight`](../tests/battles/moves/foresight.rs) | 2 | Match | Tackle can hit the Ghost target. | [みやぶる](https://wiki.pokemonwiki.com/wiki/みやぶる) 686136 |
| [`fresh_snack`](../tests/battles/moves/fresh_snack.rs) | 2 | Game | This combined move restores half of maximum HP. It cannot exceed maximum HP. | [タマゴうみ](https://wiki.pokemonwiki.com/wiki/タマゴうみ) 687895, [ミルクのみ](https://wiki.pokemonwiki.com/wiki/ミルクのみ) 686159 |
| [`fury_strikes`](../tests/battles/moves/fury_strikes.rs) | 4 | Game | The replacement move uses the two-to-five hit range. The wiki articles describe the original moves. | [みだれづき](https://wiki.pokemonwiki.com/wiki/みだれづき) 726366, [みだれひっかき](https://wiki.pokemonwiki.com/wiki/みだれひっかき) 686133 |
| [`future_sight`](../tests/battles/moves/future_sight.rs) | 8 | Match | The attack hits the active target two turns later. Protect does not prevent the hit. | [みらいよち](https://wiki.pokemonwiki.com/wiki/みらいよち) 710139, [みらいにこうげき](https://wiki.pokemonwiki.com/wiki/みらいにこうげき) 642708 |

### Moves G to I

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`giga_drain`](../tests/battles/moves/giga_drain.rs) | 2 | Match | The user recovers half the damage. Liquid Ooze reverses the effect. | [ギガドレイン](https://wiki.pokemonwiki.com/wiki/ギガドレイン) 733454, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`giga_impact`](../tests/battles/moves/giga_impact.rs) | 3 | Match | Recharge requires a successful hit and takes one turn. | [ギガインパクト](https://wiki.pokemonwiki.com/wiki/ギガインパクト) 737056 |
| [`glare`](../tests/battles/moves/glare.rs) | 2 | Match | The move can paralyze a Ground type. An Electric type prevents paralysis. | [へびにらみ](https://wiki.pokemonwiki.com/wiki/へびにらみ) 721145, [まひ](https://wiki.pokemonwiki.com/wiki/まひ) 674635 |
| [`growl`](../tests/battles/moves/growl.rs) | 2 | Match | Attack decreases by one stage unless Clear Amulet prevents the decrease. | [なきごえ](https://wiki.pokemonwiki.com/wiki/なきごえ) 691071, [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407 |
| [`growth`](../tests/battles/moves/growth.rs) | 6 | Match | Sunlight increases the change from one stage to two for both attack stats. | [せいちょう](https://wiki.pokemonwiki.com/wiki/せいちょう) 685923 |
| [`gunk_shot`](../tests/battles/moves/gunk_shot.rs) | 2 | Match | The chance of poison is 30%. | [ダストシュート](https://wiki.pokemonwiki.com/wiki/ダストシュート) 709525 |
| [`gust`](../tests/battles/moves/gust.rs) | 2 | Version | The game doubles damage against Fly as in generation II. From generation IV, the standard rule doubles power. | [かぜおこし](https://wiki.pokemonwiki.com/wiki/かぜおこし) 684555, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`gyro_ball`](../tests/battles/moves/gyro_ball.rs) | 3 | Revision | The formula adds one before the limit of 150. Two original checks hid the difference through rounding. | [ジャイロボール](https://wiki.pokemonwiki.com/wiki/ジャイロボール) 715301, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`hail`](../tests/battles/moves/hail.rs) | 4 | Match | Hail lasts five turns. Icy Rock adds three. An Ice type takes no damage. | [あられ](https://wiki.pokemonwiki.com/wiki/あられ) 719424, [あられ (天気)](https://wiki.pokemonwiki.com/wiki/あられ_%28天気%29) 592519, [つめたいいわ](https://wiki.pokemonwiki.com/wiki/つめたいいわ) 675710 |
| [`haze`](../tests/battles/moves/haze.rs) | 2 | Match | The move clears the stat changes. | [くろいきり](https://wiki.pokemonwiki.com/wiki/くろいきり) 713407 |
| [`headbutt`](../tests/battles/moves/headbutt.rs) | 2 | Match | The chance of a flinch is 30%. | [ずつき](https://wiki.pokemonwiki.com/wiki/ずつき) 721957 |
| [`healinglight`](../tests/battles/moves/healinglight.rs) | 3 | Game | From 120 maximum HP, recover 60 in clear weather, 30 in rain and 80 in sunlight. | [あさのひざし](https://wiki.pokemonwiki.com/wiki/あさのひざし) 684099, [つきのひかり](https://wiki.pokemonwiki.com/wiki/つきのひかり) 705160 |
| [`heal_bell`](../tests/battles/moves/heal_bell.rs) | 2 | Match | The move cures status on the bench. | [いやしのすず](https://wiki.pokemonwiki.com/wiki/いやしのすず) 731473 |
| [`hex`](../tests/battles/moves/hex.rs) | 3 | Game | The description doubles damage against poison or burn. The wiki doubles power. | [たたりめ](https://wiki.pokemonwiki.com/wiki/たたりめ) 739020, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`hidden_power`](../tests/battles/moves/hidden_power.rs) | 6 | Game | Polished Crystal specifies power 70 and permits the Fairy type. | [めざめるパワー](https://wiki.pokemonwiki.com/wiki/めざめるパワー) 690534, [めざめるパワー計算法](https://wiki.pokemonwiki.com/wiki/めざめるパワー計算法) 655612 |
| [`hi_jump_kick`](../tests/battles/moves/hi_jump_kick.rs) | 2 | Version | From generation V, a miss costs half of maximum HP. | [とびひざげり](https://wiki.pokemonwiki.com/wiki/とびひざげり) 725014 |
| [`hone_claws`](../tests/battles/moves/hone_claws.rs) | 4 | Match | Attack and accuracy each increase by one stage. | [つめとぎ](https://wiki.pokemonwiki.com/wiki/つめとぎ) 715310 |
| [`horn_attack`](../tests/battles/moves/horn_attack.rs) | 3 | Match | Physical power is 65. Protect blocks the attack. | [つのでつく](https://wiki.pokemonwiki.com/wiki/つのでつく) 709650 |
| [`hurricane`](../tests/battles/moves/hurricane.rs) | 2 | Match | The chance of confusion is 30%. | [ぼうふう](https://wiki.pokemonwiki.com/wiki/ぼうふう) 721146 |
| [`hydro_pump`](../tests/battles/moves/hydro_pump.rs) | 4 | Match | Special power is 110. Accuracy is 80%. | [ハイドロポンプ](https://wiki.pokemonwiki.com/wiki/ハイドロポンプ) 737053 |
| [`hyper_beam`](../tests/battles/moves/hyper_beam.rs) | 3 | Match | After a hit, the user spends one turn on recharge. | [はかいこうせん](https://wiki.pokemonwiki.com/wiki/はかいこうせん) 731360 |
| [`hyper_fang`](../tests/battles/moves/hyper_fang.rs) | 2 | Match | The chance of a flinch is 10%. | [ひっさつまえば](https://wiki.pokemonwiki.com/wiki/ひっさつまえば) 729749 |
| [`hyper_voice`](../tests/battles/moves/hyper_voice.rs) | 3 | Match | Special power is 90. Protect blocks the attack. | [ハイパーボイス](https://wiki.pokemonwiki.com/wiki/ハイパーボイス) 737693 |
| [`hypnosis`](../tests/battles/moves/hypnosis.rs) | 2 | Match | The move causes sleep with 60% accuracy. | [さいみんじゅつ](https://wiki.pokemonwiki.com/wiki/さいみんじゅつ) 720230 |
| [`ice_beam`](../tests/battles/moves/ice_beam.rs) | 2 | Match | The chance to freeze the target is 10%. | [れいとうビーム](https://wiki.pokemonwiki.com/wiki/れいとうビーム) 737051 |
| [`ice_punch`](../tests/battles/moves/ice_punch.rs) | 2 | Match | The chance to freeze the target is 10%. | [れいとうパンチ](https://wiki.pokemonwiki.com/wiki/れいとうパンチ) 718645 |
| [`ice_shard`](../tests/battles/moves/ice_shard.rs) | 2 | Match | Positive priority takes precedence over Speed. | [こおりのつぶて](https://wiki.pokemonwiki.com/wiki/こおりのつぶて) 711298 |
| [`icicle_crash`](../tests/battles/moves/icicle_crash.rs) | 2 | Match | The chance of a flinch is 30%. | [つららおとし](https://wiki.pokemonwiki.com/wiki/つららおとし) 681580 |
| [`icicle_spear`](../tests/battles/moves/icicle_spear.rs) | 4 | Match | The move hits two to five times and uses PP once. | [つららばり](https://wiki.pokemonwiki.com/wiki/つららばり) 728650 |
| [`icy_wind`](../tests/battles/moves/icy_wind.rs) | 2 | Match | A hit decreases Speed unless Shield Dust prevents the decrease. | [こごえるかぜ](https://wiki.pokemonwiki.com/wiki/こごえるかぜ) 720111, [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`iron_head`](../tests/battles/moves/iron_head.rs) | 2 | Game | The game specifies a 20% chance of a flinch. The wiki gives 30%. | [アイアンヘッド](https://wiki.pokemonwiki.com/wiki/アイアンヘッド) 734934 |
| [`iron_tail`](../tests/battles/moves/iron_tail.rs) | 2 | Match | The chance to decrease Defense is 30%. | [アイアンテール](https://wiki.pokemonwiki.com/wiki/アイアンテール) 725259 |

### Moves J to L

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`karate_chop`](../tests/battles/moves/karate_chop.rs) | 4 | Match | Physical power is 50. The critical stage increases by one. | [からてチョップ](https://wiki.pokemonwiki.com/wiki/からてチョップ) 711288, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`knock_off`](../tests/battles/moves/knock_off.rs) | 2 | Match | The attack removes the item unless Sticky Hold prevents removal. | [はたきおとす](https://wiki.pokemonwiki.com/wiki/はたきおとす) 739284, [ねんちゃく](https://wiki.pokemonwiki.com/wiki/ねんちゃく) 729177 |
| [`leech_life`](../tests/battles/moves/leech_life.rs) | 2 | Match | The user recovers half the damage. Liquid Ooze reverses the effect. | [きゅうけつ](https://wiki.pokemonwiki.com/wiki/きゅうけつ) 720069, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`leech_seed`](../tests/battles/moves/leech_seed.rs) | 15 | Match | A non-Grass target loses one eighth per turn. The target’s switch or Rapid Spin ends the effect. | [やどりぎのタネ](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ) 737429, [やどりぎのタネ (状態変化)](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ_%28状態変化%29) 644541, [こうそくスピン](https://wiki.pokemonwiki.com/wiki/こうそくスピン) 685863 |
| [`leer`](../tests/battles/moves/leer.rs) | 2 | Match | Defense decreases by one stage unless Clear Amulet prevents the decrease. | [にらみつける](https://wiki.pokemonwiki.com/wiki/にらみつける) 685985, [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407 |
| [`lick`](../tests/battles/moves/lick.rs) | 2 | Match | The chance of paralysis is 30%. | [したでなめる](https://wiki.pokemonwiki.com/wiki/したでなめる) 685886 |
| [`light_screen`](../tests/battles/moves/light_screen.rs) | 2 | Match | The screen lasts five turns. Light Clay adds three. | [ひかりのかべ](https://wiki.pokemonwiki.com/wiki/ひかりのかべ) 689863, [ひかりのねんど](https://wiki.pokemonwiki.com/wiki/ひかりのねんど) 661707 |
| [`low_kick`](../tests/battles/moves/low_kick.rs) | 2 | Match | Power is 20 below 10 kg and 80 at 95 kg. | [けたぐり](https://wiki.pokemonwiki.com/wiki/けたぐり) 711286 |

### Moves M to O

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`mach_punch`](../tests/battles/moves/mach_punch.rs) | 2 | Match | Positive priority takes precedence over Speed. | [マッハパンチ](https://wiki.pokemonwiki.com/wiki/マッハパンチ) 686112 |
| [`magnitude`](../tests/battles/moves/magnitude.rs) | 7 | Match | Magnitudes 4 to 10 give powers 10, 30, 50, 70, 90, 110 and 150. | [マグニチュード](https://wiki.pokemonwiki.com/wiki/マグニチュード) 686111 |
| [`mean_look`](../tests/battles/moves/mean_look.rs) | 2 | Action | The action check blocks a switch after a hit. | [くろいまなざし](https://wiki.pokemonwiki.com/wiki/くろいまなざし) 685855 |
| [`megahorn`](../tests/battles/moves/megahorn.rs) | 4 | Match | Physical power is 120. Accuracy is 85%. | [メガホーン](https://wiki.pokemonwiki.com/wiki/メガホーン) 715332 |
| [`mega_drain`](../tests/battles/moves/mega_drain.rs) | 2 | Match | The user recovers half the damage. Liquid Ooze reverses the effect. | [メガドレイン](https://wiki.pokemonwiki.com/wiki/メガドレイン) 686160, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102 |
| [`metal_claw`](../tests/battles/moves/metal_claw.rs) | 2 | Match | The chance to increase Attack is 10%. | [メタルクロー](https://wiki.pokemonwiki.com/wiki/メタルクロー) 738171 |
| [`metronome`](../tests/battles/moves/metronome.rs) | 3 | Match | The move can call Swords Dance or Defense Curl. It cannot call itself. | [ゆびをふる](https://wiki.pokemonwiki.com/wiki/ゆびをふる) 733728 |
| [`minimize`](../tests/battles/moves/minimize.rs) | 2 | Version | From generation V, evasion increases by two stages. | [ちいさくなる](https://wiki.pokemonwiki.com/wiki/ちいさくなる) 708927 |
| [`mirror_coat`](../tests/battles/moves/mirror_coat.rs) | 3 | Match | Only special damage qualifies in this pair. The move returns twice that damage. | [ミラーコート](https://wiki.pokemonwiki.com/wiki/ミラーコート) 710141 |
| [`moonblast`](../tests/battles/moves/moonblast.rs) | 2 | Game | The game specifies a 10% chance to decrease Special Attack. The wiki gives 30%. | [ムーンフォース](https://wiki.pokemonwiki.com/wiki/ムーンフォース) 721334 |
| [`mud_slap`](../tests/battles/moves/mud_slap.rs) | 2 | Match | A hit decreases accuracy unless Shield Dust prevents the decrease. | [どろかけ](https://wiki.pokemonwiki.com/wiki/どろかけ) 738174, [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`nasty_plot`](../tests/battles/moves/nasty_plot.rs) | 2 | Match | Special Attack increases by two stages. | [わるだくみ](https://wiki.pokemonwiki.com/wiki/わるだくみ) 715335 |
| [`night_shade`](../tests/battles/moves/night_shade.rs) | 2 | Match | Damage equals the user’s level. The Normal target takes no damage. | [ナイトヘッド](https://wiki.pokemonwiki.com/wiki/ナイトヘッド) 729029, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`night_slash`](../tests/battles/moves/night_slash.rs) | 4 | Match | Physical power is 70. The critical stage increases by one. | [つじぎり](https://wiki.pokemonwiki.com/wiki/つじぎり) 734944, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`octazooka`](../tests/battles/moves/octazooka.rs) | 2 | Game | Polished Crystal uses 30% for the accuracy decrease. Faithful and the wiki use 50%. | [オクタンほう](https://wiki.pokemonwiki.com/wiki/オクタンほう) 710190 |
| [`outrage`](../tests/battles/moves/outrage.rs) | 6 | Match | The user continues for two or three turns. A blocked first hit does not start the effect. | [げきりん](https://wiki.pokemonwiki.com/wiki/げきりん) 734912, [あばれる (状態変化)](https://wiki.pokemonwiki.com/wiki/あばれる_%28状態変化%29) 674651 |

### Moves P to R

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`pain_split`](../tests/battles/moves/pain_split.rs) | 5 | Match | Both sides get half the total current HP, rounded down. Dig avoids the effect. | [いたみわけ](https://wiki.pokemonwiki.com/wiki/いたみわけ) 684121, [あなをほる (状態変化)](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29) 614563 |
| [`pay_day`](../tests/battles/moves/pay_day.rs) | 2 | Game | A hit adds five times the level. The game specifies no payment against a substitute. | [ネコにこばん](https://wiki.pokemonwiki.com/wiki/ネコにこばん) 695179 |
| [`peck`](../tests/battles/moves/peck.rs) | 3 | Match | Physical power is 35. Protect blocks the attack. | [つつく](https://wiki.pokemonwiki.com/wiki/つつく) 730232 |
| [`perish_song`](../tests/battles/moves/perish_song.rs) | 4 | Match | The first count is three. A switch clears it. Soundproof prevents it. | [ほろびのうた](https://wiki.pokemonwiki.com/wiki/ほろびのうた) 736889, [ほろびのうた (状態変化)](https://wiki.pokemonwiki.com/wiki/ほろびのうた_%28状態変化%29) 614520, [ぼうおん](https://wiki.pokemonwiki.com/wiki/ぼうおん) 730446 |
| [`petal_dance`](../tests/battles/moves/petal_dance.rs) | 6 | Match | The user continues for two or three turns. A blocked first hit does not start the effect. | [はなびらのまい](https://wiki.pokemonwiki.com/wiki/はなびらのまい) 733451, [あばれる (状態変化)](https://wiki.pokemonwiki.com/wiki/あばれる_%28状態変化%29) 674651 |
| [`pin_missile`](../tests/battles/moves/pin_missile.rs) | 4 | Match | The move hits two to five times and uses PP once. | [ミサイルばり](https://wiki.pokemonwiki.com/wiki/ミサイルばり) 713401 |
| [`play_rough`](../tests/battles/moves/play_rough.rs) | 2 | Match | The chance to decrease Attack is 10%. | [じゃれつく](https://wiki.pokemonwiki.com/wiki/じゃれつく) 734916 |
| [`poisonpowder`](../tests/battles/moves/poisonpowder.rs) | 3 | Version | Accuracy is 75%. From generation VI, a Grass type prevents this effect. | [どくのこな](https://wiki.pokemonwiki.com/wiki/どくのこな) 733448 |
| [`poison_jab`](../tests/battles/moves/poison_jab.rs) | 2 | Match | The chance of poison is 30%. | [どくづき](https://wiki.pokemonwiki.com/wiki/どくづき) 725148 |
| [`poison_sting`](../tests/battles/moves/poison_sting.rs) | 2 | Match | The chance of poison is 30%. | [どくばり](https://wiki.pokemonwiki.com/wiki/どくばり) 739295 |
| [`power_gem`](../tests/battles/moves/power_gem.rs) | 3 | Match | Special power is 80. Protect blocks the attack. | [パワージェム](https://wiki.pokemonwiki.com/wiki/パワージェム) 739014 |
| [`power_whip`](../tests/battles/moves/power_whip.rs) | 4 | Match | Physical power is 120. Accuracy is 85%. | [パワーウィップ](https://wiki.pokemonwiki.com/wiki/パワーウィップ) 725161 |
| [`protect`](../tests/battles/moves/protect.rs) | 2 | Match | The target blocks direct damage from Tackle. | [まもる](https://wiki.pokemonwiki.com/wiki/まもる) 728812 |
| [`psybeam`](../tests/battles/moves/psybeam.rs) | 2 | Match | The chance of confusion is 10%. | [サイケこうせん](https://wiki.pokemonwiki.com/wiki/サイケこうせん) 713404 |
| [`psychic_m`](../tests/battles/moves/psychic_m.rs) | 2 | Match | The chance to decrease Special Defense is 10%. | [サイコキネシス](https://wiki.pokemonwiki.com/wiki/サイコキネシス) 720229 |
| [`psystrike`](../tests/battles/moves/psystrike.rs) | 2 | Match | The calculation uses the attacker’s Special Attack and the target’s Defense. | [サイコブレイク](https://wiki.pokemonwiki.com/wiki/サイコブレイク) 709616 |
| [`pursuit`](../tests/battles/moves/pursuit.rs) | 5 | Version | The move hits the departing target. The generation II rule doubles damage. | [おいうち](https://wiki.pokemonwiki.com/wiki/おいうち) 684281, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`quick_attack`](../tests/battles/moves/quick_attack.rs) | 2 | Match | Positive priority takes precedence over Speed. | [でんこうせっか](https://wiki.pokemonwiki.com/wiki/でんこうせっか) 734941 |
| [`rage`](../tests/battles/moves/rage.rs) | 4 | Version | A hit raises Attack while Rage is active. This effect applies from generation III. | [いかり](https://wiki.pokemonwiki.com/wiki/いかり) 688187, [いかり (状態変化)](https://wiki.pokemonwiki.com/wiki/いかり_%28状態変化%29) 614467 |
| [`rain_dance`](../tests/battles/moves/rain_dance.rs) | 6 | Match | Rain lasts five turns. Damp Rock adds three. | [あまごい](https://wiki.pokemonwiki.com/wiki/あまごい) 690341, [しめったいわ](https://wiki.pokemonwiki.com/wiki/しめったいわ) 675706 |
| [`rapid_spin`](../tests/battles/moves/rapid_spin.rs) | 3 | Match | A hit removes Spikes. A Ghost target can prevent the hit. | [こうそくスピン](https://wiki.pokemonwiki.com/wiki/こうそくスピン) 685863 |
| [`razor_leaf`](../tests/battles/moves/razor_leaf.rs) | 6 | Match | Power is 55. Accuracy is 95%. The critical stage increases by one. | [はっぱカッター](https://wiki.pokemonwiki.com/wiki/はっぱカッター) 734921, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`recover`](../tests/battles/moves/recover.rs) | 3 | Match | The user recovers half its maximum HP, up to the maximum. | [じこさいせい](https://wiki.pokemonwiki.com/wiki/じこさいせい) 720231 |
| [`reflect`](../tests/battles/moves/reflect.rs) | 4 | Match | The screen lasts five turns. Light Clay adds three. | [リフレクター](https://wiki.pokemonwiki.com/wiki/リフレクター) 689859, [ひかりのねんど](https://wiki.pokemonwiki.com/wiki/ひかりのねんど) 661707 |
| [`rest`](../tests/battles/moves/rest.rs) | 4 | Match | The move replaces poison with sleep and restores HP. Full HP prevents use. | [ねむる](https://wiki.pokemonwiki.com/wiki/ねむる) 729138 |
| [`return`](../tests/battles/moves/return.rs) | 5 | Game | The reference game reaches power 102 at 160 friendship. The wiki uses a different formula. | [おんがえし](https://wiki.pokemonwiki.com/wiki/おんがえし) 710210 |
| [`reversal`](../tests/battles/moves/reversal.rs) | 2 | Match | Power is 200 at one HP in this test and 20 at full HP. | [きしかいせい](https://wiki.pokemonwiki.com/wiki/きしかいせい) 685835 |
| [`roar`](../tests/battles/moves/roar.rs) | 2 | Match | The target switches unless Suction Cups prevents the switch. | [ほえる](https://wiki.pokemonwiki.com/wiki/ほえる) 686039, [きゅうばん](https://wiki.pokemonwiki.com/wiki/きゅうばん) 694414 |
| [`rock_blast`](../tests/battles/moves/rock_blast.rs) | 4 | Match | The move hits two to five times and uses PP once. | [ロックブラスト](https://wiki.pokemonwiki.com/wiki/ロックブラスト) 718114 |
| [`rock_slide`](../tests/battles/moves/rock_slide.rs) | 2 | Match | The chance of a flinch is 30%. | [いわなだれ](https://wiki.pokemonwiki.com/wiki/いわなだれ) 735060 |
| [`rock_throw`](../tests/battles/moves/rock_throw.rs) | 6 | Match | Physical power is 50. Accuracy is 90%. A Flying target is weak to Rock. | [いわおとし](https://wiki.pokemonwiki.com/wiki/いわおとし) 737214, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`rollout`](../tests/battles/moves/rollout.rs) | 6 | Version | The generation II rule doubles damage on the next hit or after Defense Curl. A miss ends the sequence. | [ころがる](https://wiki.pokemonwiki.com/wiki/ころがる) 728972, [まるくなる (状態変化)](https://wiki.pokemonwiki.com/wiki/まるくなる_%28状態変化%29) 614523, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`roost`](../tests/battles/moves/roost.rs) | 5 | Match | The user recovers half its maximum HP and loses the Flying type for the turn. | [はねやすめ](https://wiki.pokemonwiki.com/wiki/はねやすめ) 694087 |

### Moves S to U

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`sacred_fire`](../tests/battles/moves/sacred_fire.rs) | 2 | Match | The chance of a burn is 50%. | [せいなるほのお](https://wiki.pokemonwiki.com/wiki/せいなるほのお) 721007 |
| [`safeguard`](../tests/battles/moves/safeguard.rs) | 2 | Match | The effect prevents bad poison from Toxic. | [しんぴのまもり](https://wiki.pokemonwiki.com/wiki/しんぴのまもり) 715303 |
| [`sandstorm`](../tests/battles/moves/sandstorm.rs) | 6 | Match | A sandstorm lasts five turns. Smooth Rock adds three. Ground, Rock and Steel avoid the damage. | [すなあらし](https://wiki.pokemonwiki.com/wiki/すなあらし) 720353, [すなあらし (天気)](https://wiki.pokemonwiki.com/wiki/すなあらし_%28天気%29) 603536, [さらさらいわ](https://wiki.pokemonwiki.com/wiki/さらさらいわ) 675708 |
| [`scald`](../tests/battles/moves/scald.rs) | 4 | Match | The chance of a burn is 30%. The attack thaws the user. | [ねっとう](https://wiki.pokemonwiki.com/wiki/ねっとう) 720781 |
| [`scary_face`](../tests/battles/moves/scary_face.rs) | 2 | Match | Speed decreases by two stages unless Clear Amulet prevents the decrease. | [こわいかお](https://wiki.pokemonwiki.com/wiki/こわいかお) 720559, [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407 |
| [`scratch`](../tests/battles/moves/scratch.rs) | 3 | Match | Physical power is 40. Protect blocks the attack. | [ひっかく](https://wiki.pokemonwiki.com/wiki/ひっかく) 727880 |
| [`screech`](../tests/battles/moves/screech.rs) | 2 | Match | Accuracy is 85%. A hit decreases Defense by two stages. | [いやなおと](https://wiki.pokemonwiki.com/wiki/いやなおと) 719425 |
| [`seed_bomb`](../tests/battles/moves/seed_bomb.rs) | 3 | Match | Physical power is 80. Protect blocks the attack. | [タネばくだん](https://wiki.pokemonwiki.com/wiki/タネばくだん) 734913 |
| [`seismic_toss`](../tests/battles/moves/seismic_toss.rs) | 2 | Match | Damage equals the user’s level. The Ghost target takes no damage. | [ちきゅうなげ](https://wiki.pokemonwiki.com/wiki/ちきゅうなげ) 687899, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`shadow_ball`](../tests/battles/moves/shadow_ball.rs) | 2 | Match | The chance to decrease Special Defense is 20%. | [シャドーボール](https://wiki.pokemonwiki.com/wiki/シャドーボール) 725160 |
| [`shadow_claw`](../tests/battles/moves/shadow_claw.rs) | 4 | Match | Physical power is 70. The critical stage increases by one. | [シャドークロー](https://wiki.pokemonwiki.com/wiki/シャドークロー) 739017, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`shell_smash`](../tests/battles/moves/shell_smash.rs) | 10 | Match | Both defenses decrease one stage. Both attack stats and Speed increase two stages. | [からをやぶる](https://wiki.pokemonwiki.com/wiki/からをやぶる) 664398 |
| [`sing`](../tests/battles/moves/sing.rs) | 2 | Game | The game specifies 75% accuracy. The wiki gives 55%. | [うたう](https://wiki.pokemonwiki.com/wiki/うたう) 719428 |
| [`sketch`](../tests/battles/moves/sketch.rs) | 2 | Match | The user replaces Sketch with the last move of the opponent. | [スケッチ](https://wiki.pokemonwiki.com/wiki/スケッチ) 719064 |
| [`skill_swap`](../tests/battles/moves/skill_swap.rs) | 3 | Match | The two Pokémon exchange abilities. Dig prevents the exchange. | [スキルスワップ](https://wiki.pokemonwiki.com/wiki/スキルスワップ) 729947, [あなをほる (状態変化)](https://wiki.pokemonwiki.com/wiki/あなをほる_%28状態変化%29) 614563 |
| [`slash`](../tests/battles/moves/slash.rs) | 4 | Match | Physical power is 70. The critical stage increases by one. | [きりさく](https://wiki.pokemonwiki.com/wiki/きりさく) 735414, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`sleep_powder`](../tests/battles/moves/sleep_powder.rs) | 3 | Version | Accuracy is 75%. From generation VI, a Grass type prevents this effect. | [ねむりごな](https://wiki.pokemonwiki.com/wiki/ねむりごな) 685989 |
| [`sleep_talk`](../tests/battles/moves/sleep_talk.rs) | 5 | Match | The user must be asleep. The selected move keeps its PP. | [ねごと](https://wiki.pokemonwiki.com/wiki/ねごと) 685986 |
| [`sludge_bomb`](../tests/battles/moves/sludge_bomb.rs) | 2 | Match | The chance of poison is 30%. | [ヘドロばくだん](https://wiki.pokemonwiki.com/wiki/ヘドロばくだん) 736451 |
| [`smokescreen`](../tests/battles/moves/smokescreen.rs) | 2 | Match | Accuracy decreases by one stage unless Clear Amulet prevents the decrease. | [えんまく](https://wiki.pokemonwiki.com/wiki/えんまく) 691386, [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407 |
| [`solar_beam`](../tests/battles/moves/solar_beam.rs) | 6 | Match | Sunlight or Power Herb removes the charge turn. The user consumes the herb. | [ソーラービーム](https://wiki.pokemonwiki.com/wiki/ソーラービーム) 709626, [パワフルハーブ](https://wiki.pokemonwiki.com/wiki/パワフルハーブ) 675927 |
| [`sonic_boom`](../tests/battles/moves/sonic_boom.rs) | 2 | Match | Damage is 20 HP. The Ghost target takes no damage. | [ソニックブーム](https://wiki.pokemonwiki.com/wiki/ソニックブーム) 689783, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`spark`](../tests/battles/moves/spark.rs) | 2 | Match | The chance of paralysis is 30%. | [スパーク](https://wiki.pokemonwiki.com/wiki/スパーク) 718162 |
| [`spikes`](../tests/battles/moves/spikes.rs) | 9 | Match | One, two and three layers cost 1/8, 1/6 and 1/4 of maximum HP. Flying targets and boots prevent damage. | [まきびし](https://wiki.pokemonwiki.com/wiki/まきびし) 686110, [まきびし (場の状態)](https://wiki.pokemonwiki.com/wiki/まきびし_%28場の状態%29) 624152, [あつぞこブーツ](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ) 661709 |
| [`splash`](../tests/battles/moves/splash.rs) | 2 | Match | The move has no effect. | [はねる](https://wiki.pokemonwiki.com/wiki/はねる) 715323 |
| [`spore`](../tests/battles/moves/spore.rs) | 2 | Version | From generation VI, a Grass type prevents sleep from Spore. | [キノコのほうし](https://wiki.pokemonwiki.com/wiki/キノコのほうし) 693279 |
| [`steel_wing`](../tests/battles/moves/steel_wing.rs) | 2 | Match | The chance to increase Defense is 10%. | [はがねのつばさ](https://wiki.pokemonwiki.com/wiki/はがねのつばさ) 734923 |
| [`stomp`](../tests/battles/moves/stomp.rs) | 2 | Match | The hit causes double damage after Minimize. | [ふみつけ](https://wiki.pokemonwiki.com/wiki/ふみつけ) 726086 |
| [`stone_edge`](../tests/battles/moves/stone_edge.rs) | 6 | Match | Power is 100. Accuracy is 80%. The critical stage increases by one. | [ストーンエッジ](https://wiki.pokemonwiki.com/wiki/ストーンエッジ) 737050, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`strength`](../tests/battles/moves/strength.rs) | 5 | Game | Polished Crystal uses the Fighting type with physical power 80. | [かいりき](https://wiki.pokemonwiki.com/wiki/かいりき) 685821, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`string_shot`](../tests/battles/moves/string_shot.rs) | 2 | Version | Accuracy is 95%. From generation VI, Speed decreases by two stages. | [いとをはく](https://wiki.pokemonwiki.com/wiki/いとをはく) 694691 |
| [`struggle`](../tests/battles/moves/struggle.rs) | 4 | Match | The user can attack with no PP. Recoil uses one quarter of maximum HP. | [わるあがき](https://wiki.pokemonwiki.com/wiki/わるあがき) 738144, [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353 |
| [`stun_spore`](../tests/battles/moves/stun_spore.rs) | 3 | Version | Accuracy is 75%. From generation VI, a Grass type prevents this effect. | [しびれごな](https://wiki.pokemonwiki.com/wiki/しびれごな) 685892 |
| [`substitute`](../tests/battles/moves/substitute.rs) | 16 | Version | The user must have more HP than the cost. From generation VI, sound moves can bypass the substitute. | [みがわり](https://wiki.pokemonwiki.com/wiki/みがわり) 725578, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [`sucker_punch`](../tests/battles/moves/sucker_punch.rs) | 3 | Match | The target must have selected an attack and must still have its action. | [ふいうち](https://wiki.pokemonwiki.com/wiki/ふいうち) 734943 |
| [`sunny_day`](../tests/battles/moves/sunny_day.rs) | 4 | Match | Sunlight replaces rain. Heat Rock extends the duration from five turns to eight. | [にほんばれ](https://wiki.pokemonwiki.com/wiki/にほんばれ) 722954, [あついいわ](https://wiki.pokemonwiki.com/wiki/あついいわ) 675709 |
| [`supersonic`](../tests/battles/moves/supersonic.rs) | 2 | Game | The game specifies 65% accuracy. The wiki gives 55%. | [ちょうおんぱ](https://wiki.pokemonwiki.com/wiki/ちょうおんぱ) 726083 |
| [`super_fang`](../tests/battles/moves/super_fang.rs) | 3 | Match | The target loses half its current HP, with a minimum of one. The Ghost target takes no damage. | [いかりのまえば](https://wiki.pokemonwiki.com/wiki/いかりのまえば) 684115, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`surf`](../tests/battles/moves/surf.rs) | 3 | Match | Special power is 90. Protect blocks the attack. | [なみのり](https://wiki.pokemonwiki.com/wiki/なみのり) 739315 |
| [`swagger`](../tests/battles/moves/swagger.rs) | 4 | Match | Accuracy is 85%. A hit causes confusion and raises Attack by two stages. | [いばる](https://wiki.pokemonwiki.com/wiki/いばる) 684126 |
| [`sweet_kiss`](../tests/battles/moves/sweet_kiss.rs) | 2 | Match | The move causes confusion with 75% accuracy. | [てんしのキッス](https://wiki.pokemonwiki.com/wiki/てんしのキッス) 685954 |
| [`swift`](../tests/battles/moves/swift.rs) | 2 | Match | The attack ignores increased evasion. | [スピードスター](https://wiki.pokemonwiki.com/wiki/スピードスター) 728661 |
| [`swords_dance`](../tests/battles/moves/swords_dance.rs) | 4 | Match | Attack increases two stages up to +6. | [つるぎのまい](https://wiki.pokemonwiki.com/wiki/つるぎのまい) 705740, [ランク補正](https://wiki.pokemonwiki.com/wiki/ランク補正) 668708 |
| [`tackle`](../tests/battles/moves/tackle.rs) | 5 | Match | Physical power is 40. The move has the usual critical rate. | [たいあたり](https://wiki.pokemonwiki.com/wiki/たいあたり) 734954, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`take_down`](../tests/battles/moves/take_down.rs) | 2 | Match | Recoil costs one quarter of the damage. Rock Head prevents recoil. | [とっしん](https://wiki.pokemonwiki.com/wiki/とっしん) 730234, [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565, [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353 |
| [`teleport`](../tests/battles/moves/teleport.rs) | 4 | Version | The later rule permits a switch in a trainer battle. This move has negative priority. | [テレポート](https://wiki.pokemonwiki.com/wiki/テレポート) 726428 |
| [`thief`](../tests/battles/moves/thief.rs) | 4 | Match | The user needs an empty item slot. Sticky Hold protects the surviving target. | [どろぼう](https://wiki.pokemonwiki.com/wiki/どろぼう) 739286, [ねんちゃく](https://wiki.pokemonwiki.com/wiki/ねんちゃく) 729177 |
| [`thrash`](../tests/battles/moves/thrash.rs) | 6 | Match | The user continues for two or three turns. A blocked first hit does not start the effect. | [あばれる](https://wiki.pokemonwiki.com/wiki/あばれる) 730786, [あばれる (状態変化)](https://wiki.pokemonwiki.com/wiki/あばれる_%28状態変化%29) 674651 |
| [`thunder`](../tests/battles/moves/thunder.rs) | 2 | Match | The chance of paralysis is 30%. | [かみなり](https://wiki.pokemonwiki.com/wiki/かみなり) 715285 |
| [`thunderbolt`](../tests/battles/moves/thunderbolt.rs) | 2 | Match | The chance of paralysis is 10%. | [10まんボルト](https://wiki.pokemonwiki.com/wiki/10まんボルト) 738973 |
| [`thunderpunch`](../tests/battles/moves/thunderpunch.rs) | 2 | Match | The chance of paralysis is 10%. | [かみなりパンチ](https://wiki.pokemonwiki.com/wiki/かみなりパンチ) 718644 |
| [`thundershock`](../tests/battles/moves/thundershock.rs) | 2 | Match | The chance of paralysis is 10%. | [でんきショック](https://wiki.pokemonwiki.com/wiki/でんきショック) 739327 |
| [`thunder_wave`](../tests/battles/moves/thunder_wave.rs) | 2 | Match | Accuracy is 90%. | [でんじは](https://wiki.pokemonwiki.com/wiki/でんじは) 720584 |
| [`toxic`](../tests/battles/moves/toxic.rs) | 3 | Match | The counter increases each turn. Bad poison cannot replace a burn. | [どくどく](https://wiki.pokemonwiki.com/wiki/どくどく) 733447, [もうどく](https://wiki.pokemonwiki.com/wiki/もうどく) 674639 |
| [`toxic_spikes`](../tests/battles/moves/toxic_spikes.rs) | 6 | Match | Two layers cause bad poison. A grounded Poison type removes the layers. | [どくびし](https://wiki.pokemonwiki.com/wiki/どくびし) 671310, [どくびし (場の状態)](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29) 624153 |
| [`transform`](../tests/battles/moves/transform.rs) | 4 | Match | The user copies the target and its moves. A substitute prevents the copy. | [へんしん](https://wiki.pokemonwiki.com/wiki/へんしん) 711340, [へんしん (状態変化)](https://wiki.pokemonwiki.com/wiki/へんしん_%28状態変化%29) 711977, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [`trick`](../tests/battles/moves/trick.rs) | 4 | Match | The users exchange items unless Sticky Hold prevents the exchange. | [トリック](https://wiki.pokemonwiki.com/wiki/トリック) 739283, [ねんちゃく](https://wiki.pokemonwiki.com/wiki/ねんちゃく) 729177 |
| [`trick_room`](../tests/battles/moves/trick_room.rs) | 3 | Match | The first use reverses Speed order. The second use cancels the effect. | [トリックルーム](https://wiki.pokemonwiki.com/wiki/トリックルーム) 690972, [トリックルーム (場の状態)](https://wiki.pokemonwiki.com/wiki/トリックルーム_%28場の状態%29) 611307 |
| [`tri_attack`](../tests/battles/moves/tri_attack.rs) | 7 | Match | The chance of a status effect is 20%. The applicable type immunity still operates. | [トライアタック](https://wiki.pokemonwiki.com/wiki/トライアタック) 688186 |
| [`u_turn`](../tests/battles/moves/u_turn.rs) | 8 | Match | A successful hit precedes the switch. Protect blocks both the hit and the switch. | [とんぼがえり](https://wiki.pokemonwiki.com/wiki/とんぼがえり) 681604 |

### Moves V to X

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`venoshock`](../tests/battles/moves/venoshock.rs) | 4 | Game | The game description doubles damage against poison. The wiki doubles power. | [ベノムショック](https://wiki.pokemonwiki.com/wiki/ベノムショック) 719576, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`vine_whip`](../tests/battles/moves/vine_whip.rs) | 5 | Match | Physical power is 45. A Water target is weak to Grass. | [つるのムチ](https://wiki.pokemonwiki.com/wiki/つるのムチ) 723504, [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [`volt_switch`](../tests/battles/moves/volt_switch.rs) | 3 | Match | The user cannot switch if the target is immune to the hit. | [ボルトチェンジ](https://wiki.pokemonwiki.com/wiki/ボルトチェンジ) 711820, [ちくでん](https://wiki.pokemonwiki.com/wiki/ちくでん) 718863 |
| [`waterfall`](../tests/battles/moves/waterfall.rs) | 2 | Version | From generation IV, the chance of a flinch is 20%. | [たきのぼり](https://wiki.pokemonwiki.com/wiki/たきのぼり) 715307 |
| [`water_gun`](../tests/battles/moves/water_gun.rs) | 3 | Match | Special power is 40. Protect blocks the attack. | [みずでっぽう](https://wiki.pokemonwiki.com/wiki/みずでっぽう) 735370 |
| [`water_pulse`](../tests/battles/moves/water_pulse.rs) | 2 | Match | The chance of confusion is 20%. | [みずのはどう](https://wiki.pokemonwiki.com/wiki/みずのはどう) 721333 |
| [`whirlpool`](../tests/battles/moves/whirlpool.rs) | 5 | Game | The game uses 90% accuracy. The trap costs one eighth of maximum HP per damage event. | [うずしお](https://wiki.pokemonwiki.com/wiki/うずしお) 719561, [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285 |
| [`wild_charge`](../tests/battles/moves/wild_charge.rs) | 2 | Match | Recoil costs one quarter of the damage. Rock Head prevents recoil. | [ワイルドボルト](https://wiki.pokemonwiki.com/wiki/ワイルドボルト) 721455, [いしあたま](https://wiki.pokemonwiki.com/wiki/いしあたま) 735565, [反動技](https://wiki.pokemonwiki.com/wiki/反動技) 699353 |
| [`will_o_wisp`](../tests/battles/moves/will_o_wisp.rs) | 2 | Match | The move causes a burn. The Fire target cannot get a burn. | [おにび](https://wiki.pokemonwiki.com/wiki/おにび) 738167, [やけど](https://wiki.pokemonwiki.com/wiki/やけど) 735227 |
| [`wing_attack`](../tests/battles/moves/wing_attack.rs) | 3 | Match | Physical power is 60. Protect blocks the attack. | [つばさでうつ](https://wiki.pokemonwiki.com/wiki/つばさでうつ) 711290 |
| [`wrap`](../tests/battles/moves/wrap.rs) | 5 | Match | Accuracy is 90%. The trap costs one eighth of maximum HP per damage event. | [まきつく](https://wiki.pokemonwiki.com/wiki/まきつく) 739331, [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285 |
| [`x_scissor`](../tests/battles/moves/x_scissor.rs) | 4 | Game | Polished Crystal adds one critical stage. Physical power is 80. | [シザークロス](https://wiki.pokemonwiki.com/wiki/シザークロス) 709533, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |

### Moves Y to Z

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`zap_cannon`](../tests/battles/moves/zap_cannon.rs) | 2 | Match | A hit causes paralysis unless Shield Dust blocks the effect. | [でんじほう](https://wiki.pokemonwiki.com/wiki/でんじほう) 710116, [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922 |
| [`zen_headbutt`](../tests/battles/moves/zen_headbutt.rs) | 2 | Match | The chance of a flinch is 20%. | [しねんのずつき](https://wiki.pokemonwiki.com/wiki/しねんのずつき) 734955 |

## Held items

The review covers 137 modules and 504 checks.

### Held items A to C

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`air_balloon`](../tests/battles/items/air_balloon.rs) | 4 | Match | A direct hit breaks the balloon. Before the hit, the holder avoids Earthquake. | [ふうせん](https://wiki.pokemonwiki.com/wiki/ふうせん) 688912 |
| [`amulet_coin`](../tests/battles/items/amulet_coin.rs) | 3 | Match | An active holder doubles the prize. A reserve that did not enter gives no bonus. | [おまもりこばん](https://wiki.pokemonwiki.com/wiki/おまもりこばん) 688904 |
| [`apicot_berry`](../tests/battles/items/apicot_berry.rs) | 4 | Match | The Berry raises Special Defense at one quarter of maximum HP. | [ズアのみ](https://wiki.pokemonwiki.com/wiki/ズアのみ) 736973 |
| [`armor_suit`](../tests/battles/items/armor_suit.rs) | 4 | Game | The game specifies the item restriction and the protection against Transform for armored Mewtwo. | [ミュウツー](https://wiki.pokemonwiki.com/wiki/ミュウツー) 717237 |
| [`aspear_berry`](../tests/battles/items/aspear_berry.rs) | 5 | Match | The Berry cures freeze. A burn leaves the Berry in place. | [ナナシのみ](https://wiki.pokemonwiki.com/wiki/ナナシのみ) 736856 |
| [`assault_vest`](../tests/battles/items/assault_vest.rs) | 4 | Match | Special Defense increases. The holder can select only attacks. | [とつげきチョッキ](https://wiki.pokemonwiki.com/wiki/とつげきチョッキ) 689439 |
| [`berry_juice`](../tests/battles/items/berry_juice.rs) | 4 | Match | The item restores 20 HP at half of maximum HP. | [きのみジュース](https://wiki.pokemonwiki.com/wiki/きのみジュース) 735120 |
| [`berserk_gene`](../tests/battles/items/berserk_gene.rs) | 5 | Game | The item raises Attack by two stages and causes confusion. The game also permits Own Tempo. | [はかいのいでんし](https://wiki.pokemonwiki.com/wiki/はかいのいでんし) 688888, [マイペース](https://wiki.pokemonwiki.com/wiki/マイペース) 697323 |
| [`big_root`](../tests/battles/items/big_root.rs) | 3 | Match | The recovery from Giga Drain increases. The damage stays the same. | [おおきなねっこ](https://wiki.pokemonwiki.com/wiki/おおきなねっこ) 688890 |
| [`binding_band`](../tests/battles/items/binding_band.rs) | 3 | Version | From generation VI, the trap costs one sixth of maximum HP each turn. The item does not extend the trap. | [しめつけバンド](https://wiki.pokemonwiki.com/wiki/しめつけバンド) 608879 |
| [`blackglasses`](../tests/battles/items/blackglasses.rs) | 3 | Match | The item increases Dark power by 20%. | [くろいメガネ](https://wiki.pokemonwiki.com/wiki/くろいメガネ) 661638 |
| [`black_belt`](../tests/battles/items/black_belt.rs) | 3 | Match | The item increases Fighting power by 20%. | [くろおび](https://wiki.pokemonwiki.com/wiki/くろおび) 706213 |
| [`black_sludge`](../tests/battles/items/black_sludge.rs) | 2 | Match | A Poison type recovers 1/16 of maximum HP. Other types lose 1/8. | [くろいヘドロ](https://wiki.pokemonwiki.com/wiki/くろいヘドロ) 688866 |
| [`bluesky_mail`](../tests/battles/items/bluesky_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [あおぞらメール](https://wiki.pokemonwiki.com/wiki/あおぞらメール) 708747, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`blundrpolicy`](../tests/battles/items/blundrpolicy.rs) | 5 | Match | A miss in the accuracy check increases Speed by two stages. Immunity gives no increase. | [からぶりほけん](https://wiki.pokemonwiki.com/wiki/からぶりほけん) 702620 |
| [`brightpowder`](../tests/battles/items/brightpowder.rs) | 2 | Match | Tackle hits at 89 and misses at 90. | [ひかりのこな](https://wiki.pokemonwiki.com/wiki/ひかりのこな) 688896 |
| [`charcoal`](../tests/battles/items/charcoal.rs) | 3 | Match | The item increases Fire power by 20%. | [もくたん](https://wiki.pokemonwiki.com/wiki/もくたん) 661643 |
| [`cheri_berry`](../tests/battles/items/cheri_berry.rs) | 5 | Match | The Berry cures paralysis. A burn leaves the Berry in place. | [クラボのみ](https://wiki.pokemonwiki.com/wiki/クラボのみ) 736852 |
| [`chesto_berry`](../tests/battles/items/chesto_berry.rs) | 5 | Match | The Berry cures sleep. A burn leaves the Berry in place. | [カゴのみ](https://wiki.pokemonwiki.com/wiki/カゴのみ) 736853 |
| [`choice_band`](../tests/battles/items/choice_band.rs) | 5 | Match | The item increases Attack. A switch removes the move restriction. | [こだわりハチマキ](https://wiki.pokemonwiki.com/wiki/こだわりハチマキ) 717634 |
| [`choice_scarf`](../tests/battles/items/choice_scarf.rs) | 5 | Match | The item increases Speed. A switch removes the move restriction. | [こだわりスカーフ](https://wiki.pokemonwiki.com/wiki/こだわりスカーフ) 724455 |
| [`choice_specs`](../tests/battles/items/choice_specs.rs) | 5 | Match | The item increases Special Attack. A switch removes the move restriction. | [こだわりメガネ](https://wiki.pokemonwiki.com/wiki/こだわりメガネ) 650420 |
| [`cleanse_tag`](../tests/battles/items/cleanse_tag.rs) | 2 | Version | The encounter routine halves the rate as in generation II. Later games use two thirds. | [きよめのおふだ](https://wiki.pokemonwiki.com/wiki/きよめのおふだ) 608862 |
| [`clear_amulet`](../tests/battles/items/clear_amulet.rs) | 2 | Match | Growl cannot decrease Attack. | [クリアチャーム](https://wiki.pokemonwiki.com/wiki/クリアチャーム) 642407 |
| [`covert_cloak`](../tests/battles/items/covert_cloak.rs) | 4 | Match | The cloak blocks the extra effect of Mud-Slap. A direct decrease in accuracy still applies. | [おんみつマント](https://wiki.pokemonwiki.com/wiki/おんみつマント) 681167 |
| [`custap_berry`](../tests/battles/items/custap_berry.rs) | 5 | Match | The holder can move first at one quarter of maximum HP within the same priority group. | [イバンのみ](https://wiki.pokemonwiki.com/wiki/イバンのみ) 649817 |

### Held items D to F

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`damp_rock`](../tests/battles/items/damp_rock.rs) | 3 | Match | Rain lasts eight turns. Sunlight gets no extension. | [しめったいわ](https://wiki.pokemonwiki.com/wiki/しめったいわ) 675706 |
| [`destiny_knot`](../tests/battles/items/destiny_knot.rs) | 4 | Match | The user of Attract also becomes infatuated after a successful use. | [あかいいと](https://wiki.pokemonwiki.com/wiki/あかいいと) 682182 |
| [`dragon_fang`](../tests/battles/items/dragon_fang.rs) | 3 | Match | The item increases Dragon power by 20%. | [りゅうのキバ](https://wiki.pokemonwiki.com/wiki/りゅうのキバ) 661648 |
| [`eject_button`](../tests/battles/items/eject_button.rs) | 5 | Match | A hit triggers a switch for the holder and uses the item. | [だっしゅつボタン](https://wiki.pokemonwiki.com/wiki/だっしゅつボタン) 688942 |
| [`eject_pack`](../tests/battles/items/eject_pack.rs) | 5 | Match | A stat decrease triggers a switch for the holder and uses the item. | [だっしゅつパック](https://wiki.pokemonwiki.com/wiki/だっしゅつパック) 608661 |
| [`enigma_berry`](../tests/battles/items/enigma_berry.rs) | 4 | Match | The holder recovers one quarter of maximum HP after a super effective hit. | [ナゾのみ](https://wiki.pokemonwiki.com/wiki/ナゾのみ) 736978 |
| [`eon_mail`](../tests/battles/items/eon_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [ブイブイメール](https://wiki.pokemonwiki.com/wiki/ブイブイメール) 708773, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`eviolite`](../tests/battles/items/eviolite.rs) | 4 | Match | The holder must still be able to evolve for the increase in both defenses. | [しんかのきせき](https://wiki.pokemonwiki.com/wiki/しんかのきせき) 662938 |
| [`expert_belt`](../tests/battles/items/expert_belt.rs) | 2 | Match | A super effective hit gets a bonus. A neutral hit does not. | [たつじんのおび](https://wiki.pokemonwiki.com/wiki/たつじんのおび) 644039 |
| [`exp_share`](../tests/battles/items/exp_share.rs) | 4 | Version | A reserve receives experience and effort values. The game uses an item that the reserve must hold. | [がくしゅうそうち](https://wiki.pokemonwiki.com/wiki/がくしゅうそうち) 687566 |
| [`fairyfeather`](../tests/battles/items/fairyfeather.rs) | 3 | Match | The item increases Fairy power by 20%. | [ようせいのハネ](https://wiki.pokemonwiki.com/wiki/ようせいのハネ) 661634 |
| [`figy_berry`](../tests/battles/items/figy_berry.rs) | 4 | Version | From generation VIII, a holder at one quarter of maximum HP recovers one third. | [フィラのみ](https://wiki.pokemonwiki.com/wiki/フィラのみ) 736863 |
| [`flame_orb`](../tests/battles/items/flame_orb.rs) | 2 | Match | The orb causes a burn at the end of the turn. A Fire type cannot get a burn. | [かえんだま](https://wiki.pokemonwiki.com/wiki/かえんだま) 735577, [やけど](https://wiki.pokemonwiki.com/wiki/やけど) 735227 |
| [`flower_mail`](../tests/battles/items/flower_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [はながらメール](https://wiki.pokemonwiki.com/wiki/はながらメール) 708772, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`focus_band`](../tests/battles/items/focus_band.rs) | 3 | Version | Generation II uses 30 successful values in 256. The holder can have less than full HP. | [きあいのハチマキ](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) 736367 |
| [`focus_sash`](../tests/battles/items/focus_sash.rs) | 4 | Match | A hit from full HP leaves one HP if the item prevents a knockout. This uses the item. | [きあいのタスキ](https://wiki.pokemonwiki.com/wiki/きあいのタスキ) 692832 |

### Held items G to I

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`ganlon_berry`](../tests/battles/items/ganlon_berry.rs) | 4 | Match | The Berry raises Defense at one quarter of maximum HP. | [リュガのみ](https://wiki.pokemonwiki.com/wiki/リュガのみ) 736970 |
| [`grepa_berry`](../tests/battles/items/grepa_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [ウブのみ](https://wiki.pokemonwiki.com/wiki/ウブのみ) 736958, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`grip_claw`](../tests/battles/items/grip_claw.rs) | 3 | Version | From generation V, a trap lasts seven turns. The item does not increase the damage per turn. | [ねばりのかぎづめ](https://wiki.pokemonwiki.com/wiki/ねばりのかぎづめ) 608553 |
| [`hard_stone`](../tests/battles/items/hard_stone.rs) | 3 | Match | The item increases Rock power by 20%. | [かたいいし](https://wiki.pokemonwiki.com/wiki/かたいいし) 667472 |
| [`heat_rock`](../tests/battles/items/heat_rock.rs) | 3 | Match | Sunlight lasts eight turns. Rain gets no extension. | [あついいわ](https://wiki.pokemonwiki.com/wiki/あついいわ) 675709 |
| [`heavy_boots`](../tests/battles/items/heavy_boots.rs) | 5 | Match | The holder avoids Spikes and Toxic Spikes. The hazards stay on the field. | [あつぞこブーツ](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ) 661709 |
| [`hondew_berry`](../tests/battles/items/hondew_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [ロメのみ](https://wiki.pokemonwiki.com/wiki/ロメのみ) 736955, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`icy_rock`](../tests/battles/items/icy_rock.rs) | 3 | Match | Hail lasts eight turns. A sandstorm gets no extension. | [つめたいいわ](https://wiki.pokemonwiki.com/wiki/つめたいいわ) 675710 |
| [`iron_ball`](../tests/battles/items/iron_ball.rs) | 5 | Match | The ball halves Speed and makes the holder vulnerable to Earthquake. | [くろいてっきゅう](https://wiki.pokemonwiki.com/wiki/くろいてっきゅう) 688878 |

### Held items J to L

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`jaboca_berry`](../tests/battles/items/jaboca_berry.rs) | 4 | Match | A physical hit costs the attacker one eighth of its maximum HP. | [ジャポのみ](https://wiki.pokemonwiki.com/wiki/ジャポのみ) 649818 |
| [`kee_berry`](../tests/battles/items/kee_berry.rs) | 4 | Match | A physical hit raises Defense by one stage. | [アッキのみ](https://wiki.pokemonwiki.com/wiki/アッキのみ) 652876 |
| [`kelpsy_berry`](../tests/battles/items/kelpsy_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [ネコブのみ](https://wiki.pokemonwiki.com/wiki/ネコブのみ) 736953, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`kings_rock`](../tests/battles/items/kings_rock.rs) | 3 | Match | Tackle has a 10% chance to cause a flinch. Bite has no second check. | [おうじゃのしるし](https://wiki.pokemonwiki.com/wiki/おうじゃのしるし) 675606 |
| [`lagging_tail`](../tests/battles/items/lagging_tail.rs) | 2 | Match | The holder acts last within the same priority group. | [こうこうのしっぽ](https://wiki.pokemonwiki.com/wiki/こうこうのしっぽ) 688941 |
| [`lansat_berry`](../tests/battles/items/lansat_berry.rs) | 4 | Match | The Berry increases the critical stage at one quarter of maximum HP. | [サンのみ](https://wiki.pokemonwiki.com/wiki/サンのみ) 736974, [きゅうしょアップ](https://wiki.pokemonwiki.com/wiki/きゅうしょアップ) 690286 |
| [`leek`](../tests/battles/items/leek.rs) | 5 | Match | The critical stage increases by two for Farfetch’d and Sirfetch’d. | [ながねぎ](https://wiki.pokemonwiki.com/wiki/ながねぎ) 719443, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`leftovers`](../tests/battles/items/leftovers.rs) | 4 | Match | The item restores one sixteenth of maximum HP at the end of the turn. | [たべのこし](https://wiki.pokemonwiki.com/wiki/たべのこし) 707207 |
| [`leppa_berry`](../tests/battles/items/leppa_berry.rs) | 5 | Match | When PP reaches zero, the Berry restores up to 10 PP. | [ヒメリのみ](https://wiki.pokemonwiki.com/wiki/ヒメリのみ) 736857 |
| [`liechi_berry`](../tests/battles/items/liechi_berry.rs) | 4 | Match | The Berry raises Attack at one quarter of maximum HP. | [チイラのみ](https://wiki.pokemonwiki.com/wiki/チイラのみ) 736969 |
| [`life_orb`](../tests/battles/items/life_orb.rs) | 5 | Partial | The bonus is about 30%. The selected damage values cannot identify the calculation step. A hit costs 1/10 of maximum HP. | [いのちのたま](https://wiki.pokemonwiki.com/wiki/いのちのたま) 673268, [ダメージ](https://wiki.pokemonwiki.com/wiki/ダメージ) 731294 |
| [`light_ball`](../tests/battles/items/light_ball.rs) | 4 | Version | Both physical and special attacks from Pikachu get the bonus from generation IV. | [でんきだま](https://wiki.pokemonwiki.com/wiki/でんきだま) 671080 |
| [`light_clay`](../tests/battles/items/light_clay.rs) | 5 | Match | Reflect and Light Screen last eight turns. Safeguard gets no extension. | [ひかりのねんど](https://wiki.pokemonwiki.com/wiki/ひかりのねんど) 661707 |
| [`litebluemail`](../tests/battles/items/litebluemail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [みずいろメール](https://wiki.pokemonwiki.com/wiki/みずいろメール) 708740, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`loaded_dice`](../tests/battles/items/loaded_dice.rs) | 4 | Match | An attack with a range of two to five hits gives at least four hits. Double Kick stays at two. | [いかさまダイス](https://wiki.pokemonwiki.com/wiki/いかさまダイス) 701204 |
| [`lovely_mail`](../tests/battles/items/lovely_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [ラブリーメール](https://wiki.pokemonwiki.com/wiki/ラブリーメール) 708745, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`lucky_egg`](../tests/battles/items/lucky_egg.rs) | 2 | Match | The holder gets extra experience after participation. | [しあわせタマゴ](https://wiki.pokemonwiki.com/wiki/しあわせタマゴ) 667480 |
| [`lucky_punch`](../tests/battles/items/lucky_punch.rs) | 4 | Match | The critical stage increases by two for Chansey. | [ラッキーパンチ](https://wiki.pokemonwiki.com/wiki/ラッキーパンチ) 633949, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`lum_berry`](../tests/battles/items/lum_berry.rs) | 12 | Match | The Berry cures a status condition or confusion. | [ラムのみ](https://wiki.pokemonwiki.com/wiki/ラムのみ) 736860 |

### Held items M to O

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`macho_brace`](../tests/battles/items/macho_brace.rs) | 4 | Match | The item doubles effort values. The separate tests check the Speed decrease. | [きょうせいギプス](https://wiki.pokemonwiki.com/wiki/きょうせいギプス) 608651 |
| [`magnet`](../tests/battles/items/magnet.rs) | 3 | Match | The item increases Electric power by 20%. | [じしゃく](https://wiki.pokemonwiki.com/wiki/じしゃく) 667473 |
| [`marangaberry`](../tests/battles/items/marangaberry.rs) | 4 | Match | A special hit raises Special Defense by one stage. | [タラプのみ](https://wiki.pokemonwiki.com/wiki/タラプのみ) 651383 |
| [`mental_herb`](../tests/battles/items/mental_herb.rs) | 5 | Match | The herb cures attraction and Encore. A failed Attract leaves the item in place. | [メンタルハーブ](https://wiki.pokemonwiki.com/wiki/メンタルハーブ) 628483 |
| [`metal_coat`](../tests/battles/items/metal_coat.rs) | 3 | Match | The item increases Steel power by 20%. | [メタルコート](https://wiki.pokemonwiki.com/wiki/メタルコート) 713566 |
| [`metal_powder`](../tests/battles/items/metal_powder.rs) | 3 | Version | From generation III, only Defense increases for Ditto before Transform. | [メタルパウダー](https://wiki.pokemonwiki.com/wiki/メタルパウダー) 735119 |
| [`metronome_i`](../tests/battles/items/metronome_i.rs) | 2 | Match | The next use of the same move causes more damage. Another move resets the effect. | [メトロノーム](https://wiki.pokemonwiki.com/wiki/メトロノーム) 688929 |
| [`miracle_seed`](../tests/battles/items/miracle_seed.rs) | 3 | Match | The item increases Grass power by 20%. | [きせきのタネ](https://wiki.pokemonwiki.com/wiki/きせきのタネ) 661640 |
| [`mirage_mail`](../tests/battles/items/mirage_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [まぼろしメール](https://wiki.pokemonwiki.com/wiki/まぼろしメール) 708739, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`mirror_herb`](../tests/battles/items/mirror_herb.rs) | 5 | Match | The holder copies an increase of two stages. A decrease has no effect. | [ものまねハーブ](https://wiki.pokemonwiki.com/wiki/ものまねハーブ) 700285 |
| [`morph_mail`](../tests/battles/items/morph_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [へんしんメール](https://wiki.pokemonwiki.com/wiki/へんしんメール) 708737, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`muscle_band`](../tests/battles/items/muscle_band.rs) | 2 | Match | Physical attacks get the bonus. Special attacks do not. | [ちからのハチマキ](https://wiki.pokemonwiki.com/wiki/ちからのハチマキ) 642406 |
| [`music_mail`](../tests/battles/items/music_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [おんぷメール](https://wiki.pokemonwiki.com/wiki/おんぷメール) 708754, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`mystic_water`](../tests/battles/items/mystic_water.rs) | 3 | Match | The item increases Water power by 20%. | [しんぴのしずく](https://wiki.pokemonwiki.com/wiki/しんぴのしずく) 673264 |
| [`nevermeltice`](../tests/battles/items/nevermeltice.rs) | 3 | Match | The item increases Ice power by 20%. | [とけないこおり](https://wiki.pokemonwiki.com/wiki/とけないこおり) 667475 |
| [`oran_berry`](../tests/battles/items/oran_berry.rs) | 7 | Match | At half of maximum HP, the Berry restores 10 HP. | [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |

### Held items P to R

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`pecha_berry`](../tests/battles/items/pecha_berry.rs) | 6 | Match | The Berry cures poison or bad poison. A burn leaves the Berry in place. | [モモンのみ](https://wiki.pokemonwiki.com/wiki/モモンのみ) 736854 |
| [`persim_berry`](../tests/battles/items/persim_berry.rs) | 5 | Match | The Berry cures confusion. A burn leaves the Berry in place. | [キーのみ](https://wiki.pokemonwiki.com/wiki/キーのみ) 736861 |
| [`petaya_berry`](../tests/battles/items/petaya_berry.rs) | 4 | Match | The Berry raises Special Attack at one quarter of maximum HP. | [ヤタピのみ](https://wiki.pokemonwiki.com/wiki/ヤタピのみ) 736972 |
| [`poison_barb`](../tests/battles/items/poison_barb.rs) | 3 | Match | The item increases Poison power by 20%. | [どくバリ](https://wiki.pokemonwiki.com/wiki/どくバリ) 734836 |
| [`pomeg_berry`](../tests/battles/items/pomeg_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [ザロクのみ](https://wiki.pokemonwiki.com/wiki/ザロクのみ) 736952, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`portraitmail`](../tests/battles/items/portraitmail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [にがおえメール](https://wiki.pokemonwiki.com/wiki/にがおえメール) 708769, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`power_anklet`](../tests/battles/items/power_anklet.rs) | 3 | Version | From generation VII, the item adds eight Speed effort values up to the limit. | [パワーアンクル](https://wiki.pokemonwiki.com/wiki/パワーアンクル) 612459 |
| [`power_band`](../tests/battles/items/power_band.rs) | 3 | Version | From generation VII, the item adds eight Special Defense effort values up to the limit. | [パワーバンド](https://wiki.pokemonwiki.com/wiki/パワーバンド) 612461 |
| [`power_belt`](../tests/battles/items/power_belt.rs) | 3 | Version | From generation VII, the item adds eight Defense effort values up to the limit. | [パワーベルト](https://wiki.pokemonwiki.com/wiki/パワーベルト) 612462 |
| [`power_bracer`](../tests/battles/items/power_bracer.rs) | 3 | Version | From generation VII, the item adds eight Attack effort values up to the limit. | [パワーリスト](https://wiki.pokemonwiki.com/wiki/パワーリスト) 612465 |
| [`power_herb`](../tests/battles/items/power_herb.rs) | 4 | Match | Dig attacks in one turn. Solar Beam in sunlight does not use the herb. | [パワフルハーブ](https://wiki.pokemonwiki.com/wiki/パワフルハーブ) 675927 |
| [`power_lens`](../tests/battles/items/power_lens.rs) | 3 | Version | From generation VII, the item adds eight Special Attack effort values up to the limit. | [パワーレンズ](https://wiki.pokemonwiki.com/wiki/パワーレンズ) 612463 |
| [`power_weight`](../tests/battles/items/power_weight.rs) | 3 | Version | From generation VII, the item adds eight HP effort values up to the limit. | [パワーウエイト](https://wiki.pokemonwiki.com/wiki/パワーウエイト) 724957 |
| [`protect_pads`](../tests/battles/items/protect_pads.rs) | 3 | Match | The item prevents damage from Iron Barbs and Rocky Helmet. | [ぼうごパット](https://wiki.pokemonwiki.com/wiki/ぼうごパット) 639162 |
| [`punchinglove`](../tests/battles/items/punchinglove.rs) | 4 | Match | A punch gets a bonus and avoids contact. Tackle still makes contact. | [パンチグローブ](https://wiki.pokemonwiki.com/wiki/パンチグローブ) 655525 |
| [`qualot_berry`](../tests/battles/items/qualot_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [タポルのみ](https://wiki.pokemonwiki.com/wiki/タポルのみ) 736954, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`quick_claw`](../tests/battles/items/quick_claw.rs) | 3 | Match | From generation III, the item has a 20% chance to change the order. | [せんせいのツメ](https://wiki.pokemonwiki.com/wiki/せんせいのツメ) 692833 |
| [`quick_powder`](../tests/battles/items/quick_powder.rs) | 4 | Match | Ditto’s Speed doubles until Transform. | [スピードパウダー](https://wiki.pokemonwiki.com/wiki/スピードパウダー) 612478 |
| [`rawst_berry`](../tests/battles/items/rawst_berry.rs) | 5 | Match | The Berry cures a burn. Poison leaves the Berry in place. | [チーゴのみ](https://wiki.pokemonwiki.com/wiki/チーゴのみ) 736855 |
| [`razor_claw`](../tests/battles/items/razor_claw.rs) | 3 | Match | The item adds one critical stage. | [するどいツメ](https://wiki.pokemonwiki.com/wiki/するどいツメ) 713567, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`razor_fang`](../tests/battles/items/razor_fang.rs) | 3 | Match | Tackle has a 10% chance to cause a flinch. Bite has no second check. | [するどいキバ](https://wiki.pokemonwiki.com/wiki/するどいキバ) 661587 |
| [`red_card`](../tests/battles/items/red_card.rs) | 5 | Match | A hit causes a switch for the attacker and uses the item. | [レッドカード](https://wiki.pokemonwiki.com/wiki/レッドカード) 722170 |
| [`rocky_helmet`](../tests/battles/items/rocky_helmet.rs) | 3 | Match | Contact costs the attacker one sixth of its maximum HP. | [ゴツゴツメット](https://wiki.pokemonwiki.com/wiki/ゴツゴツメット) 722167 |
| [`room_service`](../tests/battles/items/room_service.rs) | 4 | Match | Trick Room decreases the holder’s Speed by one stage and uses the item. | [ルームサービス](https://wiki.pokemonwiki.com/wiki/ルームサービス) 620778 |
| [`rowap_berry`](../tests/battles/items/rowap_berry.rs) | 4 | Match | A special hit costs the attacker one eighth of its maximum HP. | [レンブのみ](https://wiki.pokemonwiki.com/wiki/レンブのみ) 649820 |

### Held items S to U

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`safe_goggles`](../tests/battles/items/safe_goggles.rs) | 6 | Match | The holder avoids Spore and damage from hail or sand. | [ぼうじんゴーグル](https://wiki.pokemonwiki.com/wiki/ぼうじんゴーグル) 661708 |
| [`salac_berry`](../tests/battles/items/salac_berry.rs) | 4 | Match | The Berry raises Speed at one quarter of maximum HP. | [カムラのみ](https://wiki.pokemonwiki.com/wiki/カムラのみ) 736971 |
| [`scope_lens`](../tests/battles/items/scope_lens.rs) | 3 | Match | The item adds one critical stage. | [ピントレンズ](https://wiki.pokemonwiki.com/wiki/ピントレンズ) 670314, [急所](https://wiki.pokemonwiki.com/wiki/急所) 737430 |
| [`sharp_beak`](../tests/battles/items/sharp_beak.rs) | 3 | Match | The item increases Flying power by 20%. | [するどいくちばし](https://wiki.pokemonwiki.com/wiki/するどいくちばし) 667492 |
| [`shed_shell`](../tests/battles/items/shed_shell.rs) | 2 | Action | The action check permits a switch despite Arena Trap. | [きれいなぬけがら](https://wiki.pokemonwiki.com/wiki/きれいなぬけがら) 673460 |
| [`shell_bell`](../tests/battles/items/shell_bell.rs) | 3 | Match | After a successful hit, the holder recovers one eighth of the damage. | [かいがらのすず](https://wiki.pokemonwiki.com/wiki/かいがらのすず) 688843 |
| [`silk_scarf`](../tests/battles/items/silk_scarf.rs) | 3 | Match | The item increases Normal power by 20%. | [シルクのスカーフ](https://wiki.pokemonwiki.com/wiki/シルクのスカーフ) 688953 |
| [`silverpowder`](../tests/battles/items/silverpowder.rs) | 3 | Match | The item increases Bug power by 20%. | [ぎんのこな](https://wiki.pokemonwiki.com/wiki/ぎんのこな) 661639 |
| [`sitrus_berry`](../tests/battles/items/sitrus_berry.rs) | 6 | Version | From generation IV, the Berry restores one quarter of maximum HP at half HP. | [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) 736862 |
| [`smoke_ball`](../tests/battles/items/smoke_ball.rs) | 7 | Match | The holder can escape from a wild battle regardless of Speed. | [けむりだま](https://wiki.pokemonwiki.com/wiki/けむりだま) 688913 |
| [`smooth_rock`](../tests/battles/items/smooth_rock.rs) | 3 | Match | A sandstorm lasts eight turns. Hail gets no extension. | [さらさらいわ](https://wiki.pokemonwiki.com/wiki/さらさらいわ) 675708 |
| [`soft_sand`](../tests/battles/items/soft_sand.rs) | 3 | Match | The item increases Ground power by 20%. | [やわらかいすな](https://wiki.pokemonwiki.com/wiki/やわらかいすな) 672758 |
| [`soothe_bell`](../tests/battles/items/soothe_bell.rs) | 3 | Match | The bell increases the friendship gain at a new level. | [やすらぎのすず](https://wiki.pokemonwiki.com/wiki/やすらぎのすず) 688805 |
| [`spell_tag`](../tests/battles/items/spell_tag.rs) | 3 | Match | The item increases Ghost power by 20%. | [のろいのおふだ](https://wiki.pokemonwiki.com/wiki/のろいのおふだ) 688955 |
| [`starf_berry`](../tests/battles/items/starf_berry.rs) | 4 | Match | The Berry raises one of five stats by two stages at one quarter of maximum HP. | [スターのみ](https://wiki.pokemonwiki.com/wiki/スターのみ) 736975 |
| [`surf_mail`](../tests/battles/items/surf_mail.rs) | 3 | Game | Thief and Trick cannot transfer Mail in this battle. The game also protects Mail from Knock Off. | [なみのりメール](https://wiki.pokemonwiki.com/wiki/なみのりメール) 708768, [メール](https://wiki.pokemonwiki.com/wiki/メール) 739285 |
| [`tamato_berry`](../tests/battles/items/tamato_berry.rs) | 2 | Game | The game explicitly prevents Bug Bite from taking this Berry. Knock Off can remove it. | [マトマのみ](https://wiki.pokemonwiki.com/wiki/マトマのみ) 736959, [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [`thick_club`](../tests/battles/items/thick_club.rs) | 4 | Match | Cubone and Marowak get the Attack increase. Eevee does not. | [ふといホネ](https://wiki.pokemonwiki.com/wiki/ふといホネ) 667479 |
| [`throat_spray`](../tests/battles/items/throat_spray.rs) | 5 | Match | A sound move increases Special Attack and uses the item. | [のどスプレー](https://wiki.pokemonwiki.com/wiki/のどスプレー) 608894 |
| [`toxic_orb`](../tests/battles/items/toxic_orb.rs) | 2 | Match | The orb causes bad poison at the end of the turn. A Poison type prevents it. | [どくどくだま](https://wiki.pokemonwiki.com/wiki/どくどくだま) 717469, [もうどく](https://wiki.pokemonwiki.com/wiki/もうどく) 674639 |
| [`twistedspoon`](../tests/battles/items/twistedspoon.rs) | 3 | Match | The item increases Psychic power by 20%. | [まがったスプーン](https://wiki.pokemonwiki.com/wiki/まがったスプーン) 661650 |

### Held items V to X

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`weak_policy`](../tests/battles/items/weak_policy.rs) | 6 | Match | Super effective damage increases both attack stats by two stages and uses the item. | [じゃくてんほけん](https://wiki.pokemonwiki.com/wiki/じゃくてんほけん) 688970 |
| [`white_herb`](../tests/battles/items/white_herb.rs) | 6 | Match | The herb resets negative stages. Positive stages stay the same. | [しろいハーブ](https://wiki.pokemonwiki.com/wiki/しろいハーブ) 630017 |
| [`wide_lens`](../tests/battles/items/wide_lens.rs) | 4 | Match | The lens increases the accuracy of Hypnosis from 60% to 66%. | [こうかくレンズ](https://wiki.pokemonwiki.com/wiki/こうかくレンズ) 688892, [さいみんじゅつ](https://wiki.pokemonwiki.com/wiki/さいみんじゅつ) 720230 |
| [`wise_glasses`](../tests/battles/items/wise_glasses.rs) | 2 | Match | Special attacks get the bonus. Physical attacks do not. | [ものしりメガネ](https://wiki.pokemonwiki.com/wiki/ものしりメガネ) 661262 |

### Held items Y to Z

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`zoom_lens`](../tests/battles/items/zoom_lens.rs) | 4 | Match | Hypnosis gets 72% accuracy only if the target has already used its action. | [フォーカスレンズ](https://wiki.pokemonwiki.com/wiki/フォーカスレンズ) 675357, [さいみんじゅつ](https://wiki.pokemonwiki.com/wiki/さいみんじゅつ) 720230 |

## Bag items

The review covers 85 modules and 245 checks.

### Bag items A to C

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`antidote`](../tests/battles/bag/antidote.rs) | 3 | Match | The medicine cures poison and bad poison. A burn remains. | [どくけし](https://wiki.pokemonwiki.com/wiki/どくけし) 682393 |
| [`apicot_berry`](../tests/battles/bag/apicot_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [ズアのみ](https://wiki.pokemonwiki.com/wiki/ズアのみ) 736973, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`aspear_berry`](../tests/battles/bag/aspear_berry.rs) | 2 | Match | The Berry cures freeze. Poison remains. | [ナナシのみ](https://wiki.pokemonwiki.com/wiki/ナナシのみ) 736856 |
| [`awakening`](../tests/battles/bag/awakening.rs) | 2 | Match | The medicine cures sleep. Poison remains. | [ねむけざまし](https://wiki.pokemonwiki.com/wiki/ねむけざまし) 682396 |
| [`berry_juice`](../tests/battles/bag/berry_juice.rs) | 2 | Match | The item restores 20 HP. | [きのみジュース](https://wiki.pokemonwiki.com/wiki/きのみジュース) 735120 |
| [`burn_heal`](../tests/battles/bag/burn_heal.rs) | 2 | Match | The medicine cures a burn. Poison remains. | [やけどなおし](https://wiki.pokemonwiki.com/wiki/やけどなおし) 682394 |
| [`cherish_ball`](../tests/battles/bag/cherish_ball.rs) | 3 | Game | The game permits a throw with the usual catch rate. The wiki describes an event Ball. | [プレシャスボール](https://wiki.pokemonwiki.com/wiki/プレシャスボール) 619916 |
| [`cheri_berry`](../tests/battles/bag/cheri_berry.rs) | 2 | Match | The Berry cures paralysis. Poison remains. | [クラボのみ](https://wiki.pokemonwiki.com/wiki/クラボのみ) 736852 |
| [`chesto_berry`](../tests/battles/bag/chesto_berry.rs) | 2 | Match | The Berry cures sleep. Poison remains. | [カゴのみ](https://wiki.pokemonwiki.com/wiki/カゴのみ) 736853 |
| [`custap_berry`](../tests/battles/bag/custap_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [イバンのみ](https://wiki.pokemonwiki.com/wiki/イバンのみ) 649817, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |

### Bag items D to F

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`dire_hit`](../tests/battles/bag/dire_hit.rs) | 2 | Match | The item gives the Focus Energy effect. A second use fails. | [クリティカット](https://wiki.pokemonwiki.com/wiki/クリティカット) 737940, [きゅうしょアップ](https://wiki.pokemonwiki.com/wiki/きゅうしょアップ) 690286 |
| [`dive_ball`](../tests/battles/bag/dive_ball.rs) | 3 | Match | The factor is 3.5 for a water or fishing encounter and one on land. | [ダイブボール](https://wiki.pokemonwiki.com/wiki/ダイブボール) 707627 |
| [`dream_ball`](../tests/battles/bag/dream_ball.rs) | 4 | Version | From generation VIII, sleep gives a factor of four. Freeze gives no Ball bonus. | [ドリームボール](https://wiki.pokemonwiki.com/wiki/ドリームボール) 661623 |
| [`dusk_ball`](../tests/battles/bag/dusk_ball.rs) | 5 | Version | A cave gives a factor of three from generation VII. The separate tests check night. | [ダークボール](https://wiki.pokemonwiki.com/wiki/ダークボール) 669521 |
| [`elixir`](../tests/battles/bag/elixir.rs) | 3 | Match | The item restores up to 10 PP per move. | [ピーピーエイダー](https://wiki.pokemonwiki.com/wiki/ピーピーエイダー) 686191 |
| [`energypowder`](../tests/battles/bag/energypowder.rs) | 3 | Version | From generation VII, the powder restores 60 HP. The bitter medicine decreases friendship. | [ちからのこな](https://wiki.pokemonwiki.com/wiki/ちからのこな) 719070 |
| [`energy_root`](../tests/battles/bag/energy_root.rs) | 3 | Version | From generation VII, the root restores 120 HP. The bitter medicine decreases friendship. | [ちからのねっこ](https://wiki.pokemonwiki.com/wiki/ちからのねっこ) 673273 |
| [`enigma_berry`](../tests/battles/bag/enigma_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [ナゾのみ](https://wiki.pokemonwiki.com/wiki/ナゾのみ) 736978, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`ether`](../tests/battles/bag/ether.rs) | 3 | Match | The item restores up to 10 PP for the selected move only. | [ピーピーエイド](https://wiki.pokemonwiki.com/wiki/ピーピーエイド) 686189 |
| [`fast_ball`](../tests/battles/bag/fast_ball.rs) | 3 | Version | From HeartGold and SoulSilver, a base Speed of 100 or more gives a factor of four. | [スピードボール](https://wiki.pokemonwiki.com/wiki/スピードボール) 674517 |
| [`figy_berry`](../tests/battles/bag/figy_berry.rs) | 2 | Version | From generation VIII, the Berry restores one third of maximum HP. | [フィラのみ](https://wiki.pokemonwiki.com/wiki/フィラのみ) 736863 |
| [`fresh_water`](../tests/battles/bag/fresh_water.rs) | 2 | Version | From generation VII, the item restores 30 HP. | [おいしいみず](https://wiki.pokemonwiki.com/wiki/おいしいみず) 686186 |
| [`friend_ball`](../tests/battles/bag/friend_ball.rs) | 3 | Version | The catch rate stays the same. The generation VIII value for friendship is 150. | [フレンドボール](https://wiki.pokemonwiki.com/wiki/フレンドボール) 661613 |
| [`full_heal`](../tests/battles/bag/full_heal.rs) | 8 | Match | The item cures status conditions. It has no effect on a healthy member. | [なんでもなおし](https://wiki.pokemonwiki.com/wiki/なんでもなおし) 682399 |
| [`full_restore`](../tests/battles/bag/full_restore.rs) | 3 | Match | The item restores all HP and cures the burn. | [かいふくのくすり](https://wiki.pokemonwiki.com/wiki/かいふくのくすり) 686185 |

### Bag items G to I

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`ganlon_berry`](../tests/battles/bag/ganlon_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [リュガのみ](https://wiki.pokemonwiki.com/wiki/リュガのみ) 736970, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`great_ball`](../tests/battles/bag/great_ball.rs) | 3 | Match | The catch factor is 1.5. A trainer blocks the throw. | [スーパーボール](https://wiki.pokemonwiki.com/wiki/スーパーボール) 669513 |
| [`guard_spec`](../tests/battles/bag/guard_spec.rs) | 4 | Version | The protection lasts five turns from generation III. Growl cannot decrease Attack. | [エフェクトガード](https://wiki.pokemonwiki.com/wiki/エフェクトガード) 682404 |
| [`heal_ball`](../tests/battles/bag/heal_ball.rs) | 7 | Match | A capture restores HP and PP and cures status. | [ヒールボール](https://wiki.pokemonwiki.com/wiki/ヒールボール) 669517 |
| [`heal_powder`](../tests/battles/bag/heal_powder.rs) | 8 | Match | The powder cures status and decreases friendship. | [ばんのうごな](https://wiki.pokemonwiki.com/wiki/ばんのうごな) 719071 |
| [`heavy_ball`](../tests/battles/bag/heavy_ball.rs) | 3 | Match | Weight changes the catch rate. A failed throw must leave the original rate available. | [ヘビーボール](https://wiki.pokemonwiki.com/wiki/ヘビーボール) 669510 |
| [`hyper_potion`](../tests/battles/bag/hyper_potion.rs) | 2 | Version | From generation VII, the item restores 120 HP. | [すごいキズぐすり](https://wiki.pokemonwiki.com/wiki/すごいキズぐすり) 686183 |
| [`ice_heal`](../tests/battles/bag/ice_heal.rs) | 2 | Match | The medicine cures freeze. Poison remains. | [こおりなおし](https://wiki.pokemonwiki.com/wiki/こおりなおし) 682395 |

### Bag items J to L

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`jaboca_berry`](../tests/battles/bag/jaboca_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [ジャポのみ](https://wiki.pokemonwiki.com/wiki/ジャポのみ) 649818, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`kee_berry`](../tests/battles/bag/kee_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [アッキのみ](https://wiki.pokemonwiki.com/wiki/アッキのみ) 652876, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`lansat_berry`](../tests/battles/bag/lansat_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [サンのみ](https://wiki.pokemonwiki.com/wiki/サンのみ) 736974, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`lemonade`](../tests/battles/bag/lemonade.rs) | 2 | Version | From generation VII, the item restores 70 HP. | [ミックスオレ](https://wiki.pokemonwiki.com/wiki/ミックスオレ) 686188 |
| [`leppa_berry`](../tests/battles/bag/leppa_berry.rs) | 3 | Match | The Berry restores up to 10 PP for one move. | [ヒメリのみ](https://wiki.pokemonwiki.com/wiki/ヒメリのみ) 736857 |
| [`level_ball`](../tests/battles/bag/level_ball.rs) | 6 | Version | The higher level increases the factor to two, four or eight. The separate tests check the exact limits. | [レベルボール](https://wiki.pokemonwiki.com/wiki/レベルボール) 730088 |
| [`liechi_berry`](../tests/battles/bag/liechi_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [チイラのみ](https://wiki.pokemonwiki.com/wiki/チイラのみ) 736969, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`love_ball`](../tests/battles/bag/love_ball.rs) | 3 | Version | Species must match. The two Pokémon must have opposite sexes from HeartGold and SoulSilver. | [ラブラブボール](https://wiki.pokemonwiki.com/wiki/ラブラブボール) 674507 |
| [`lum_berry`](../tests/battles/bag/lum_berry.rs) | 7 | Match | The Berry cures status. It has no effect on a healthy member. | [ラムのみ](https://wiki.pokemonwiki.com/wiki/ラムのみ) 736860 |
| [`lure_ball`](../tests/battles/bag/lure_ball.rs) | 2 | Match | No bonus applies to a land or Surf encounter. The separate case checks fishing. | [ルアーボール](https://wiki.pokemonwiki.com/wiki/ルアーボール) 674364 |
| [`luxury_ball`](../tests/battles/bag/luxury_ball.rs) | 3 | Match | The usual catch rate applies. A trainer blocks the throw. | [ゴージャスボール](https://wiki.pokemonwiki.com/wiki/ゴージャスボール) 733175 |

### Bag items M to O

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`marangaberry`](../tests/battles/bag/marangaberry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [タラプのみ](https://wiki.pokemonwiki.com/wiki/タラプのみ) 651383, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`master_ball`](../tests/battles/bag/master_ball.rs) | 2 | Game | The game uses 255 for a guaranteed capture. A trainer blocks the throw. | [マスターボール](https://wiki.pokemonwiki.com/wiki/マスターボール) 733172 |
| [`max_elixir`](../tests/battles/bag/max_elixir.rs) | 3 | Match | The item restores all PP for all moves. | [ピーピーマックス](https://wiki.pokemonwiki.com/wiki/ピーピーマックス) 688874 |
| [`max_ether`](../tests/battles/bag/max_ether.rs) | 3 | Match | The item restores all PP for one move. | [ピーピーリカバー](https://wiki.pokemonwiki.com/wiki/ピーピーリカバー) 688867 |
| [`max_potion`](../tests/battles/bag/max_potion.rs) | 3 | Match | The item restores all HP. A burn remains. | [まんたんのくすり](https://wiki.pokemonwiki.com/wiki/まんたんのくすり) 686184 |
| [`max_revive`](../tests/battles/bag/max_revive.rs) | 2 | Match | The item restores a fainted member to full HP. | [げんきのかたまり](https://wiki.pokemonwiki.com/wiki/げんきのかたまり) 661685 |
| [`moomoo_milk`](../tests/battles/bag/moomoo_milk.rs) | 2 | Match | The item restores 100 HP. | [モーモーミルク](https://wiki.pokemonwiki.com/wiki/モーモーミルク) 710005 |
| [`moon_ball`](../tests/battles/bag/moon_ball.rs) | 3 | Game | Clefairy and Eevee qualify for the factor of four in this game. Squirtle does not. | [ムーンボール](https://wiki.pokemonwiki.com/wiki/ムーンボール) 669514 |
| [`nest_ball`](../tests/battles/bag/nest_ball.rs) | 4 | Game | The game divides the difference between 41 and the level by five. The minimum factor is one. | [ネストボール](https://wiki.pokemonwiki.com/wiki/ネストボール) 733171 |
| [`net_ball`](../tests/battles/bag/net_ball.rs) | 3 | Version | From generation VII, the factor is 3.5 for Water or Bug. | [ネットボール](https://wiki.pokemonwiki.com/wiki/ネットボール) 672044 |
| [`oran_berry`](../tests/battles/bag/oran_berry.rs) | 2 | Match | The Berry restores 10 HP. | [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |

### Bag items P to R

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`paralyzeheal`](../tests/battles/bag/paralyzeheal.rs) | 2 | Match | The medicine cures paralysis. Poison remains. | [まひなおし](https://wiki.pokemonwiki.com/wiki/まひなおし) 682397 |
| [`pecha_berry`](../tests/battles/bag/pecha_berry.rs) | 3 | Match | The Berry cures poison and bad poison. A burn remains. | [モモンのみ](https://wiki.pokemonwiki.com/wiki/モモンのみ) 736854 |
| [`persim_berry`](../tests/battles/bag/persim_berry.rs) | 2 | Match | The Berry cures confusion. The game refuses it without confusion. | [キーのみ](https://wiki.pokemonwiki.com/wiki/キーのみ) 736861 |
| [`petaya_berry`](../tests/battles/bag/petaya_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [ヤタピのみ](https://wiki.pokemonwiki.com/wiki/ヤタピのみ) 736972, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`pewtercrunch`](../tests/battles/bag/pewtercrunch.rs) | 7 | Match | The item cures status. It has no effect on a healthy member. | [ニビあられ](https://wiki.pokemonwiki.com/wiki/ニビあられ) 626115 |
| [`poke_ball`](../tests/battles/bag/poke_ball.rs) | 3 | Match | The usual catch rate applies. A trainer blocks the throw. | [モンスターボール](https://wiki.pokemonwiki.com/wiki/モンスターボール) 722173 |
| [`poke_doll`](../tests/battles/bag/poke_doll.rs) | 2 | Match | The item permits escape from a wild battle. It cannot end a trainer battle. | [ピッピにんぎょう](https://wiki.pokemonwiki.com/wiki/ピッピにんぎょう) 688937 |
| [`potion`](../tests/battles/bag/potion.rs) | 4 | Match | The item restores up to 20 HP without a change in friendship. | [キズぐすり](https://wiki.pokemonwiki.com/wiki/キズぐすり) 713980 |
| [`premier_ball`](../tests/battles/bag/premier_ball.rs) | 3 | Match | The usual catch rate applies. A trainer blocks the throw. | [プレミアボール](https://wiki.pokemonwiki.com/wiki/プレミアボール) 669509 |
| [`quick_ball`](../tests/battles/bag/quick_ball.rs) | 2 | Version | From generation V, the factor is five on the first turn only. | [クイックボール](https://wiki.pokemonwiki.com/wiki/クイックボール) 733170 |
| [`ragecandybar`](../tests/battles/bag/ragecandybar.rs) | 7 | Version | From generation VII, the item cures status. It has no effect on a healthy member. | [いかりまんじゅう](https://wiki.pokemonwiki.com/wiki/いかりまんじゅう) 688895 |
| [`rawst_berry`](../tests/battles/bag/rawst_berry.rs) | 2 | Match | The Berry cures a burn. Poison remains. | [チーゴのみ](https://wiki.pokemonwiki.com/wiki/チーゴのみ) 736855 |
| [`repeat_ball`](../tests/battles/bag/repeat_ball.rs) | 2 | Version | From generation VII, a previous capture of the same species gives a factor of 3.5. | [リピートボール](https://wiki.pokemonwiki.com/wiki/リピートボール) 669519 |
| [`revival_herb`](../tests/battles/bag/revival_herb.rs) | 2 | Match | The herb restores a fainted member to full HP. | [ふっかつそう](https://wiki.pokemonwiki.com/wiki/ふっかつそう) 719072 |
| [`revive`](../tests/battles/bag/revive.rs) | 2 | Match | The item restores a fainted member to half HP. | [げんきのかけら](https://wiki.pokemonwiki.com/wiki/げんきのかけら) 661684 |
| [`rowap_berry`](../tests/battles/bag/rowap_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [レンブのみ](https://wiki.pokemonwiki.com/wiki/レンブのみ) 649820, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |

### Bag items S to U

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`safari_ball`](../tests/battles/bag/safari_ball.rs) | 3 | Game | The game uses a factor of two. The wiki gives one or 1.5 for the standard games. | [サファリボール](https://wiki.pokemonwiki.com/wiki/サファリボール) 669522 |
| [`salac_berry`](../tests/battles/bag/salac_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [カムラのみ](https://wiki.pokemonwiki.com/wiki/カムラのみ) 736971, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`sitrus_berry`](../tests/battles/bag/sitrus_berry.rs) | 2 | Match | The Berry restores one quarter of maximum HP. | [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) 736862 |
| [`soda_pop`](../tests/battles/bag/soda_pop.rs) | 2 | Version | From generation VII, the item restores 50 HP. | [サイコソーダ](https://wiki.pokemonwiki.com/wiki/サイコソーダ) 733206 |
| [`starf_berry`](../tests/battles/bag/starf_berry.rs) | 2 | Game | The game refuses the held effect from the Bag. Oran Berry works in the same turn. | [スターのみ](https://wiki.pokemonwiki.com/wiki/スターのみ) 736975, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [`super_potion`](../tests/battles/bag/super_potion.rs) | 2 | Version | From generation VII, the item restores 60 HP. | [いいキズぐすり](https://wiki.pokemonwiki.com/wiki/いいキズぐすり) 686182 |
| [`timer_ball`](../tests/battles/bag/timer_ball.rs) | 5 | Game | The game adds 0.3 per completed turn up to a factor of four. See the separate test for the high count. | [タイマーボール](https://wiki.pokemonwiki.com/wiki/タイマーボール) 669505 |
| [`ultra_ball`](../tests/battles/bag/ultra_ball.rs) | 3 | Match | The catch factor is two. A trainer blocks the throw. | [ハイパーボール](https://wiki.pokemonwiki.com/wiki/ハイパーボール) 672030 |

### Bag items V to X

| Test module | Checks | Finding | Expected result and limits | Article and revision |
| --- | ---: | --- | --- | --- |
| [`x_accuracy`](../tests/battles/bag/x_accuracy.rs) | 2 | Version | From generation VII, accuracy increases by two stages. | [ヨクアタール](https://wiki.pokemonwiki.com/wiki/ヨクアタール) 682405 |
| [`x_attack`](../tests/battles/bag/x_attack.rs) | 2 | Version | From generation VII, Attack increases by two stages. | [プラスパワー](https://wiki.pokemonwiki.com/wiki/プラスパワー) 692827 |
| [`x_defend`](../tests/battles/bag/x_defend.rs) | 2 | Version | From generation VII, Defense increases by two stages. | [ディフェンダー](https://wiki.pokemonwiki.com/wiki/ディフェンダー) 737975 |
| [`x_speed`](../tests/battles/bag/x_speed.rs) | 2 | Version | From generation VII, Speed increases by two stages. | [スピーダー](https://wiki.pokemonwiki.com/wiki/スピーダー) 737973 |
| [`x_sp_atk`](../tests/battles/bag/x_sp_atk.rs) | 2 | Version | From generation VII, Special Attack increases by two stages. | [スペシャルアップ](https://wiki.pokemonwiki.com/wiki/スペシャルアップ) 682408 |
| [`x_sp_def`](../tests/battles/bag/x_sp_def.rs) | 2 | Version | From generation VII, Special Defense increases by two stages. | [スペシャルガード](https://wiki.pokemonwiki.com/wiki/スペシャルガード) 612127 |
