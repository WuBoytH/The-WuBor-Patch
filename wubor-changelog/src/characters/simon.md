# Simon

*There’s a lot of stuff Simon shouldn’t be able to do, so with the help of our trusty animation team we made his moveset more whip-centric and updated a few of his specials to be more canon accurate.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 107 > 105
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.085 > 0.063
* **Walk Speed:** 0.76 > 0.78
* <buff>**Walk Acceleration (Base):** 0.1 > 1.0</buff>
* <ovhl>**Walk Acceleration (Additional):** 0.3 > 0.1</ovhl>
* <nerf>**Initial Dash Speed:** 1.73 > 1.55</nerf>
* <buff>**Run Speed:** 1.52 > 1.53</buff>
* **Initial Horizontal Jump Speed:** 0.8 > 1.0
* **Horizontal Jump Speed Multiplier:** 0.8 > 1.0
* **Air Jump Horizontal Speed Multiplier:** 0.8 > 0.75
* **Initial Jump Height:** 12 > 14.25
* <ovhl>**Full Hop Height:** 30 > 31.25</ovhl>
* <ovhl>**Short Hop Height:** 18 > 19</ovhl>
* <ovhl>**Air Jump Height:** 29 > 24</ovhl>
* <nerf>**Air Speed:** 0.94 > 0.86</nerf>
* <nerf>**Air Acceleration (Base):** 0.01 > 0.005</nerf>
* **Air Acceleration (Additional):** 0.02 > 0.025
* **Air Friction:** 0.02 > 0.006
* **Vertical Air Friction:** 0.015 > 0.00375
* <ovhl>**Gravity:** 0.085 > 0.092</ovhl>
* <ovhl>**Fall Speed:** 1.85 > 1.91</ovhl>
* <ovhl>**Fast Fall Speed:** 2.96 > 3.056</ovhl>
* **Ladder Down Air Fall (ladder_attack_lw_fall):** Yes > No

## System

### Whip

* All Whip Attacks use the fire effect when hitting with the spike ball.
* Forward Tilt, Forward Air and Back Air now all share Forward Tilt's damage change. Down Tilt deals 1 less on the spike ball and whip.
* Tether rewind time (rewind_frame): 9 > 18 frames.

### Whip Dangle

* <ovhl>Pressing Special while in Shield will perform the Whip Dangle. You’ll need to quickly hold the Attack button after to keep holding out the whip.</ovhl>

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

### Jab 1

* Now pops the opponent up with fixed knockback, and stays active longer.
* The hitboxes are larger (size 1.5-1.8 > 2.5-3.5).

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5             | Close             | 2      | 361   | 20  | 0   | 20  |
| Vanilla | 5             | Middle            | 2      | 361   | 15  | 0   | 20  |
| Vanilla | 5             | Tip (vs fighters) | 2      | 180   | 20  | 0   | 20  |
| WuBor   | 5-9           | All               | 2      | 70    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 30 (unchanged)

### Jab 2

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Close  | 2      | 361   | 30  | 0   | 25  |
| Vanilla | 3-4           | Tip    | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 3-4           | All    | 2      | 70    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 30 (unchanged)

### Dash Attack

* <ovhl>Has a new two-part Dash Attack consisting of a body tackle and a whip strike. The end of the whip strike is significantly stronger but cannot normally be confirmed into from the body tackle.</ovhl>

<datatable>

| Active Frames | Hitbox         | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------- |:------ |:----- |:--- |:--- |:--- |
| 8-12          | Tackle (lower) | 3      | 361   | 0   | 80  | 100 |
| 8-12          | Tackle (upper) | 3      | 15    | 0   | 80  | 100 |
| 29-30         | Whip (tip)     | 15     | 80    | 50  | 0   | 85  |
| 29-30         | Whip           | 7      | 65    | 100 | 0   | 30  |

</datatable>

* **Cancel Frame:** 55 > 65

### Forward Tilt

* <ovhl>Can now be angled up and down.</ovhl>
* <nerf>Damage reduced. Startup increased by 2 frames.</nerf>
* The up-angled version launches at an angle of 45.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-13         | Tip    | 12     | 361   | 65  | 0   | 65  |
| Vanilla | 12-13         | Whip   | 10     | 361   | 65  | 0   | 65  |
| Vanilla | 12-13         | Arm    | 2      | 361   | 65  | 0   | 65  |
| WuBor   | 14-15         | Tip    | 9      | 361   | 65  | 0   | 65  |
| WuBor   | 14-15         | Whip   | 7      | 361   | 65  | 0   | 65  |
| WuBor   | 14-15         | Arm    | 2      | 361   | 65  | 0   | 65  |

</datatable>

* <nerf>**Cancel Frame:** 31 > 33</nerf>

### Down Tilt

* <ovhl>Effectively a crouching Forward Tilt. Unlike Forward Tilt, the spike ball pulls opponents towards Simon.</ovhl>
* The slide and its follow-up kick have been removed.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 15-16         | Tip    | 8      | 100   | 65  | 0   | 65  |
| 15-16         | Whip   | 6      | 60    | 65  | 0   | 65  |
| 15-16         | Arm    | 2      | 60    | 65  | 0   | 65  |

</datatable>

* **Cancel Frame:** 32

## Aerials

### Forward Air

* <ovhl>Effectively an aerial Forward Tilt. Has a strong hit and a lingering late hit.</ovhl>
* Applies to all angles.
* <nerf>Damage reduced. Startup increased by 2 frames.</nerf>

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14            | Tip         | 12     | 361   | 80  | 0   | 55  |
| Vanilla | 14            | Whip        | 10     | 361   | 80  | 0   | 55  |
| Vanilla | 14            | Arm         | 2      | 361   | 80  | 0   | 55  |
| WuBor   | 16-17         | Tip         | 9      | 361   | 80  | 0   | 55  |
| WuBor   | 16-17         | Whip        | 7      | 361   | 80  | 0   | 55  |
| WuBor   | 16-17         | Arm         | 2      | 361   | 80  | 0   | 55  |
| WuBor   | 18-29         | Tip (late)  | 4      | 80    | 80  | 0   | 30  |
| WuBor   | 18-29         | Whip (late) | 3      | 80    | 80  | 0   | 30  |
| WuBor   | 18-29         | Arm (late)  | 2      | 80    | 80  | 0   | 30  |

</datatable>

* <nerf>**Cancel Frame:** 40 > 42</nerf>
* <nerf>**Landing Lag:** 10 > 14</nerf>
* <nerf>**Autocancel Frame:** 29 > 42</nerf>

### Back Air

* <ovhl>Using Back Air will instantly turn Simon around and perform Forward Air instead.</ovhl>
* Applies to all angles. See Forward Air for the hitboxes, Cancel Frame and Landing Lag.

### Up Air

* <nerf>Startup increased: active frames 14-16 > 18-20.</nerf>
* <nerf>**Cancel Frame:** 40 > 44</nerf>
* <nerf>**Landing Lag:** 10 > 14</nerf>
* <nerf>**Autocancel Frame:** 28 > 32</nerf>

### Down Air

* <ovhl>Is now a downwards whip attack that has a powerful spike on the spike ball, and a weak spike everywhere else. Cannot be used close to the ground.</ovhl>
* Simon no longer dives or bounces off the opponent.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 16-18         | Tip    | 14     | 270   | 14  | 0   | 98  |
| 16-18         | Whip   | 7      | 270   | 16  | 0   | 64  |
| 16-18         | Arm    | 1.5    | 270   | 18  | 0   | 32  |

</datatable>

* **Cancel Frame:** 54
* **Landing Lag:** 26 > 25
* **Autocancel Frame:** 47 > 30

## Specials

### Neutral Special

* <ovhl>Trying to use Axe while holding an item will throw that item instead.</ovhl>
* <ovhl>Throwing an Axe while one already exists throws nothing instead.</ovhl>
* <ovhl>Throw angles have been adjusted: 60 > 55 (neutral), 55 > 40 (holding forward), 65 > 60 (holding back).</ovhl>
* Throw speed: 2.9 > 2.5. Gravity: 0.15 > 0.13. Maximum fall speed: 2.1 > 2.0. Horizontal deceleration: 0.01 > 0.018.
* <ovhl>Lifetime increased (68 > 90 frames).</ovhl>
* <ovhl>Startup reduced: the Axe is thrown on frame 30 > 25.</ovhl>
* Rebound (hop) parameters: angle 75 > 45, random angle 35 > 0, lifetime 45 > 120 frames.

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15     | 74    | 50  | 0   | 75  |
| WuBor   | 10     | 69    | 50  | 0   | 70  |

</datatable>

* <buff>**Cancel Frame:** 67 > 62</buff>

### Side Special

* <ovhl>No longer bounces back to Simon if the Cross hits something during its initial toss.</ovhl>

### Up Special

* <ovhl>Is now a single hit attack, sending out to the side, similar to Marth’s Dolphin Slash.</ovhl>

<datatable>

|                | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla        | 6             | Initial   | 2      | 95    | 0   | 155 | 100 |
| Vanilla        | 9-20          | Multi-hit | 1.5    | 367   | 0   | 80  | 100 |
| Vanilla        | 21            | Launcher  | 6      | 61    | 85  | 0   | 86  |
| WuBor (ground) | 6-8           | Early     | 14     | 361   | 70  | 0   | 60  |
| WuBor (ground) | 9-21          | Late      | 10     | 361   | 30  | 0   | 84  |
| WuBor (air)    | 6-8           | Early     | 12     | 361   | 70  | 0   | 56  |
| WuBor (air)    | 9-21          | Late      | 8      | 361   | 30  | 0   | 80  |

</datatable>

### Down Special

* <ovhl>Simon's Holy Water is now thrown a short distance forward in an arc. This applies even when throwing Holy Water to the side as an item, giving everybody the classic throwing arc.</ovhl>
* <ovhl>Trying to use Holy Water while holding an item will throw that item instead.</ovhl>
* <ovhl>Holy Water now explodes when it hits an opponent and deals a single burst of damage. It still bounces when thrown against a shield.</ovhl>
* <ovhl>Throw angle adjusted: -16 (ground) / -48 (air) > 20. Throw speed adjusted: 2.5 > 1.2.</ovhl>
* Side throw angle as an item: 0 > 20.
* <ovhl>Startup increased: the Holy Water is thrown on frame 18 > 22.</ovhl>
* <ovhl>Thrown Bottle Lifetime increased (75 > 80 frames).</ovhl>
* <ovhl>Fire Pillar Lifetime reduced (55 > 40 frames).</ovhl>
* The bottle now breaks on the first hit (HP 6 > 15, HP lost per hit 3 > 15).

Bottle:

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2      | 60    | 0   | 44  | 100 |
| WuBor   | 2      | 90    | 0   | 65  | 100 |

</datatable>

Flames (frames counted from when the flames appear; previously a multi-hit dealing 1.4 damage per hit):

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 3-12          | 12     | 78    | 50  | 0   | 70  |
| 13-22         | 10     | 70    | 50  | 0   | 70  |
| 23-32         | 8      | 68    | 50  | 0   | 70  |
| 33-40         | 6      | 60    | 50  | 0   | 70  |

</datatable>

* <nerf>**Cancel Frame:** 46 > 50</nerf>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Up Throw

* <buff>The throw is stronger. The whip hit before it (6 damage) is unchanged.</buff>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4      | 90    | 70  | 0   | 82  |
| WuBor   | 8      | 90    | 78  | 0   | 90  |

</datatable>

* **Cancel Frame:** 57 (unchanged)

## Taunts

### Side Taunt

* <funny>**S.Taunt:** now has hitboxes along the travel path of Simon’s whip, these hitboxes are for the most part identical to his nair in all forms except timing.</funny>
  * <funny>Frame 8 - 14, 20 - 21, 23 - 30</funny>
  * <buff>FAF: 50 > 42</buff>

### Down Taunt

* <funny>**D.Taunt:** now has hitboxes along the travel path of Simon’s whip, which can spike; additionally due to animation quirks this attack always occurs to the left of Simon, making for a very unwieldy tool, despite this, the FAF is relatively low for a spiking taunt.</funny>
  * <funny>Frame 20 - 21, 22 - 26</funny>
  * <funny>Damage: 3.2/7.6</funny>
  * <funny>Angle: 361/255</funny>
  * <funny>Base Knockback: 25/50</funny>
  * <funny>Knockback Growth: 20/40</funny>
  * <nerf>FAF: 50 > 60</nerf>
