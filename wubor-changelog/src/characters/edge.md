# Sephiroth

*This is the first character we’re going to give fun things to. For some reason. Because, you know, it’s Sephiroth. He’s not exactly known for being fun…*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 79 > 75
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.08
* **Initial Dash Speed:** 1.92 > 1.75
* **Run Speed:** 1.86 > 1.69

## System

### Guard Cancel Attack

* Uses the animation of Side Special (Shadow Flare).
* Fires a Shadow Flare projectile on frame 10.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames          | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------ |:----- |:--- |:--- |:--- |
| 10 onwards (projectile) | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

* Now launches upwards with fixed knockback.
* No longer adds 2 extra frames of hitstun.
* Jab 2 can be performed from frame 12 (was 9).

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Inner                | 2.5    | 361   | 25  | 0   | 10  |
| Vanilla | 5-7           | Outer (vs. fighters) | 2.5    | 180   | 25  | 0   | 15  |
| Vanilla | 5-7           | Outer (vs. others)   | 2.5    | 361   | 25  | 0   | 15  |
| WuBor   | 5-8           | Thigh                | 2.5    | 60    | 0   | 30  | 100 |
| WuBor   | 5-8           | Knee                 | 2.5    | 70    | 0   | 30  | 100 |
| WuBor   | 5-8           | Foot                 | 2.5    | 90    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 29 (unchanged)

Jab 2:

* Now launches upwards with fixed knockback.
* No longer adds 3 extra frames of hitstun.
* Jab 3 can be performed from frame 12 (was 9).

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Inner  | 2      | 361   | 35  | 0   | 20  |
| Vanilla | 5-7           | Outer  | 2      | 361   | 25  | 0   | 15  |
| WuBor   | 5-7           | Thigh  | 2      | 60    | 0   | 30  | 100 |
| WuBor   | 5-7           | Knee   | 2      | 70    | 0   | 30  | 100 |
| WuBor   | 5-7           | Foot   | 2      | 90    | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 34 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 35 (unchanged)
* **Landing Lag:** 9 > 11

### Forward Air

* **Cancel Frame:** 42 (unchanged)
* **Landing Lag:** 14 > 16

### Back Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-16         | Inner  | 9.5    | 42    | 35  | 0   | 106 |
| Vanilla | 15-16         | Middle | 14.5   | 42    | 47  | 0   | 91  |
| Vanilla | 15-16         | Tip    | 11.5   | 42    | 39  | 0   | 104 |
| WuBor   | 15-16         | Inner  | 9.5    | 42    | 35  | 0   | 91  |
| WuBor   | 15-16         | Middle | 14.5   | 42    | 47  | 0   | 76  |
| WuBor   | 15-16         | Tip    | 11.5   | 42    | 39  | 0   | 89  |

</datatable>

* **Cancel Frame:** 47 (unchanged)
* **Landing Lag:** 16 > 18

### Up Air

* **Cancel Frame:** 55 (unchanged)
* **Landing Lag:** 21 > 23

### Down Air

* **Cancel Frame:** 61 (unchanged)
* **Landing Lag:** 26 > 28

## Specials

### Up Special (Tap)

<buff>**Blade Dash**</buff>

* <ovhl>Launch angle is now determined by Sephiroth’s angle. If you’re completely horizontal, it launches straight up, while if you’re completely vertical, it launches up and behind Sephiroth.</ovhl>
* <buff>Sephiroth can now "Blade Dash Cancel" on hit into either another Up Special, Jump, or Air Dash.</buff>
* <buff>Sephiroth can perform up to three Blade Dashes in a row this way.</buff>
* <buff>Canceling into a jump uses all remaining Blade Dash Cancels.</buff>
* <buff>You cannot cancel into Jump or Air Dash on the third Blade Dash.</buff>
* Blade Dashes performed after a Blade Dash Cancel have more base knockback.
* Can no longer grab the ledge while Sephiroth is still rising.

<datatable>

|         | Active Frames | Hitbox                    | Damage | Angle                             | BKB | FKB | KBG |
|:------- |:------------- |:------------------------- |:------ |:--------------------------------- |:--- |:--- |:--- |
| Vanilla | 2-5           | Dash                      | 7      | 107                               | 70  | 0   | 60  |
| WuBor   | 2-5           | Dash                      | 7      | 90 (horizontal) to 125 (vertical) | 70  | 0   | 60  |

</datatable>

Active frames are counted from the start of the dash itself.

### Up Special (Hold)

<ovhl>**Octaslash**</ovhl>

* <ovhl>Launch angle of the final slash is now determined by Sephiroth’s angle. Being within 15 degrees of rotation uses the Sakurai angle, while angling further up or down causes the launch angle to increase until it maxes out at 60 degrees.</ovhl>
* <ovhl>If the launch angle is below 0 degrees, the final slash has much lower knockback.</ovhl>
* The angled final slash only applies when Octaslash ends in the air. The grounded ending is unchanged.
* <nerf>Startup increased (36 > 41).</nerf>
* Can no longer grab the ledge after the final slash while Sephiroth is still rising.

<datatable>

|         | Hitbox                                     | Damage | Angle      | BKB | FKB | KBG |
|:------- |:------------------------------------------ |:------ |:---------- |:--- |:--- |:--- |
| Vanilla | Final slash                                | 7      | 361        | 68  | 0   | 104 |
| WuBor   | Final slash (within 15 degrees of level)   | 7      | 361        | 64  | 0   | 104 |
| WuBor   | Final slash (angled upwards)               | 7      | 15 to 60   | 64  | 0   | 104 |
| WuBor   | Final slash (angled downwards)             | 7      | 345 to 300 | 55  | 0   | 30  |

</datatable>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* The grab box now starts further back (Z 4.7 > 2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Down Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4      | 56    | 80  | 0   | 94  |
| WuBor   | 4      | 70    | 80  | 0   | 80  |

</datatable>

* **Cancel Frame:** 48 (unchanged)

## Taunts

### Side Taunt

* <ovhl>Can now be held infinitely</ovhl><funny>**…?...?**</funny>

### Down Taunt

* <ovhl>Can now be held infinitely.</ovhl>
