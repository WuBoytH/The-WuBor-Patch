# Bowser Jr.

*Bowser Jr. and friends’ intended niche was hard to grasp, but with these quality-of-life improvements to their projectiles and a few previously terrible hitboxes, the Koopa Kids are now pretty solid.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 108 > 105
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.085 > 0.065
* **Initial Dash Speed:** 1.76 > 1.6
* **Run Speed:** 1.566 > 1.48
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998

## System

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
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

* The hitboxes are now attached to the Clown Car’s arm instead of a fixed position in front of Bowser Jr.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 4-5           | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 4-5           | Outer (vs. others)   | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 4-6           | All                  | 3      | 361   | 10  | 0   | 50  |

</datatable>

* **Cancel Frame:** 20 (unchanged)
* Jab 2 can now be started from frame 7 instead of frame 6.

Jab 2:

* The hitboxes are now attached to the Clown Car’s arm instead of a fixed position in front of Bowser Jr.
* No longer adds 3 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner  | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 4-5           | Outer  | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 4-6           | Inner  | 2      | 70    | 24  | 0   | 50  |
| WuBor   | 4-6           | Outer  | 2      | 80    | 24  | 0   | 50  |

</datatable>

* **Cancel Frame:** 30 (unchanged)
* Rapid Jab can now be started from frame 9 at the earliest (frame 6 in vanilla).

### Forward Tilt

* <buff>**Cancel Frame:** 32 > 28</buff>

### Up Tilt

* <buff>**Cancel Frame:** 31 > 28</buff>

### Down Tilt

* <buff>**Cancel Frame:** 41 > 39</buff>

## Aerials

### Neutral Air

* <buff>The hitboxes inside Bowser Jr. now match the properties of the rest of the move.</buff>
* The late hit lasts longer, and a new final hit comes out as the Clown Car sticks out its tongue.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-8           | Inner  | 6.5    | 361   | 50  | 0   | 83  |
| Vanilla | 7-8           | Outer  | 8      | 361   | 50  | 0   | 83  |
| Vanilla | 9-13          | Inner  | 5.5    | 361   | 40  | 0   | 81  |
| Vanilla | 9-13          | Outer  | 7      | 361   | 40  | 0   | 81  |
| Vanilla | 14-19         | Inner  | 3.5    | 361   | 30  | 0   | 80  |
| Vanilla | 14-19         | Outer  | 5      | 361   | 30  | 0   | 80  |
| WuBor   | 7-8           | All    | 8      | 361   | 50  | 0   | 83  |
| WuBor   | 9-13          | All    | 7      | 361   | 40  | 0   | 81  |
| WuBor   | 14-24         | Inner  | 5      | 361   | 30  | 0   | 80  |
| WuBor   | 14-30         | Outer  | 5      | 361   | 30  | 0   | 80  |
| WuBor   | 25-30         | Tongue | 4      | 50    | 100 | 0   | 70  |

</datatable>

* **Cancel Frame:** 44 (unchanged)
* <nerf>**Landing Lag:** 9 > 12</nerf>

### Forward Air

* **Cancel Frame:** 44 (unchanged)
* <nerf>**Landing Lag:** 16 > 18</nerf>

### Up Air

* **Cancel Frame:** 26 (unchanged)
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Down Air

* **Cancel Frame:** 70 (unchanged)
* <nerf>**Landing Lag:** 15 > 17</nerf>

## Specials

### Neutral Special

* <buff>**Cancel Frame (firing):** 40 > 32, on the ground and in the air.</buff>

### Down Special

* <buff>The motion rate modifier is removed, so the Mechakoopa is released on frame 10 instead of frame 13.</buff>
* <buff>**Cancel Frame:** 68 > 54</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.2).
* The grab box now starts further back (Z 6.5 > 2.2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Down Throw

* You can now mash Attack to increase the amount of hits.
* The drill now hits every 8 frames by default instead of every 5 frames. Each Attack press during the drill shortens the interval by 1 frame, down to every 2 frames after 6 presses.
* **Cancel Frame:** 78 (unchanged)

## Taunts

### Up Taunt

* <funny>**U.Taunt:** Now deals damage with a multihit into a potent launcher.</funny>
  * <funny>Frame 25 - 44</funny>
  * <funny>Damage: 0.1 per hit</funny>
  * <funny>Angle: 367</funny>
  * <funny>Base Knockback: 25</funny>
  * <funny>Knockback Growth: 20</funny>
  * <funny>Fixed Knockback : 2</funny>
    * <funny>Frame 46 - 47</funny>
    * <funny>Damage: 7.9</funny>
    * <funny>Angle: 58</funny>
    * <funny>Base Knockback: 80</funny>
    * <funny>Knockback Growth: 60</funny>
    * <funny>Fixed Knockback : 0</funny>
* <nerf>FAF: 50 > 72</nerf>

### Down Taunt

* <funny>**D.Taunt:** Now has actual movement during the motion. Now hits opponents along the travel path of clown car with a good chance of tripping grounded opponents, air hitboxes listed second (where available).</funny>
  * <funny>Frame 28 - 37</funny>
  * <funny>Damage: 1.2</funny>
  * <funny>Angle: 361/80</funny>
  * <funny>Base Knockback: 20/30</funny>
  * <funny>Knockback Growth: 25/35</funny>
  * <funny>Fixed Knockback : 2/0</funny>
  * <funny>Trip Chance : 50/0</funny>
