# Mii Brawler

*Affected by the universal minimum landing lag value of 7 and the minimum OOS frame of 5.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 94 > 90
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.12 > 0.085
* **Initial Dash Speed:** 1.87 > 1.7
* **Run Speed:** 1.92 > 1.8
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998

## System

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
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
| Vanilla | 2-3           | Inner                | 1.8    | 361   | 25  | 0   | 25  |
| Vanilla | 2-3           | Outer (vs. fighters) | 1.8    | 180   | 20  | 0   | 15  |
| Vanilla | 2-3           | Outer (vs. others)   | 1.8    | 361   | 20  | 0   | 15  |
| WuBor   | 2-3           | Inner                | 3      | 45    | 0   | 10  | 100 |
| WuBor   | 2-3           | Outer                | 3      | 80    | 0   | 15  | 100 |

</datatable>

* **Cancel Frame:** 16 (unchanged)
* Jab 2 can now be started from frame 7 instead of frame 4.

Jab 2:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Inner                | 1      | 361   | 25  | 0   | 25  |
| Vanilla | 2-3           | Outer (vs. fighters) | 1      | 180   | 25  | 0   | 20  |
| Vanilla | 2-3           | Outer (vs. others)   | 1      | 361   | 25  | 0   | 20  |
| WuBor   | 2-3           | Inner                | 2      | 45    | 25  | 0   | 25  |
| WuBor   | 2-3           | Outer                | 2      | 94    | 25  | 0   | 20  |

</datatable>

* **Cancel Frame:** 19 (unchanged)
* Rapid Jab can now be started from frame 7 instead of frame 5.

## Aerials

### Neutral Air

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 6 > 9</nerf>

### Forward Air

* **Cancel Frame:** 45 (unchanged)
* **Landing Lag:** 11 > 13

### Back Air

* **Cancel Frame:** 40 (unchanged)
* **Landing Lag:** 11 > 13

### Up Air

* **Cancel Frame:** 36 (unchanged)
* **Landing Lag:** 10 > 12

### Down Air

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 18 > 20

## Specials

### Side Special 3 (Suplex)

* The windboxes that pulled opponents in before the grab (frames 9-12) have been removed, on the ground and in the air.
* On the ground, the grab is still active from frame 13 but now lasts 3 frames longer (frames 13-21 > 13-24).
* On the ground, the small grab box that can also catch airborne opponents now sits closer to Mii Brawler (Z 8 to 2 > Z 0 to 2).
* In the air, the grab comes out 2 frames earlier and lasts longer (frames 13-21 > 11-22).
* **Cancel Frame (Ground):** 52 > 55

### Up Special 1 (Soaring Axe Kick)

* The second part of the move can now grab ledges from its frame 7 instead of frame 5.
* The descent no longer enables its ledge grab immediately; it now does so on frame 13 of the descent.

### Up Special 2 (Helicopter Kick)

* Can no longer grab ledges while rising (in vanilla it can grab ledges in front from frame 16 and on both sides from frame 32). It can now grab ledges on both sides from frame 38, after the final hit.

### Up Special 3 (Thrust Uppercut)

The ground and air versions use the same hitboxes.

<datatable>

|         | Active Frames         | Hitbox                          | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------------------- |:------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3                     | First hit (body)                | 0.8    | 80    | 0   | 170 | 100 |
| Vanilla | 3                     | First hit (front)               | 0.8    | 105   | 0   | 160 | 100 |
| Vanilla | 5-6, 8-9, 11-12       | Multi-hit (airborne opponents)  | 0.8    | 367   | 0   | 80  | 100 |
| Vanilla | 5-6, 8-9, 11-12       | Multi-hit (grounded opponents)  | 0.8    | 70    | 0   | 90  | 100 |
| Vanilla | 14                    | Multi-hit (airborne opponents)  | 0.8    | 367   | 0   | 80  | 100 |
| Vanilla | 14                    | Multi-hit (grounded opponents)  | 0.8    | 367   | 0   | 50  | 100 |
| Vanilla | 19-20                 | Final hit                       | 9      | 89    | 74  | 0   | 71  |
| WuBor   | 3                     | First hit (body)                | 0.8    | 80    | 0   | 170 | 100 |
| WuBor   | 3                     | First hit (front)               | 0.8    | 80    | 0   | 160 | 100 |
| WuBor   | 5-6, 8-9, 11-12, 14   | Multi-hit (airborne opponents)  | 0.8    | 367   | 0   | 80  | 100 |
| WuBor   | 5-6, 8-9, 11-12, 14   | Multi-hit (grounded opponents)  | 0.8    | 367   | 0   | 90  | 100 |
| WuBor   | 19-20                 | Final hit                       | 9      | 89    | 74  | 0   | 71  |

</datatable>

* Can no longer grab ledges while rising (in vanilla it can grab ledges in front from frame 10). It can still grab ledges on both sides from frame 21, after the final hit.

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

### Up Taunt

* <ovhl>Now has actual movement during the motion.</ovhl>
