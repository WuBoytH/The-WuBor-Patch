# Greninja

*Here’s a nice little series of hitbox fixes (for Kyle) and a nerf to movement (for the other Kyle).*

## Stats

* **Air Dash Tier:** Average
* <nerf>**Weight:** 88 > 81</nerf>
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.087 > 0.065
* <nerf>**Walk Speed:** 1.502 > 1.45</nerf>
* <nerf>**Initial Dash Speed:** 2.178 > 1.95</nerf>
* <nerf>**Run Speed:** 2.288 > 2.03</nerf>
* **Run Acceleration (Base):** 0.055 > 0.05
* **Run Acceleration (Additional):** 0.132 > 0.12
* <buff>**Short Hop Height:** 22.11 > 21</buff>
* <nerf>**Air Speed:** 1.239 > 1.18</nerf>
* **Gravity:** 0.18 > 0.165

## System

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* Jab 1 and Jab 2 now launch upwards, and their hitboxes follow Greninja's arms.

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner                | 2      | 361   | 20  | 0   | 25  |
| Vanilla | 3             | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 3             | Outer (vs. others)   | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 3-6           | Shoulder             | 2      | 60    | 30  | 0   | 30  |
| WuBor   | 3-6           | Arm                  | 2      | 70    | 30  | 0   | 30  |
| WuBor   | 3-6           | Hand                 | 2      | 80    | 30  | 0   | 30  |

</datatable>

* **Cancel Frame:** 22 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner    | 2      | 361   | 20  | 0   | 25  |
| Vanilla | 3-4           | Outer    | 2      | 361   | 20  | 0   | 20  |
| WuBor   | 3-4           | Shoulder | 2      | 60    | 30  | 0   | 50  |
| WuBor   | 3-4           | Arm      | 2      | 70    | 30  | 0   | 50  |
| WuBor   | 3-4           | Hand     | 2      | 90    | 30  | 0   | 50  |

</datatable>

* **Cancel Frame:** 22 (unchanged)

### Dash Attack

* The animation now ends with a spin. Hitboxes and frame data are unchanged.

### Forward Tilt

* All three angles now use the same values. In vanilla, the up and down angles dealt 8.3 damage, and the up angle had 2 more KBG on each hitbox.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-12         | Foot   | 7.3    | 361   | 50  | 0   | 98  |
| Vanilla | 10-12         | Knee   | 7.3    | 361   | 50  | 0   | 77  |
| Vanilla | 10-12         | Thigh  | 7.3    | 361   | 50  | 0   | 56  |
| WuBor   | 10-12         | Foot   | 8      | 361   | 50  | 0   | 98  |
| WuBor   | 10-12         | Knee   | 8      | 361   | 50  | 0   | 77  |
| WuBor   | 10-12         | Thigh  | 8      | 361   | 50  | 0   | 56  |

</datatable>

* <buff>**Cancel Frame:** 33 > 30</buff>

### Up Tilt

* <buff>Active for 2 additional frames (9-12 > 9-14), allowing it to hit in front of Greninja.</buff>
* **Cancel Frame:** 33 (unchanged)

### Down Tilt

* <ovhl>Motion rates applied to increase startup by 1 frame (active frames 5-6 > 6-7).</ovhl>
* **Cancel Frame:** 23 (unchanged)

## Smash Attacks

### Up Smash

* <buff>The first hit's hitbox against grounded opponents now pulls them downwards, keeping the opponent in place on platforms.</buff>
* The second hit's sweet spot is slightly larger (size 6 > 6.5).

<datatable>

|         | Active Frames | Hitbox                         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-17         | First hit (airborne opponents) | 5      | 367   | 30  | 0   | 90  |
| Vanilla | 12-17         | First hit (grounded opponents) | 5      | 367   | 20  | 0   | 10  |
| Vanilla | 18            | Sweet Spot                     | 14     | 90    | 30  | 0   | 104 |
| Vanilla | 18-20         | Blades                         | 11     | 44    | 30  | 0   | 100 |
| Vanilla | 21            | Late                           | 10     | 40    | 30  | 0   | 98  |
| WuBor   | 12-17         | First hit (airborne opponents) | 5      | 367   | 30  | 0   | 90  |
| WuBor   | 12-17         | First hit (grounded opponents) | 5      | 260   | 20  | 0   | 10  |
| WuBor   | 18            | Sweet Spot                     | 14     | 90    | 30  | 0   | 104 |
| WuBor   | 18-20         | Blades                         | 11     | 44    | 30  | 0   | 100 |
| WuBor   | 21            | Late                           | 10     | 40    | 30  | 0   | 98  |

</datatable>

* **Cancel Frame:** 52 (unchanged)

## Aerials

### Neutral Air

* <buff>Two frames of startup shaved off.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-13         | Early  | 11     | 60    | 30  | 0   | 95  |
| Vanilla | 14-19         | Late   | 6      | 60    | 30  | 0   | 95  |
| WuBor   | 10-11         | Early  | 11     | 60    | 30  | 0   | 95  |
| WuBor   | 12-17         | Late   | 6      | 60    | 30  | 0   | 95  |

</datatable>

* <buff>**Cancel Frame:** 53 > 51</buff>
* <nerf>**Landing Lag:** 7 > 9</nerf>
* **Autocancel Frame:** 40 > 38

### Forward Air

* <buff>New hitbox added below Greninja, covering the blade trail.</buff>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-17         | 14     | 45    | 30  | 0   | 95  |
| WuBor   | 15-16         | 14     | 45    | 30  | 0   | 95  |

</datatable>

* <buff>**Cancel Frame:** 55 > 54</buff>
* <nerf>**Landing Lag:** 11 > 13</nerf>
* **Autocancel Frame:** 40 > 39

### Back Air

* <buff>Updated the hitbox to be more consistent.</buff>
* Each hit is now a single larger hitbox behind Greninja instead of three hitboxes along the leg.

<datatable>

|         | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5             | Hit 1 (foot)                 | 3      | 367   | 0   | 0   | 100 |
| Vanilla | 5             | Hit 1 (knee)                 | 3      | 35    | 0   | 100 | 100 |
| Vanilla | 5             | Hit 1 (thigh)                | 3      | 35    | 0   | 130 | 100 |
| Vanilla | 7             | Hit 2 (foot)                 | 2.5    | 365   | 0   | 0   | 100 |
| Vanilla | 7             | Hit 2 (knee)                 | 2.5    | 40    | 0   | 105 | 100 |
| Vanilla | 7             | Hit 2 (thigh)                | 2.5    | 35    | 0   | 140 | 100 |
| Vanilla | 11-14         | Hit 3                        | 6      | 361   | 60  | 0   | 95  |
| WuBor   | 5             | Hit 1 (airborne opponents)   | 2.5    | 367   | 0   | 0   | 100 |
| WuBor   | 5             | Hit 1 (grounded opponents)   | 2.5    | 80    | 74  | 0   | 0   |
| WuBor   | 7             | Hit 2 (airborne opponents)   | 2.5    | 367   | 0   | 0   | 100 |
| WuBor   | 7             | Hit 2 (grounded opponents)   | 2.5    | 80    | 74  | 0   | 0   |
| WuBor   | 11-14         | Hit 3                        | 6      | 361   | 60  | 0   | 95  |

</datatable>

* **Cancel Frame:** 41 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* <buff>The lower hitbox placement is now active throughout the multi-hit, making it somewhat less inconsistent when used rising.</buff>
* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

### Down Air

* **Cancel Frame:** 52 (unchanged)
* <buff>**Landing Lag:** 30 > 29</buff>

## Specials

### Up Special

* <buff>**Landing Lag:** 32 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2).
* The grab box now starts further back (Z 4 > 1).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).

### Down Throw

* The 7-frame freeze just before the opponent is released was removed.
* **Cancel Frame:** 38 (unchanged)

## Taunts

### Down Taunt

* <funny>It is said that a certain water-based appeal can now be acted out of, should our froggy friend spray someone with it.</funny>
