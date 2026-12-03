# Ness

*Changes had to be made to support the new jab changes. Sorry.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 94 > 90
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.131 > 0.07
* **Initial Dash Speed:** 1.826 > 1.65
* **Run Speed:** 1.609 > 1.55
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.07161 > 0.0651
* **Air Acceleration (Additional):** 0.09 > 0.085
* **Air Friction:** 0.0225 > 0.016

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt (angled up).
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-13         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner                | 2      | 361   | 30  | 0   | 25  |
| Vanilla | 3             | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 3             | Outer (vs. others)   | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 3-4           | All                  | 2      | 361   | 8   | 0   | 50  |

</datatable>

* **Cancel Frame:** 20 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner  | 1.5    | 361   | 30  | 0   | 25  |
| Vanilla | 3             | Outer  | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 3-4           | All    | 2      | 70    | 8   | 0   | 50  |

</datatable>

* **Cancel Frame:** 20 (unchanged)

### Down Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Leg    | 4.5    | 361   | 20  | 0   | 3   |
| Vanilla | 3-4           | Foot   | 3      | 361   | 20  | 0   | 3   |
| WuBor   | 3-4           | Leg    | 2      | 361   | 20  | 0   | 3   |
| WuBor   | 3-4           | Foot   | 1.5    | 361   | 20  | 0   | 3   |

</datatable>

* <nerf>**Cancel Frame:** 12 > 17</nerf>

## Smash Attacks

### Forward Smash

* <buff>Can now be angled.</buff>
* The up-angled and down-angled versions use new animations, and the forward version's animation was also replaced.
* The angled versions only differ in launch angle.
* The bat still reflects projectiles on every angle.
* Reflected projectile damage multiplier: 2.0 > 1.4
* Reflected projectile speed multiplier: 2.5 > 1.4
* Maximum damage the bat can reflect: 80 > 150

<datatable>

|                     | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla             | 21-22         | Handle | 18     | 361   | 70  | 0   | 67  |
| Vanilla             | 21-22         | Middle | 20     | 361   | 70  | 0   | 67  |
| Vanilla             | 21-22         | Tip    | 22     | 361   | 70  | 0   | 67  |
| WuBor (forward)     | 21-22         | Handle | 18     | 361   | 70  | 0   | 67  |
| WuBor (forward)     | 21-22         | Middle | 20     | 361   | 70  | 0   | 67  |
| WuBor (forward)     | 21-22         | Tip    | 22     | 361   | 70  | 0   | 67  |
| WuBor (angled up)   | 21-22         | Handle | 18     | 42    | 70  | 0   | 67  |
| WuBor (angled up)   | 21-22         | Middle | 20     | 42    | 70  | 0   | 67  |
| WuBor (angled up)   | 21-22         | Tip    | 22     | 42    | 70  | 0   | 67  |
| WuBor (angled down) | 21-22         | Handle | 18     | 0     | 70  | 0   | 67  |
| WuBor (angled down) | 21-22         | Middle | 20     | 0     | 70  | 0   | 67  |
| WuBor (angled down) | 21-22         | Tip    | 22     | 0     | 70  | 0   | 67  |

</datatable>

* **Cancel Frame:** 55 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 36 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Forward Air

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

### Back Air

* **Cancel Frame:** 36 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* **Cancel Frame:** 34 (unchanged)
* <nerf>**Landing Lag:** 8 > 11</nerf>

### Down Air

* **Cancel Frame:** 53 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

## Specials

### Side Special

* The hitbox values of the fire pillar are unchanged from vanilla.
* The fire pillar's SDI multiplier was reduced (1.5 > 0.5).

### Up Special

* PK Thunder 2 no longer loses speed when it hits an opponent (hit brake 0.064 > 0).
* After bouncing off a wall during PK Thunder 2, Ness goes into a normal fall once the bounce animation ends.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).
* The grab box now starts further back (Z 4 > 2.2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1             | 1.3    | 361   | 0   | 30  | 100 |
| WuBor   | 4             | 1.6    | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 7 > 10
