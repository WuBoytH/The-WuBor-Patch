# Yu Narukami

*We’ve replaced Lucina with a brand new move set inspired by Yu Narukami’s appearance in Persona 4 Arena. Lucina’s skins have been fully replaced with Yu in the WuBoy Ultimate Modpack, so it was only fitting that this became our premiere challenge for The WuBor Patch.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 81
* **Jump Squat:** 4 frames
* **Ground Friction:** 0.08
* **Initial Dash Speed:** 1.7
* **Run Speed:** 1.6
* **Run Acceleration (Base):** 0.04
* **Run Acceleration (Additional):** 0.082
* **Walk Speed:** 1.1
* **Air Speed:** 1.142
* **Air Acceleration (Base):** 0.045
* **Air Acceleration (Additional):** 0
* **Air Friction:** 0.006
* **Gravity:** 0.1
* **Fall Speed:** 1.68
* **Fast Fall Speed:** 2.688
* **Short Hop Height:** 14
* **Full Hop Height:** 28
* **Air Jump Height:** 28

## System

### The SP Gauge

* Yu also has an SP Gauge, lifted from Persona 4 Arena.
* Hitting the opponent will build your SP Gauge, which is indicated by a glowing effect around Yu’s hands once he has at least 25 SP.
* When it becomes possible, we will add a visible meter above Yu’s battle UI instead.
* The SP Gauge can store up to 100 SP, which is then spent on EX moves and One More!.
* A star will appear above Yu’s head for every 25 SP he’s gained.
* Using both One More! and EX Moves will decrease the meter by 25 SP, while Supers decrease the meter by 50 SP.
* Yu gains SP equal to 75% of the damage he deals. Hitting a shield gives a tenth of that.
* The gauge is emptied when Yu loses a stock.

### Awakening

* Yu also has a passive perk from Persona 4 Arena Ultimax called **Awakening.**
* At 100% or more, Yu takes x0.8 damage, and his meter cap increases from 100 to 150.
* Yu also instantly gains 50 SP.
* Yu can only activate Awakening if he is safely on the ground.
* We’ve also lowered his weight value from Lucina’s (90 > 81) to make up for any accidental knockback reduction.
* This change makes Yu more vulnerable to early KOs, but more resilient at higher percent, compared to Lucina.

### One More! Cancel

* Yu’s Down Special is a primary mechanic from Persona 4 Arena Ultimax, the **One More!** Cancel.
* Unlike other characters’ specials, Yu can One More! Cancel out of any of his attacks that hit or are blocked, as well as out of a throw once the opponent is released, and will cancel its animation, at the cost of 25 SP.
* The exact effects of One More! Cancels are detailed in the Specials section.

### EX Moves

* Inputting a command input will cause Yu to perform an EX Move.
* EX Moves have different properties compared to their normal counterparts.
* Moves that can be EX’d will have a <funny>**(EX)**</funny> next to their name.
* Command inputs only read the Special button.
* If Yu does not have enough SP, the command input performs the normal version instead.
* While performing an EX move, **you are unable to gain SP until the move ends.**
* You will also have a 0.1x multiplier on SP gain for 180 frames (3 seconds). The same penalty applies after a One More! Cancel or a Super.

### Cancel System

* <buff>**Jabs**</buff> cancel into <orng>**Tilts**</orng> and <wip>**Specials**</wip>.
* <orng>**Tilts**</orng> cancel into <wip>**Specials**</wip>.
* <orng>**Aerials**</orng> are all cancelable into <wip>**Specials**</wip>, and into Jump except for <orng>**Down Air**</orng>.
* Dash Attack and <nerf>**Smash Attacks**</nerf> only cancel into One More! and Supers.
* Heroic Bravery’s slash, Raging Lion’s dive and Big Gamble also only cancel into One More! and Supers.
* All of these cancels work on hit or block, except for Jump cancels, which only work on hit.

### Moveset

* Moves will be listed as such: <ovhl>**Jab 1 (5A)**</ovhl>
* Meaning that Yu’s Jab 1 is based off of his 5A attack in Persona 4 Arena Ultimax.
* If there isn’t a move referenced, the animation is unchanged.

### Shadow Yu

* Shadow Yu is currently disabled: the costume check in the code is switched off, so costumes 7 and 8 play as normal Yu.
* If you select costumes 7 or 8, you instead play as Shadow Yu!
* Shadow Yu has all of the same moves as normal Yu, but has a few key differences.
* Shadow Yu always has a 0.8x modifier on his damage output, but he also has a 0.92x damage reduction multiplier.
* This is to replicate Shadow characters in Persona 4 Arena Ultimax, who deal less damage but have more HP.
* Shadow Yu also gains SP faster than normal Yu (100% of the damage dealt instead of 75%).
* In order to better differentiate him from Yu, Shadow Yu also has his own voice and has a blue aura around him at all times.

### Shadow Frenzy

* Shadow Frenzy is currently disabled along with Shadow Yu.
* Shadow Yu does not have **Awakening.** Instead, he has **Shadow Frenzy!**
* You can activate it by pressing Up-Taunt after hitting an opponent while he has at least 25 SP, which will cause him to perform a burst with fixed knockback.
* His hands will start to glow <wip>Purple</wip> and his SP will slowly drain at 1 SP per every 12 frames.
* A full 100 SP meter will completely drain in 1200 frames, or around 20 seconds.
* You will also be **unable to gain SP while it is active.**
* However, during **Shadow Frenzy**, Shadow Yu can perform EX moves at 10 SP instead of 25 SP, and Super moves at 20 SP instead of 50 SP!
* That said, as long as Yu has SP left over while in **Shadow Frenzy**, he can use any action that costs meter.
* Jabs and Tilts are also jump-cancelable, and Specials can cancel into other Specials.
* **Shadow Frenzy** can also be activated outside of a combo by performing an Up Taunt, then pressing Up Taunt again with at least 25 SP.

Burst:

<datatable>

| Active Frames | Version  | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| 9-12          | Grounded | 0      | 80    | 30  | 80  | 60  |
| 9-12          | Aerial   | 0      | 85    | 35  | 80  | 60  |

</datatable>

* **Cancel Frame:** 37

### Training Mode

* In Training Mode, while shielding, pressing Right Taunt will increase your SP Gauge by 25 SP, and pressing Left Taunt will decrease it by 25 SP.

### Guard Cancel Attack

* Uses the animation of Forward Throw.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

* Note: Jabs and Tilts are Special and Super Cancellable. Any other cancels will be noted in each move’s description.

### Jab 1

<ovhl>**Jab 1 (5A)**</ovhl>

* Cancellable into Tilts.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 4-5           | 2      | 361   | 20  | 0   | 16  |

</datatable>

* **Cancel Frame:** 17

### Jab 2

<ovhl>**Jab 2 (5AA)**</ovhl>

* Cancellable into Tilts.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 6-8           | 4      | 361   | 35  | 0   | 40  |

</datatable>

* **Cancel Frame:** 23

### Dash Attack

<ovhl>**Dash Attack**</ovhl>

* Animation borrowed from Cloud’s Down Tilt.
* The multihits deal 1 damage three times and link into the final hit.
* Yu’s left leg is intangible on frames 7-17.
* Only cancels into One More! and Supers.
* Note: If Yu has enough SP for an EX move, he can spend SP to cancel into EX Big Gamble by pressing Up Special during the Dash Attack. Final Hit 1 will be replaced by Final Hit 2 instead, and Yu goes into EX Big Gamble on frame 18.

<datatable>

| Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| 7-8           | Multihit (body)       | 1      | 0     | 60  | 10  | 40  |
| 7-15          | Multihit (leg)        | 1      | 0     | 40  | 10  | 40  |
| 16-17         | Final Hit 1           | 6      | 361   | 60  | 0   | 70  |
| 16-17         | Final Hit 2 (into EX Big Gamble) | 4 | 0 | 40  | 10  | 40  |

</datatable>

* **Cancel Frame:** 35

### Forward Tilt

<ovhl>**Forward Tilt (5B)**</ovhl>

* Currently uses Lucina’s animation. Will have a new animation down the line.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-11          | 11     | 361   | 42  | 0   | 74  |
| WuBor   | 8-11          | 8      | 361   | 50  | 0   | 85  |

</datatable>

* **Cancel Frame:** 34 > 31

### Up Tilt

<ovhl>**Up Tilt (2B)**</ovhl>

* Hit 1 links into hit 2.
* Both hits are jump-cancellable on hit.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 8-10          | Hit 1  | 1.5    | 100   | 50  | 40  | 60  |
| 11-23         | Hit 2  | 5.5    | 75    | 65  | 0   | 60  |

</datatable>

* **Cancel Frame:** 36

### Down Tilt

<ovhl>**Down Tilt**</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 6      | 71    | 57  | 0   | 44  |

</datatable>

* **Cancel Frame:** 26

## Smash Attacks

* Smash Attacks only cancel into One More! and Supers.

### Forward Smash

<ovhl>**Forward Smash**</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 13-14         | 14     | 361   | 30  | 0   | 85  |

</datatable>

* **Cancel Frame:** 50

### Up Smash

<ovhl>**Up Smash**</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 20-24         | 17     | 79    | 42  | 0   | 76  |

</datatable>

* **Cancel Frame:** 66

### Down Smash

<ovhl>**Down Smash**</ovhl>

* Uses Lucina’s animation with adjusted timing.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Front  | 9.5    | 361   | 55  | 0   | 88  |
| Vanilla | 21-23         | Back   | 14     | 361   | 45  | 0   | 88  |
| WuBor   | 11-12         | Front  | 12     | 45    | 55  | 0   | 88  |
| WuBor   | 22-24         | Back   | 15.5   | 45    | 45  | 0   | 88  |

</datatable>

* **Cancel Frame:** 56 > 51

## Aerials

* Certain aerials can cancel into other aerials, like in P4AU.
* Only one of each aerial can be performed in a string.
* A string resets when Yu becomes normally actionable or until he leaves the “ATTACK\_AIR” status.
* **All Aerials EXCEPT for Down Air** can cancel into any other aerial on hit or block, and are also jump-cancellable on hit.

### Neutral Air

<ovhl>**Neutral Air (j.5A)**</ovhl>

* Autocancels before frame 4 and from frame 19.
* Special/Jump Cancellable on hit.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 7-8           | 4.5    | 51    | 40  | 0   | 70  |

</datatable>

* **Cancel Frame:** 23
* **Landing Lag:** 10

### Forward Air

<ovhl>**Forward Air (j.5B)**</ovhl>

* Hit 1 should link into Hit 2.
* Autocancels before frame 6.
* Special Cancellable on both hits, Jump Cancellable only on Hit 2.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 10-12         | Hit 1  | 3      | 367   | 40  | 10  | 50  |
| 13-15         | Hit 2  | 5      | 75    | 90  | 0   | 40  |

</datatable>

* **Cancel Frame:** 39
* **Landing Lag:** 15

### Back Air

<ovhl>**Back Air (j.2B)**</ovhl>

* Hit 1 hits in front of Yu, launches forwards.
* Hit 2 hits behind Yu, launches backwards.
* Autocancels before frame 3.
* Special/Jump Cancellable on both hits.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 11-12         | Hit 1  | 10     | 361   | 55  | 0   | 72  |
| 13-15         | Hit 2  | 12     | 361   | 55  | 0   | 72  |

</datatable>

* **Cancel Frame:** 32
* **Landing Lag:** 15

### Up Air

<ovhl>**Up Air (5AAA)**</ovhl>

* Hitbox follows the sword.
* Autocancels before frame 5 and from frame 35.
* Special/Jump Cancellable on hit.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-16          | 7      | 59    | 40  | 0   | 48  |

</datatable>

* **Cancel Frame:** 38
* **Landing Lag:** 12

### Down Air

<ovhl>**Down Air (j.2A)**</ovhl>

* Stops all momentum on frame 1.
* From frame 16, Yu is sent forwards and starts falling again.
* Autocancels from frame 60.
* Not Jump Cancellable, and cannot be canceled into another aerial.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 16-59         | 10     | 40    | 60  | 0   | 30  |

</datatable>

* **Cancel Frame:** 75
* **Landing Lag:** 10

## Specials

### Neutral Special

<ovhl>**Neutral Special / Heroic Bravery (236A/B)**</ovhl> <funny>**(EX)**</funny>

* Causes Yu to dash forward. Holding Special causes Yu to dash further.
* Releasing the button transitions to a launching slash, which comes out on frame 6 after release.
* The EX Version slash is Frame 7, but paralyzes long enough to combo afterwards.
* Holding Special until the end of the dash causes Yu to perform the slash anyway.
* Using this in the air disables Heroic Bravery and Raging Lion until he touches the ground or grabs a ledge.
* The slash only cancels into One More! and Supers.

Slash (frames counted from the start of the slash):

<datatable>

| Version | Active Frames | Damage | Angle | BKB | FKB | KBG | Cancel Frame |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |:------------ |
| Normal  | 6-8           | 9      | 361   | 95  | 0   | 20  | 49           |
| EX (paralyzes) | 7-10   | 9      | 60    | 30  | 0   | 80  | 51           |

</datatable>

### Side Special

<ovhl>**Side Special / Raging Lion (214A/B)**</ovhl> <funny>**(EX)**</funny>

* Leaps forward and performs a diving attack.
* The dive starts on frame 17, and its hitbox comes out on frame 20. The hitbox stays out until Yu lands.
* The EX version deals more damage and dives faster.
* Holding Special by frame 17 causes Yu to skip the attack, leaving him actionable on frame 23.
* Using this in the air disables Heroic Bravery and Raging Lion until he touches the ground or grabs a ledge.
* The dive only cancels into One More! and Supers.

<datatable>

| Version | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Normal  | 11     | 361   | 45  | 0   | 71  |
| EX      | 16     | 361   | 45  | 0   | 71  |

</datatable>

* On landing from the dive, Yu is actionable on frame 24 of the landing animation.

### Up Special

<ovhl>**Up Special / Big Gamble (BD)**</ovhl> <funny>**(EX)**</funny>

* An Invincible Uppercut, the Dragon Fist, the **DP!!!**
* Normal Version: Upper-Body Invincible on frame 1 on the ground, on frame 3 in the air. Invincibility goes away on frame 10.
* EX Version: Fully Intangible on frame 1 on the ground and in the air. Intangibility goes away on frame 10.
* Both versions deal two hits. The second hit launches out.
* Only cancels into One More!.

Grounded:

<datatable>

| Version | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Normal  | 10-11         | Hit 1  | 3      | 79    | 0   | 100 | 100 |
| Normal  | 12-23         | Hit 2  | 6      | 40    | 70  | 0   | 80  |
| EX      | 8-9           | Hit 1  | 3      | 79    | 0   | 100 | 100 |
| EX      | 10-20         | Hit 2  | 9      | 40    | 75  | 0   | 85  |

</datatable>

Aerial:

<datatable>

| Version | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Normal  | 10-11         | Hit 1  | 3      | 79    | 0   | 100 | 100 |
| Normal  | 12-23         | Hit 2  | 5      | 40    | 70  | 0   | 80  |
| EX      | 8-9           | Hit 1  | 3      | 79    | 0   | 100 | 100 |
| EX      | 10-20         | Hit 2  | 8      | 40    | 75  | 0   | 85  |

</datatable>

### Down Special

<ovhl>**Down Special: One More! Cancel**</ovhl>

* Costs 25 SP to perform.
* Yu strikes a pose, slowing down nearby opponents on Frame 17.
* While in the pose, Yu can move slightly to the left or right to reposition himself.
* Grants full invincibility and Frame 1 slowdown if canceled into while landing a hit or having an attack blocked.
* The invincibility lasts from frame 1 to frame 32.
* The slowdown lasts 19 frames (20 frames for the Frame 1 version).
* Canceling into One More! from an attack also lets Yu use Heroic Bravery and Raging Lion in the air again.
* **Cancel Frame:** 36

## Supers

### Lightning Flash

<ovhl>**Lightning Flash (236236A/B)**</ovhl>

* Performed the same as Buster Wolf.
* Can only be performed on the ground.
* Costs 50 SP to perform.
* Yu dashes across the screen, dragging the opponent with him. He then performs a forward sword thrust, launching the opponent away.
* Can be One More! canceled.

<datatable>

| Hitbox                           | Damage | Angle | BKB | FKB | KBG |
|:-------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Dash (rehits every 2 frames)     | 0.5    | 367   | 0   | 50  | 140 |
| Sword thrust                     | 13     | 45    | 60  | 0   | 60  |

</datatable>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* The grab box now starts further back (Z 4 > 2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Down Throw

* **Cancel Frame:** 43 > 38
