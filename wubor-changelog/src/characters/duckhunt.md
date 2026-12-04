# Duck Hunt

*It wasn’t exactly buffs that they needed, more like fixes. A hefty payload of hitbox adjustments, plus a round of improvements to Duck Jump should be enough.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 86 > 81
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.09 > 0.065
* **Initial Dash Speed:** 1.76 > 1.6
* **Run Speed:** 1.793 > 1.68
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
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

* The hitboxes now follow the dog's arm instead of sitting at fixed positions in front of it.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4             | Inner                | 1.5    | 361   | 20  | 0   | 30  |
| Vanilla | 4             | Outer (vs. fighters) | 1.5    | 180   | 20  | 0   | 20  |
| Vanilla | 4             | Outer (vs. others)   | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 4-7           | Shoulder             | 2      | 60    | 0   | 25  | 100 |
| WuBor   | 4-7           | Arm                  | 2      | 70    | 0   | 25  | 100 |
| WuBor   | 4-7           | Hand                 | 2      | 80    | 0   | 25  | 100 |

</datatable>

* **Cancel Frame:** 26 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Lower  | 1.5    | 361   | 30  | 0   | 30  |
| Vanilla | 5-6           | Upper  | 1.5    | 361   | 25  | 0   | 25  |
| WuBor   | 5-6           | Lower  | 1.5    | 55    | 0   | 25  | 100 |
| WuBor   | 5-6           | Upper  | 1.5    | 65    | 0   | 25  | 100 |

</datatable>

* **Cancel Frame:** 28 (unchanged)

Rapid Jab:

* SDI multiplier 0.4 > 0.1.

### Up Tilt

* <buff>Disabled Jostling/Body Blocking until the hitbox comes out.</buff>
* <buff>The Dog now has a sourspot that launches with slightly worse damage and knockback.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-11          | Duck   | 7      | 93    | 95  | 0   | 40  |
| WuBor   | 7-11          | Duck   | 7      | 93    | 95  | 0   | 40  |
| WuBor   | 7-11          | Dog    | 6      | 93    | 90  | 0   | 38  |

</datatable>

* **Cancel Frame:** 28 (unchanged)

### Down Tilt

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | 8      | 25    | 50  | 0   | 60  |
| WuBor   | 6-7           | 8      | 60    | 50  | 0   | 60  |

</datatable>

* **Cancel Frame:** 28 (unchanged)

## Smash Attacks

### Forward Smash

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12            | First shot  | 4      | 45    | 0   | 66  | 100 |
| Vanilla | 18            | Second shot | 4      | 30    | 0   | 60  | 100 |
| Vanilla | 24            | Third shot  | 9      | 361   | 50  | 0   | 125 |
| WuBor   | 12            | First shot  | 4      | 10    | 0   | 66  | 100 |
| WuBor   | 18            | Second shot | 4      | 10    | 0   | 60  | 100 |
| WuBor   | 24            | Third shot  | 9      | 39    | 50  | 0   | 125 |

</datatable>

Active Frames shows the frame each shot comes out on.

* <buff>**Cancel Frame:** 67 > 62</buff>

## Aerials

### Neutral Air

* <buff>Early hit hitbox moved 1 unit backwards and made 1 unit larger (size 7 > 8).</buff>
* **Cancel Frame:** 56 (unchanged)
* **Landing Lag:** 10 > 12

### Forward Air

* <buff>Late hit now matches the early hit.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-9           | Body   | 6.5    | 48    | 40  | 0   | 80  |
| Vanilla | 8-9           | Beak   | 10     | 48    | 30  | 0   | 80  |
| Vanilla | 10-11         | Beak   | 7.5    | 48    | 30  | 0   | 80  |
| WuBor   | 7-9           | Body   | 6.5    | 48    | 40  | 0   | 80  |
| WuBor   | 8-11          | Beak   | 10     | 48    | 30  | 0   | 80  |

</datatable>

* **Cancel Frame:** 45 (unchanged)
* **Landing Lag:** 9 > 11

### Back Air

* **Cancel Frame:** 42 (unchanged)
* **Landing Lag:** 14 > 16

### Up Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Hit 1  | 3      | 95    | 0   | 50  | 100 |
| Vanilla | 12-13         | Hit 2  | 3      | 363   | 0   | 50  | 100 |
| Vanilla | 20-21         | Hit 3  | 6      | 91    | 50  | 0   | 120 |
| WuBor   | 6-7           | Hit 1  | 3      | 367   | 0   | 50  | 100 |
| WuBor   | 12-13         | Hit 2  | 3      | 367   | 0   | 50  | 100 |
| WuBor   | 20-21         | Hit 3  | 6      | 91    | 50  | 0   | 120 |

</datatable>

* **Cancel Frame:** 40 (unchanged)
* **Landing Lag:** 11 > 13

### Down Air

* <ovhl>Smaller hitbox removed from the first hit.</ovhl>

<datatable>

|         | Active Frames | Hitbox                      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14-15         | Hit 1 (small)               | 5      | 130   | 20  | 0   | 20  |
| Vanilla | 14-15         | Hit 1 (large)               | 5      | 255   | 20  | 0   | 20  |
| Vanilla | 20-21         | Hit 2 (airborne opponents)  | 10     | 270   | 10  | 0   | 80  |
| Vanilla | 20-21         | Hit 2 (grounded opponents)  | 10     | 70    | 10  | 0   | 90  |
| WuBor   | 14-15         | Hit 1                       | 5      | 270   | 20  | 0   | 20  |
| WuBor   | 20-21         | Hit 2 (airborne opponents)  | 10     | 255   | 10  | 0   | 90  |
| WuBor   | 20-21         | Hit 2 (grounded opponents)  | 10     | 70    | 10  | 0   | 90  |

</datatable>

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 15 > 17

## Specials

### Side Special

* <buff>Discus hitbox now covers the whole discus (size 1 > 2, stretched along the discus).</buff>
* <buff>Hitbox no longer accepts trades; now, attacks only interact with the discus’s hurtbox.</buff>

### Up Special

* <buff>Maximum horizontal speed 1.05 > 1.155.</buff>
* <buff>Deceleration rate 0.01 > 0.04.</buff>
* <buff>Initial horizontal speed 0.5 > 1.</buff>
* <buff>The flight can be cancelled from frame 45 > 39 of the flight.</buff>
* <buff>**Landing Lag:** 30 > 20</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

## Taunts

### Side Taunt

* <funny>Now has actual movement during the motion.</funny>
