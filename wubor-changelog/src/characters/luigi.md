# Luigi

*We had to do our civic duty and rework Luigi.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 97 > 94
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.096 > 0.04
* **Initial Dash Speed:** 1.815 > 1.65
* **Run Speed:** 1.65 > 1.55
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.08646 > 0.0786
* <buff>**Air Speed:** 0.77 > 0.81</buff>

## System

### Poltergust

* <nerf>We’ve removed Luigi’s access to **tether aerial (zair).**</nerf>
* Luigi no longer uses the Poltergust to grab. See [Grabs and Throws](#grabs-and-throws).

### Guard Cancel Attack

* Uses the animation of Jab 3.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-10          | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 55

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Inner                | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 2-3           | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 20  |
| Vanilla | 2-3           | Outer (vs. others)   | 2      | 361   | 20  | 0   | 20  |
| WuBor   | 2-3           | Left arm             | 3      | 90    | 0   | 20  | 100 |
| WuBor   | 2-3           | Left shoulder        | 3      | 65    | 0   | 20  | 100 |
| WuBor   | 2-3           | Right shoulder       | 3      | 50    | 0   | 20  | 100 |

</datatable>

* The hitboxes now follow Luigi's arm and shoulders.
* Jab 2 can now be started from frame 6 instead of frame 4.
* **Cancel Frame:** 19 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner     | 2      | 361   | 35  | 0   | 25  |
| Vanilla | 3-4           | Outer     | 2      | 361   | 25  | 0   | 20  |
| WuBor   | 3-4           | Right arm | 2      | 70    | 0   | 15  | 100 |
| WuBor   | 3-4           | Shoulders | 2      | 60    | 0   | 20  | 100 |

</datatable>

* The hitboxes now follow Luigi's arm and shoulders.
* Jab 3 can now be started from frame 7 instead of frame 5.
* **Cancel Frame:** 19 (unchanged)

### Up Tilt

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-10          | 6      | 100   | 8   | 0   | 150 |
| WuBor   | 5-10          | 6      | 100   | 25  | 0   | 150 |

</datatable>

* <buff>**Cancel Frame:** 28 > 26</buff>

### Down Tilt

* <nerf>Can never trip.</nerf>
* <nerf>**Cancel Frame:** 14 > 16</nerf>

## Aerials

### Neutral Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-5           | Early  | 12     | 90    | 20  | 0   | 90  |
| Vanilla | 6-31          | Late   | 6      | 80    | 20  | 0   | 100 |
| WuBor   | 3-5           | Early  | 12     | 80    | 20  | 0   | 90  |
| WuBor   | 6-31          | Late   | 6      | 80    | 20  | 0   | 100 |

</datatable>

* <ovhl>Angle always 80.</ovhl>
* **Cancel Frame:** 45 (unchanged)
* **Landing Lag:** 8 > 10

### Forward Air

* **Cancel Frame:** 24 (unchanged)
* **Landing Lag:** 13 > 15

### Back Air

* **Landing Lag:** 10 > 12

### Up Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Early  | 11     | 55    | 0   | 0   | 100 |
| Vanilla | 8-11          | Late   | 7      | 55    | 0   | 0   | 100 |
| WuBor   | 5-11          |        | 7      | 60    | 80  | 0   | 25  |

</datatable>

* **Cancel Frame:** 27 (unchanged)
* **Landing Lag:** 7 > 9

### Down Air

* **Landing Lag:** 12 > 14

## Specials

### Neutral Special

Fireball:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1-28          | Early  | 6      | 361   | 7   | 0   | 25  |
| Vanilla | 29 onwards    | Late   | 5      | 361   | 7   | 0   | 25  |
| WuBor   | 1-28          | Early  | 6      | 361   | 20  | 0   | 25  |
| WuBor   | 29 onwards    | Late   | 5      | 361   | 20  | 0   | 25  |

</datatable>

### Side Special

<ovhl>**Green Missile > Thunderhand**</ovhl>

* <ovhl>Luigi uses the Thunderhand to magnetically pull opponents in front of him inwards.</ovhl>
* <ovhl>When the Special button is no longer being held, Luigi attacks, launching foes upwards.</ovhl>
* <ovhl>Luigi can cancel the pull-in with Shield.</ovhl>
* The Shield cancel is only available while Luigi is on the ground.
* The pull is a set of windboxes that deal no damage and do not flinch. They stay out while the button is held and for the first 11 frames after it is released.
* Luigi attacks on his own if the button is held for as long as Green Missile could be charged.
* The attack is electric.

<datatable>

| Active Frames          | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------ |:----- |:--- |:--- |:--- |
| 12-15 (after release)  | 6      | 90    | 45  | 0   | 60  |

</datatable>

* **Cancel Frame:** 36 (after release)

### Up Special

Super Jump Punch (Ground):

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8             | Sweetspot | 25     | 88    | 50  | 0   | 88  |
| Vanilla | 9-23          | Sourspot  | 1      | 80    | 1   | 0   | 1   |
| WuBor   | 8             | Sweetspot | 20     | 80    | 80  | 0   | 55  |
| WuBor   | 9-23          | Sourspot  | 1      | 80    | 1   | 0   | 1   |

</datatable>

Super Jump Punch (Air):

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6             | Sweetspot | 20     | 90    | 40  | 0   | 80  |
| Vanilla | 7-23          | Sourspot  | 1      | 80    | 1   | 0   | 1   |
| WuBor   | 6             | Sweetspot | 18     | 80    | 80  | 0   | 55  |
| WuBor   | 7-23          | Sourspot  | 1      | 80    | 1   | 0   | 1   |

</datatable>

* <buff>Luigi can cancel this move at the peak of the jump (before he falls down) if the sweetspot connects.</buff>
* Can only grab the ledge from frame 24 (was frame 11 on the ground and frame 10 in the air).
* <buff>**Landing Lag:** 67 > 40</buff>

### Down Special

<ovhl>**Luigi Cyclone**</ovhl>

* <ovhl>Changed to two hits and has more horizontal movement, like Melee.</ovhl>
* <ovhl>Mashing also increases Luigi’s height more than before.</ovhl>
* No longer has the windbox that pulls opponents in.
* <nerf>No longer has intangibility at the start (was frames 4-8 on the ground and 1-7 in the air).</nerf>
* Horizontal acceleration: 0.04 > 0.1 (ground), 0.04 > 0.09 (air)
* Maximum horizontal speed: 1.1 > 1.8 (ground), 0.7 > 1.1 (air)
* Horizontal deceleration at the end of the spin: 0.045 > 0.075
* Rise per button press: 0.65 > 1.0
* Maximum rising speed: 0.85 > 1.5

Luigi Cyclone (Ground):

<datatable>

|         | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-33         | Spin (upper)            | 2      | 367   | 85  | 0   | 30  |
| Vanilla | 10-33         | Spin (lower)            | 2      | 367   | 25  | 0   | 60  |
| Vanilla | 40            | Final hit (arms)        | 4      | 70    | 85  | 0   | 140 |
| Vanilla | 40            | Final hit (body)        | 4      | 90    | 85  | 0   | 140 |
| WuBor   | 6-23          | First hit               | 8      | 90    | 80  | 0   | 30  |
| WuBor   | 37-41         | Second hit              | 12     | 90    | 50  | 0   | 80  |

</datatable>

The vanilla spin hitboxes can hit again every 6 frames.

Luigi Cyclone (Air):

<datatable>

|         | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-33         | Spin                    | 2      | 367   | 80  | 0   | 30  |
| Vanilla | 40            | Final hit (arms)        | 4      | 70    | 85  | 0   | 130 |
| Vanilla | 40            | Final hit (body)        | 4      | 89    | 85  | 0   | 130 |
| WuBor   | 6-23          | First hit               | 9      | 90    | 80  | 0   | 30  |
| WuBor   | 37-41         | Second hit              | 12     | 90    | 50  | 0   | 80  |

</datatable>

* **Cancel Frame:** 86 > 73

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

* <ovhl>All Grab and Throw animations were reverted to Smash 4.</ovhl>
* Luigi's grab is no longer a tether: the Poltergust and its plunger are not used, and the grab has a normal grab box in front of him instead.

### Grab

* Grab box active on frames 6-7 (was 14-20 with the plunger).
* The grab box is a single ground-and-air grab box (size 3.3). The vanilla close-range box was ground-only and size 3.
* <buff>**Cancel Frame:** 48 > 29</buff>

### Dash Grab

* Grab box active on frames 8-9 (was 16-22 with the plunger).
* The grab box is a single ground-and-air grab box (size 2.6). The vanilla close-range box was ground-only.
* The grab box now starts further back (Z 4 > 1.6).
* <buff>**Cancel Frame:** 52 > 36</buff>

### Pivot Grab

* Grab box active on frames 9-10 (was 17-23 with the plunger).
* The grab box is a single ground-and-air grab box (size 3.3). The vanilla close-range box was ground-only.
* <buff>**Cancel Frame:** 50 > 34</buff>

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 16            | 4.5    | 361   | 0   | 40  | 100 |

</datatable>

* **Cancel Frame:** 23

### Forward Throw

* The opponent is released on frame 13 instead of frame 15.
* <buff>**Cancel Frame:** 38 > 28</buff>

### Back Throw

* Luigi now swings the opponent around before throwing them. The swing can hit other opponents.
* The opponent is released on frame 44 instead of frame 15.

<datatable>

| Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| 13-39         | Swing (bystanders)   | 6      | 361   | 30  | 0   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 38 > 67</nerf>

### Down Throw

* The opponent is released on frame 19 instead of frame 29.
* **Cancel Frame:** 41 (unchanged)
