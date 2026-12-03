# King K. Rool

*… “we’ll trade, like a stock exchange!”*

## Stats

* **Air Dash Tier:** Bad
* <nerf>**Weight:** 133 > 120</nerf>
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.105 > 0.077
* **Initial Dash Speed:** 1.936 > 1.75
* **Run Speed:** 1.485 > 1.41
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.066 > 0.06
* <buff>**Walk Speed:** 0.903 > 1.25</buff>
* <buff>**Air Speed:** 0.945 > 1.045</buff>

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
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

* The hitboxes are now attached to K. Rool’s arm instead of a fixed position in front of him.
* No longer adds 4 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 2.5    | 361   | 30  | 0   | 30  |
| Vanilla | 4-5           | Outer (vs. fighters) | 2.5    | 180   | 20  | 0   | 15  |
| Vanilla | 4-5           | Outer (vs. others)   | 2.5    | 361   | 20  | 0   | 15  |
| WuBor   | 6-8           | Shoulder             | 3      | 361   | 35  | 0   | 15  |
| WuBor   | 6-8           | Arm                  | 3      | 70    | 40  | 0   | 10  |
| WuBor   | 6-8           | Hand                 | 3      | 105   | 40  | 0   | 10  |

</datatable>

* **Cancel Frame:** 25 > 27
* Jab 2 can now be started from frame 12 instead of frame 6.

Jab 2:

* No longer adds 4 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner                | 2.5    | 361   | 25  | 0   | 30  |
| Vanilla | 3-4           | Outer (vs. fighters) | 2.5    | 180   | 20  | 0   | 15  |
| Vanilla | 3-4           | Outer (vs. others)   | 2.5    | 361   | 20  | 0   | 15  |
| WuBor   | 4-6           | Inner                | 3      | 361   | 35  | 0   | 15  |
| WuBor   | 4-6           | Middle               | 3      | 70    | 40  | 0   | 10  |
| WuBor   | 4-6           | Outer                | 3      | 105   | 40  | 0   | 10  |

</datatable>

* **Cancel Frame:** 28 > 29
* Jab 3 can now be started from frame 10 instead of frame 8.

Jab 3:

* The hitbox values are unchanged, but the hit comes out later (active frames 5-8 > 8-11).
* **Cancel Frame:** 34 > 37

## Smash Attacks

### Forward Smash

* <buff>**Cancel Frame:** 62 > 55</buff>

## Aerials

### Neutral Air

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Forward Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

### Back Air

* **Cancel Frame:** 60 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

### Up Air

* **Cancel Frame:** 72 (unchanged)
* <nerf>**Landing Lag:** 13 > 15</nerf>

### Down Air

* **Cancel Frame:** 62 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

## Specials

### Up Special

* You can now mash Special to increase the amount of hits.
* The propeller hits every 16 frames by default (15 in vanilla). Every 3 Special presses during the flight shorten the interval by 2 frames, down to every 2 frames.
* K. Rool can only grab ledges from frame 45 of the flight onwards (in vanilla he could grab them at any point).

<datatable>

|         | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Propeller | 3      | 80    | 90  | 0   | 30  |
| WuBor   | Propeller | 2      | 80    | 90  | 0   | 30  |

</datatable>

* <buff>**Landing Lag:** 30 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 6).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4.8).
* The grab box now starts slightly further forward (Z 3 > 3.8).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 6).
