# Mii Swordfighter

*They fixed Gale Stab, so we fixed the rest.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 100 > 97
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.087
* **Initial Dash Speed:** 1.74 > 1.6
* **Run Speed:** 1.58 > 1.48
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.13167 > 0.1197
* **Air Friction:** 0.0038 > 0.006

## System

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
| Vanilla | 6-7           | Inner                | 3      | 361   | 27  | 0   | 25  |
| Vanilla | 6-7           | Outer (vs. fighters) | 3      | 180   | 25  | 0   | 15  |
| Vanilla | 6-7           | Outer (vs. others)   | 3      | 361   | 25  | 0   | 15  |
| WuBor   | 5-6           | Inner                | 3      | 361   | 27  | 0   | 25  |
| WuBor   | 5-6           | Outer                | 3      | 90    | 25  | 0   | 15  |

</datatable>

* **Cancel Frame:** 20 > 19

Jab 2:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Inner                | 3      | 361   | 30  | 0   | 25  |
| Vanilla | 6-7           | Outer (vs. fighters) | 3      | 180   | 25  | 0   | 15  |
| Vanilla | 6-7           | Outer (vs. others)   | 3      | 361   | 25  | 0   | 15  |
| WuBor   | 6-7           | Inner                | 3      | 361   | 30  | 0   | 25  |
| WuBor   | 6-7           | Outer                | 3      | 90    | 25  | 0   | 15  |

</datatable>

* **Cancel Frame:** 23 (unchanged)
* Jab 3 can now be started from frame 9 instead of frame 8.

### Up Tilt

* <buff>**Cancel Frame:** 33 > 31</buff>

## Smash Attacks

### Up Smash

* <buff>Every hit comes out 2 frames earlier: the first hit is active on frames 9-10 instead of 11-12, and the final hit on frames 19-20 instead of 21-22.</buff>
* <buff>**Cancel Frame:** 60 > 58</buff>

## Aerials

### Neutral Air

* <buff>The attack comes out 2 frames earlier (active frames 10-23 > 8-21).</buff>
* <buff>**Cancel Frame:** 49 > 47</buff>
* **Landing Lag:** 9 > 11
* **Autocancel Frame:** 32 > 30

### Forward Air

* **Cancel Frame:** 47 (unchanged)
* **Landing Lag:** 12 > 14

### Back Air

* <buff>The attack comes out 2 frames earlier (active frames 10-11 > 8-9).</buff>
* <buff>**Cancel Frame:** 38 > 36</buff>
* **Landing Lag:** 9 > 11
* **Autocancel Frame:** 29 > 27

### Up Air

* <buff>The attack comes out 1 frame earlier (strong hit frames 11-13 > 10-12, late hit frames 14-23 > 13-22).</buff>
* <buff>**Cancel Frame:** 45 > 44</buff>
* **Landing Lag:** 10 > 12
* **Autocancel Frame:** 30 > 29

### Down Air

* **Cancel Frame:** 59 (unchanged)
* **Landing Lag:** 18 > 20

## Specials

### Neutral Special 3 (Blurring Blade)

* <buff>**Cancel Frame:** 74 > 66 (release animation)</buff>

### Up Special 3 (Hero's Spin)

Ground:

* <buff>The strongest hit lasts 1 frame longer (frames 4-5 > 4-6).</buff>
* The weaker hits that follow each start 1 frame later (frames 6, 11 and 21 > 7, 12 and 22); the attack still ends on frame 36.
* **Cancel Frame:** 75 (unchanged)

Air:

* <buff>The fourth front hit now launches upwards, and the final hit is active for two additional frames.</buff>
* The fourth back hit launches at a lower angle.
* The other hits are unchanged.

<datatable>

|         | Active Frames | Hitbox           | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 31            | Fourth front hit | 2      | 65    | 0   | 60  | 95  |
| Vanilla | 38            | Fourth back hit  | 2      | 60    | 0   | 100 | 100 |
| Vanilla | 47-48         | Final hit        | 5      | 361   | 30  | 0   | 200 |
| WuBor   | 31            | Fourth front hit | 2      | 92    | 0   | 60  | 95  |
| WuBor   | 38            | Fourth back hit  | 2      | 35    | 0   | 100 | 100 |
| WuBor   | 47-50         | Final hit        | 5      | 361   | 30  | 0   | 200 |

</datatable>

* Can no longer grab ledges in front from frame 12. It can still grab ledges on both sides from frame 32.

### Down Special 3 (Power Thrust)

* <buff>**Cancel Frame (landing):** 40 > 25 when the aerial version lands on the ground.</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
