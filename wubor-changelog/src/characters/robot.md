# R.O.B.

*Bor wanted to nerf R.O.B.’s movement. And some other things. But not his forward normals.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 106 > 102
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.105 > 0.08
* <nerf>**Initial Dash Speed:** 2.002 > 1.55</nerf>
* <nerf>**Run Speed:** 1.725 > 1.45</nerf>
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.12408 > 0.1128
* <nerf>**Walk Speed:** 1.178 > 1.05</nerf>

## System

### Guard Cancel Attack

* Uses the animation of Forward Smash.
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

* No longer deals 5 additional frames of hitstun.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner / Middle       | 3      | 361   | 18  | 0   | 15  |
| Vanilla | 3-4           | Outer (vs. fighters) | 3      | 180   | 23  | 0   | 15  |
| Vanilla | 3-4           | Outer (vs. others)   | 3      | 361   | 18  | 0   | 15  |
| WuBor   | 3-4           | Inner                | 3      | 60    | 0   | 30  | 100 |
| WuBor   | 3-4           | Middle               | 3      | 70    | 0   | 30  | 100 |
| WuBor   | 3-4           | Outer                | 3      | 80    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 21 (unchanged)

### Forward Tilt

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-9           | Body        | 7      | 361   | 48  | 0   | 77  |
| Vanilla | 7-9           | Arm         | 8      | 361   | 48  | 0   | 77  |
| Vanilla | 7-9           | Hand        | 10     | 361   | 48  | 0   | 77  |
| WuBor   | 7-9           | Body        | 9      | 361   | 48  | 0   | 77  |
| WuBor   | 7-9           | Arm         | 10     | 361   | 48  | 0   | 77  |
| WuBor   | 7-9           | Hand        | 10     | 361   | 48  | 0   | 77  |

</datatable>

* The angled versions use the same values.
* **Cancel Frame:** 34 (unchanged)

### Up Tilt

* <buff>Hitbox improved to more consistently connect its first hit into its second hit.</buff>
* The first hit no longer has a hitbox on R.O.B.’s body, only on his arms.

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Hit 1 (body)  | 3      | 90    | 0   | 60  | 100 |
| Vanilla | 4-5           | Hit 1 (arms)  | 3      | 105   | 0   | 50  | 100 |
| Vanilla | 6-7           | Hit 2 (tip)   | 5      | 90    | 55  | 0   | 80  |
| Vanilla | 6-7           | Hit 2 (rest)  | 6      | 90    | 55  | 0   | 80  |
| WuBor   | 5-7           | Hit 1 (arms)  | 3      | 105   | 0   | 50  | 100 |
| WuBor   | 8-9           | Hit 2         | 6      | 90    | 55  | 0   | 80  |

</datatable>

* <nerf>**Cancel Frame:** 27 > 29</nerf>

### Down Tilt

* <ovhl>Animation adjusted to avoid interpolation errors.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | 5      | 361   | 2   | 0   | 100 |
| WuBor   | 5             | 5      | 60    | 20  | 0   | 90  |

</datatable>

* <nerf>**Cancel Frame:** 15 > 18</nerf>

## Aerials

### Neutral Air

* **Cancel Frame:** 48 (unchanged)
* <nerf>**Landing Lag:** 7 > 10</nerf>

### Forward Air

* <buff>Hitboxes adjusted to follow R.O.B.’s arms.</buff>
* <nerf>Slower startup: the hitboxes are active on frames 8-10 instead of frames 6-8. Hitbox values are unchanged.</nerf>
* <nerf>**Cancel Frame:** 36 > 38</nerf>
* <nerf>**Landing Lag:** 9 > 11</nerf>
* <nerf>**Autocancel Frame:** 25 > 27</nerf>

### Back Air

* **Cancel Frame:** 53 (unchanged)
* <nerf>**Landing Lag:** 13 > 15</nerf>

### Up Air

* <nerf>The final hit always launches more towards the direction that R.O.B. is facing, making the move easier to DI.</nerf>
* **Cancel Frame:** 52 (unchanged)
* <nerf>**Landing Lag:** 13 > 15</nerf>

### Down Air

* **Cancel Frame:** 70 (unchanged)
* <nerf>**Landing Lag:** 13 > 17</nerf>

## Specials

### Side Special

The final hit of the aerial version:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7             | 3      | 45    | 40  | 0   | 210 |
| WuBor   | 7             | 3      | 45    | 30  | 0   | 180 |

</datatable>

* **Cancel Frame:** 49 (unchanged)

### Up Special

* R.O.B. can now be grabbed during the startup of Up Special.
* During the startup, R.O.B. only grabs ledges while moving downwards.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.8).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.2).
* The grab box now starts further back (Z 4 > 1.2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.8).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1             | 1.3    | 361   | 0   | 30  | 100 |
| WuBor   | 4             | 1.9    | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 6 > 10

## Taunts

### Up Taunt

* <funny>Can now be held to loop.</funny>
