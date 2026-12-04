# Shulk

*May need more nerfs eventually, but here’s some quality of life changes for Shulk.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 97 > 94
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.094 > 0.064
* **Initial Dash Speed:** 1.87 > 1.7
* **Run Speed:** 1.672 > 1.57
* **Run Acceleration (Base):** 0.011 > 0.01
* **Run Acceleration (Additional):** 0.07964 > 0.0724
* **Gravity:** 0.098 > 0.1176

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

* <ovhl>Animations and hitboxes reverted to Smash 4.</ovhl>

Jab 1:

<datatable>

| Active Frames | Hitbox   | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| 5-6           | Shoulder | 3.5    | 60    | 0   | 40  | 100 |
| 5-6           | Arm      | 3.5    | 70    | 0   | 40  | 100 |
| 5-6           | Hand     | 3.5    | 80    | 0   | 40  | 100 |

</datatable>

* **Cancel Frame:** 26

Jab 2:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 5-7           | Leg    | 3.5    | 66    | 0   | 52  | 100 |
| 5-7           | Knee   | 3.5    | 70    | 0   | 52  | 100 |
| 5-7           | Foot   | 3.5    | 80    | 0   | 52  | 100 |

</datatable>

* **Cancel Frame:** 34

Jab 3:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 12-13         | Early  | 5.3    | 50    | 60  | 0   | 100 |
| 14            | Late   | 4.2    | 70    | 70  | 0   | 100 |

</datatable>

* **Cancel Frame:** 45

## Smash Attacks

### Down Smash

* <ovhl>Added a hit on the final backswing.</ovhl>
* The first five hits are unchanged from vanilla.

New sixth hit:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 49-50         | Blade  | 4      | 361   | 60  | 0   | 90  |
| 49-50         | Tip    | 2      | 361   | 60  | 0   | 90  |

</datatable>

* **Cancel Frame:** 83 (unchanged)

## Aerials

### Neutral Air

* <ovhl>Shulk now swings the sword slower, making the move active for 8 more frames.</ovhl>
* <buff>Endlag reduced by 8 frames, keeping the move’s total length the same.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-30         | Blade  | 8.5    | 50    | 40  | 0   | 100 |
| Vanilla | 13-30         | Tip    | 7.5    | 50    | 40  | 0   | 100 |
| WuBor   | 13-38         | Blade  | 8      | 50    | 40  | 0   | 100 |
| WuBor   | 13-38         | Tip    | 7      | 50    | 40  | 0   | 100 |

</datatable>

* **Cancel Frame:** 60 (unchanged)
* <nerf>**Landing Lag:** 6 > 11</nerf>
* **Autocancel Frame:** 54 (unchanged)

### Forward Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14-18         | Blade  | 8      | 361   | 46  | 0   | 100 |
| Vanilla | 14-18         | Tip    | 6.5    | 361   | 46  | 0   | 100 |
| WuBor   | 14-18         | Blade  | 10     | 361   | 44  | 0   | 100 |
| WuBor   | 14-18         | Tip    | 8.5    | 361   | 44  | 0   | 100 |

</datatable>

* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 10 > 15</nerf>

### Back Air

* <ovhl>Ported Smash 4’s animation and hitbox placement.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 18-22         | Blade  | 12.5   | 361   | 35  | 0   | 100 |
| 21-22         | Tip    | 8.5    | 361   | 35  | 0   | 100 |

</datatable>

* **Cancel Frame:** 55
* <nerf>**Landing Lag:** 11 > 18</nerf>

### Up Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 9 > 12</nerf>

### Down Air

* **Cancel Frame:** 61 (unchanged)
* <nerf>**Landing Lag:** 14 > 20</nerf>

## Specials

### Neutral Special

<ovhl>**Monado Arts**</ovhl>

* <ovhl>Can no longer be changed during hitstun.</ovhl>
* <ovhl>Can now be changed during Shulk’s normal attacks.</ovhl>
* Arts can also be changed during grabs and throws, while shielding, during jump squat, and during an air dash.
* <ovhl>Art Activation can now be reversed.</ovhl>
* <ovhl>Monado Arts no longer automatically recharge over time.</ovhl>
* <ovhl>Hitting the opponent with a non-special move now refills the Art gauge.</ovhl>
* <ovhl>Arts require 6 hits to be fully recharged.</ovhl>
* Vanilla recharge times were 18 seconds (Jump), 16 seconds (Speed), 18 seconds (Shield), 14 seconds (Buster) and 16 seconds (Smash).
* <ovhl>Active time for Jump and Shield art adjusted to 8 seconds (6 > 8). Speed art remains at 8 seconds.</ovhl>
* <ovhl>Active time for Smash art adjusted to 10 seconds (8 > 10). Buster art remains at 10 seconds.</ovhl>
* <nerf>**Monado Speed:** Buffed ground speed reduced. Initial dash speed and run speed multipliers x2 > x1.55 (run speed while active: 3.344 > 2.4335).</nerf>
* <nerf>**Monado Buster:** Buffed damage reduced x1.4 > x1.3.</nerf>
* <nerf>**Monado Smash:** Buffed knockback reduced x1.25 > x1.21.</nerf>

### Side Special

<buff>**Back Slash**</buff>

* <buff>Startup motion rate 0.7 > 0.6, shaving off 2 frames of startup (frame 23 > 21).</buff>
* <buff>Back Slash can now grab the ledge earlier: the ledge check during the fall starts on frame 12 of the falling animation instead of frame 26.</buff>
* Back Slash uses its own ledge-grab box while falling.
* The hitbox values of the falling slash are unchanged from vanilla.

### Up Special

* <buff>**Landing Lag:** 30 > 24</buff>

### Down Special

<buff>**Vision**</buff>

* <buff>Slows down the target significantly more while countering.</buff>
* <nerf>Base damage reduced to 8.</nerf>
* <buff>Down special’s active frames no longer stale.</buff>

Counterattack:

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-10          | Sweetspot | 10     | 50    | 70  | 0   | 80  |
| Vanilla | 8-10          | Sourspot  | 9      | 50    | 70  | 0   | 80  |
| WuBor   | 8-10          | Both      | 8      | 50    | 70  | 0   | 80  |

</datatable>

Counterattack (forward input):

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 21-22         | Sweetspot | 13     | 50    | 70  | 0   | 90  |
| Vanilla | 21-22         | Sourspot  | 10     | 50    | 70  | 0   | 90  |
| WuBor   | 21-22         | Both      | 8      | 50    | 70  | 0   | 90  |

</datatable>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.5).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.8).
* The grab box now starts further back (Z 4 > 1.8).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.5).

## Taunts

### Down Taunt

* <funny>**D.Taunt:** Now deals damage during the beam’s very lengthy active duration. Can kill during full extension, similarly to Fsmash.</funny>
  * <funny>Frame 27 - 28, 30 - 31, 32 - 59</funny>
  * <funny>Damage: 3.5, 11.0/9.5, 6.0</funny>
  * <funny>Angle: 68, 68, 32</funny>
  * <funny>Base Knockback: 0, 35, 0</funny>
  * <funny>Knockback Growth: 100, 90, 100</funny>
  * <funny>Fixed Knockback : 28, 0, 28</funny>
* <nerf>**Cancel Frame:** 50 > 70</nerf>
