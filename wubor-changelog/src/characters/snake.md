# Snake

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 106 > 102
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.116 > 0.075
* **Initial Dash Speed:** 1.76 > 1.6
* **Run Speed:** 1.595 > 1.5
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.12694 > 0.1154
* <ovhl>**Air Acceleration (Additional):** 0.02 > 0.035</ovhl>
* **Air Friction:** 0.005 > 0.006
* <ovhl>**Gravity:** 0.08 > 0.105</ovhl>
* <ovhl>**Full Hop Height:** 21.62 > 24</ovhl>

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt 2.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>Mostly reverted to Brawl knockback data.</ovhl>

Jab 1:

<datatable>

|         | Active Frames | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Near               | 2.5    | 361   | 25  | 0   | 25  |
| Vanilla | 3-4           | Mid                | 2.5    | 361   | 20  | 0   | 25  |
| Vanilla | 3-4           | Far (vs. fighters) | 2.5    | 180   | 26  | 0   | 20  |
| Vanilla | 3-4           | Far (vs. others)   | 2.5    | 361   | 20  | 0   | 20  |
| WuBor   | 3-4           | Near               | 2.5    | 361   | 0   | 30  | 100 |
| WuBor   | 3-4           | Mid                | 2.5    | 80    | 0   | 20  | 100 |
| WuBor   | 3-4           | Far                | 2.5    | 88    | 0   | 20  | 100 |
| WuBor   | 3-4           | Body               | 2.5    | 80    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 16 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Near   | 2.5    | 361   | 28  | 0   | 25  |
| Vanilla | 4-5           | Others | 2.5    | 361   | 25  | 0   | 25  |
| WuBor   | 4-5           | All    | 2.5    | 361   | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 25 (unchanged)

Jab 3:

* The hitbox values are unchanged from vanilla.
* **Active Frames:** 8-9 > 10-11
* **Cancel Frame:** 47 > 49

### Forward Tilt 1

* The hitbox values are unchanged from vanilla.
* <nerf>Startup increased.</nerf>
* <nerf>**Active Frames:** 4-5 > 8-9</nerf>
* <nerf>**Cancel Frame:** 32 > 33</nerf>

### Forward Tilt 2

* <ovhl>Damage normalized to 10 on every hitbox.</ovhl>

<datatable>

|         | Active Frames | Hitbox                   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8             | Near                     | 9      | 361   | 85  | 0   | 62  |
| Vanilla | 8             | Far (grounded opponents) | 11     | 361   | 85  | 0   | 62  |
| Vanilla | 8             | Far (airborne opponents) | 10     | 361   | 85  | 0   | 62  |
| WuBor   | 8             | All                      | 10     | 361   | 85  | 0   | 62  |

</datatable>

* **Cancel Frame:** 40 (unchanged)

### Up Tilt

* <ovhl>Startup increased.</ovhl>
* <ovhl>Damage adjusted.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Early  | 14.5   | 95    | 65  | 0   | 82  |
| Vanilla | 9-13          | Late   | 13.5   | 95    | 50  | 0   | 88  |
| WuBor   | 8-10          | Early  | 15     | 95    | 65  | 0   | 82  |
| WuBor   | 11-15         | Late   | 12     | 95    | 50  | 0   | 88  |

</datatable>

* **Cancel Frame:** 38 > 40

### Down Tilt

* <ovhl>Damage adjusted.</ovhl>
* The tipper now has the lowest hitbox priority instead of the highest.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Tipper | 12     | 80    | 60  | 0   | 62  |
| Vanilla | 6-7           | Middle | 12     | 75    | 60  | 0   | 62  |
| Vanilla | 6-7           | Inner  | 12     | 70    | 60  | 0   | 62  |
| WuBor   | 6-7           | Tipper | 13     | 80    | 60  | 0   | 62  |
| WuBor   | 6-7           | Middle | 10     | 75    | 60  | 0   | 62  |
| WuBor   | 6-7           | Inner  | 10     | 70    | 60  | 0   | 62  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

## Aerials

### Neutral Air

* <ovhl>Changed to just the last kick of his vanilla neutral air, with adjustments.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 6-9           | 10     | 67    | 25  | 0   | 90  |

</datatable>

* **Cancel Frame:** 33
* **Landing Lag:** 14

### Forward Air

* **Cancel Frame:** 70 (unchanged)
* <nerf>**Landing Lag:** 19 > 21</nerf>

### Back Air

* **Cancel Frame:** 43 (unchanged)
* <nerf>**Landing Lag:** 19 > 21</nerf>

### Up Air

* **Cancel Frame:** 48 (unchanged)
* <nerf>**Landing Lag:** 15 > 17</nerf>

### Down Air

* <ovhl>Changed to a longer-lasting version of the first kick of his vanilla down air.</ovhl>
* <ovhl>On hit, he performs the rest of vanilla down air.</ovhl>
* <ovhl>Functions similarly to Ranno’s down air from Rivals of Aether.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 14-33         | 4      | 90    | 0   | 35  | 100 |

</datatable>

* **Cancel Frame:** 52
* **Landing Lag:** 17

Follow-up kicks (on hit; frames counted from the start of the follow-up):

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 8-9           | Hit 1  | 3      | 366   | 0   | 35  | 70  |
| 15-16         | Hit 2  | 3      | 366   | 0   | 35  | 70  |
| 23-24         | Hit 3  | 6      | 70    | 70  | 0   | 60  |

</datatable>

* Snake rises slightly with each follow-up kick.
* **Cancel Frame:** 41
* **Landing Lag:** 17

## Specials

### Neutral Special

<ovhl>**Grenade**</ovhl>

* <ovhl>No longer explodes upon taking damage. Instead gets launched by the attack that hit it.</ovhl>
* <ovhl>Snake can now hit the grenade.</ovhl>
* <ovhl>The upwards grenade toss now tosses the grenade much lower.</ovhl>
* Grenades that have been thrown or dropped can no longer be picked up.

### Up Special

<ovhl>**Cypher**</ovhl>

* <ovhl>No longer has a hitbox when Snake lets go.</ovhl>
* <ovhl>Snake no longer has armor during Cypher.</ovhl>
* <ovhl>Rising acceleration increased (0.05 > 0.0625).</ovhl>
* <ovhl>Maximum vertical speed increased (1.25 > 1.3).</ovhl>
* <ovhl>Cancel frame and manual drop frame reduced (frame 41 > 19 of the rising animation).</ovhl>
* <ovhl>Maximum rising time reduced (frame 89 > 74 of the rising animation).</ovhl>
* Cypher uses its own ledge-grab box.

### Down Special

<ovhl>**C4**</ovhl>

* <ovhl>C4 now always has a reticle over it. This reticle is the same color as your player color (P1 > Red, P2 > Blue, P3 > Yellow, etc).</ovhl>
* <ovhl>C4 now has a sound effect when being placed.</ovhl>
* <ovhl>When C4 is on the last 180 frames before it explodes automatically, it will beep every 60 frames until it explodes (for a total of 3 beeps).</ovhl>
* The reticle also blinks during those last 180 frames.
* C4 now explodes automatically sooner (1600 > 1200 frames).
* <ovhl>C4 no longer randomly falls off of opponents when they get hit.</ovhl>
* <ovhl>C4 automatically falls off opponents faster (780 > 540 frames).</ovhl>
* C4 stuck to a fighter no longer transfers to other fighters that touch them.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).
* The grab box now starts further back (Z 7 > 3).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).
