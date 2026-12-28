# Audit of the failed battle tests

The audit started with 598 failed checks in 86 groups on [Polished Crystal 8d20fd09](https://github.com/Rangi42/polishedcrystal/commit/8d20fd096ae09a194410e4d2201492b62acdd194).
The counts below refer to the original checks.
The [passing test audit](passing-audit.md) gives the results of the next review.
See the [current regression report](regressions.md) for each expected and actual result.

This audit uses the [Japanese Pokémon Wiki](https://wiki.pokemonwiki.com/) for the standard rules.
The [WikiTeam edition of 1 June 2025](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601) contains the text for this audit.
The number after each article link is the revision in that edition.
The links open the current articles. They can change.
The [cartridge test results](cartridge-audit.md) give additional evidence for some checks.

Use the [game-specific rules](mechanics.md#source-of-the-expected-result) first.
A difference from a standard game can be intentional.
An issue report and a test of a local change cannot establish the intended rule.

| Finding | Checks | Meaning |
| --- | ---: | --- |
| Supports | 478 | The article supports the rule for the tested conditions. |
| Partial | 51 | The article supports part of the check. The test also uses another source or control. |
| Generation | 24 | The rule changes between generations. Confirm which rule applies to this game. |
| Game | 37 | Only Polished Crystal can specify the complete result. |
| Correction | 8 | The original test expected an incorrect result. The revised test checks the opposite result. |

## Findings by test group

| Test group | Checks | Finding | Rule and limits | Wiki articles and revisions |
| --- | ---: | --- | --- | --- |
| [Innards Out](regressions.md#innards-out) | 7 | Supports | Use the HP before the first hit, including a move with two hits. Magic Guard prevents this damage. No test in this group restores HP between hits. | [とびだすなかみ](https://wiki.pokemonwiki.com/wiki/とびだすなかみ) 653244, [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Magic Bounce](regressions.md#magic-bounce) | 3 | Partial | Magic Bounce returns Growl once. Growl decreases Attack by one stage. The game text and the PP tests also check the move name and the cost. | [マジックミラー](https://wiki.pokemonwiki.com/wiki/マジックミラー) 718856, [マジックコート (状態変化)](https://wiki.pokemonwiki.com/wiki/マジックコート_%28状態変化%29) 617134, [なきごえ](https://wiki.pokemonwiki.com/wiki/なきごえ) 691071 |
| [Weak Armor](regressions.md#weak-armor) | 6 | Supports | From generation VII, each physical hit decreases Defense by one stage and increases Speed by two stages. | [くだけるよろい](https://wiki.pokemonwiki.com/wiki/くだけるよろい) 718682 |
| [Cud Chew](regressions.md#cud-chew) | 10 | Supports | The next use occurs at the end of the next turn. Each Oran Berry restores 10 HP. | [はんすう](https://wiki.pokemonwiki.com/wiki/はんすう) 679018, [オレンのみ](https://wiki.pokemonwiki.com/wiki/オレンのみ) 736858 |
| [Pain Split](regressions.md#pain-split) | 9 | Supports | Protect and a substitute prevent the exchange of HP. Infiltrator can bypass the substitute. | [いたみわけ](https://wiki.pokemonwiki.com/wiki/いたみわけ) 684121, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [Brave Bird](regressions.md#brave-bird) | 9 | Generation | Generation IV discards the fraction after division by three. From generation V, round 33% to the nearest integer. Both rules agree for the tested values. The game takes one quarter. | [ブレイブバード](https://wiki.pokemonwiki.com/wiki/ブレイブバード) 725156 |
| [Skill Swap](regressions.md#skill-swap) | 2 | Supports | Protect prevents the exchange of abilities. A substitute alone cannot prevent it. | [スキルスワップ](https://wiki.pokemonwiki.com/wiki/スキルスワップ) 729947 |
| [Sleep Talk](regressions.md#sleep-talk) | 18 | Supports | Sleep Talk selects a move that the user knows. It cannot select itself, an empty slot, or a move that needs a turn to charge. | [ねごと](https://wiki.pokemonwiki.com/wiki/ねごと) 685986 |
| [Return](regressions.md#return) | 1 | Partial | The minimum power is 1. Polished Crystal changes the friendship scale. Its documentation gives no separate minimum for zero friendship. | [おんがえし](https://wiki.pokemonwiki.com/wiki/おんがえし) 710210 |
| [Speed with effort value items](regressions.md#speed-with-effort-value-items) | 14 | Supports | Macho Brace and each of the six Power items divide Speed by two. The tests also check the order of the moves. | [きょうせいギプス](https://wiki.pokemonwiki.com/wiki/きょうせいギプス) 608651, [パワー系アイテム](https://wiki.pokemonwiki.com/wiki/パワー系アイテム) 608597 |
| [Dusk Ball](regressions.md#dusk-ball) | 2 | Partial | From generation VII, a cave or night gives a factor of 3. PolishedDex also specifies the evening. The game defines the hours for each period. | [ダークボール](https://wiki.pokemonwiki.com/wiki/ダークボール) 669521 |
| [Love Ball](regressions.md#love-ball) | 2 | Supports | From generation IV, the factor is 8 for the same species with opposite sexes. The Polished Crystal features specify opposite sexes. | [ラブラブボール](https://wiki.pokemonwiki.com/wiki/ラブラブボール) 674507 |
| [Level Ball](regressions.md#level-ball) | 6 | Generation | The game uses the rule through generation IV. The tests use generation VII or later. For a level 10 target, the higher rates start at 20 and 40 in the later rule. | [レベルボール](https://wiki.pokemonwiki.com/wiki/レベルボール) 730088 |
| [Timer Ball](regressions.md#timer-ball) | 1 | Supports | The initial turn has number 0. The factor stops at 4. The change log specifies the increase per turn for Polished Crystal. | [タイマーボール](https://wiki.pokemonwiki.com/wiki/タイマーボール) 669505 |
| [Lure Ball](regressions.md#lure-ball) | 1 | Generation | Generation VII gives a factor of 5 for fishing. Generation VIII gives 4. The game matches VII. The test follows PolishedDex and VIII. | [ルアーボール](https://wiki.pokemonwiki.com/wiki/ルアーボール) 674364 |
| [Trainer potions](regressions.md#trainer-potions) | 2 | Supports | Super Potion and Hyper Potion restore 60 and 120 HP from generation VII. The change log specifies these amounts for Polished Crystal. | [いいキズぐすり](https://wiki.pokemonwiki.com/wiki/いいキズぐすり) 686182, [すごいキズぐすり](https://wiki.pokemonwiki.com/wiki/すごいキズぐすり) 686183 |
| [Trainer switch choices](regressions.md#trainer-switch-choices) | 3 | Game | The type chart confirms the weaknesses and resistances. Only the trainer rules in Polished Crystal can determine which reserve the trainer must select. | [相性](https://wiki.pokemonwiki.com/wiki/相性) 736304 |
| [Maximum HP in the catch rate](regressions.md#maximum-hp-in-the-catch-rate) | 3 | Partial | The formula uses three times the maximum HP and twice the current HP. Early games can lose precision. The tests use the full values before division. | [捕獲処理](https://wiki.pokemonwiki.com/wiki/捕獲処理) 723649 |
| [Critical capture at the rate limit](regressions.md#critical-capture-at-the-rate-limit) | 2 | Partial | The standard calculation limits the rate before it calculates a critical capture. The Pokédex thresholds and the limit of 21 are specific to this game. | [捕獲処理](https://wiki.pokemonwiki.com/wiki/捕獲処理) 723649 |
| [Heavy Boots and Toxic Spikes](regressions.md#heavy-boots-and-toxic-spikes) | 3 | Supports | A grounded Poison type removes Toxic Spikes on entry, including when it holds Heavy Boots. | [あつぞこブーツ](https://wiki.pokemonwiki.com/wiki/あつぞこブーツ) 661709, [どくびし (場の状態)](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29) 624153 |
| [Synchronize and Toxic Spikes](regressions.md#synchronize-and-toxic-spikes) | 3 | Supports | From generation V, Toxic Spikes cannot activate Synchronize. This rule also applies after a forced switch. | [シンクロ](https://wiki.pokemonwiki.com/wiki/シンクロ) 718809, [どくびし (場の状態)](https://wiki.pokemonwiki.com/wiki/どくびし_%28場の状態%29) 624153 |
| [Sheer Force and Rapid Spin](regressions.md#sheer-force-and-rapid-spin) | 4 | Generation | The wiki permits removal in VIII and prevents it in IX. The tests use IX. The game matches the wiki for VIII. The simulator differs for VIII. | [こうそくスピン](https://wiki.pokemonwiki.com/wiki/こうそくスピン) 685863 |
| [Magic Guard and bad poison](regressions.md#magic-guard-and-bad-poison) | 3 | Supports | Magic Guard prevents HP loss. The game must count each turn of bad poison, including turns without HP loss. | [もうどく](https://wiki.pokemonwiki.com/wiki/もうどく) 674639, [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Magic Guard and Black Sludge](regressions.md#magic-guard-and-black-sludge) | 3 | Supports | Magic Guard prevents damage from Black Sludge to a holder that is not a Poison type. | [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Magic Guard and trap duration](regressions.md#magic-guard-and-trap-duration) | 5 | Supports | Magic Guard prevents damage only. The time limit on the trap still applies. Grip Claw sets a limit of seven turns. | [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285, [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122, [ねばりのかぎづめ](https://wiki.pokemonwiki.com/wiki/ねばりのかぎづめ) 608553 |
| [Damage on the last turn of a trap](regressions.md#damage-on-the-last-turn-of-a-trap) | 9 | Supports | From generation III, the number of damage applications equals the duration. The release occurs one turn later. Check the HP total separately from the release message. | [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285, [ねばりのかぎづめ](https://wiki.pokemonwiki.com/wiki/ねばりのかぎづめ) 608553 |
| [Prankster and Soundproof](regressions.md#prankster-and-soundproof) | 4 | Supports | Prankster adds one priority level to a status move. Soundproof prevents the effects of Screech and Perish Song. | [いたずらごころ](https://wiki.pokemonwiki.com/wiki/いたずらごころ) 697197, [ぼうおん](https://wiki.pokemonwiki.com/wiki/ぼうおん) 730446 |
| [Custap Berry before a move](regressions.md#custap-berry-before-a-move) | 6 | Supports | From generation V, Custap Berry activates on move selection even if the priorities differ. Check Unnerve before the other side switches. | [イバンのみ](https://wiki.pokemonwiki.com/wiki/イバンのみ) 649817 |
| [Held items during two switches](regressions.md#held-items-during-two-switches) | 5 | Supports | Use the Speed of the two members that leave. A switch does not use Custap Berry. Lagging Tail affects the order of moves. | [ターン](https://wiki.pokemonwiki.com/wiki/ターン) 698558, [イバンのみ](https://wiki.pokemonwiki.com/wiki/イバンのみ) 649817, [こうこうのしっぽ](https://wiki.pokemonwiki.com/wiki/こうこうのしっぽ) 688941 |
| [Lower evasion and accuracy abilities](regressions.md#lower-evasion-and-accuracy-abilities) | 3 | Supports | Keen Eye ignores all evasion stages, including decreases. Illuminate and Mind’s Eye also ignore changes to evasion. | [するどいめ](https://wiki.pokemonwiki.com/wiki/するどいめ) 697065, [はっこう](https://wiki.pokemonwiki.com/wiki/はっこう) 704801, [しんがん](https://wiki.pokemonwiki.com/wiki/しんがん) 678143 |
| [Sunlight and move accuracy](regressions.md#sunlight-and-move-accuracy) | 8 | Supports | In sunlight, the base accuracy of Thunder and Hurricane is 50. A roll of 50 fails before other changes to accuracy. | [かみなり](https://wiki.pokemonwiki.com/wiki/かみなり) 715285, [ぼうふう](https://wiki.pokemonwiki.com/wiki/ぼうふう) 721146 |
| [Sturdy and Focus items](regressions.md#sturdy-and-focus-items) | 4 | Supports | At full HP, Sturdy takes effect before Focus Sash. Failure of a Focus Band cannot remove the effect of Sturdy. | [がんじょう](https://wiki.pokemonwiki.com/wiki/がんじょう) 718817, [きあいのハチマキ](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) 736367 |
| [Roar and Protect](regressions.md#roar-and-protect) | 2 | Generation | Through generation V, Protect stops Roar. From generation VI, Roar bypasses Protect. The game uses the earlier rule. The tests use the later rule. | [ほえる](https://wiki.pokemonwiki.com/wiki/ほえる) 686039 |
| [Parental Bond after a substitute breaks](regressions.md#parental-bond-after-a-substitute-breaks) | 8 | Supports | A second fixed hit keeps its damage. Super Fang uses half the current HP of the target. The first hit removes the substitute. | [おやこあい](https://wiki.pokemonwiki.com/wiki/おやこあい) 677505, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [Parental Bond and an intact substitute](regressions.md#parental-bond-and-an-intact-substitute) | 3 | Supports | Parental Bond adds a second strike. A substitute that remains after the first strike must take the second strike. | [おやこあい](https://wiki.pokemonwiki.com/wiki/おやこあい) 677505, [連続攻撃技](https://wiki.pokemonwiki.com/wiki/連続攻撃技) 693380, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [Berserk after the last hit](regressions.md#berserk-after-the-last-hit) | 3 | Supports | For a move with multiple hits, check the HP after the last Berry. Berserk cannot activate if more than half the HP remains. | [ぎゃくじょう](https://wiki.pokemonwiki.com/wiki/ぎゃくじょう) 678426 |
| [Effects after substitute damage](regressions.md#effects-after-substitute-damage) | 7 | Supports | Substitute prevents the six reactions in the tests, even if it breaks. A hit on a substitute can still break Air Balloon. | [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597, [ふうせん](https://wiki.pokemonwiki.com/wiki/ふうせん) 688912 |
| [Pressure and the entire field](regressions.md#pressure-and-the-entire-field) | 7 | Supports | From generation IV, a move that targets the entire field uses one more PP against one opponent with Pressure. | [プレッシャー](https://wiki.pokemonwiki.com/wiki/プレッシャー) 718665 |
| [Choice lock before the first move](regressions.md#choice-lock-before-the-first-move) | 16 | Partial | An interruption before move use cannot start a Choice item restriction. The Gorilla Tactics article gives an example for Focus Punch. It does not specify all four interruptions. | [こだわり系アイテム](https://wiki.pokemonwiki.com/wiki/こだわり系アイテム) 670815, [ごりむちゅう](https://wiki.pokemonwiki.com/wiki/ごりむちゅう) 679075 |
| [Struggle recoil](regressions.md#struggle-recoil) | 4 | Supports | From generation V, round one quarter of maximum HP to the nearest integer. Round a half point up. Generation IV discards the fraction. | [わるあがき](https://wiki.pokemonwiki.com/wiki/わるあがき) 738144 |
| [Choice items from Trick](regressions.md#choice-items-from-trick) | 12 | Supports | From generation V, Trick does not restrict its user to Trick when it receives a Choice item. A move before receipt cannot start the restriction. | [こだわり系アイテム](https://wiki.pokemonwiki.com/wiki/こだわり系アイテム) 670815 |
| [Rage before the next action](regressions.md#rage-before-the-next-action) | 2 | Supports | A different move ends Rage when the user executes that move. An earlier hit on the same turn can still increase Attack. | [いかり (状態変化)](https://wiki.pokemonwiki.com/wiki/いかり_%28状態変化%29) 614467 |
| [Bad poison after Baton Pass](regressions.md#bad-poison-after-baton-pass) | 4 | Supports | From generation III, the first damage after a switch is 1/16 of maximum HP. Only generation II transfers the count. | [もうどく](https://wiki.pokemonwiki.com/wiki/もうどく) 674639, [バトンタッチ](https://wiki.pokemonwiki.com/wiki/バトンタッチ) 690572 |
| [A trap after the opponent leaves](regressions.md#a-trap-after-the-opponent-leaves) | 6 | Supports | A trap ends when the member that caused it leaves. Baton Pass does not transfer the trap. | [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285, [バトンタッチ](https://wiki.pokemonwiki.com/wiki/バトンタッチ) 690572 |
| [Binding moves against a substitute](regressions.md#binding-moves-against-a-substitute) | 6 | Supports | The substitute takes the hit. It prevents the trap. A move that creates a substitute can also remove an existing trap. | [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597, [バインド](https://wiki.pokemonwiki.com/wiki/バインド) 690285 |
| [Move history after Baton Pass](regressions.md#move-history-after-baton-pass) | 5 | Supports | From generation V, Disable, Encore, and Sketch fail immediately after the replacement enters. Its own move slots do not change this result. | [バトンタッチ](https://wiki.pokemonwiki.com/wiki/バトンタッチ) 690572 |
| [Switch items and a substitute](regressions.md#switch-items-and-a-substitute) | 12 | Supports | A hit on a substitute cannot activate an Eject Button or a Red Card. | [だっしゅつボタン](https://wiki.pokemonwiki.com/wiki/だっしゅつボタン) 688942, [レッドカード](https://wiki.pokemonwiki.com/wiki/レッドカード) 722170 |
| [Eject Button after a switch move](regressions.md#eject-button-after-a-switch-move) | 12 | Supports | The Eject Button switches its holder. It prevents the switch from the attack that activated it. | [だっしゅつボタン](https://wiki.pokemonwiki.com/wiki/だっしゅつボタン) 688942 |
| [Red Card after a switch move](regressions.md#red-card-after-a-switch-move) | 8 | Supports | Red Card selects the replacement before the attacker can make a voluntary switch with U-turn or Volt Switch. | [レッドカード](https://wiki.pokemonwiki.com/wiki/レッドカード) 722170 |
| [Suction Cups and the Eject Button](regressions.md#suction-cups-and-the-eject-button) | 2 | Supports | Suction Cups on the attacker cannot prevent the holder of an Eject Button from leaving. | [だっしゅつボタン](https://wiki.pokemonwiki.com/wiki/だっしゅつボタン) 688942 |
| [Red Card before recoil and recovery](regressions.md#red-card-before-recoil-and-recovery) | 4 | Supports | A switch from Red Card prevents the attacker from losing HP to Life Orb or recovering HP from Shell Bell. | [レッドカード](https://wiki.pokemonwiki.com/wiki/レッドカード) 722170, [かいがらのすず](https://wiki.pokemonwiki.com/wiki/かいがらのすず) 688843 |
| [Eject Pack after an Attack boost](regressions.md#eject-pack-after-an-attack-boost) | 4 | Supports | The trigger is a decrease in a stat stage. The final stage can be zero or positive. | [だっしゅつパック](https://wiki.pokemonwiki.com/wiki/だっしゅつパック) 608661 |
| [Infiltrator against Mist](regressions.md#infiltrator-against-mist) | 9 | Supports | Infiltrator bypasses Mist on the other side. The effect on the side of the user stays active. | [すりぬけ](https://wiki.pokemonwiki.com/wiki/すりぬけ) 718811 |
| [Solar Beam in adverse weather](regressions.md#solar-beam-in-adverse-weather) | 12 | Supports | From generation V, rain, sand, and hail divide the power of Solar Beam by two. Apply the change before the damage calculation. | [ソーラービーム](https://wiki.pokemonwiki.com/wiki/ソーラービーム) 709626 |
| [Freeze in sunlight](regressions.md#freeze-in-sunlight) | 14 | Supports | Sunlight prevents a new freeze. It does not cure an existing freeze. The hit cannot replace an existing status with a freeze. | [にほんばれ (天気)](https://wiki.pokemonwiki.com/wiki/にほんばれ_%28天気%29) 721918, [こおり (状態異常)](https://wiki.pokemonwiki.com/wiki/こおり_%28状態異常%29) 696679 |
| [Survival after confusion damage](regressions.md#survival-after-confusion-damage) | 8 | Partial | Sturdy, Focus Sash, and Focus Band can prevent a knockout from confusion. The random byte values for Focus Band come from Polished Crystal. | [こんらん](https://wiki.pokemonwiki.com/wiki/こんらん) 736215, [がんじょう](https://wiki.pokemonwiki.com/wiki/がんじょう) 718817, [きあいのタスキ](https://wiki.pokemonwiki.com/wiki/きあいのタスキ) 692832, [きあいのハチマキ](https://wiki.pokemonwiki.com/wiki/きあいのハチマキ) 736367 |
| [Recharge after a late hit](regressions.md#recharge-after-a-late-hit) | 12 | Supports | A flinch can prevent an action on the same turn. It cannot cancel the recharge after a successful Hyper Beam or Giga Impact. | [はかいこうせん](https://wiki.pokemonwiki.com/wiki/はかいこうせん) 731360, [ギガインパクト](https://wiki.pokemonwiki.com/wiki/ギガインパクト) 737056, [ひるみ](https://wiki.pokemonwiki.com/wiki/ひるみ) 664074 |
| [Flinches with Covert Cloak](regressions.md#flinches-with-covert-cloak) | 10 | Supports | Covert Cloak prevents flinches from Stench, King’s Rock, and Razor Fang. Check the item at the time of the hit. | [おんみつマント](https://wiki.pokemonwiki.com/wiki/おんみつマント) 681167, [ひるみ](https://wiki.pokemonwiki.com/wiki/ひるみ) 664074 |
| [Flinches after a substitute breaks](regressions.md#flinches-after-a-substitute-breaks) | 6 | Supports | The substitute takes the hit. A flinch from that hit cannot affect the member behind the substitute. | [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597, [ひるみ](https://wiki.pokemonwiki.com/wiki/ひるみ) 664074 |
| [Protection against Poison Touch](regressions.md#protection-against-poison-touch) | 4 | Supports | Shield Dust and Covert Cloak both prevent poison from Poison Touch. | [りんぷん](https://wiki.pokemonwiki.com/wiki/りんぷん) 687922, [おんみつマント](https://wiki.pokemonwiki.com/wiki/おんみつマント) 681167 |
| [Synchronize with a held orb](regressions.md#synchronize-with-a-held-orb) | 4 | Supports | The holder causes its own status with Flame Orb or Toxic Orb. Neither item activates Synchronize. | [シンクロ](https://wiki.pokemonwiki.com/wiki/シンクロ) 718809 |
| [Synchronize through a substitute](regressions.md#synchronize-through-a-substitute) | 8 | Supports | Synchronize can give the attacker a status through a substitute. From generation V, the return of bad poison also causes bad poison. | [シンクロ](https://wiki.pokemonwiki.com/wiki/シンクロ) 718809 |
| [Magic Guard against Liquid Ooze](regressions.md#magic-guard-against-liquid-ooze) | 14 | Supports | Magic Guard prevents damage from Liquid Ooze. It does not give the user HP. | [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Crash damage with Magic Guard](regressions.md#crash-damage-with-magic-guard) | 6 | Supports | Magic Guard prevents crash damage if Hi Jump Kick fails. | [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Reckless with Flare Blitz](regressions.md#reckless-with-flare-blitz) | 2 | Supports | Reckless changes the power of Flare Blitz from 120 to 144. Apply the increase before the damage calculation. | [すてみ](https://wiki.pokemonwiki.com/wiki/すてみ) 678473 |
| [Belly Drum with Contrary](regressions.md#belly-drum-with-contrary) | 4 | Supports | Belly Drum with Contrary fails at +6. At −6 it still costs HP. The check for failure occurs before the change of direction. | [はらだいこ](https://wiki.pokemonwiki.com/wiki/はらだいこ) 686028, [あまのじゃく](https://wiki.pokemonwiki.com/wiki/あまのじゃく) 697426 |
| [Damp on the user of Explosion](regressions.md#damp-on-the-user-of-explosion) | 4 | Supports | Damp prevents Explosion from any member, including the member with Damp. | [しめりけ](https://wiki.pokemonwiki.com/wiki/しめりけ) 687051 |
| [Magic Guard against Aftermath](regressions.md#magic-guard-against-aftermath) | 2 | Supports | Magic Guard prevents damage from Aftermath. | [マジックガード](https://wiki.pokemonwiki.com/wiki/マジックガード) 680122 |
| [Ghost Curse against a substitute](regressions.md#ghost-curse-against-a-substitute) | 2 | Generation | A substitute stops Ghost Curse through generation IV. From generation V it cannot stop the curse. The game matches the earlier rule. The tests use the later rule. | [のろい](https://wiki.pokemonwiki.com/wiki/のろい) 685994 |
| [Cud Chew with Leppa Berry](regressions.md#cud-chew-with-leppa-berry) | 6 | Supports | Cud Chew repeats the Berry at the end of the next turn. Leppa Berry restores PP to the first eligible move slot. | [はんすう](https://wiki.pokemonwiki.com/wiki/はんすう) 679018 |
| [Enigma Berry at zero HP](regressions.md#enigma-berry-at-zero-hp) | 6 | Supports | A knockout prevents the use of Enigma Berry. The Berry can restore HP only if the holder survives the hit. | [ナゾのみ](https://wiki.pokemonwiki.com/wiki/ナゾのみ) 736978 |
| [Defense Berries behind a substitute](regressions.md#defense-berries-behind-a-substitute) | 8 | Supports | A hit on a substitute cannot activate Kee Berry or Maranga Berry, even if that hit breaks the substitute. | [アッキのみ](https://wiki.pokemonwiki.com/wiki/アッキのみ) 652876, [タラプのみ](https://wiki.pokemonwiki.com/wiki/タラプのみ) 651383, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [Defense Berries at a stat limit](#berry-correction) | 8 | Correction | The eight original checks required consumption at +6 without Contrary or −6 with Contrary. Both articles and the Contrary exception require the holder to keep the Berry. The simulator differs. | [アッキのみ](https://wiki.pokemonwiki.com/wiki/アッキのみ) 652876, [タラプのみ](https://wiki.pokemonwiki.com/wiki/タラプのみ) 651383, [あまのじゃく](https://wiki.pokemonwiki.com/wiki/あまのじゃく) 697426 |
| [Bug Bite against a substitute](regressions.md#bug-bite-against-a-substitute) | 4 | Supports | Bug Bite cannot take a Berry when the substitute receives the hit. | [むしくい](https://wiki.pokemonwiki.com/wiki/むしくい) 734945 |
| [Pickup after the turn of use](regressions.md#pickup-after-the-turn-of-use) | 4 | Supports | Pickup checks for an item that another member used on the same turn. An item from a previous turn is not eligible. | [ものひろい](https://wiki.pokemonwiki.com/wiki/ものひろい) 696195 |
| [Explosion after Unnerve ends](regressions.md#explosion-after-unnerve-ends) | 14 | Supports | Explosion ends Unnerve after the damage calculation and before the target loses HP. An eligible Berry can activate then. The target must still receive the hit. | [だいばくはつ](https://wiki.pokemonwiki.com/wiki/だいばくはつ) 689547, [きんちょうかん](https://wiki.pokemonwiki.com/wiki/きんちょうかん) 694316 |
| [Unburden after item loss](regressions.md#unburden-after-item-loss) | 14 | Supports | Unburden doubles Speed after loss of the item. Knock Off, Thief, Trick, and Pickpocket can each cause the loss. | [かるわざ](https://wiki.pokemonwiki.com/wiki/かるわざ) 690650 |
| [Unburden after item receipt](regressions.md#unburden-after-item-receipt) | 6 | Supports | A new held item ends the Speed increase. Later loss of that item can activate Unburden again. | [かるわざ](https://wiki.pokemonwiki.com/wiki/かるわざ) 690650 |
| [Item loss through a substitute](regressions.md#item-loss-through-a-substitute) | 8 | Supports | A substitute prevents the theft or removal of the item. Pickpocket cannot activate when the substitute takes the hit. | [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597, [どろぼう](https://wiki.pokemonwiki.com/wiki/どろぼう) 739286 |
| [Armor Suit on ordinary Mewtwo](regressions.md#armor-suit-on-ordinary-mewtwo) | 10 | Game | Polished Crystal defines Armor Suit and its form restriction. The standard Mewtwo article cannot determine which form can receive that item. | [ミュウツー](https://wiki.pokemonwiki.com/wiki/ミュウツー) 717237 |
| [Berry use after Trick](regressions.md#berry-use-after-trick) | 16 | Partial | The Sitrus Berry article specifies immediate use after receipt at half HP or less. The other checks extend the timing to Oran, Chesto, and Rawst Berries. | [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) 736862, [トリック](https://wiki.pokemonwiki.com/wiki/トリック) 739283, [ターン](https://wiki.pokemonwiki.com/wiki/ターン) 698558 |
| [Berry use during Thief](regressions.md#berry-use-during-thief) | 6 | Supports | Thief acts before the usual check for an HP Berry. From generation V, the new holder uses an eligible Berry immediately. | [どろぼう](https://wiki.pokemonwiki.com/wiki/どろぼう) 739286, [ターン](https://wiki.pokemonwiki.com/wiki/ターン) 698558, [オボンのみ](https://wiki.pokemonwiki.com/wiki/オボンのみ) 736862 |
| [Honey Gather at the level limits](regressions.md#honey-gather-at-the-level-limits) | 11 | Supports | The first ten levels give 5%. Each group of ten adds five percentage points. Levels 91 through 100 give 50%. | [みつあつめ](https://wiki.pokemonwiki.com/wiki/みつあつめ) 694013 |
| [Counter and Mirror Coat](regressions.md#counter-and-mirror-coat) | 16 | Supports | From generation II, neither move returns damage to a substitute. A hit through the substitute can damage the user directly. | [カウンター](https://wiki.pokemonwiki.com/wiki/カウンター) 734937, [ミラーコート](https://wiki.pokemonwiki.com/wiki/ミラーコート) 710141, [みがわり (状態変化)](https://wiki.pokemonwiki.com/wiki/みがわり_%28状態変化%29) 708597 |
| [Leech Seed](regressions.md#leech-seed) | 28 | Supports | Use the actual HP loss, including the last HP. Apply the current recipient’s Big Root. Liquid Ooze reverses recovery. Magic Guard prevents the resulting damage. | [やどりぎのタネ (状態変化)](https://wiki.pokemonwiki.com/wiki/やどりぎのタネ_%28状態変化%29) 644541, [ヘドロえき](https://wiki.pokemonwiki.com/wiki/ヘドロえき) 680102, [おおきなねっこ](https://wiki.pokemonwiki.com/wiki/おおきなねっこ) 688890 |
| [Held items after evolution](regressions.md#held-items-after-evolution) | 24 | Game | The wiki confirms that evolution uses the required held item. Polished Crystal defines the evolution methods, the timing, and the item records during and after a battle. | [進化](https://wiki.pokemonwiki.com/wiki/進化) 736226, [りゅうのウロコ](https://wiki.pokemonwiki.com/wiki/りゅうのウロコ) 719068, [おうじゃのしるし](https://wiki.pokemonwiki.com/wiki/おうじゃのしるし) 675606 |

## Berry correction

The eight original tests used the result from [@pkmn/sim 0.11.3](https://www.npmjs.com/package/@pkmn/sim/v/0.11.3).
The simulator consumed the Berry at a stat limit in generations VI through IX.
The specific [Contrary rule](https://wiki.pokemonwiki.com/wiki/あまのじゃく) gives a different result.
The game kept the item in the eight original checks.
The [corrected tests](../tests/battles/berries/defense.rs) check that the holder keeps the Berry.

Both sides use the same initial stages.
Kee Berry affects Defense. Maranga Berry affects Special Defense.
A physical hit tests Kee Berry. A special hit tests Maranga Berry.

| Ability | Initial stage | Expected stage | Expected item | Result on 8d20fd09 |
| --- | ---: | ---: | --- | --- |
| Solid Rock | −6 | −5 | None | Pass |
| Solid Rock | +5 | +6 | None | Pass |
| Solid Rock | +6 | +6 | Same Berry | Pass |
| Contrary | −6 | −6 | Same Berry | Pass |
| Contrary | −5 | −6 | None | Pass |
| Contrary | 0 | −1 | None | Pass |
| Contrary | +5 | +4 | None | Pass |
| Contrary | +6 | +6 | Same Berry | [Fail](regressions.md#contrary-at-the-upper-defense-limit). The stage becomes +5. The holder loses the Berry. |

The last row adds four new checks.
The original 598 checks do not include these four checks.

## Limits of the comparison

The Japanese wiki gives rules for specific generations.
The [Polished Crystal change log](https://github.com/Rangi42/polishedcrystal/blob/8d20fd096ae09a194410e4d2201492b62acdd194/CHANGELOG.md) can specify a different rule.
The audit uses the rule for the selected generation only when that rule applies to the game.

For [Leech Seed](regressions.md#leech-seed), the wiki supports recovery equal to the HP loss.
[Game commit f0dc1d1a](https://github.com/Rangi42/polishedcrystal/commit/f0dc1d1a686e40bc4a8c5bfd1b8c3721949c73f0) specifies half the damage in Polished Crystal.
The 28 comparisons include this difference, the low HP limit and the effect of Magic Guard.

The [turn article](https://wiki.pokemonwiki.com/wiki/ターン) lists Synchronize in the sequence of move effects.
The [ability article](https://wiki.pokemonwiki.com/wiki/シンクロ) specifies the causes that can activate it.
A check of the final status alone cannot show when Synchronize started.
Use the messages, the status before a second action, and the order of Berry use to check timing.
