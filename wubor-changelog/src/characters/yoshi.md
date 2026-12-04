# Yoshi

*“...what, did you think I wasn’t gonna fix Egg Roll?” -Bor*

*This statement no longer makes sense because, surprise, we removed Egg Roll!*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 104 > 100
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.095 > 0.065
* **Initial Dash Speed:** 1.98 > 1.8
* **Run Speed:** 2.046 > 1.86
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.1056 > 0.096
* <ovhl>**Air Speed:** 1.344 > 1.25</ovhl>
* **Air Friction:** 0.005 > 0.007
* <ovhl>**Gravity:** 0.08 > 0.135</ovhl>
* <ovhl>**Fall Speed:** 1.29 > 1.875</ovhl>
* <ovhl>**Fast Fall Speed:** 2.064 > 3</ovhl>
* <ovhl>**Short Hop Height:** 14.43 > 17.25</ovhl>
* <ovhl>**Air Jump Height:** 51.56 > 38</ovhl>

## System

### Double Jump

* <nerf>Now has a normal Double Jump.</nerf>
* The Double Jump no longer has armor.

### Guard Cancel Attack

* Uses the animation of Jab 2.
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
| Vanilla | 3             | Inner                | 3      | 361   | 40  | 0   | 30  |
| Vanilla | 3             | Middle               | 3      | 361   | 35  | 0   | 28  |
| Vanilla | 3             | Outer (vs. fighters) | 3      | 180   | 10  | 0   | 20  |
| Vanilla | 3             | Outer (vs. others)   | 3      | 361   | 10  | 0   | 20  |
| WuBor   | 3-4           | Thigh                | 3      | 50    | 30  | 0   | 50  |
| WuBor   | 3-4           | Knee                 | 3      | 60    | 30  | 0   | 50  |
| WuBor   | 3-4           | Foot                 | 3      | 90    | 30  | 0   | 50  |

</datatable>

* The hitboxes are now attached to Yoshi’s leg.
* Jab 2 can now be started from frame 8 instead of frame 5.
* **Cancel Frame:** 18 (unchanged)

### Up Tilt

* <buff>Now properly starts on Frame 7.</buff>
* <ovhl>Angle adjusted.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-15          | 7      | 100   | 72  | 0   | 45  |
| WuBor   | 7-13          | 7      | 105   | 72  | 0   | 45  |

</datatable>

* **Cancel Frame:** 32 (unchanged)

### Down Tilt

* <ovhl>Damage and angle are now the same on every hitbox.</ovhl>
* Trip chance is now 40% on every hitbox (in vanilla it is 30% on the base and middle hitboxes).

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-10          | Base   | 5      | 28    | 67  | 0   | 30  |
| Vanilla | 8-10          | Middle | 4.5    | 28    | 67  | 0   | 30  |
| Vanilla | 8-10          | Tip    | 4      | 361   | 67  | 0   | 30  |
| WuBor   | 8-10          | All    | 4.5    | 28    | 67  | 0   | 30  |

</datatable>

* **Cancel Frame:** 24 (unchanged)

## Smash Attacks

### Down Smash

* <buff>Sourspot removed.</buff>

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-8           | Front (sweetspot) | 12     | 26    | 51  | 0   | 75  |
| Vanilla | 7-8           | Front (sourspot)  | 10     | 26    | 46  | 0   | 63  |
| Vanilla | 22-23         | Back (sweetspot)  | 12     | 26    | 51  | 0   | 83  |
| Vanilla | 22-23         | Back (sourspot)   | 10     | 26    | 44  | 0   | 75  |
| WuBor   | 7-8           | Front             | 12     | 26    | 51  | 0   | 75  |
| WuBor   | 22-23         | Back              | 12     | 26    | 51  | 0   | 83  |

</datatable>

* **Cancel Frame:** 50 (unchanged)

## Aerials

### Neutral Air

* <ovhl>Startup increased to 5.</ovhl>
* <ovhl>Active for significantly less time.</ovhl>
* Active frames: clean hit 3-4 > 5-6, mid hit 5-11 > 7-13, late hit 12-25 > 14-21.
* Damage, angle and knockback are unchanged.
* <buff>**Cancel Frame:** 45 > 37</buff>
* <nerf>**Landing Lag:** 7 > 10</nerf>
* **Autocancel Frame:** 38 > 30

### Forward Air

* **Cancel Frame:** 44 (unchanged)
* <nerf>**Landing Lag:** 12 > 16</nerf>

### Back Air

* **Cancel Frame:** 56 (unchanged)
* <nerf>**Landing Lag:** 11 > 16</nerf>

### Up Air

* <nerf>Startup increased to 7 (active frames 5-6 > 7-8).</nerf>
* Damage, angle and knockback are unchanged.
* <nerf>**Cancel Frame:** 37 > 39</nerf>
* <nerf>**Landing Lag:** 8 > 13</nerf>
* <nerf>**Autocancel Frame:** 31 > 33</nerf>

### Down Air

* <nerf>Deals only 5 hits.</nerf>
* <nerf>Can reverse hit.</nerf>
* Damage and angle are now the same on every hitbox of a hit.

<datatable>

|         | Active Frames            | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------------------ |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-26 (every 2 frames)   | Hits 1-6 (center)  | 2.3    | 367   | 5   | 0   | 80  |
| Vanilla | 16-26 (every 2 frames)   | Hits 1-6 (sides)   | 1.8    | 367   | 5   | 0   | 80  |
| Vanilla | 28-38 (every 2 frames)   | Hits 7-12 (center) | 1.9    | 367   | 5   | 0   | 100 |
| Vanilla | 28-38 (every 2 frames)   | Hits 7-12 (sides)  | 1.4    | 367   | 5   | 0   | 100 |
| Vanilla | 41                       | Final hit (center) | 2.8    | 80    | 55  | 0   | 179 |
| Vanilla | 41                       | Final hit (sides)  | 2.8    | 40    | 55  | 0   | 179 |
| WuBor   | 14-18                    | Hit 1              | 3.5    | 367   | 5   | 0   | 80  |
| WuBor   | 19-23                    | Hit 2              | 3.5    | 367   | 5   | 0   | 80  |
| WuBor   | 24-28                    | Hit 3              | 3.5    | 367   | 5   | 0   | 80  |
| WuBor   | 29-33                    | Hit 4              | 3.5    | 367   | 5   | 0   | 80  |
| WuBor   | 34-37                    | Final hit          | 5      | 75    | 55  | 0   | 125 |

</datatable>

Landing hit:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | 1      | 361   | 65  | 0   | 100 |
| WuBor   | 2             | 1.5    | 40    | 65  | 0   | 100 |

</datatable>

* <buff>**Cancel Frame:** 57 > 53</buff>
* **Autocancel Frame:** 50 > 46

## Specials

### Side Special

<ovhl>**Egg Roll > Egg Toss**</ovhl>

* <ovhl>Moved from Up Special to Side Special.</ovhl>
* <ovhl>Yoshi always hops when used, even on the ground and when used multiple times.</ovhl>
* <ovhl>The hop happens when Yoshi throws the egg instead of when the move starts.</ovhl>
* <ovhl>Yoshi’s gravity is now unmodified during the move.</ovhl>
* The egg is thrown on frame 16, as in vanilla.
* **Cancel Frame:** 56 (same as vanilla Egg Toss)

### Up Special

<ovhl>**Egg Toss > Flutter Jump**</ovhl>

* <ovhl>Up Special is now a unique command jump recreated from Yoshi’s Island.</ovhl>
* <ovhl>Yoshi starts the move by canceling his vertical momentum and dipping downwards.</ovhl>
* <ovhl>Yoshi begins to rise as Special is being held.</ovhl>
* <ovhl>Releasing Special while Yoshi is rising cancels the rise.</ovhl>
* <ovhl>Yoshi cannot use Flutter Jump unless he touches the ground, or if he performs a Double Jump.</ovhl>
* Yoshi accelerates upwards from frame 7 to frame 30, then falls with half of his normal gravity until the move ends.
* The move can be ended by releasing Special from frame 15 onwards; if Special was released earlier, it ends on frame 15.
* From frame 15, Yoshi can grab ledges even while rising.
* Horizontal air speed is limited to 80% of Yoshi’s normal air speed during the move.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The tongue’s ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.5).
* The close-range grab box in front of Yoshi’s body is unchanged.

### Dash Grab

* The tongue’s ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
* The close-range grab box in front of Yoshi’s body now starts further back (Z 9 > 4.5).

### Pivot Grab

* The tongue’s ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.5).
* The close-range grab box behind Yoshi’s body is unchanged.
