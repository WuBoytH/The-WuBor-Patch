# Mr. Game & Watch

*The funny flat man’s funny out of shield option was maybe a little too funny.*

## Stats

* **Air Dash Tier:** Bad
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.131 > 0.1
* <buff>**Walk Speed:** 1.18 > 1.29</buff>
* **Initial Dash Speed:** 1.98 > 1.8
* <nerf>**Run Speed:** 1.679 > 1.52</nerf>
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.09053 > 0.0823
* <buff>**Air Speed:** 1.176 > 1.29</buff>
* <nerf>**Air Acceleration (Additional):** 0.03 > 0.01</nerf>
* <buff>**Fall Speed:** 1.24 > 1.29</buff>
* <buff>**Fast Fall Speed:** 1.984 > 2.064</buff>

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-22         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>Multi-jab removed.</ovhl>
* <ovhl>The pull-in hitbox was removed.</ovhl>
* <ovhl>The outer hitbox is smaller (size 4.3 > 3.8), and is moved inwards by 0.5 units.</ovhl>

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 3      | 361   | 25  | 0   | 22  |
| Vanilla | 4-5           | Outer (vs. fighters) | 3      | 180   | 20  | 0   | 15  |
| Vanilla | 4-5           | Outer (vs. others)   | 3      | 361   | 20  | 0   | 15  |
| WuBor   | 6-7           | Inner                | 3      | 66    | 48  | 0   | 12  |
| WuBor   | 6-7           | Outer                | 3      | 66    | 48  | 0   | 12  |

</datatable>

* **Cancel Frame:** 16 > 18

### Dash Attack

* <ovhl>Advances to the third frame of animation on frame 11.</ovhl>
* <ovhl>Sweet spot activity lengthened by 1 frame to reinforce this change.</ovhl>
* <ovhl>Advances to the final frame of animation on frame 21.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-9           | Early  | 10     | 50    | 70  | 0   | 70  |
| Vanilla | 10-19         | Late   | 6.5    | 50    | 70  | 0   | 70  |
| WuBor   | 6-10          | Early  | 10     | 50    | 70  | 0   | 70  |
| WuBor   | 11-20         | Late   | 6.5    | 50    | 70  | 0   | 70  |

</datatable>

* **Cancel Frame:** 38 > 36

### Up Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 20-22         | Hit 2  | 7      | 75    | 50  | 0   | 117 |
| WuBor   | 20-22         | Hit 2  | 7      | 80    | 50  | 0   | 117 |

</datatable>

* **Cancel Frame:** 34 (unchanged)

### Down Tilt

* <buff>Hand hurtbox intangible while active.</buff>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | 9      | 30    | 45  | 0   | 112 |
| WuBor   | 6-24          | 9      | 30    | 45  | 0   | 112 |

</datatable>

* **Cancel Frame:** 43 (unchanged)

## Smash Attacks

### Forward Smash

* <nerf>The middle hitbox is now removed, and the sourspot has been moved slightly closer to the sweet spot.</nerf>
* The sourspot is slightly larger (size 2.6 > 3).
* <nerf>The sourspot now has proper on-hit sound effects.</nerf>
* **Cancel Frame:** 43 (unchanged)

### Up Smash

* <ovhl>Overall, this move has 7 frames less startup and 12 frames more endlag.</ovhl>
* The charge hold frame is now frame 7 (was 16).
* The invincibility still covers the active frames (21-25 > 14-18).

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 21-25         | 16     | 83    | 40  | 0   | 98  |
| WuBor   | 14-18         | 16     | 83    | 40  | 0   | 98  |

</datatable>

* **Cancel Frame:** 39 > 44

### Down Smash

* <ovhl>Rather than burying grounded opponents, the sweet spot of the attack now spikes them.</ovhl>
* <ovhl>Airborne opponents will be launched away at a low angle, similarly to the inner sourspot.</ovhl>
* The charge hold frame is now frame 9 (was 7).

<datatable>

|         | Active Frames | Hitbox                               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-16         | Inner                                | 13     | 20    | 30  | 0   | 80  |
| Vanilla | 12-16         | Outer (grounded opponents, buries)   | 15     | 80    | 20  | 0   | 55  |
| Vanilla | 12-16         | Outer (airborne opponents)           | 15     | 80    | 60  | 0   | 85  |
| WuBor   | 15-19         | Inner                                | 13     | 20    | 30  | 0   | 80  |
| WuBor   | 15-19         | Outer (grounded opponents)           | 15     | 269   | 60  | 0   | 90  |
| WuBor   | 15-19         | Outer (airborne opponents)           | 15     | 20    | 30  | 0   | 70  |

</datatable>

* **Cancel Frame:** 38 > 41

## Aerials

### Neutral Air

* The multi-hits come out faster. The hitbox values are unchanged.

<datatable>

|         | Hit 1 | Hit 2 | Hit 3 | Final Hit |
|:------- |:----- |:----- |:----- |:--------- |
| Vanilla | 7-10  | 12-15 | 17-20 | 22-23     |
| WuBor   | 7-10  | 11-14 | 15-18 | 19-20     |

</datatable>

* **Cancel Frame:** 43 > 40
* <nerf>**Landing Lag:** 7 > 10</nerf>
* **Autocancel Frame:** 43 > 40

### Forward Air

* <buff>*It’s back.* Imported directly from Smash 4.</buff>
* <buff>Effects strengthened (MK > HP, LK > MK).</buff>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 10-12         | Early  | 12     | 361   | 30  | 0   | 86  |
| 13-25         | Late   | 6      | 361   | 10  | 0   | 80  |

</datatable>

* **Cancel Frame:** 44
* **Landing Lag:** 12

### Back Air

* <nerf>Landing hitbox now matches the final hit.</nerf>
* <nerf>The landing hitbox no longer comes out if he lands after the final hit.</nerf>

<datatable>

|         | Active Frames       | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-21               | Multi-hit (3 hits) | 2      | 367   | 0   | 0   | 100 |
| Vanilla | 22                  | Final hit          | 3      | 361   | 35  | 0   | 185 |
| Vanilla | 1-2 (after landing) | Landing            | 3      | 58    | 95  | 0   | 60  |
| WuBor   | 10-21               | Multi-hit (3 hits) | 2.5    | 367   | 0   | 0   | 100 |
| WuBor   | 22                  | Final hit          | 3      | 58    | 35  | 0   | 185 |
| WuBor   | 1-2 (after landing) | Landing            | 3      | 58    | 35  | 0   | 185 |

</datatable>

* <nerf>**Cancel Frame:** 40 > 46</nerf>
* **Landing Lag:** 18 > 17

### Up Air

Final hit of the projectile:

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3      | 80    | 65  | 0   | 35  |
| WuBor   | 3      | 80    | 65  | 0   | 80  |

</datatable>

* **Cancel Frame:** 43 > 47
* **Landing Lag:** 12 > 19

### Down Air

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 22 > 25

## Specials

### Side Special

<buff>**Judge**</buff>

* <buff>On-hit effects for Judge have been made overall less volatile. This could be considered a buff to the move as a whole.</buff>
* <buff>2: This now deals heavy shield damage as opposed to 3. Deals 28 extra shield damage (3 dealt 25).</buff>
* <ovhl>5: Inflicts one more multi-hit, with the final hitbox delayed by an equivalent amount of frames.</ovhl>
* 1 and 6 are unchanged.

<datatable>

|         | Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-23         | 2                         | 4      | 361   | 10  | 0   | 40  |
| Vanilla | 16-23         | 3                         | 6      | 140   | 45  | 0   | 50  |
| Vanilla | 16-23         | 4                         | 8      | 40    | 50  | 0   | 40  |
| Vanilla | 16-24         | 5, multi-hit (3 hits, inner) | 3   | 75    | 25  | 0   | 70  |
| Vanilla | 16-24         | 5, multi-hit (3 hits, outer) | 3   | 75    | 15  | 0   | 60  |
| Vanilla | 25-27         | 5, final hit              | 3      | 75    | 40  | 0   | 80  |
| Vanilla | 16-23         | 7                         | 14     | 45    | 45  | 0   | 50  |
| Vanilla | 16-23         | 8                         | 13     | 80    | 0   | 60  | 100 |
| Vanilla | 16-23         | 9                         | 32     | 361   | 100 | 0   | 80  |
| WuBor   | 16-23         | 2                         | 4      | 361   | 10  | 0   | 40  |
| WuBor   | 16-23         | 3                         | 6      | 140   | 45  | 0   | 120 |
| WuBor   | 16-23         | 4                         | 8      | 50    | 60  | 0   | 80  |
| WuBor   | 16-27         | 5, multi-hit (4 hits, inner) | 2   | 367   | 25  | 0   | 70  |
| WuBor   | 16-27         | 5, multi-hit (4 hits, outer) | 2   | 367   | 15  | 0   | 60  |
| WuBor   | 28-30         | 5, final hit              | 2      | 75    | 40  | 0   | 90  |
| WuBor   | 16-23         | 7                         | 14     | 45    | 45  | 0   | 70  |
| WuBor   | 16-23         | 8                         | 16     | 80    | 0   | 60  | 100 |
| WuBor   | 16-23         | 9                         | 27     | 361   | 60  | 0   | 60  |

</datatable>

* **Cancel Frame:** 50 (unchanged)

### Up Special

<nerf>**Fire**</nerf>

* <buff>Can now cancel into air dash on the same frame it can cancel into aerials.</buff>
* Can grab the ledge from frame 19 (was 14).

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 13            | 2.6    | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 19
