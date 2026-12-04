# Inkling

*Was going to make the run hurtbox taller… didn’t know how. As a result, this. Also, landing lag!*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 94 > 86
* **Jump Squat:** 3 > 4 frames
* **Walk Speed:** 1.134 > 1.208
* **Ground Friction:** 0.102 > 0.11
* **Initial Dash Speed:** 2.118 > 1.8
* **Run Speed:** 1.925 > 1.8
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998
* **Short Hop Height:** 17.54 > 16.8
* **Air Jump Height:** 36.33 > 37
* **Gravity:** 0.087 > 0.102

## System

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
* Uses 10 ink. The hitbox does not come out if Inkling does not have enough ink.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

* The hitboxes are now attached to the arm.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner                | 2      | 361   | 25  | 0   | 30  |
| Vanilla | 3-4           | Middle               | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 3-4           | Outer (vs. fighters) | 2      | 180   | 15  | 0   | 20  |
| Vanilla | 3-4           | Outer (vs. others)   | 2      | 361   | 15  | 0   | 20  |
| WuBor   | 3-7           | Inner                | 2      | 361   | 0   | 40  | 100 |
| WuBor   | 3-7           | Middle               | 2      | 40    | 0   | 40  | 100 |
| WuBor   | 3-7           | Outer                | 2      | 50    | 0   | 40  | 100 |

</datatable>

* **Cancel Frame:** 20 (unchanged)
* Jab 2 can now be started from frame 8 instead of frame 5.
* Holding the Attack button now repeats Jab 1 from frame 12 instead of frame 7.

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Inner  | 2      | 361   | 28  | 0   | 30  |
| Vanilla | 2-3           | Middle | 2      | 361   | 28  | 0   | 25  |
| Vanilla | 2-3           | Foot   | 2      | 361   | 25  | 0   | 20  |
| WuBor   | 3-5           | Inner  | 2      | 361   | 28  | 0   | 30  |
| WuBor   | 3-5           | Middle | 2      | 60    | 28  | 0   | 25  |
| WuBor   | 3-5           | Foot   | 2      | 70    | 25  | 0   | 20  |

</datatable>

* **Cancel Frame:** 22 > 23

Jab 3:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | 3.5    | 361   | 60  | 0   | 70  |
| WuBor   | 5-8           | 3.5    | 361   | 60  | 0   | 70  |

</datatable>

* **Cancel Frame:** 30 > 31

## Aerials

### Neutral Air

* <ovhl>Can now be Air Dash Canceled on hit.</ovhl>
* The Air Dash Cancel window is frames 6-19.
* <ovhl>**Cancel Frame:** 32 > 43</ovhl>
* <nerf>**Landing Lag:** 5 > 9</nerf>

### Forward Air

* <buff>The strong hit now always deals 12 damage.</buff>

<datatable>

|         | Active Frames | Hitbox         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-11         | Strong (inner) | 10     | 361   | 30  | 0   | 90  |
| Vanilla | 10-11         | Strong (outer) | 12     | 361   | 30  | 0   | 90  |
| Vanilla | 12-21         | Late           | 7      | 361   | 30  | 0   | 78  |
| WuBor   | 10-11         | Strong (inner) | 12     | 361   | 30  | 0   | 90  |
| WuBor   | 10-11         | Strong (outer) | 12     | 361   | 30  | 0   | 90  |
| WuBor   | 12-21         | Late           | 7      | 361   | 30  | 0   | 78  |

</datatable>

* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

### Back Air

* **Cancel Frame:** 37 (unchanged)
* <nerf>**Landing Lag:** 6 > 10</nerf>

### Up Air

* **Cancel Frame:** 44 (unchanged)
* <nerf>**Landing Lag:** 6 > 9</nerf>

### Down Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-17         | Body   | 10     | 361   | 60  | 0   | 60  |
| Vanilla | 16-17         | Spike  | 12     | 270   | 30  | 0   | 72  |
| WuBor   | 16-17         | Body   | 10     | 361   | 47  | 0   | 60  |
| WuBor   | 16-17         | Spike  | 12     | 270   | 30  | 0   | 72  |

</datatable>

* **Cancel Frame:** 62 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

## Specials

### Side Special

* <ovhl>Ink placed by splat roller no longer causes opponents to slow down.</ovhl>
* <ovhl>Instead, Inkling’s traction is reduced by 0.65x while standing in their own ink.</ovhl>
* Movement speed multiplier while standing in the ink: 0.7 > 1 (no slowdown).
* Traction multiplier while standing in the ink: 0.7 > 0.65.

### Up Special

* The ink splash at the start of the jump is no longer created.
* <buff>**Landing Lag:** 40 > 28</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 8             | 2      | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 12
