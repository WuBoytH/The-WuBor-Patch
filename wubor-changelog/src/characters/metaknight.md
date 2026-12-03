# Meta Knight

*Meta Knight was an overly linear rushdown fighter with some really awkward hitboxes, paired with the best recovery in the game and a few very situational killer combos. This changes Meta Knight’s movement and hitboxes to make him more versatile on stage, and shifts his design focus towards setting up for his powerful edge-guarding game.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 80 > 75
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.097 > 0.075
* **Initial Dash Speed:** 2.211 > 2.0
* **Run Speed:** 2.09 > 1.9
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10428 > 0.0948
* <buff>**Gravity:** 0.11 > 0.135</buff>
* <ovhl>**Air Jump Height:** 28.93 > 30</ovhl>
* <nerf>**Total Jumps:** 6 > 4</nerf>
* <ovhl>**Aerial Jump Heights** increased by 1.2x.</ovhl> (Rising speed of each successive air jump: 2.2 / 2.1 / 2.0 / 1.88 / 1.75 > 2.64 / 2.52 / 2.4 / 2.256 / 2.1)

## System

### Guard Cancel Attack

* Uses the animation of the Rapid Jab finisher.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>**Now has a Jab 1, 2, and 3**. Jab 3 transitions into Rapid Jab.</ovhl>
* <ovhl>**Jab 2** and **3** combo from Jab 1, of course.</ovhl>

Jab 1:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 5-6           | Inner  | 1.5    | 361   | 40  | 0   | 10  |
| 5-6           | Outer  | 1.5    | 361   | 25  | 0   | 20  |

</datatable>

* **Cancel Frame:** 19

Jab 2:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 8             | 1.5    | 361   | 25  | 0   | 20  |

</datatable>

* **Cancel Frame:** 29

Jab 3:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-11          | 3      | 361   | 60  | 10  | 10  |

</datatable>

* **Cancel Frame:** 29

Rapid Jab:

* <ovhl>**Rapid Jab**’s startup now has Meta Knight dash forwards before starting his slashes.</ovhl>

<datatable>

|         | Active Frames | Hitbox   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Every 3 frames | Each hit | 1      | 361   | 10  | 0   | 30  |
| Vanilla | 3             | Finisher | 2      | 361   | 60  | 0   | 140 |
| WuBor   | Every 3 frames | Each hit | 0.6    | 361   | 10  | 0   | 30  |
| WuBor   | 8             | Finisher | 4      | 361   | 60  | 0   | 140 |

</datatable>

* **Cancel Frame (Finisher):** 31 > 30

### Dash Attack

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-11          | Tip    | 7      | 60    | 65  | 0   | 107 |
| Vanilla | 7-11          | Middle | 7      | 70    | 65  | 0   | 107 |
| Vanilla | 7-11          | Inner  | 6      | 80    | 67  | 0   | 107 |
| WuBor   | 7-11          | All    | 7      | 70    | 65  | 0   | 100 |

</datatable>

* **Cancel Frame:** 33 (unchanged)

### Forward Tilt

* <ovhl>Is now based on an old move of his from the original Meta Knightmare. A large, frame 9 button.</ovhl>
* No longer a three-part combo; it is a single attack.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 9-10          | 7      | 35    | 30  | 0   | 97  |

</datatable>

* **Cancel Frame:** 27

### Up Tilt

* <buff>Sourspot hitbox properties now match the sweetspot. (The late hit is still weaker.)</buff>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-14          | Sweetspot  | 7      | 95    | 60  | 0   | 90  |
| Vanilla | 8-10          | Sourspot   | 6      | 95    | 60  | 0   | 90  |
| Vanilla | 11-14         | Late       | 5      | 85    | 35  | 0   | 120 |
| WuBor   | 8-14          | Sweetspot  | 7      | 95    | 60  | 0   | 90  |
| WuBor   | 8-10          | Sourspot   | 7      | 95    | 60  | 0   | 90  |
| WuBor   | 11-14         | Late       | 5      | 85    | 35  | 0   | 120 |

</datatable>

* <buff>**Cancel Frame:** 35 > 33</buff>

### Down Tilt

* <ovhl>Is now a sliding sword attack. Hits 4 times, then launches.</ovhl>

<datatable>

| Active Frames | Hitbox                              | Damage | Angle | BKB | FKB | KBG |
|:------------- |:----------------------------------- |:------ |:----- |:--- |:--- |:--- |
| 7-22          | Each hit (inner)                    | 0.5    | 366   | 15  | 10  | 88  |
| 7-22          | Each hit (outer, grounded opponents only) | 0.5    | 361   | 15  | 10  | 10  |
| 23-26         | Final hit                           | 5      | 55    | 85  | 0   | 55  |

</datatable>

The multi-hit can hit again every 4 frames.

* **Cancel Frame:** 48

## Smash Attacks

### Forward Smash

* <nerf>**Cancel Frame:** 42 > 44 (It is now -8 on block, matching Mewtwo’s.)</nerf>

### Down Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4             | Front  | 10     | 35    | 50  | 0   | 77  |
| Vanilla | 9             | Back   | 13     | 35    | 50  | 0   | 78  |
| WuBor   | 6             | Front  | 10     | 35    | 50  | 0   | 80  |
| WuBor   | 11            | Back   | 13     | 35    | 50  | 0   | 80  |

</datatable>

* <nerf>**Cancel Frame:** 38 > 40</nerf>

## Aerials

### Neutral Air

* <ovhl>Sweet spot frames 6-7 > 4-6.</ovhl>
* The late hit is active on frames 7-20 (was 8-20).
* **Cancel Frame:** 44 (unchanged)
* <nerf>**Landing Lag:** 7 > 10</nerf>

### Forward Air

* <buff>Hits 1 & 2 enlarged to match the animation.</buff>

Final hit:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15            | All    | 3      | 48    | 60  | 0   | 140 |
| WuBor   | 15            | Outer  | 3      | 48    | 60  | 0   | 140 |
| WuBor   | 15            | Inner  | 3      | 48    | 60  | 0   | 100 |

</datatable>

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Back Air

* <nerf>**Landing Lag:** 11 > 14</nerf>

### Up Air

* <buff>Meta Knight’s sword now has a lingering hitbox on it for 4 frames.</buff>
* <ovhl>Intended to be balanced around MK’s higher gravity preventing proper ladder combos.</ovhl>

<datatable>

|         | Active Frames | Hitbox           | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6             | Front and centre | 4      | 67    | 30  | 0   | 128 |
| Vanilla | 6             | Back             | 4      | 50    | 30  | 0   | 128 |
| WuBor   | 7             | Swing            | 6      | 45    | 45  | 0   | 100 |
| WuBor   | 7-10          | Sword            | 6      | 45    | 45  | 0   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 27 > 28</nerf>
* <nerf>**Landing Lag:** 9 > 12</nerf>
* <nerf>**Autocancel Frame:** 24 > 27</nerf>

### Down Air

* <ovhl>Has been replaced with Down Thrust. Meta Knight stalls in the air and swings his sword down, setting his opponents up to be spiked downwards. Has a landing hitbox that launches out.</ovhl>
* Meta Knight starts plunging downwards on frame 14.

<datatable>

| Active Frames       | Hitbox                                  | Damage | Angle | BKB | FKB | KBG |
|:------------------- |:--------------------------------------- |:------ |:----- |:--- |:--- |:--- |
| 7-8                 | Swing (pulls opponents below Meta Knight) | 4 | 368   | 50  | 0   | 60  |
| 14-53               | Plunge                                  | 4      | 270   | 50  | 10  | 60  |
| 1-3 (after landing) | Landing                                 | 6      | 50    | 80  | 0   | 35  |

</datatable>

* **Cancel Frame:** 59
* **Landing Lag:** 22

## Specials

### Neutral Special

<buff>**Mach Tornado**</buff>

* <buff>Returned to a multi-hit move. Can now be mashed like in previous games.</buff>
* The spin starts sooner (frame 13 > 9).
* The vanilla windbox that pulled opponents in has been removed.
* Pressing the button during the spin switches to larger, stronger hits that repeat faster.
* The ending now has a launching final hit.

<datatable>

|         | Active Frames  | Hitbox                                          | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------- |:----------------------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Spin           | Single hit                                      | 12     | 361   | 90  | 0   | 44  |
| WuBor   | Spin           | Each hit (airborne opponents)                   | 1      | 367   | 10  | 0   | 100 |
| WuBor   | Spin           | Each hit (grounded opponents)                   | 1      | 90    | 10  | 0   | 100 |
| WuBor   | Spin           | Each hit after a button press (airborne opponents) | 1.5 | 367   | 10  | 0   | 100 |
| WuBor   | Spin           | Each hit after a button press (grounded opponents) | 1.5 | 95    | 10  | 0   | 100 |
| WuBor   | 1-3 (ending)   | Final hit                                       | 3      | 70    | 55  | 0   | 170 |

</datatable>

The spin can hit again every 6 frames (every 4 frames after a button press).

* <buff>**Cancel Frame (grounded ending):** 59 > 55</buff>
* The aerial ending is also 4 frames shorter.

### Up Special

* The second slash of the aerial version launches at a lower angle (80 > 72).
* <nerf>Meta Knight can no longer grab the ledge until the second slash has ended (ground version: frame 8 > 28; aerial version: frame 14 > 21 of the loop).</nerf>
* <buff>**Landing Lag:** 30 > 24</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.4).
* The grab box now starts further back (Z 4 > 1.4).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 6             | 2      | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 12

### Forward Throw

* <buff>**Cancel Frame:** 28 > 24</buff>

### Up Throw

* <buff>**Cancel Frame:** 78 > 68</buff>
