# Lucas

*The WebbJP Experience™. This round of changes to Lucas’ aerials and air movement might make him pretty scary… or not. You be the judge.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 94 > 90
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.116 > 0.07
* **Initial Dash Speed:** 1.815 > 1.65
* **Run Speed:** 1.65 > 1.55
* **Run Acceleration (Base):** 0.022 > 0.02
* **Run Acceleration (Additional):** 0.088 > 0.08
* <buff>**Fall Speed:** 1.37 > 1.48</buff>
* <buff>**Fast Fall Speed:** 2.192 > 2.368</buff>
* <buff>**Full Hop Height:** 29.41 > 31.41</buff>
* <buff>**Double Jump:** Rises slightly faster.</buff>

## System

### Guard Cancel Attack

* Uses the animation of Jab 3.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-11          | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 55

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner                 | 2.5    | 361   | 35  | 0   | 35  |
| Vanilla | 2             | Middle (vs. fighters) | 2.5    | 180   | 20  | 0   | 28  |
| Vanilla | 2             | Middle (vs. others)   | 2.5    | 361   | 20  | 0   | 28  |
| Vanilla | 2             | Outer (vs. fighters)  | 2.5    | 180   | 20  | 0   | 20  |
| Vanilla | 2             | Outer (vs. others)    | 2.5    | 361   | 20  | 0   | 20  |
| WuBor   | 2             | Inner                 | 2      | 60    | 0   | 30  | 100 |
| WuBor   | 2             | Middle                | 2      | 80    | 0   | 30  | 100 |
| WuBor   | 2             | Outer                 | 2      | 90    | 0   | 30  | 100 |

</datatable>

* The earliest frame Jab 2 can come out on is later (frame 4 > 8).
* Jab 1 can no longer be restarted into itself.
* **Cancel Frame:** 20 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner  | 1.5    | 361   | 25  | 0   | 30  |
| Vanilla | 3             | Middle | 1.5    | 361   | 20  | 0   | 28  |
| Vanilla | 3             | Outer  | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 3             | Inner  | 2      | 60    | 0   | 30  | 100 |
| WuBor   | 3             | Middle | 2      | 70    | 0   | 30  | 100 |
| WuBor   | 3             | Outer  | 2      | 80    | 0   | 30  | 100 |

</datatable>

* No longer adds 2 extra frames of hitstun.
* The earliest frame Jab 3 can come out on is later (frame 4 > 8).
* **Cancel Frame:** 20 (unchanged)

Jab 3:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | 3.5    | 361   | 64  | 0   | 80  |
| WuBor   | 6-7           | 3      | 361   | 64  | 0   | 80  |

</datatable>

* **Cancel Frame:** 30 (unchanged)

### Down Tilt

* <ovhl>No longer has the set weight property.</ovhl>
* **Cancel Frame:** 16 (unchanged)

## Smash Attacks

### Up Smash

* <nerf>Has less invincibility and intangibility.</nerf>
  * Full-body invincibility: frames 1-7 > 1-4
  * Head and arm intangibility: frames 15-29 > 13-15
* <buff>The attack comes out on frame 20. Endlag has been cut in half. It’s still punishable.</buff>
  * Launcher hit: frame 28 > 20
  * Main hit: frames 30-54 > 22-46
* The hitbox values are unchanged from vanilla.
* <buff>**Cancel Frame:** 99 > 69</buff>

### Down Smash

* The second and third hits come out later, and the first two hits stay out longer (hits start on frames 20 / 29 / 39 > 20 / 34 / 48; last active frame 41 > 50).
* The hitbox values are unchanged from vanilla.
* <nerf>**Cancel Frame:** 60 > 74</nerf>

## Aerials

### Neutral Air

* <buff>Always launches forward.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-21          | Loop   | 2      | 366   | 20  | 0   | 70  |
| Vanilla | 26            | Final  | 4      | 60    | 40  | 0   | 140 |
| WuBor   | 7-21          | Loop   | 2      | 366   | 20  | 0   | 70  |
| WuBor   | 26            | Final  | 4      | 361   | 55  | 0   | 140 |

</datatable>

* **Cancel Frame:** 45 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>
* <buff>**Autocancel Frame:** 37 > 33</buff>

### Forward Air

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-10          | Sour spot  | 9      | 361   | 10  | 0   | 100 |
| Vanilla | 9-12          | Sweet spot | 12.5   | 42    | 30  | 0   | 103 |
| WuBor   | 9-10          | Sour spot  | 7      | 361   | 10  | 0   | 100 |
| WuBor   | 9-12          | Sweet spot | 10     | 75    | 15  | 0   | 112 |

</datatable>

* <buff>**Cancel Frame:** 42 > 33</buff>
* <nerf>**Landing Lag:** 7 > 9</nerf>
* **Autocancel Frame:** 34 > 33

### Back Air

* <buff>The “supersourspot” has the same damage and knockback as the sour spot.</buff>
* <ovhl>The first two frames of the spike hitbox is now a stronger, outer launching hit like in Project Plus.</ovhl>
* Against grounded opponents, the first two frames keep the spike angle but use the stronger knockback.

<datatable>

|         | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-22         | Sour spot                    | 9      | 361   | 30  | 0   | 80  |
| Vanilla | 15-19         | Spike (airborne opponents)   | 12     | 280   | 30  | 0   | 90  |
| Vanilla | 15-18         | Spike (grounded opponents)   | 12     | 280   | 30  | 0   | 90  |
| Vanilla | 19-22         | Late (grounded opponents)    | 12     | 361   | 30  | 0   | 90  |
| Vanilla | 15-22         | Supersourspot                | 7      | 361   | 10  | 0   | 60  |
| WuBor   | 15-22         | Sour spot                    | 9      | 361   | 30  | 0   | 80  |
| WuBor   | 15-16         | Early (airborne opponents)   | 12     | 361   | 40  | 0   | 100 |
| WuBor   | 17-19         | Spike (airborne opponents)   | 12     | 280   | 30  | 0   | 90  |
| WuBor   | 15-16         | Early (grounded opponents)   | 12     | 280   | 40  | 0   | 100 |
| WuBor   | 17-18         | Spike (grounded opponents)   | 12     | 280   | 30  | 0   | 90  |
| WuBor   | 19-22         | Late (grounded opponents)    | 12     | 361   | 30  | 0   | 90  |
| WuBor   | 15-22         | Supersourspot                | 9      | 361   | 30  | 0   | 80  |

</datatable>

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Up Air

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | 11     | 80    | 20  | 0   | 100 |
| WuBor   | 7-10          | 11     | 80    | 12  | 0   | 110 |

</datatable>

* **Cancel Frame:** 32 (unchanged)
* <nerf>**Landing Lag:** 7 > 9</nerf>

### Down Air

* <ovhl>Startup decreased (10 > 6).</ovhl>
* The four hits now start on frames 6 / 13 / 21 / 29 instead of 10 / 18 / 26 / 34.
* The hitbox values are unchanged from vanilla.
* **Cancel Frame:** 57 > 52
* <ovhl>**Landing Lag:** 16 > 20</ovhl>
* **Autocancel Frame:** 47 > 42

### Air Grab (Rope Snake)

* The ledge tether check happens one frame later (frame 7 > 8).
* Tether rewind time: 10 > 18 frames
* The hitbox values are unchanged from vanilla.

## Specials

### Up Special

* After bouncing off a wall during PK Thunder 2, Lucas goes into a normal fall once the bounce animation ends.
* <buff>**Landing Lag:** 30 > 28</buff>

### Down Special

* <ovhl>The attack portion now launches the opponent upwards with fixed knockback.</ovhl>
* The attack now adds 3 extra frames of hitstun.
* The ground and air versions are identical.

<datatable>

|         | Active Frames  | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1 (on release) | 8      | 25    | 40  | 0   | 98  |
| WuBor   | 1 (on release) | 8      | 85    | 60  | 40  | 98  |

</datatable>

* **Cancel Frame:** 10 after release (unchanged)

## Grabs and Throws

### Grab

* Lucas’ Rope Snake already used a single ground-and-air grab box in vanilla, so the grab boxes of Grab, Dash Grab and Pivot Grab are unchanged. See [Grabs](../system/system.md#grabs) in System Changes for the universal change.

### Down Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 11     | 74    | 100 | 0   | 32  |
| WuBor   | 11     | 80    | 80  | 0   | 40  |

</datatable>

* **Cancel Frame:** 58 (unchanged)
