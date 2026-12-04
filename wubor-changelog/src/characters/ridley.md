# Ridley

*What started as a small request from a friend has turned into a nice little suite of buffs.*

## Stats

* **Air Dash Tier:** Great
* <buff>**Weight:** 107 > 110</buff>
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.08 > 0.06
* **Initial Dash Speed:** 1.8 > 2.05
* **Run Speed:** 2.2 > 2.0
* **Run Acceleration (Base):** 0.04 > 0.01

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

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 2      | 361   | 30  | 0   | 20  |
| Vanilla | 4-5           | Outer (vs. fighters) | 2      | 180   | 25  | 0   | 15  |
| Vanilla | 4-5           | Outer (vs. others)   | 2      | 361   | 25  | 0   | 15  |
| WuBor   | 4-5           | All                  | 2      | 60    | 30  | 0   | 20  |

</datatable>

* **Cancel Frame:** 24 (unchanged)
* Jab 2 can now be started from frame 9 instead of frame 6.

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Inner  | 1.5    | 361   | 30  | 0   | 20  |
| Vanilla | 5-6           | Outer  | 1.5    | 361   | 25  | 0   | 20  |
| WuBor   | 5-6           | All    | 3      | 361   | 30  | 0   | 20  |

</datatable>

* **Cancel Frame:** 27 (unchanged)
* Jab 3 and the rapid jab can now be started from frame 11 instead of frame 9.

### Down Tilt

* <buff>The tip hitbox now takes priority over the base hitbox.</buff>
* <buff>The tip hitbox is larger (size 4.5 > 5.5).</buff>
* Both hitboxes sit 1 unit closer to Ridley.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-11          | Base   | 6      | 78    | 65  | 0   | 80  |
| Vanilla | 9-11          | Tip    | 9      | 80    | 65  | 0   | 80  |
| WuBor   | 9-11          | Base   | 6      | 78    | 65  | 0   | 80  |
| WuBor   | 9-11          | Tip    | 9      | 95    | 65  | 0   | 80  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

### Forward Air

* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 16 > 18</nerf>

### Back Air

* <buff>**Landing Lag:** 17 > 16</buff>

### Up Air

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

### Down Air

* <buff>The sweetspot is larger (size 3.5 > 4.5) and sits slightly higher (Y -0.5 > 0).</buff>
* <buff>Added the landing hitbox from Ganondorf’s Wizard’s Foot to the move.</buff>
* The hitbox values of the dive itself are unchanged from vanilla.

Landing hitbox:

<datatable>

| Active Frames       | Hitbox                            | Damage | Angle | BKB | FKB | KBG |
|:------------------- |:--------------------------------- |:------ |:----- |:--- |:--- |:--- |
| 2-3 (after landing) | Landing (grounded opponents only) | 8      | 80    | 80  | 0   | 35  |

</datatable>

* **Cancel Frame:** 56 (unchanged)
* <buff>**Landing Lag:** 32 > 29</buff>

## Specials

### Neutral Special

* Fireball launch angle: 30 > 0 degrees
* Fireball maximum size multiplier: 1.3 > 2.1

### Up Special

* Ridley no longer bonks off walls and ceilings during the upward, forward and backward dashes.
* <buff>**Landing Lag (forward dash):** 38 > 32</buff>
* <buff>**Landing Lag (downward dash):** 34 > 28</buff>
* <buff>**Landing Lag (special fall):** 32 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 5).
* The vanilla air-only box reached further forward than the ground-only box (Z 14 vs. 11.5); the single box ends at Z 11.5.

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4.5).
* The grab box now starts further back (Z 7 > 3.5).
* The vanilla air-only box reached further forward than the ground-only box (Z 13.75 vs. 11.5); the single box ends at Z 11.5.

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 5).
* The vanilla air-only box reached further back than the ground-only box (Z -20.5 vs. -18); the single box ends at Z -18.

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 12            | 4      | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 18
