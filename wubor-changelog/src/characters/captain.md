# Captain Falcon

*To the Captain Falcon player that led to this being part of the landing lag nerfs… sorry :(*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 104 > 100
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.105 > 0.07
* **Initial Dash Speed:** 1.98 > 1.8
* **Run Speed:** 2.552 > 2.25
* **Run Acceleration (Base):** 0.11 > 0.1
* **Run Acceleration (Additional):** 0.066 > 0.06

## System

### Boost Power

* <ovhl>Boost Power is gained when Captain Falcon deals damage, at a rate of 1x damage dealt to other fighters.</ovhl>
* <ovhl>He also \*loses\* Boost Power if he takes damage, at the same rate.</ovhl>
* <ovhl>One "stock" of Boost Power is 50 points, and Captain Falcon can hold up to 2 stocks.</ovhl>
* <ovhl>When Captain Falcon has Boost Power, his dash, run, air speed, fall speed, fast fall speed, and gravity increase by 1.1x. If he has 2 stocks, this multiplier is 1.2x instead.</ovhl>
* <ovhl>Holding Special during the startup of all of his Special Moves "boosts" them and grants them different properties.</ovhl>
* Boosting a Special Move consumes one stock of Boost Power. The Special button must be held on frame 8 of the move.
* All Boost Power is lost when Captain Falcon is KO'd.

### Turn Dash

* <buff>Turn Dash animation adjusted.</buff>

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 57

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner                | 1.5    | 361   | 20  | 0   | 25  |
| Vanilla | 3             | Outer (vs. fighters) | 1.5    | 180   | 20  | 0   | 20  |
| Vanilla | 3             | Outer (vs. others)   | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 3-5           | All                  | 2      | 80    | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 18 (unchanged)
* Jab 2 can now be started from frame 7 instead of frame 4.

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5             | Inner  | 1.5    | 361   | 20  | 0   | 25  |
| Vanilla | 5             | Outer  | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 5-7           | All    | 2      | 80    | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 19 (unchanged)
* Jab 3 can now be started from frame 9 instead of frame 7.
* The window to start Rapid Jab is now frames 9-11 instead of frames 7-9.

Jab 3:

* Now has an electric effect.
* **Cancel Frame:** 33 (unchanged)

Rapid Jab:

* SDI multiplier reduced (0.4 > 0.1).

### Dash Attack

* <ovhl>Distance traveled increases if Captain Falcon has Boost Power.</ovhl>
* The movement speed of the attack is multiplied by 1 + (0.5 × Boost Power / 100), reaching 1.5x at full Boost Power.
* **Cancel Frame:** 35 (unchanged)

## Aerials

### Neutral Air

* <ovhl>The second hit now comes out slower.</ovhl>
* The second hit is now active on frames 18-20 instead of frames 13-15. Its hitbox values, and the first hit, are unchanged.
* <nerf>**Cancel Frame:** 40 > 45</nerf>
* <nerf>**Landing Lag:** 7 > 10</nerf>
* <nerf>**Autocancel Frame:** 32 > 37</nerf>

### Forward Air

* <nerf>Knockback adjusted to not kill \*as\* early as before (but it still will).</nerf>

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14            | Knee (clean)  | 22     | 32    | 30  | 0   | 81  |
| Vanilla | 14            | Body (clean)  | 6      | 361   | 35  | 0   | 80  |
| Vanilla | 15-30         | Late          | 3      | 361   | 35  | 0   | 80  |
| WuBor   | 14            | Knee (clean)  | 18     | 32    | 24  | 0   | 90  |
| WuBor   | 14            | Body (clean)  | 6      | 32    | 24  | 0   | 90  |
| WuBor   | 15-30         | Late          | 3      | 32    | 35  | 0   | 80  |

</datatable>

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 18 > 20</nerf>

### Back Air

* **Cancel Frame:** 36 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* <ovhl>Now sends outwards, with lower knockback growth, better for horizontal combos.</ovhl>

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | Early (foot) | 10     | 66    | 20  | 0   | 96  |
| Vanilla | 7-10          | Early (leg)  | 9      | 66    | 20  | 0   | 96  |
| Vanilla | 11-12         | Late (foot)  | 9      | 30    | 12  | 0   | 80  |
| Vanilla | 11-12         | Late (leg)   | 8      | 30    | 12  | 0   | 80  |
| WuBor   | 7-10          | Early (foot) | 10     | 45    | 20  | 0   | 80  |
| WuBor   | 7-10          | Early (leg)  | 9      | 45    | 20  | 0   | 80  |
| WuBor   | 11-12         | Late (foot)  | 9      | 30    | 12  | 0   | 80  |
| WuBor   | 11-12         | Late (leg)   | 8      | 30    | 12  | 0   | 80  |

</datatable>

* **Cancel Frame:** 32 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Down Air

* **Cancel Frame:** 45 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

## Specials

### Neutral Special

* <ovhl>When boosted, Falcon Punch’s startup is reduced, and Captain Falcon rockets forwards.</ovhl>
* When boosted, the forward-facing punch (ground or air) is active on frames 35-54 instead of frames 53-57.
* The hitbox values are unchanged from vanilla, boosted or not.
* **Cancel Frame:** 104 (unchanged), 101 when boosted

### Side Special

* <nerf>Both versions should no longer trigger counters with the detection hitbox.</nerf>
* <nerf>Both versions’ hitstop multiplier reduced (ground: 1.5 > 1.0, air: 2.0 > 1.5 on the spike and 2.0 > 1.0 otherwise).</nerf>
* <nerf>The ground version's dash now starts later: the detection hitbox is active on frames 12-27 instead of frames 10-25.</nerf>
* <nerf>The ground version's uppercut no longer has armor, and no longer deals extra hitstun.</nerf>
* <ovhl>When boosted, Raptor Boost travels further, deals multiple hits, and has increased kill power.</ovhl>
* When boosted, the dash moves 1.5x as fast and its detection hitbox lasts longer (ground: frames 12-35, air: frames 19-42 instead of 19-35).

Ground version, counted from the start of the uppercut:

<datatable>

|                 | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:--------------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla         | 5-7           | Uppercut                     | 10     | 85    | 82  | 0   | 30  |
| WuBor           | 6-8           | Uppercut                     | 10     | 75    | 82  | 0   | 35  |
| WuBor (Boosted) | 6             | Hit 1                        | 5      | 368   | 0   | 0   | 100 |
| WuBor (Boosted) | 7-8           | Hit 2 (can hit every frame)  | 2      | 368   | 0   | 0   | 100 |
| WuBor (Boosted) | 9-10          | Final hit                    | 9      | 85    | 100 | 0   | 75  |

</datatable>

* **Cancel Frame (dash, if nothing is hit):** 72 > 74, 105 when boosted
* **Cancel Frame (uppercut):** 28 > 30, 31 when boosted

Air version, counted from the start of the punch:

<datatable>

|                 | Active Frames | Hitbox                              | Damage | Angle | BKB | FKB | KBG |
|:--------------- |:------------- |:----------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla         | 5-6           | Fist (airborne opponents)           | 10     | 270   | 60  | 0   | 70  |
| Vanilla         | 5-6           | Fist (grounded opponents) and body  | 10     | 60    | 60  | 0   | 80  |
| WuBor           | 5-6           | Fist (airborne opponents)           | 10     | 270   | 60  | 0   | 70  |
| WuBor           | 5-6           | Fist (grounded opponents) and body  | 10     | 45    | 60  | 0   | 80  |
| WuBor (Boosted) | 5             | Hit 1                               | 5      | 367   | 0   | 0   | 100 |
| WuBor (Boosted) | 6-7           | Hit 2 (can hit every frame)         | 2      | 367   | 0   | 0   | 100 |
| WuBor (Boosted) | 8             | Final hit                           | 9      | 270   | 60  | 0   | 70  |

</datatable>

* **Cancel Frame (punch):** 45 (unchanged), 47 when boosted

### Up Special

* <ovhl>When boosted, Falcon Dive now has hitboxes while rising, dealing multiple hits before ending with the command grab.</ovhl>
* When boosted, the command grab is active on frames 31-35 instead of frames 14-30, and its grab boxes are larger (size 5 / 5.5 > 8).
* When boosted, Falcon Dive's movement speed is multiplied by 1.1x.

Boosted version only:

<datatable>

| Active Frames | Hitbox                                 | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------------------------------- |:------ |:----- |:--- |:--- |:--- |
| 14            | Launcher, inner (airborne opponents)   | 5      | 60    | 0   | 160 | 100 |
| 14            | Launcher, middle                       | 5      | 86    | 0   | 150 | 100 |
| 14            | Launcher, outer                        | 5      | 100   | 0   | 150 | 100 |
| 15-30         | Multi-hit                              | 0.6    | 367   | 0   | 85  | 100 |

</datatable>

The multi-hit hitbox can hit again every 2 frames.

* <buff>**Landing Lag:** 24 > 20</buff>

### Down Special

* <ovhl>When boosted, Falcon Kick launches the opponent upwards, and Captain Falcon bounces off of them, allowing for a follow-up attack.</ovhl>
* <nerf>The unboosted Falcon Kick comes out 2 frames later, on the ground and in the air.</nerf>
* When boosted, Falcon Kick comes out 1 frame faster than in vanilla.
* The boosted bounce happens on hit or on shield, and Captain Falcon can act out of it from frame 10.

Ground version:

<datatable>

|                 | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:--------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla         | 13-16         | Early  | 15     | 52    | 60  | 0   | 88  |
| Vanilla         | 17-23         | Mid    | 11     | 52    | 90  | 0   | 60  |
| Vanilla         | 24-33         | Late   | 7      | 46    | 80  | 0   | 65  |
| WuBor           | 15-18         | Early  | 15     | 52    | 60  | 0   | 88  |
| WuBor           | 19-25         | Mid    | 11     | 52    | 90  | 0   | 60  |
| WuBor           | 26-35         | Late   | 7      | 46    | 80  | 0   | 65  |
| WuBor (Boosted) | 12-15         | Early  | 15     | 95    | 30  | 60  | 100 |
| WuBor (Boosted) | 16-22         | Mid    | 11     | 95    | 30  | 60  | 100 |
| WuBor (Boosted) | 23-32         | Late   | 7      | 95    | 30  | 60  | 100 |

</datatable>

Air version:

<datatable>

|                 | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:--------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla         | 14-18         | Early  | 15     | 361   | 80  | 0   | 57  |
| Vanilla         | 19-24         | Mid    | 12     | 361   | 80  | 0   | 46  |
| Vanilla         | 25-32         | Late   | 9      | 361   | 80  | 0   | 46  |
| WuBor           | 16-20         | Early  | 15     | 361   | 80  | 0   | 57  |
| WuBor           | 21-26         | Mid    | 12     | 361   | 80  | 0   | 46  |
| WuBor           | 27-34         | Late   | 9      | 361   | 80  | 0   | 46  |
| WuBor (Boosted) | 13-17         | Early  | 15     | 95    | 30  | 60  | 100 |
| WuBor (Boosted) | 18-23         | Mid    | 12     | 95    | 30  | 60  | 100 |
| WuBor (Boosted) | 24-31         | Late   | 9      | 95    | 30  | 60  | 100 |

</datatable>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
