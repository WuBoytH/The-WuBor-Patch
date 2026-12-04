# Richter [NEW]

*The intent here was to make Richter’s zoning tools more aggressively oriented, while giving him slower normals designed to play off them, alongside improved air mobility counteracted by shorter range. This should reflect Richter’s more mobile vampire hunting style from Symphony of the Night.*

## Stats

* **Air Dash Tier:** Bad
* <nerf>**Weight:** 107 > 94</nerf>
* **Jump Squat:** 3 > 4 frames
* <nerf>**Walk Speed:** 0.76 > 0.7</nerf>
* <ovhl>**Walk Acceleration (Base):** 0.1 > 1.0</ovhl>
* <ovhl>**Walk Acceleration (Additional):** 0.3 > 0.1</ovhl>
* **Walk Slow Speed Multiplier:** 0.2 > 0.25
* **Walk Middle Ratio:** 0.5 > 0.57
* **Walk Fast Ratio:** 0.75 > 0.78
* <nerf>**Initial Dash Speed:** 1.73 > 1.6</nerf>
* **Run Speed:** 1.52 > 1.48
* **Run Acceleration (Base):** 0.04 > 0.08
* **Initial Horizontal Jump Speed:** 0.8 > 0.7
* **Horizontal Jump Speed Multiplier:** 0.8 > 0.7
* <nerf>**Air Jump Horizontal Speed Multiplier:** 0.8 > 0.4</nerf>
* **Initial Jump Height:** 12 > 13
* <ovhl>**Full Hop Height:** 30 > 25</ovhl>
* <ovhl>**Short Hop Height:** 18 > 15</ovhl>
* <ovhl>**Air Jump Height:** 29 > 27</ovhl>
* <buff>**Air Speed:** 0.94 > 1.12</buff>
* <nerf>**Air Acceleration (Base):** 0.01 > 0.005</nerf>
* **Air Acceleration (Additional):** 0.02 > 0.025
* **Air Friction:** 0.02 > 0.006
* **Vertical Air Friction:** 0.015 > 0.00375
* **Landing Speed Friction:** 0.06 > 0.04
* <buff>**Wall Jump:** No > Yes</buff>

## System

### Whip

* All Whip Attacks use the aura effect when hitting with the spike ball.
* Forward Tilt, Forward Air, and Up Smash also have slightly reduced range.

### Whip Dangle

* <ovhl>Pressing Special while in Shield will perform the Whip Dangle. You’ll need to quickly hold the Attack button after to keep holding out the whip.</ovhl>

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

### Jab 1

* <ovhl>Is now his Spin Kick from Symphony of the Night. Only hits in front of him.</ovhl>
* Holding Attack no longer leads into the Whip Dangle.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 5-7           | Foot   | 4      | 70    | 0   | 40  | 100 |
| 5-7           | Knee   | 4      | 80    | 0   | 40  | 100 |

</datatable>

* Jab 2 can be performed from frame 10.
* **Cancel Frame:** 28

### Jab 2

* <ovhl>Is now a reverse kick following up from Jab 1.</ovhl>
* The rapid jab has been removed.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 8-9           | 5      | 20    | 50  | 0   | 60  |

</datatable>

* **Cancel Frame:** 36

### Dash Attack

* <ovhl>Is now a two-hit attack based on Eltnum's 421B (Cutting Sync)</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 16-18         | Hit 1  | 4      | 90    | 0   | 30  | 100 |
| 19-21         | Hit 2  | 8      | 77    | 60  | 0   | 40  |

</datatable>

* **Cancel Frame:** 41

### Forward Tilt

* <nerf>Damage slightly reduced.</nerf>
* <nerf>Range slightly reduced (the tip reaches 3 units less far).</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-13         | Tip    | 12     | 361   | 65  | 0   | 65  |
| Vanilla | 12-13         | Whip   | 10     | 361   | 65  | 0   | 65  |
| Vanilla | 12-13         | Arm    | 2      | 361   | 65  | 0   | 65  |
| WuBor   | 12-13         | Tip    | 11     | 361   | 65  | 0   | 65  |
| WuBor   | 12-13         | Whip   | 8      | 361   | 65  | 0   | 65  |
| WuBor   | 12-13         | Arm    | 2      | 361   | 65  | 0   | 65  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

### Up Tilt

* <ovhl>Is now a multihit move that ends with a vertical launcher.</ovhl>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-22         | Whip      | 10     | 93    | 88  | 0   | 57  |
| Vanilla | 10-22         | Arm       | 2      | 93    | 88  | 0   | 82  |
| WuBor   | 15-26         | Multi-hit | 2      | 367   | 0   | 10  | 57  |
| WuBor   | 27            | Launcher  | 5      | 87    | 88  | 0   | 57  |

</datatable>

The multi-hit can hit again every 4 frames.

* <nerf>**Cancel Frame:** 38 > 43</nerf>

### Down Tilt

* <ovhl>Richter performs a leg sweep that pops the opponent upwards onto platforms.</ovhl>
* The slide and its follow-up kick have moved to Down Special.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 6-9           | 8      | 74    | 40  | 0   | 70  |

</datatable>

* **Cancel Frame:** 28

## Smash Attacks

### Forward Smash

* <nerf>Startup increased: active frames 24-25 > 28-29.</nerf>
* <buff>**Cancel Frame:** 63 > 58</buff>

### Up Smash

* <nerf>Range reduced (the tip reaches 6 units less high).</nerf>
* **Cancel Frame:** 54 (unchanged)

### Down Smash

* The front hit no longer has its tip hitbox, reducing its range.
* The back hit has a new tip hitbox that reaches further.

<datatable>

|         | Active Frames | Hitbox           | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14-15         | Front (close)    | 12     | 48    | 65  | 0   | 82  |
| Vanilla | 14-15         | Front (middle)   | 14     | 48    | 65  | 0   | 82  |
| Vanilla | 14-15         | Front (tip)      | 16     | 48    | 65  | 0   | 82  |
| Vanilla | 20-21         | Back (close)     | 12     | 48    | 65  | 0   | 87  |
| Vanilla | 20-21         | Back (middle)    | 14     | 48    | 65  | 0   | 87  |
| Vanilla | 20-21         | Back (tip)       | 16     | 48    | 65  | 0   | 87  |
| WuBor   | 14-15         | Front (close)    | 12     | 48    | 65  | 0   | 82  |
| WuBor   | 14-15         | Front (tip)      | 14     | 48    | 65  | 0   | 82  |
| WuBor   | 20-21         | Back (close)     | 12     | 48    | 65  | 0   | 87  |
| WuBor   | 20-21         | Back (middle)    | 14     | 48    | 65  | 0   | 87  |
| WuBor   | 20-21         | Back (far)       | 16     | 48    | 65  | 0   | 87  |
| WuBor   | 20-21         | Back (tip)       | 18     | 48    | 65  | 0   | 87  |

</datatable>

* **Cancel Frame:** 56 (unchanged)

## Aerials

### Neutral Air

* <ovhl>Is also the Spin Kick from Symphony of the Night. This one has a stronger hitbox behind him.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 5-8           | Early  | 6      | 361   | 40  | 0   | 40  |
| 10-15         | Late   | 8      | 38    | 40  | 0   | 60  |

</datatable>

* **Cancel Frame:** 36
* **Landing Lag:** 8

### Forward Air

* Applies to all angles.
* <nerf>Range slightly reduced (the tip reaches 4 units less far).</nerf>
* <nerf>Tether range reduced: -18 units horizontally, -12 units on both vertical sides</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14            | Tip    | 12     | 361   | 80  | 0   | 55  |
| Vanilla | 14            | Whip   | 10     | 361   | 80  | 0   | 55  |
| Vanilla | 14            | Arm    | 2      | 361   | 80  | 0   | 55  |
| WuBor   | 14-15         | Tip    | 12     | 45    | 80  | 0   | 55  |
| WuBor   | 14-15         | Whip   | 10     | 45    | 80  | 0   | 55  |
| WuBor   | 14-15         | Arm    | 2      | 45    | 80  | 0   | 55  |

</datatable>

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 10 > 16</nerf>

### Back Air

* Applies to all angles.
* <nerf>Tether range reduced: -10 units horizontally and on both vertical sides</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14-15         | Tip    | 12     | 361   | 70  | 0   | 70  |
| Vanilla | 14-15         | Whip   | 10     | 361   | 70  | 0   | 70  |
| Vanilla | 14-15         | Arm    | 2      | 361   | 70  | 0   | 70  |
| WuBor   | 15-16         | Tip    | 12     | 361   | 70  | 0   | 70  |
| WuBor   | 15-16         | Whip   | 10     | 361   | 70  | 0   | 70  |
| WuBor   | 15-16         | Arm    | 2      | 361   | 70  | 0   | 70  |

</datatable>

* <nerf>**Cancel Frame:** 40 > 41</nerf>
* <nerf>**Landing Lag:** 10 > 16</nerf>
* <nerf>**Autocancel Frame:** 28 > 30</nerf>

### Up Air

* <nerf>Startup increased: active frames 14-16 > 15-17.</nerf>
* <nerf>Tether range reduced: -15 units on both horizontal sides</nerf>
* <nerf>**Cancel Frame:** 40 > 41</nerf>
* <nerf>**Landing Lag:** 10 > 12</nerf>
* <nerf>**Autocancel Frame:** 28 > 29</nerf>

### Down Air

* <ovhl>Is now an axe kick heavily based on Rock Howard's j.HK.</ovhl>

<datatable>

| Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| 10            | Leg and heel | 7      | 45    | 40  | 0   | 90  |
| 11-14         | Heel (spike) | 12     | 300   | 60  | 0   | 20  |
| 11-14         | Leg          | 7      | 45    | 40  | 0   | 90  |
| 15-20         | Late         | 5      | 45    | 30  | 0   | 75  |

</datatable>

* **Cancel Frame:** 39
* **Landing Lag:** 12

## Specials

### Neutral Special

**Axe > Holy Water**

* <ovhl>Richter now throws Holy Water downwards.</ovhl>
* The Holy Water is thrown on frame 17.
* Throw angle: -16 (ground) / -48 (air) > -45. Throw speed: 2.5 > 3.0.
* <ovhl>If performed in the air, the move land cancels during the entire animation.</ovhl>
* <ovhl>Holy Water now disappears sooner before bursting into flames (75 > 60 frames).</ovhl>
* <ovhl>Holy Water's flame pillar now travels faster (speed 0.95).</ovhl>
* <ovhl>Holy Water's flame pillar is now a single hit launcher.</ovhl>
* The flame pillar lasts 55 > 60 frames.

<datatable>

| Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------------ |:------ |:----- |:--- |:--- |:--- |
| Flame pillar | 6      | 80    | 50  | 0   | 60  |

</datatable>

* **Cancel Frame:** 67 > 36

### Side Special

**Cross > Blade Dash**

* <ovhl>Blade Dash is moved to Side Special. When performed in the air, Richter can act afterwards, though it has more endlag.</ovhl>
* <ovhl>If he is in the air, Richter begins falling during the endlag of the move. Richter can land cancel during this, though he takes 20 frames of landing lag.</ovhl>
* <ovhl>Richter can perform this once in the air unless he gets hit.</ovhl>

<datatable>

| Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| 10-24         | Multi-hit (front, upper)  | 1.5    | 10    | 55  | 0   | 10  |
| 10-24         | Multi-hit (front, lower)  | 1.5    | 40    | 50  | 0   | 10  |
| 10-24         | Multi-hit (back)          | 1.5    | 367   | 70  | 0   | 10  |
| 25-26         | Finisher                  | 4.5    | 47    | 70  | 0   | 90  |

</datatable>

The multi-hit can hit again every 3 frames.

* **Cancel Frame:** 55 (ground), 59 (air)
* **Landing Lag:** 20 (when landing from frame 27 onwards)

### Up Special

* <buff>No longer puts Richter into the Special Fall state. He must get hit, land safely on the ground, or grab ledge in order to Uppercut again.</buff>
* <ovhl>The launching hitbox angle and knockback was changed to a weak outwards launch to allow for easier follow-ups.</ovhl>
* <nerf>Startup increased.</nerf>
* <nerf>Vertical distance decreased if performed in the air.</nerf>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6             | Initial   | 2      | 95    | 0   | 155 | 100 |
| Vanilla | 9-20          | Multi-hit | 1.5    | 367   | 0   | 80  | 100 |
| Vanilla | 21            | Launcher  | 6      | 61    | 85  | 0   | 86  |
| WuBor   | 9             | Initial   | 2      | 95    | 0   | 155 | 100 |
| WuBor   | 12-23         | Multi-hit | 1.5    | 367   | 0   | 80  | 100 |
| WuBor   | 24            | Launcher  | 6      | 45    | 85  | 0   | 30  |

</datatable>

* **Cancel Frame:** 46

### Down Special

**Holy Water > Slide Kick / Dive Kick**

* <ovhl>On the ground, Richter performs his Slide Kick. Pressing Jump has him perform his Slide Kick Jump.</ovhl>
* <ovhl>In the air, Richter performed his Dive Kick.</ovhl>
* Holding forward during the startup of Dive Kick makes Richter dive diagonally instead of straight down.
* <ovhl>If Slide Kick Jump / Dive Kick hits, the opponent is popped upwards and Richter will perform a backflip. Richter is actionable quickly during the backflip.</ovhl>
  * <ovhl>If Richter hits a Shield / Counter, Richter will instead bounce off of the shield with higher endlag.</ovhl>

Slide Kick:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 7-23          | 5      | 50    | 50  | 0   | 40  |

</datatable>

* Slide Kick Jump can be performed on frames 8-27.
* **Cancel Frame:** 45

Slide Kick Jump (previously the Down Tilt follow-up):

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-19          | Early  | 7      | 361   | 90  | 0   | 55  |
| Vanilla | 20-28         | Late   | 3.5    | 50    | 60  | 0   | 40  |
| WuBor   | 11-22         | Early  | 7      | 72    | 90  | 0   | 20  |
| WuBor   | 23-31         | Late   | 3.5    | 72    | 90  | 0   | 20  |

</datatable>

* **Cancel Frame:** 44 > 41
* **Landing Lag:** 25 > 20

Dive Kick:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 16-39         | 7      | 72    | 90  | 0   | 20  |

</datatable>

* **Cancel Frame:** 52
* Landing during the dive (frames 16-49) uses a unique landing animation with a Cancel Frame of 20. Landing at any other point of the move has 15 frames of landing lag.

Bounce:

* On hit, the backflip has a Cancel Frame of 20.
* On shield, the bounce lasts 28 frames and cannot be canceled. Landing during it has 15 frames of landing lag.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Back Throw

* <buff>**Cancel Frame:** 42 > 35</buff>

### Up Throw

* Uses a new animation. Richter no longer hits the opponent with the whip (previously a 6 damage hit before the 4 damage throw).
* The opponent is released on frame 10.

<datatable>

| Damage | Angle | BKB | FKB | KBG |
|:------ |:----- |:--- |:--- |:--- |
| 4      | 95    | 70  | 0   | 45  |

</datatable>

* **Cancel Frame:** 28

### Down Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8      | 57    | 80  | 0   | 65  |
| WuBor   | 8      | 57    | 75  | 0   | 65  |

</datatable>

* **Cancel Frame:** 40 (unchanged)

## Taunts

### Up Taunt

* <funny>**U.Taunt:** ????</funny>
  * <funny>Frame 23 - 46, 47 - 48</funny>
  * <nerf>FAF: 50 > 59</nerf>
