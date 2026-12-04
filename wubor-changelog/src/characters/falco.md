# Falco

*… wait, Falco didn’t get any actual changes, so what is he even doing here…?*

*I wish we didn’t change Falco at all so I could keep that description.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 82 > 79
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.127 > 0.088
* **Initial Dash Speed:** 2.035 > 1.85
* **Run Speed:** 1.619 > 1.52
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.1232 > 0.112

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

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner                | 1.5    | 361   | 25  | 0   | 30  |
| Vanilla | 2             | Middle               | 1.5    | 361   | 25  | 0   | 25  |
| Vanilla | 2             | Outer (vs. fighters) | 1.5    | 180   | 20  | 0   | 20  |
| Vanilla | 2             | Outer (vs. others)   | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 2             | All                  | 2      | 361   | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 23 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner                | 1.5    | 361   | 25  | 0   | 25  |
| Vanilla | 3-4           | Middle               | 1.5    | 361   | 25  | 0   | 20  |
| Vanilla | 3-4           | Outer (vs. fighters) | 1.5    | 180   | 20  | 0   | 20  |
| Vanilla | 3-4           | Outer (vs. others)   | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 3-4           | All                  | 2      | 361   | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 26 (unchanged)

## Smash Attacks

### Up Smash

* <nerf>Startup increased (7 > 9).</nerf>
* The second kick is now active on frames 15-22 (13-20 in vanilla). Hitbox values are unchanged.
* <nerf>**Cancel Frame:** 50 > 52</nerf>

### Down Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-10          | Feet   | 15     | 25    | 20  | 0   | 78  |
| Vanilla | 8-10          | Legs   | 12     | 361   | 20  | 0   | 78  |
| WuBor   | 8-10          | Feet   | 15     | 25    | 20  | 0   | 78  |
| WuBor   | 8-10          | Legs   | 12     | 25    | 20  | 0   | 78  |

</datatable>

* **Cancel Frame:** 47 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 47 (unchanged)
* **Landing Lag:** 9 > 12

### Forward Air

* **Cancel Frame:** 51 (unchanged)
* **Landing Lag:** 15 > 18

### Back Air

* **Cancel Frame:** 38 (unchanged)
* **Landing Lag:** 13 > 16

### Up Air

* **Cancel Frame:** 34 (unchanged)
* **Landing Lag:** 9 > 12

### Down Air

* **Cancel Frame:** 44 (unchanged)
* **Landing Lag:** 11 > 14

## Specials

### Side Special (Ground)

* <nerf>Startup increased by about 3 frames (the startup animation's motion rate is 0.68 > 0.88).</nerf>

### Up Special

* <nerf>**Landing Lag:** 18 > 20</nerf>

### Down Special

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-14          | 5      | 361   | 35  | 0   | 30  |
| WuBor   | 5-14          | 5      | 361   | 48  | 0   | 40  |

</datatable>

* **Cancel Frame:** 45 (unchanged)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).
* The grab box now starts further back (Z 4 > 1.5).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).

## Taunts

### Down Taunt

* <funny>**HANDS OFF MY KAA:** If you cancel Down Taunt with Down Smash and leave Down Smash completely uncharged, if the opponent gets hit they instantly explode. To support this change, Down Taunt now has intangibility below the belt from frames 3 to 45.</funny>
