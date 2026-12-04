# Olimar

*For the people who played Project M, you’ll know where the first change comes from. The rest are some… questionable? moveset updates for the funny little space man.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 79 > 75
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.093 > 0.08
* **Initial Dash Speed:** 1.606 > 1.47
* **Run Speed:** 1.617 > 1.52
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.09592 > 0.0872

## System

### Pikmin

* <ovhl>Olimar’s antenna light will change colors depending on what Pikmin he has “on deck”. The light turns dim when no Pikmin are currently available.</ovhl>
* The new Pikmin attacks (Guard Cancel Attack and Dash Attack) scale their damage by the Pikmin's color: Red x1.4 (flame), Yellow x1 (electric, hitbox 1.5x larger), Blue x1, White x0.8, Purple x1.6.

### Guard Cancel Attack

* Uses the animation of Forward Smash.
* Olimar launches his currently "equipped" Pikmin on frame 10. Olimar himself has no hitbox, so the attack does nothing if no Pikmin is available.
* The Pikmin is intangible until its hitbox ends.
* Purple Pikmin travel a shorter distance.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames                    | Hitbox | Damage                           | Angle | BKB | FKB | KBG |
|:-------------------------------- |:------ |:-------------------------------- |:----- |:--- |:--- |:--- |
| 19 frames (launched on frame 10) | Pikmin | 8 x the Pikmin's damage modifier | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 3      | 361   | 30  | 0   | 25  |
| Vanilla | 4             | Outer (vs. fighters) | 3      | 180   | 30  | 0   | 25  |
| Vanilla | 4             | Outer (vs. others)   | 3      | 361   | 30  | 0   | 25  |
| Vanilla | 5             | Outer (vs. fighters) | 4      | 180   | 25  | 0   | 15  |
| Vanilla | 5             | Outer (vs. others)   | 4      | 361   | 25  | 0   | 15  |
| WuBor   | 4-5           | Inner                | 3      | 361   | 0   | 40  | 80  |
| WuBor   | 4             | Outer                | 3      | 80    | 0   | 30  | 80  |
| WuBor   | 5             | Outer                | 4      | 80    | 0   | 35  | 80  |

</datatable>

* <buff>**Cancel Frame:** 20 > 15</buff>

### Dash Attack

* <buff>Now hits 3 times before the launcher instead of once.</buff>
* <ovhl>Olimar's currently "equipped" Pikmin now joins him in the cartwheel. The Pikmin's hitbox data is virtually identical to Olimar's, save for hitbox size and positioning. The multihits also only deal 0.5 damage x the pikmin's damage modifier.</ovhl>
* <ovhl>When a Pikmin joins Olimar, Olimar no longer has a launcher attached to him. The Pikmin is now responsible for launching the opponent.</ovhl>
* <ovhl>When a Pikmin doesn't join Olimar, Olimar keeps his launcher hitbox.</ovhl>

<datatable>

|         | Active Frames | Hitbox                                 | Damage                               | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------------------- |:------------------------------------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-10          | Early                                  | 7                                    | 68    | 30  | 0   | 50  |
| Vanilla | 11-14         | Late                                   | 4                                    | 75    | 90  | 0   | 50  |
| WuBor   | 6-11          | Olimar, multihits (3 hits)             | 1.5                                  | 365   | 0   | 50  | 25  |
| WuBor   | 12-13         | Olimar, final multihit (with a Pikmin) | 1.5                                  | 365   | 0   | 35  | 25  |
| WuBor   | 12-13         | Olimar, launcher (without a Pikmin)    | 4                                    | 60    | 40  | 0   | 80  |
| WuBor   | 6-11          | Pikmin, multihits (3 hits)             | 0.5 x the Pikmin's damage modifier   | 365   | 0   | 25  | 25  |
| WuBor   | 12-13         | Pikmin, launcher                       | 4 x the Pikmin's damage modifier     | 60    | 60  | 0   | 100 |

</datatable>

Each multihit lasts 2 frames.

* **Cancel Frame:** 38 (unchanged)

### Forward Tilt

* <buff>Hitbox slightly enlarged to match Olimar’s fist.</buff>
* <buff>The wind-up can be looped if the Attack button is held.</buff>
* <buff>F.Tilt’s power increases the more you charge, capping at 7 arm rotations.</buff>
* <buff>Holding Shield will cancel F.Tilt and store the move’s power for the next time you use it.</buff>
* Each loop adds 1.5 damage and 2 shield damage (starting from -2) and increases shieldstun (x0.8, +0.1 per loop), up to 6 loops.
* The move is now split into a wind-up, the optional loops and the punch. The punch's active frames and cancel frame below are counted from the start of the punch.

<datatable>

|         | Active Frames  | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-17          | -         | 11     | 361   | 35  | 0   | 97  |
| WuBor   | 4-6 (of punch) | No loops  | 8      | 361   | 35  | 0   | 80  |
| WuBor   | 4-6 (of punch) | 6 loops   | 17     | 361   | 35  | 0   | 80  |

</datatable>

* **Cancel Frame:** 36 > 28 (of the punch)

### Up Tilt

* <buff>Olimar is now considered airborne during the attack and can drift left or right.</buff>
* <buff>Olimar is actionable before he touches the ground again.</buff>
* Olimar can drift once the final hit ends (frame 20).
* Has a new first hit on frame 6, and the final hit now also hits grounded opponents.

<datatable>

|         | Active Frames      | Hitbox                           | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------------ |:-------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6, 8, 10, 12, 14   | Multihits (sides)                | 0.6    | 120   | 0   | 50  | 100 |
| Vanilla | 6, 8, 10, 12, 14   | Multihits (head)                 | 0.6    | 92    | 0   | 20  | 100 |
| Vanilla | 16                 | Final (airborne opponents only)  | 4      | 90    | 50  | 0   | 120 |
| WuBor   | 6                  | First hit                        | 1      | 120   | 0   | 50  | 100 |
| WuBor   | 9, 11, 13, 15, 17  | Multihits (sides)                | 0.6    | 120   | 0   | 50  | 100 |
| WuBor   | 9, 11, 13, 15, 17  | Multihits (head)                 | 0.6    | 92    | 0   | 20  | 100 |
| WuBor   | 19                 | Final                            | 2      | 70    | 40  | 0   | 160 |

</datatable>

* **Cancel Frame:** 39 > 37

### Down Tilt

* <buff>Now sends opponents behind him.</buff>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-12          | 6      | 80    | 30  | 0   | 115 |
| WuBor   | 6-12          | 6      | 65    | 30  | 0   | 115 |

</datatable>

* <buff>**Cancel Frame:** 30 > 25</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab, Dash Grab and Pivot Grab

* Olimar's grabs all use the same Pikmin grab boxes. The Pikmin's ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* White Pikmin now use the same grab box as the other Pikmin (size 3.5 > 3).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1             | 1      | 361   | 30  | 0   | 100 |
| WuBor   | 5             | 1.8    | 361   | 30  | 0   | 100 |

</datatable>

* **Cancel Frame:** 7 > 11

## Taunts

* <funny>da pickies now join Olimar in da widdle taunt d'aaaaaaw</funny>
* <funny>da pickies awe a widdle siwwy and wiww somedimes do da wong taunt but it's ok dey're trying deyr best</funny>
