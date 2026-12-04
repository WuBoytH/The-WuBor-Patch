# Wolf

*So why exactly does he have a frame 2 airdodge in the first place?*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 92 > 90
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.075
* **Initial Dash Speed:** 2.09 > 1.85
* **Run Speed:** 1.54 > 1.45
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998
* **Air Friction:** 0.004 > 0.007

## System

### Air Dodge

* <nerf>Intangibility is now one frame later (frames 2-26 > 3-27).</nerf>

### Guard Cancel Attack

* Uses the animation of Forward Throw.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4             | Inner                | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 4             | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 20  |
| Vanilla | 4             | Outer (vs. others)   | 2      | 361   | 20  | 0   | 20  |
| WuBor   | 4-5           | All                  | 2      | 70    | 25  | 0   | 25  |

</datatable>

* The hitboxes are larger (sizes 1.6/1.8/2.2 > 3.0/3.5).
* Jab 2 can be started from frame 10 instead of frame 6.
* **Cancel Frame:** 22 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4             | Inner  | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 4             | Outer  | 2      | 361   | 20  | 0   | 20  |
| WuBor   | 4             | All    | 2      | 70    | 25  | 0   | 25  |

</datatable>

* The hitboxes are larger (sizes 2.0/2.5/3.0 > 3.0/3.5).
* Jab 3 can be started from frame 10 instead of frame 6.
* **Cancel Frame:** 22 (unchanged)

Jab 3:

* Active for one more frame (frame 4 > frames 4-5). Hitbox values are unchanged.
* **Cancel Frame:** 35 (unchanged)

### Up Tilt

* <ovhl>Animation swapped with Up Throw.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-15          | 8      | 80    | 40  | 0   | 110 |

</datatable>

* **Cancel Frame:** 34

### Down Tilt

* <buff>**Cancel Frame:** 28 > 25</buff>

## Smash Attacks

### Forward Smash

* <buff>Can now be angled.</buff>
* Angled up, the launch angle is 44; angled down, it is 0. Damage and knockback are the same as the unangled version, which is unchanged.

### Down Smash

* <nerf>**Cancel Frame:** 44 > 49</nerf>

## Aerials

### Neutral Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-9           | Early  | 12     | 361   | 30  | 0   | 75  |
| Vanilla | 10-26         | Late   | 8      | 361   | 0   | 0   | 100 |
| WuBor   | 7-9           | Early  | 11     | 361   | 30  | 0   | 75  |
| WuBor   | 10-26         | Late   | 8      | 361   | 0   | 0   | 100 |

</datatable>

* **Cancel Frame:** 43 (unchanged)
* **Landing Lag:** 9 > 11

### Forward Air

* **Cancel Frame:** 41 (unchanged)
* **Landing Lag:** 10 > 12

### Back Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-15         | Foot   | 15     | 361   | 37  | 0   | 96  |
| Vanilla | 13-15         | Leg    | 13     | 361   | 37  | 0   | 96  |
| Vanilla | 13-15         | Body   | 11     | 361   | 37  | 0   | 96  |
| WuBor   | 13-15         | Foot   | 14     | 361   | 37  | 0   | 90  |
| WuBor   | 13-15         | Leg    | 12     | 361   | 37  | 0   | 90  |
| WuBor   | 13-15         | Body   | 10     | 361   | 37  | 0   | 90  |

</datatable>

* **Cancel Frame:** 45 (unchanged)
* **Landing Lag:** 15 > 17
* <nerf>**Autocancel Frame:** 19 > 25</nerf>

### Up Air

* **Cancel Frame:** 39 (unchanged)
* **Landing Lag:** 10 > 12

### Down Air

* <ovhl>Damage normalized to 14.</ovhl>
* <ovhl>The lower hitbox is smaller (size 7.0 > 6.0).</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-17         | Upper  | 13     | 270   | 6   | 0   | 90  |
| Vanilla | 16-17         | Lower  | 15     | 270   | 6   | 0   | 90  |
| WuBor   | 16-17         | All    | 14     | 270   | 6   | 0   | 90  |

</datatable>

* **Cancel Frame:** 54 (unchanged)
* <ovhl>**Landing Lag:** 19 > 17</ovhl>

## Specials

### Neutral Special

* <ovhl>Holding Up or Down before frame 8 allows Wolf to angle his blaster.</ovhl>
* <ovhl>In the air, Wolf will now perform a small hop when the blaster is fired.</ovhl>
* <ovhl>Wolf can now land-cancel his Blaster. Landing after the shot has been fired (frame 16 onwards) puts him into his normal landing.</ovhl>
* <nerf>Projectile travel speed slightly decreased (2.6 > 2.4).</nerf>
* The projectile lasts longer (35 > 45 frames).
* <nerf>Bayonet hitbox damage reduced (7 > 2).</nerf>

Bayonet:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-19         | 7      | 60    | 80  | 0   | 37  |
| WuBor   | 15-19         | 2      | 60    | 80  | 0   | 37  |

</datatable>

Projectile (frames counted from when it is fired):

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1-6           | 6      | 40    | 0   | 35  | 120 |
| Vanilla | 7-20          | 8      | 40    | 0   | 40  | 120 |
| Vanilla | 21-35         | 7      | 40    | 0   | 30  | 120 |
| WuBor   | 1-6           | 6      | 60    | 0   | 40  | 120 |
| WuBor   | 7-20          | 8      | 60    | 0   | 50  | 120 |
| WuBor   | 21-42         | 7      | 60    | 0   | 40  | 120 |
| WuBor   | 43-45         | 6      | 60    | 0   | 30  | 120 |

</datatable>

* **Cancel Frame:** 53 (unchanged)

Bayonet Swipe:

* <buff>On the ground, pressing Shield before frame 8 has Wolf only perform the bayonet swipe. Has significantly less endlag than firing the blaster.</buff>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 11-14         | 7      | 60    | 80  | 0   | 37  |

</datatable>

* **Cancel Frame:** 31

### Side Special

* <buff>Can cancel the move from frame 18 of the ending if the attack hit. If you press nothing, Wolf still goes into free-fall.</buff>
* <nerf>No longer spikes.</nerf>
* Can grab ledges earlier after the attack (frame 7 > 4 of the ending).

<datatable>

|         | Active Frames | Hitbox                               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Sweet spot (airborne opponents only) | 20     | 270   | 20  | 0   | 100 |
| Vanilla | 2-3           | Sour spot                            | 15     | 28    | 30  | 0   | 85  |
| WuBor   | 2-3           | All                                  | 15     | 28    | 30  | 0   | 85  |

</datatable>

### Up Special

* <buff>**Landing Lag:** 36 > 28</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.4).
* The grab box now starts further back (Z 4 > 1.4).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

### Up Throw

* <ovhl>Animation swapped with Up Tilt.</ovhl>
* The opponent is released on frame 12.

<datatable>

| Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------ |:------ |:----- |:--- |:--- |:--- |
| Hit    | 10     | 80    | 30  | 0   | 120 |
| Throw  | 2      | 80    | 75  | 0   | 110 |

</datatable>

* **Cancel Frame:** 50
