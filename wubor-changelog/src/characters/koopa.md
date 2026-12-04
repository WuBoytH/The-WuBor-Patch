# Bowser

*Large dude? Maybe not as large as before…*

## Stats

* **Air Dash Tier:** Average
* <nerf>**Weight:** 135 > 120</nerf>
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.104 > 0.077
* **Initial Dash Speed:** 2.255 > 1.75
* **Run Speed:** 1.971 > 1.37
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.07128 > 0.0648
* <ovhl>**Gravity:** 0.125 > 0.118</ovhl>

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-14         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-8           | Inner                | 4      | 361   | 40  | 0   | 18  |
| Vanilla | 7-8           | Middle               | 4      | 361   | 35  | 0   | 18  |
| Vanilla | 7-8           | Outer (vs. fighters) | 4      | 180   | 30  | 0   | 18  |
| Vanilla | 7-8           | Outer (vs. others)   | 4      | 361   | 30  | 0   | 18  |
| WuBor   | 7-8           | Inner                | 5      | 30    | 0   | 45  | 100 |
| WuBor   | 7-8           | Middle               | 5      | 50    | 0   | 30  | 100 |
| WuBor   | 7-8           | Outer                | 5      | 85    | 0   | 18  | 100 |

</datatable>

* **Cancel Frame:** 26 (unchanged)
* Jab 2 can now be started from frame 11 instead of frame 9.

Jab 2:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-11          | 7      | 361   | 50  | 0   | 100 |
| WuBor   | 9-11          | 5      | 63    | 50  | 0   | 100 |

</datatable>

* **Cancel Frame:** 26 (unchanged)

### Dash Attack

* <buff>Sound effect of the early hit upgraded (M > L).</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 11-14         | Early  | 12     | 80    | 110 | 0   | 35  |
| Vanilla | 15-20         | Late   | 10     | 80    | 80  | 0   | 30  |
| WuBor   | 11-14         | Early  | 12     | 42    | 85  | 0   | 50  |
| WuBor   | 15-22         | Late   | 10     | 42    | 65  | 0   | 30  |

</datatable>

* <buff>**Cancel Frame:** 56 > 40</buff>

## Aerials

### Neutral Air

* <ovhl>Now a single hit instead of up to four separate hits.</ovhl>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-29          | Left arm  | 6      | 75    | 20  | 0   | 50  |
| Vanilla | 14-29         | Right arm | 6      | 75    | 20  | 0   | 100 |
| Vanilla | 18-29         | Legs      | 6      | 75    | 60  | 0   | 90  |
| WuBor   | 12-29         | All       | 12     | 75    | 40  | 0   | 70  |

</datatable>

In vanilla, each arm and each leg is a separate hit.

* **Cancel Frame:** 48 (unchanged)
* <buff>**Landing Lag:** 15 > 14</buff>
* Landing on frames 4-6 no longer causes landing lag (the landing lag window now starts on frame 7 instead of frame 4).

### Forward Air

* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 14 > 15</nerf>

### Back Air

* **Cancel Frame:** 45 (unchanged)
* <nerf>**Landing Lag:** 24 > 26</nerf>

### Up Air

* **Cancel Frame:** 45 (unchanged)
* <nerf>**Landing Lag:** 17 > 19</nerf>

### Down Air

* **Cancel Frame:** 78 (unchanged)
* <nerf>**Landing Lag:** 34 > 36</nerf>

## Specials

### Neutral Special

<ovhl>**Fire Breath > Fireball**</ovhl>

* <ovhl>Bowser now fires a signature Fireball.</ovhl>
* <ovhl>Fireball starts fully charged, but upon use it becomes a much smaller, weaker fireball.</ovhl>
* <ovhl>Takes around 12 seconds (700 frames) of not using Fireball to restore it to full strength.</ovhl>
* <ovhl>Can land cancel.</ovhl>
* The Fireball's strength recovers gradually: damage scales from 6 to 15, knockback from 0.6x to 1x, travel speed from 1 to 2 and size from 0.6x to 1.2x.
* A flame appears in Bowser's mouth once Fireball is at least half charged, and it flashes when Fireball is fully charged.
* The Fireball is released on frame 22, lasts for up to 60 frames, and bursts when it hits something or touches the stage.
* Landing during Fireball, even before it is released, cancels the move into a regular landing.

Fully charged Fireball:

<datatable>

| Active Frames          | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------ |:----- |:--- |:--- |:--- |
| Until it disappears    | 15     | 50    | 72  | 0   | 60  |

</datatable>

* **Cancel Frame:** 52

### Side Special

* <nerf>Flying Slam has more startup on the ground and in the air: the grab is active on frame 15 instead of frame 6.</nerf>
* <nerf>**Cancel Frame (on whiff):** 53 > 62</nerf>

### Up Special

* <buff>**Landing Lag:** 36 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 6).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4.8).
* The grab box now starts further forward (Z 2 > 3.8).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 6).
