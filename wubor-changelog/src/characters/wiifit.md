# Wii Fit Trainer

*This fighter has always needed just a few fixes to be great, so here they are. After all, a fireball-based zoner with Rushdown Install never sounded like a bad deal, they were just lacking a little hitbox consistency… and a bit of actually usable rushdown.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 96 > 94
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.128 > 0.09
* **Initial Dash Speed:** 2.024 > 1.82
* **Run Speed:** 1.866 > 1.75
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998

## System

### Guard Cancel Attack

* Uses the animation of Jab 2.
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

|         | Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner (grounded opponents) | 2      | 361   | 20  | 0   | 25  |
| Vanilla | 4-5           | Inner (airborne opponents) | 2      | 340   | 20  | 0   | 25  |
| Vanilla | 4-5           | Outer (grounded fighters)  | 2      | 180   | 15  | 0   | 25  |
| Vanilla | 4-5           | Outer (airborne fighters)  | 2      | 200   | 15  | 0   | 25  |
| Vanilla | 4-5           | Outer (vs. others)         | 2      | 361   | 15  | 0   | 25  |
| Vanilla | 4-5           | Back foot                  | 2      | 361   | 40  | 0   | 130 |
| Vanilla | 5             | Body (vs. fighters)        | 2      | 180   | 20  | 0   | 30  |
| Vanilla | 5             | Body (vs. others)          | 2      | 361   | 20  | 0   | 30  |
| WuBor   | 4-5           | Arm (inner)                | 3      | 70    | 0   | 25  | 100 |
| WuBor   | 4-5           | Arm (outer)                | 3      | 80    | 0   | 25  | 100 |
| WuBor   | 5             | Body                       | 3      | 80    | 0   | 25  | 100 |
| WuBor   | 5             | Back foot                  | 3      | 361   | 40  | 0   | 140 |

</datatable>

* Jab 2 can be started from frame 12 instead of frame 8.
* **Cancel Frame:** 26 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Grounded opponents | 2      | 361   | 45  | 0   | 24  |
| Vanilla | 3-4           | Airborne opponents | 2      | 8     | 25  | 0   | 24  |
| WuBor   | 3-4           | Inner              | 2      | 45    | 0   | 25  | 100 |
| WuBor   | 3-4           | Outer              | 2      | 70    | 0   | 25  | 100 |

</datatable>

* Jab 3 can be started from frame 12 instead of frame 8.
* **Cancel Frame:** 30 (unchanged)

Jab 3:

<datatable>

|         | Active Frames | Hitbox                         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Bury (grounded opponents only) | 3      | 361   | 10  | 0   | 50  |
| Vanilla | 5-6           | Launch                         | 3      | 45    | 50  | 0   | 95  |
| WuBor   | 5-6           | Bury (grounded opponents only) | 3      | 361   | 10  | 0   | 35  |
| WuBor   | 5-6           | Launch                         | 3      | 361   | 30  | 0   | 120 |

</datatable>

* **Cancel Frame:** 40 (unchanged)

### Forward Tilt

* <buff>The reverse hit’s hitbox is improved. It now begins on frame 5 and actually matches the movement of Wii Fit’s leg.</buff>
* The front hit is now only active on frame 6.

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-10          | Front        | 11     | 361   | 50  | 0   | 85  |
| Vanilla | 6-10          | Back (upper) | 11     | 90    | 50  | 0   | 85  |
| Vanilla | 6             | Back (lower) | 11     | 90    | 50  | 0   | 85  |
| WuBor   | 6             | Front        | 11     | 361   | 50  | 0   | 85  |
| WuBor   | 5-10          | Back (leg)   | 11     | 82    | 50  | 0   | 85  |

</datatable>

* <buff>**Cancel Frame:** 33 > 31</buff>

### Up Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-12          | Arm    | 10     | 90    | 40  | 0   | 70  |
| Vanilla | 5-12          | Body   | 10     | 75    | 60  | 0   | 50  |
| WuBor   | 5-12          | Arm    | 10     | 82    | 40  | 0   | 70  |
| WuBor   | 5-12          | Body   | 10     | 82    | 60  | 0   | 50  |

</datatable>

* <buff>**Cancel Frame:** 30 > 28</buff>

### Down Tilt

* The inner hitbox is larger (size 2.8 > 4.5).

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-12          | Outer  | 13.5   | 40    | 30  | 0   | 80  |
| Vanilla | 9-12          | Inner  | 12     | 40    | 30  | 0   | 80  |
| WuBor   | 9-12          | Outer  | 13.5   | 32    | 30  | 0   | 80  |
| WuBor   | 9-12          | Inner  | 12     | 32    | 30  | 0   | 80  |

</datatable>

* **Cancel Frame:** 39 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 35 (unchanged)
* **Landing Lag:** 8 > 10

### Forward Air

* <buff>The special spike hitbox now covers Wii Fit’s whole leg.</buff>
* <buff>The infamous “crotch-box” is now a “spine-box”, which connects with the next hitbox in line.</buff>
* The “spine-box” now stays out for the whole attack (frames 9-15) instead of only frame 9, using the late hit’s values from frame 11.
* Damage, angles and knockback are unchanged.
* **Cancel Frame:** 36 (unchanged)
* **Landing Lag:** 7 > 9

### Back Air

* <buff>No longer has an extra-precise sweet spot inside the stronger hitbox; in exchange, the whole stronger hitbox matches the old properties of the sweet spot.</buff>
* <buff>The weaker hitbox is now prioritized, and its knockback properties match the old stronger hitbox.</buff>
* <buff>However, these hitboxes are still only active for 1 frame, so it still requires some precision to get the best possible results.</buff>

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5             | Sweet spot   | 13.5   | 47    | 40  | 0   | 100 |
| Vanilla | 5             | Early (far)  | 11     | 361   | 20  | 0   | 102 |
| Vanilla | 5             | Early (near) | 9      | 361   | 10  | 0   | 102 |
| Vanilla | 6-11          | Late (far)   | 6      | 361   | 30  | 0   | 102 |
| Vanilla | 6-11          | Late (near)  | 6      | 361   | 20  | 0   | 102 |
| WuBor   | 5             | Early (far)  | 13.5   | 47    | 40  | 0   | 100 |
| WuBor   | 5             | Early (near) | 11     | 361   | 20  | 0   | 102 |
| WuBor   | 6-11          | Late (far)   | 6      | 361   | 30  | 0   | 102 |
| WuBor   | 6-11          | Late (near)  | 6      | 361   | 20  | 0   | 102 |

</datatable>

* **Cancel Frame:** 49 (unchanged)
* **Landing Lag:** 12 > 14

### Up Air

* **Cancel Frame:** 40 (unchanged)
* **Landing Lag:** 9 > 11

### Down Air

* **Cancel Frame:** 40 (unchanged)
* **Landing Lag:** 12 > 14

## Specials

### Up Special

* Uses its own ledge-grab box, which keeps the vanilla height instead of the shorter one used everywhere else.
* <buff>**Landing Lag:** 30 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
