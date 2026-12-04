# Fox

*These small tweaks should make Fox more comfortable to play, while not affecting his strength in combat too much.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 77 > 75
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.115 > 0.08
* <nerf>**Walk Speed:** 1.523 > 1.5</nerf>
* <nerf>**Initial Dash Speed:** 2.09 > 2.0</nerf>
* <nerf>**Run Speed:** 2.402 > 2.07</nerf>
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.12221 > 0.1111
* <ovhl>**Gravity:** 0.23 > 0.175</ovhl>
* <nerf>**Fall Speed:** 2.1 > 2.0</nerf>
* <nerf>**Fast Fall Speed:** 3.36 > 3.2</nerf>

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
| Vanilla | 2             | Inner                | 1.8    | 361   | 20  | 0   | 35  |
| Vanilla | 2             | Middle               | 1.8    | 361   | 20  | 0   | 33  |
| Vanilla | 2             | Outer (vs. fighters) | 1.8    | 180   | 15  | 0   | 20  |
| Vanilla | 2             | Outer (vs. others)   | 1.8    | 361   | 15  | 0   | 20  |
| WuBor   | 2             | Inner                | 2      | 361   | 20  | 0   | 35  |
| WuBor   | 2             | Middle               | 2      | 361   | 20  | 0   | 33  |
| WuBor   | 2             | Outer                | 2      | 361   | 15  | 0   | 20  |

</datatable>

* **Cancel Frame:** 18 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner  | 1      | 361   | 20  | 0   | 35  |
| Vanilla | 2             | Middle | 1      | 361   | 20  | 0   | 33  |
| Vanilla | 2             | Outer  | 1      | 180   | 20  | 0   | 20  |
| WuBor   | 2             | Inner  | 1      | 361   | 20  | 0   | 35  |
| WuBor   | 2             | Middle | 1      | 361   | 20  | 0   | 33  |
| WuBor   | 2             | Outer  | 1      | 361   | 20  | 0   | 20  |

</datatable>

* **Cancel Frame:** 21 (unchanged)

### Forward Tilt

* <buff>Always deals 7 damage.</buff>

<datatable>

|         | Active Frames | Hitbox   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Straight | 6      | 361   | 40  | 0   | 80  |
| Vanilla | 6-8           | Angled   | 7      | 361   | 40  | 0   | 80  |
| WuBor   | 6-8           | Straight | 7      | 361   | 40  | 0   | 80  |
| WuBor   | 6-8           | Angled   | 7      | 361   | 40  | 0   | 80  |

</datatable>

* <buff>**Cancel Frame:** 24 > 23</buff>

### Up Tilt

* <ovhl>The extra-large hitbox at the tip of the move has been removed, and the smaller hitbox inside it now matches the rest of the move’s properties.</ovhl>
* <ovhl>Always sends in front of Fox.</ovhl>

<datatable>

|         | Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-5           | Leg                        | 6      | 110   | 20  | 0   | 125 |
| Vanilla | 3-5           | Foot (airborne opponents)  | 7      | 84    | 20  | 0   | 110 |
| Vanilla | 3-5           | Foot (grounded opponents)  | 8      | 110   | 20  | 0   | 110 |
| Vanilla | 6-7           | Leg                        | 5      | 110   | 20  | 0   | 125 |
| Vanilla | 6-7           | Foot (airborne opponents)  | 6      | 84    | 20  | 0   | 110 |
| Vanilla | 6-7           | Foot (grounded opponents)  | 6      | 110   | 20  | 0   | 110 |
| WuBor   | 5-6           | All                        | 7      | 110   | 20  | 0   | 125 |
| WuBor   | 7-8           | All                        | 6      | 110   | 20  | 0   | 125 |

</datatable>

* **Cancel Frame:** 28 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 40 (unchanged)
* **Landing Lag:** 7 > 9

### Forward Air

* <ovhl>Adds less upwards momentum to compensate for lower gravity (0.3/1.1/0.9/0.5 > 0.15/0.5/0.45/0.25 on hits 2-5).</ovhl>

<datatable>

|         | Active Frames | Hitbox                      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-8           | Hit 1 (airborne opponents)  | 1.8    | 367   | 0   | 120 | 100 |
| Vanilla | 7-8           | Hit 1 (grounded opponents)  | 1.8    | 75    | 50  | 0   | 110 |
| Vanilla | 11-12         | Hit 2 (airborne opponents)  | 1.3    | 367   | 0   | 120 | 100 |
| Vanilla | 11-12         | Hit 2 (grounded opponents)  | 1.3    | 75    | 50  | 0   | 130 |
| Vanilla | 16-17         | Hit 3 (airborne opponents)  | 1.8    | 367   | 0   | 120 | 100 |
| Vanilla | 16-17         | Hit 3 (grounded opponents)  | 1.8    | 75    | 50  | 0   | 130 |
| Vanilla | 21-22         | Hit 4 (airborne opponents)  | 2.8    | 367   | 0   | 120 | 100 |
| Vanilla | 21-22         | Hit 4 (grounded opponents)  | 2.8    | 75    | 50  | 0   | 130 |
| Vanilla | 26-27         | Hit 5                       | 4.8    | 70    | 60  | 0   | 103 |
| Vanilla | 1-2 (landing) | Landing                     | 2      | 60    | 100 | 0   | 35  |
| WuBor   | 6-7           | Hit 1 (airborne opponents)  | 3      | 367   | 0   | 120 | 100 |
| WuBor   | 6-7           | Hit 1 (grounded opponents)  | 3      | 75    | 50  | 0   | 110 |
| WuBor   | 10-11         | Hit 2 (airborne opponents)  | 3      | 367   | 0   | 120 | 100 |
| WuBor   | 10-11         | Hit 2 (grounded opponents)  | 3      | 75    | 50  | 0   | 130 |
| WuBor   | 15-16         | Hit 3 (airborne opponents)  | 3      | 367   | 0   | 120 | 100 |
| WuBor   | 15-16         | Hit 3 (grounded opponents)  | 3      | 75    | 50  | 0   | 130 |
| WuBor   | 20-21         | Hit 4 (airborne opponents)  | 3      | 367   | 0   | 120 | 100 |
| WuBor   | 20-21         | Hit 4 (grounded opponents)  | 3      | 75    | 50  | 0   | 130 |
| WuBor   | 25-26         | Hit 5                       | 5      | 55    | 60  | 0   | 103 |
| WuBor   | 1-2 (landing) | Landing                     | 3      | 55    | 100 | 0   | 35  |

</datatable>

* **Cancel Frame:** 44 > 43
* **Landing Lag:** 18 > 20
* **Autocancel Frame:** 45 > 41

### Back Air

* **Cancel Frame:** 49 (unchanged)
* <nerf>**Landing Lag:** 9 > 12</nerf>
* <nerf>**Autocancel Frame:** 18 > 29</nerf>

### Up Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-10          | Hit 1  | 5      | 92    | 0   | 30  | 130 |
| Vanilla | 12-13         | Hit 2  | 10     | 85    | 30  | 0   | 108 |
| WuBor   | 9-10          | Hit 1  | 4      | 92    | 0   | 30  | 130 |
| WuBor   | 12-13         | Hit 2  | 9      | 85    | 30  | 0   | 108 |

</datatable>

* **Cancel Frame:** 36 (unchanged)
* **Landing Lag:** 13 > 15
* <nerf>**Autocancel Frame:** 25 > 27</nerf>

### Down Air

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 17 > 19

## Specials

### Neutral Special

* <ovhl>Rapid fire interval increased by 2 frames (11 > 13).</ovhl>
* <ovhl>Damage distribution adjusted:</ovhl>
  * <ovhl>Vanilla: 3% on frames 1-2, 2% on frames 3-9, 1.4% from frame 10 onwards.</ovhl>
  * <ovhl>WuBor: 3.5% on frames 1-4, 2% from frame 5 onwards.</ovhl>
* <ovhl>Shield Stun multiplier adjusted (1.0 > 0.5).</ovhl>
* <ovhl>These changes are to ensure that blaster doesn’t lock opponents in shield after the rework.</ovhl>

### Down Special

* <buff>Now uses a single hitbox against both grounded and airborne opponents.</buff>
* <buff>Intangible frames 2-3 > 3-4.</buff>
* <buff>Reflect now begins frame 5.</buff>

<datatable>

|         | Active Frames | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Grounded opponents | 2      | 10    | 66  | 0   | 32  |
| Vanilla | 3             | Airborne opponents | 2      | 24    | 66  | 0   | 45  |
| WuBor   | 3-4           | All                | 3      | 10    | 66  | 0   | 60  |

</datatable>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.4).
* The grab box now starts further back (Z 4 > 1.4).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

## Taunts

### Up Taunt

* <funny>Now deals damage with a multihit, identical to Fire Fox’s charge hitboxes, albeit without the launcher.</funny>
  * <funny>Frame 10 - 22</funny>
  * <funny>Damage: 1.8 per hit</funny>
  * <funny>Angle: 105</funny>
  * <funny>Base Knockback: 20</funny>
  * <funny>Knockback Growth: 20</funny>
  * <funny>Fixed Knockback : 0</funny>
