# Banjo-Kazooie

*It’s finally time to remove Scrimblo Bimblo The Lovable Scrunko™ from the video game and introduce cult classic N64 icon Banjo-Kazooie. Sorry to have kept you all waiting for this round of buffs, it was \*very\* difficult to engineer from a game design perspective.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 106 > 102
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.076 > 0.05
* **Initial Dash Speed:** 1.68 > 1.5
* **Run Speed:** 2.18 > 1.98

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 57

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-6           | Inner  | 2.2    | 361   | 20  | 0   | 26  |
| Vanilla | 4-6           | Middle | 2.2    | 361   | 18  | 0   | 26  |
| Vanilla | 4-6           | Outer  | 2.2    | 180   | 30  | 0   | 24  |
| WuBor   | 4-6           | Inner  | 2.2    | 361   | 45  | 0   | 26  |
| WuBor   | 4-6           | Middle | 2.2    | 361   | 40  | 0   | 26  |
| WuBor   | 4-6           | Outer  | 2.2    | 85    | 40  | 0   | 26  |

</datatable>

* The window to continue into Jab 2 opens 2 frames later (frame 7 > 9).
* **Cancel Frame:** 28 (unchanged)

Jab 2:

* Banjo now gets a small forward boost at the start of the move.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-6           | Inner  | 2.2    | 361   | 22  | 0   | 26  |
| Vanilla | 4-6           | Middle | 2.2    | 361   | 20  | 0   | 26  |
| Vanilla | 4-6           | Outer  | 2.2    | 180   | 26  | 0   | 24  |
| WuBor   | 4-6           | Inner  | 2.2    | 361   | 45  | 0   | 26  |
| WuBor   | 4-6           | Middle | 2.2    | 361   | 40  | 0   | 26  |
| WuBor   | 4-6           | Outer  | 2.2    | 85    | 40  | 0   | 24  |

</datatable>

* **Cancel Frame:** 25 (unchanged)

Jab 3:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | 3.8    | 74    | 72  | 0   | 98  |
| WuBor   | 7-9           | 3.8    | 74    | 72  | 0   | 98  |

</datatable>

* <nerf>**Cancel Frame:** 32 > 34</nerf>

Rapid Jab:

* SDI multiplier reduced (0.6 > 0.1).

### Dash Attack

* <ovhl>Sour spot is now equal to the sweet spot.</ovhl>
* <ovhl>Now rolls off of ledges.</ovhl>
* <ovhl>Banjo will accelerate downwards at half the usual rate until he is no longer in the Dash Attack animation.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-12          | Early  | 12     | 62    | 74  | 0   | 72  |
| Vanilla | 13-20         | Late   | 8      | 62    | 58  | 0   | 42  |
| WuBor   | 9-20          | —      | 12     | 46    | 58  | 0   | 72  |

</datatable>

* **Cancel Frame:** 37 (unchanged)

### Forward Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-9           | Tip    | 9      | 46    | 42  | 0   | 82  |
| Vanilla | 7-9           | Base   | 7      | 46    | 42  | 0   | 82  |
| WuBor   | 7-9           | Tip    | 6      | 46    | 42  | 0   | 82  |
| WuBor   | 7-9           | Base   | 5      | 46    | 42  | 0   | 82  |

</datatable>

* <buff>**Cancel Frame:** 29 > 26</buff>

### Up Tilt

* <buff>Has a new first hit that consistently connects into the second hit of the move.</buff>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 11-14         | —          | 10     | 86    | 42  | 0   | 119 |
| WuBor   | 7-8           | First hit  | 1.5    | 100   | 0   | 155 | 100 |
| WuBor   | 11-14         | Second hit | 8.5    | 86    | 42  | 0   | 119 |

</datatable>

* **Cancel Frame:** 32 (unchanged)

### Down Tilt

* <buff>No longer becomes weaker late into the move.</buff>

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-17         | Tip          | 6      | 32    | 64  | 0   | 82  |
| Vanilla | 12-17         | Body         | 5      | 32    | 64  | 0   | 74  |
| Vanilla | 18-21         | Tip (late)   | 4      | 32    | 62  | 0   | 84  |
| Vanilla | 18-21         | Body (late)  | 3      | 32    | 62  | 0   | 78  |
| WuBor   | 12-21         | Tip          | 9      | 32    | 64  | 0   | 82  |
| WuBor   | 12-21         | Body         | 7      | 32    | 64  | 0   | 74  |

</datatable>

* **Cancel Frame:** 38 (unchanged)

## Aerials

### Neutral Air

* <ovhl>Is now a single hit move.</ovhl>
* <ovhl>The launch direction now depends on which side of Banjo the opponent is on, rather than the direction he is facing.</ovhl>

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle   | BKB | FKB   | KBG |
|:------- |:------------- |:----------------- |:------ |:------- |:--- |:----- |:--- |
| Vanilla | 10-29         | Looping hits (×7) | 0.8    | Various | 0   | 40-75 | 100 |
| Vanilla | 31-32         | Final hit         | 4.2    | 48      | 84  | 0     | 68  |
| WuBor   | 10-13         | Early             | 10     | 68      | 40  | 0     | 84  |
| WuBor   | 14-32         | Late              | 7      | 68      | 40  | 0     | 84  |

</datatable>

* **Cancel Frame:** 48 (unchanged)
* <buff>**Landing Lag:** 16 > 12</buff>
* <buff>**Autocancel Frame:** 39 > 37</buff>

### Forward Air

* **Cancel Frame:** 52 (unchanged)
* <nerf>**Landing Lag:** 11 > 12</nerf>

### Back Air

* **Cancel Frame:** 44 (unchanged)
* <buff>**Landing Lag:** 18 > 16</buff>

### Up Air

* <ovhl>Hitbox size reverted to the original.</ovhl>
* <ovhl>Now only hits once.</ovhl>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle   | BKB   | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:------- |:----- |:--- |:--- |
| Vanilla | 7-8           | First hit  | 1.6    | Various | 60-80 | 0   | 30  |
| Vanilla | 9-11          | Second hit | 5.8    | 76      | 42    | 0   | 94  |
| WuBor   | 7-11          | Center     | 8      | 90      | 42    | 0   | 94  |
| WuBor   | 7-8           | Sides      | 7      | 100     | 42    | 0   | 94  |

</datatable>

* **Cancel Frame:** 34 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

### Down Air

* <ovhl>The whole move will spike now instead of just the start.</ovhl>
* <ovhl>The landing hitbox now hits aerial opponents.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-17         | Early  | 10     | 270   | 20  | 0   | 86  |
| Vanilla | 18-45         | Late   | 10     | 68    | 60  | 0   | 80  |
| WuBor   | 19-33         | —      | 10     | 270   | 20  | 0   | 70  |

</datatable>

Landing hit:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1-2           | 2      | 54    | 44  | 0   | 142 |
| WuBor   | 1-2           | 2      | 41    | 44  | 0   | 142 |

</datatable>

* <buff>**Cancel Frame:** 57 > 44</buff>
* <buff>**Landing Lag:** 27 > 22</buff>
* <buff>**Autocancel Frame:** 55 > 42</buff>

## Specials

### Down Special

* <nerf>**Cancel Frame:** 45 > 48</nerf>
* <buff>Fuse duration lengthened (135 > 187).</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).
