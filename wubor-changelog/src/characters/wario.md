# Wario

*One day, I had a thought. “Why doesn’t Chomp charge Waft?” Now, in order to get his win condition, Wario needs to consume his opponents and… you know what I’m not finishing that thought. (Don’t forget, we also made all four of his throws do interesting new things!)*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 107 > 105
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.106 > 0.093
* **Initial Dash Speed:** 1.837 > 1.65
* **Run Speed:** 1.65 > 1.55
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10494 > 0.0954
* **Air Friction:** 0.04 > 0.022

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

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-9           | Inner  | 5      | 361   | 40  | 0   | 20  |
| Vanilla | 8-9           | Outer  | 5      | 361   | 38  | 0   | 20  |
| WuBor   | 8-9           | All    | 4      | 72    | 45  | 0   | 50  |

</datatable>

* The window to continue into Jab 2 opens later (on hit: frame 10 > 13; on whiff: frame 20 > 22).
* **Cancel Frame:** 28 > 30

Jab 2:

* **Cancel Frame:** 30 > 34

## Aerials

### Neutral Air

* **Landing Lag:** 7 > 9

### Forward Air

* **Cancel Frame:** 38 (unchanged)
* **Landing Lag:** 10 > 12

### Back Air

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 16 > 18

### Up Air

* **Cancel Frame:** 47 (unchanged)
* **Landing Lag:** 7 > 9

### Down Air

* **Cancel Frame:** 48 (unchanged)
* **Landing Lag:** 18 > 20

## Specials

### Neutral Special

* Each bite Wario lands on an opponent adds one Bite of **Wario Waft** charge (see Down Special).
* <ovhl>Eating an item or projectile using **Chomp** counts as three bites.</ovhl>

### Up Special

* Wario can only grab ledges from frame 24 onwards, when the final hit comes out (previously frame 3).

### Down Special

* <ovhl>**Wario Waft:** Now charges based on how many times Wario bites the opponent using **Chomp**.</ovhl>
  * <ovhl>0 Bites: Uncharged Waft.</ovhl>
  * <ovhl>1 Bite: Weak Waft.</ovhl>
  * <ovhl>4 Bites: Middle Waft.</ovhl>
  * <ovhl>7 Bites: Max Waft.</ovhl>
* Waft no longer charges over time.
* Bites are reset to 0 when Wario respawns.
* <ovhl>In addition, in Training Mode, pressing Down Taunt will give Wario three Bites of charge.</ovhl>

Waft also got upgraded utility:

Uncharged Waft:

* Still trips opponents, as in vanilla.
* <buff>**Cancel Frame:** 80 > 43</buff>

Weak Waft:

* <ovhl>Deals 6 damage and launches the opponent upwards. If you land the hit, Wario’s Cancel Frame is moved to frame 16.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-11         | Centre | 12     | 45    | 30  | 0   | 80  |
| Vanilla | 10-11         | Sides  | 10     | 45    | 20  | 0   | 80  |
| WuBor   | 10-11         | Centre | 6      | 85    | 90  | 0   | 50  |
| WuBor   | 10-11         | Sides  | 6      | 85    | 80  | 0   | 50  |

</datatable>

* **Cancel Frame:** 65 (unchanged), 16 on hit

Middle Waft:

* <ovhl>Deals 12 damage and gives Wario back his Double Jump and Air Dodge as long as its startup isn’t interrupted.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-11          | 20     | 45    | 50  | 0   | 68  |
| WuBor   | 8-11          | 12     | 40    | 100 | 0   | 40  |

</datatable>

* <ovhl>**Cancel Frame:** 55 > 47</ovhl>

Max Waft:

* <nerf>Damage decreased from 27/20 > 20/18.</nerf>
* The explosion comes out 3 frames earlier.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-13         | Early  | 27     | 35    | 50  | 0   | 75  |
| Vanilla | 14-29         | Late   | 20     | 80    | 0   | 0   | 100 |
| WuBor   | 9-10          | Early  | 20     | 35    | 50  | 0   | 75  |
| WuBor   | 11-26         | Late   | 18     | 80    | 0   | 0   | 75  |

</datatable>

* **Cancel Frame:** 63 > 60

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.7).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* The grab box now starts further back (Z 4 > 2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.7).

### Forward Throw

* <ovhl>Now performs a fixed knockback throw at a 65 degree angle.</ovhl>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8      | 45    | 60  | 0   | 70  |
| WuBor   | 5      | 65    | 80  | 10  | 60  |

</datatable>

* **Cancel Frame:** 55 (unchanged)

### Back Throw

* <buff>Wario can now move during his back throw.</buff>
* <ovhl>Now performs a fixed knockback throw at a 60 degree angle.</ovhl>
* Wario can be steered left and right from frame 10 until the release on frame 48.

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7      | 45    | 80  | 0   | 60  |
| WuBor   | 7      | 60    | 80  | 10  | 60  |

</datatable>

* **Cancel Frame:** 70 (unchanged)

### Up Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4      | 89    | 60  | 0   | 105 |
| WuBor   | 4      | 80    | 35  | 0   | 100 |

</datatable>

* **Cancel Frame:** 45 (unchanged)

### Down Throw

* <ovhl>Now sends at a 40 degree angle behind Wario. Allows Wario to re-grab at low percent, and sets up for tech chases after around three down throw chain-grabs.</ovhl>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7      | 130   | 80  | 0   | 18  |
| WuBor   | 2      | 140   | 70  | 0   | 95  |

</datatable>

* **Cancel Frame:** 55 > 43
