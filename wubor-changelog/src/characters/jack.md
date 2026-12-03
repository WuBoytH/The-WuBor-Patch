# Joker

*We took away a few things, but then I wanted to give him something cool, so here we are.*

*…and then we nerfed Arsene. Hopefully, base Joker is a lot more capable now.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 93 > 81
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.13 > 0.085
* **Initial Dash Speed:** 1.9 > 1.95
* **Run Speed:** 2.06 > 1.87
* **Run Acceleration (Additional):** 0.11 > 0.1

## System

### Rebellion Gauge

* <ovhl>The Rebellion Gauge now only charges by dealing damage, and no longer resets on death.</ovhl>
* The gauge fills by the amount of damage dealt on hit, and by 0.1x the damage dealt on shield.
* The gauge does not charge while Arsene is out.
* <ovhl>Joker **no longer automatically summons Arsene**.</ovhl>
* <ovhl>With 100% gauge, Arsene now lasts for 15 seconds.</ovhl>
* Arsene's maximum duration is halved (1800 > 900 frames).
* See [Down Special](#down-special) for summoning Arsene and for the Down Special cancel.

### Guard Cancel Attack

* Uses the animation of Jab 3.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | Knife                   | 8      | 361   | 80  | 0   | 0   |
| 10-11         | Arsene (additional hit) | 3      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|                  | Active Frames | Hitbox                          | Damage | Angle | BKB | FKB | KBG |
|:---------------- |:------------- |:------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla          | 4-5           | Inner                           | 2      | 361   | 32  | 0   | 30  |
| Vanilla          | 4-5           | Outer (vs. fighters)            | 2      | 180   | 32  | 0   | 20  |
| Vanilla          | 4-5           | Outer (vs. others)              | 2      | 361   | 25  | 0   | 20  |
| Vanilla (Arsene) | 4-5           | Arsene (additional hit), inner  | 0.7    | 361   | 33  | 0   | 30  |
| Vanilla (Arsene) | 4-5           | Arsene (additional hit), outer  | 0.7    | 180   | 33  | 0   | 30  |
| WuBor            | 4-5           | Inner                           | 2      | 70    | 0   | 25  | 100 |
| WuBor            | 4-5           | Outer                           | 2      | 80    | 0   | 25  | 100 |
| WuBor (Arsene)   | 4-5           | Arsene (additional hit), inner  | 0.7    | 70    | 0   | 25  | 100 |
| WuBor (Arsene)   | 4-5           | Arsene (additional hit), outer  | 0.7    | 80    | 0   | 25  | 100 |

</datatable>

* **Cancel Frame:** 24 (unchanged)
* Jab 2 can now be started from frame 9 instead of frame 6.

Jab 2:

<datatable>

|                  | Active Frames | Hitbox                          | Damage | Angle | BKB | FKB | KBG |
|:---------------- |:------------- |:------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla          | 3-4           | Inner                           | 1.5    | 361   | 25  | 0   | 30  |
| Vanilla          | 3-4           | Outer (vs. fighters)            | 1.5    | 180   | 30  | 0   | 30  |
| Vanilla          | 3-4           | Outer (vs. others)              | 1.5    | 361   | 30  | 0   | 30  |
| Vanilla (Arsene) | 3-4           | Arsene (additional hit), inner  | 0.7    | 361   | 25  | 0   | 30  |
| Vanilla (Arsene) | 3-4           | Arsene (additional hit), outer  | 0.7    | 180   | 25  | 0   | 30  |
| WuBor            | 4-5           | Inner                           | 2      | 70    | 0   | 25  | 80  |
| WuBor            | 4-5           | Outer                           | 2      | 80    | 0   | 25  | 80  |
| WuBor (Arsene)   | 4-5           | Arsene (additional hit), inner  | 0.7    | 70    | 0   | 25  | 80  |
| WuBor (Arsene)   | 4-5           | Arsene (additional hit), outer  | 0.7    | 80    | 0   | 25  | 80  |

</datatable>

* **Cancel Frame:** 24 > 25
* Jab 3 can now be started from frame 11 instead of frame 10.

Jab 3:

<datatable>

|                  | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:---------------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla          | 3-4           | Knife                   | 4      | 361   | 60  | 0   | 80  |
| Vanilla (Arsene) | 3-4           | Arsene (additional hit) | 3.1    | 361   | 65  | 0   | 135 |
| WuBor            | 4-6           | Knife                   | 4      | 361   | 60  | 0   | 80  |
| WuBor (Arsene)   | 4-6           | Arsene (additional hit) | 4      | 361   | 65  | 0   | 135 |

</datatable>

* **Cancel Frame:** 35 > 37

## Aerials

### Neutral Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Forward Air

* <nerf>Startup increased.</nerf>
* The first hit is now active on frames 9-10 instead of frames 7-8, and the second hit on frames 14-16 instead of frames 12-14. The hitbox values are unchanged, with or without Arsene.
* <nerf>**Cancel Frame:** 48 > 50</nerf>
* <nerf>**Autocancel Frame:** 42 > 44</nerf>

### Back Air

* <ovhl>With Arsene, all of the hitboxes now share the same knockback values.</ovhl>

<datatable>

|                  | Active Frames | Hitbox                           | Damage | Angle | BKB | FKB | KBG |
|:---------------- |:------------- |:-------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla          | 7-8           | Knife                            | 9      | 43    | 54  | 0   | 90  |
| Vanilla (Arsene) | 7-8           | Knife                            | 9      | 35    | 51  | 0   | 102 |
| Vanilla (Arsene) | 7-8           | Arsene (additional hit), lower   | 7      | 35    | 58  | 0   | 114 |
| Vanilla (Arsene) | 7-8           | Arsene (additional hit), upper   | 7      | 35    | 76  | 0   | 98  |
| WuBor            | 7-8           | Knife                            | 9      | 43    | 54  | 0   | 82  |
| WuBor (Arsene)   | 7-8           | Knife                            | 9      | 35    | 51  | 0   | 102 |
| WuBor (Arsene)   | 7-8           | Arsene (additional hit)          | 7      | 35    | 51  | 0   | 102 |

</datatable>

* **Cancel Frame:** 32 (unchanged)
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Up Air

* <nerf>Startup increased.</nerf>
* The multi-hit is now active on frames 7-20 instead of frames 5-18, and the final hit on frames 22-23 instead of frames 20-21. The hitbox values are unchanged, with or without Arsene.
* <nerf>**Cancel Frame:** 40 > 42</nerf>
* <nerf>**Landing Lag:** 14 > 17</nerf>

### Down Air

* **Cancel Frame:** 47 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

## Specials

### Neutral Special

<ovhl>**Gun / Gun Special**</ovhl>

* <ovhl>The first shot now has 15 frames of startup, but can be canceled into other Gun actions on frame 13. Canceling into Gun Dodge requires another Special button press.</ovhl>
* <funny>You can also cancel into the second gunshot by pressing Special again, but like why would you do this?</funny>
* In vanilla, the first shot comes out on frame 12. The hitbox values of the shots are unchanged.
* The slower startup applies again to the first shot fired out of a Gun Jump, but not to a shot fired out of a Gun Dodge.
* <ovhl>Gun Dodge no longer stales.</ovhl>
* <ovhl>Gun Jump no longer shoots bullets, but it:</ovhl>
  * <ovhl>can cancel into Gun Spiral, Rainstorm, or Gun Dodge on frame 19.</ovhl>
  * <ovhl>can cancel into Gun on frame 24.</ovhl>
  * <ovhl>is actionable on frame 39.</ovhl>
* Gun Jump's animation was replaced, and it gains a small burst of forward speed at the start.
* Gun Spiral's motion is sped up in the pauses between each volley of three shots. Its hitbox values are unchanged.
* <ovhl>Gun landing lag was increased:</ovhl>
* <ovhl>**Landing Lag (Gun):** 10 > 15</ovhl>
* <ovhl>**Landing Lag (Gun Special):** 13 > 15</ovhl>
* <ovhl>**Landing Lag (Gun Dodge):** 10 > 20</ovhl>
* <ovhl>**Landing Lag (Gun Jump):** 14 > 20</ovhl>
* <ovhl>**Landing Lag (Air Gun Spiral):** 20 (unchanged)</ovhl>
* <ovhl>**Landing Lag (Air Rainstorm):** 10 > 20</ovhl>

### Side Special

<ovhl>**Eiha > Phantom Dash**</ovhl>

* <ovhl>Joker dashes forward, slashing the air and launching slashed opponents upwards.</ovhl>
* <ovhl>Transitions into special fall in the air.</ovhl>
* <ovhl>On the ground, holding Special during startup turns the move into a command grab that deals some damage but restores a large amount of the Rebellion Gauge.</ovhl>
* The Special button must be held on frame 8 of the move for the command grab.
* While Arsene is out, Side Special is still Eigaon.

<datatable>

| Active Frames | Hitbox         | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------- |:------ |:----- |:--- |:--- |:--- |
| 22-30         | Slash (ground) | 8      | 80    | 80  | 0   | 20  |
| 22-30         | Slash (air)    | 8      | 80    | 70  | 0   | 20  |

</datatable>

* **Cancel Frame (ground):** 49
* The air version can grab ledges from frame 22, and enters special fall when its animation ends (frame 52).
* **Landing Lag:** 20 (landing before frame 31 continues into the ground version instead)

Command grab version:

* The grab box is active on frames 24-32 and can grab grounded and airborne opponents.
* **Cancel Frame (if the grab misses):** 51
* On a successful grab, Joker latches onto the opponent, hits them on frame 25 of the grab, then kicks off of them at the end of the animation, launching them and hopping backwards.
* The hit adds 25 to the Rebellion Gauge, on top of the gauge gained from the damage dealt.
* Joker can act 10 frames after kicking off of the opponent.

<datatable>

| Hitbox                 | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------ |:----- |:--- |:--- |:--- |
| Hit (frame 25)         | 10     | 361   | 0   | 0   | 0   |
| Throw                  | 5      | 70    | 70  | 40  | 40  |

</datatable>

### Up Special

<ovhl>**Grappling Hook**</ovhl>

* <ovhl>The air version is now a command grab like the ground version.</ovhl>
* The air version's hook no longer has a hitbox (vanilla: 5 damage on frames 20-23); it now uses the same grab detection as the ground version.
* The throw out of the grab, on the ground or in the air:

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 11     | 78    | 75  | 0   | 40  |
| WuBor   | 6      | 78    | 85  | 0   | 40  |

</datatable>

* **Cancel Frame (throw):** 30 on the ground, 38 in the air (both unchanged)
* The air version now starts checking for a ledge to tether to on frame 16 instead of frame 12.
* Tether rewind time: 9 > 18 frames
* Initial vertical speed: 2.3 > 1.65
* <buff>**Landing Lag (Wings of Rebellion):** 30 > 20</buff>

### Down Special

<ovhl>**Down Special > Summon Arsene**</ovhl>

* <ovhl>Joker now summons Arsene manually using Down Special if he has at least 20% of the Rebellion Gauge. If Joker doesn’t have enough of the Rebellion Gauge filled, he will enter a failed summon animation.</ovhl>
* <ovhl>If Joker has Arsene summoned, he will un-summon Arsene.</ovhl>
* <ovhl>Joker can cancel his jabs, dash attack, tilts, smash attacks, and aerials with Down Special at the cost of 20% of the Gauge. If he’s summoning Arsene, he no longer requires 20% of the Gauge to cancel, but if less than 20% of the gauge remains, it will take the remainder of the gauge.</ovhl>
* The cancel is available when the attack hits or is shielded.
* Rebel's Guard, Tetrakarn and Makarakarn are no longer available.
* The failed summon reuses Rebel's Guard's start and end animations, without the guard, with the ending played at twice the speed.
* Summoning and dismissing Arsene no longer grant intangibility.
* <buff>**Cancel Frame (Summon):** 45 > 15</buff>
* <buff>**Cancel Frame (Dismiss):** 50 > 15</buff>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Throws

* <ovhl>When Joker doesn’t have Arsene, his throws deal half damage but he can Special Cancel out of all of his throws.</ovhl>
* The Special Cancel is available once the opponent has been released from the throw.

### Forward Throw

<datatable>

|                | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla        | 8      | 45    | 65  | 0   | 65  |
| WuBor          | 4      | 30    | 65  | 0   | 65  |
| WuBor (Arsene) | 8      | 30    | 65  | 0   | 65  |

</datatable>

* **Cancel Frame:** 30 (unchanged)

### Back Throw

<datatable>

|                | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla        | 10     | 131   | 70  | 0   | 66  |
| WuBor          | 4      | 131   | 70  | 0   | 66  |
| WuBor (Arsene) | 8      | 131   | 70  | 0   | 66  |

</datatable>

* **Cancel Frame:** 40 (unchanged)

### Up Throw

<datatable>

|                | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla        | 7      | 90    | 70  | 0   | 72  |
| WuBor          | 3.5    | 85    | 70  | 0   | 72  |
| WuBor (Arsene) | 7      | 85    | 70  | 0   | 72  |

</datatable>

* **Cancel Frame:** 38 (unchanged)

### Down Throw

<datatable>

|                | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla        | 7      | 79    | 55  | 0   | 95  |
| WuBor          | 3.5    | 79    | 55  | 0   | 95  |
| WuBor (Arsene) | 7      | 79    | 55  | 0   | 95  |

</datatable>

* **Cancel Frame:** 41 (unchanged)
