# Sonic

*The Blue Blur now has plenty of fun, new tools that help him express himself the way he should - by going fast and being in the opponent’s face. In other words, a rushdown character, how novel.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 86 > 81
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.138 > 0.08
* <nerf>**Initial Dash Speed:** 2.31 > 2</nerf>
* <nerf>**Run Speed:** 3.85 > 3</nerf>
* **Run Acceleration (Base):** 0.044 > 0.08
* <nerf>**Run Acceleration (Additional):** 0.165 > 0</nerf>
* **Air Jump Horizontal Speed Multiplier:** 0.9 > 0.5
* **Air Jump Height:** 35 > 28

## System

### Look Up

* Holding Up on the stick now makes Sonic look up.
* Holding Up for long enough (120 frames) makes the camera shift upwards.

### Short Hop and Special Fall

* Now has unique animations.
* The new short hop animation is used when Sonic short hops with little to no horizontal speed.

### The Trick System

* <ovhl>Upon reaching certain conditions during his specials, Sonic can perform a Trick by pressing a direction and the Shield button. Doing so will play a unique sound effect and propel him in a variety of directions, helping offset his poor aerial stats.</ovhl>
* <ovhl>Up Trick: Big Air - a quick upwards hop that primarily aids vertical recovery.</ovhl>
* <ovhl>Forward Trick: Humming Top - a spinning attack that propels Sonic forwards.</ovhl>
* <ovhl>Back Trick: Back Star - a backflip that's actionable quickly.</ovhl>
* <ovhl>Down Trick: Bound - see Bound (Down Special) for more details. Can also be activated with a Down Special input.</ovhl>
* <ovhl>Neutral Trick: The SA1 Box Art Pose - uniquely the only Trick that doesn't influence your momentum in any way. Pretty much just here for The Swag, and has the lowest FAF of all of the Tricks.</ovhl>
* Tricks become available after Homing Attack connects, late into Spring Jump, after the launching kick of Light Speed Flurry connects, and after Bound connects with something.

Humming Top:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 15-50         | 10     | 25    | 60  | 0   | 75  |

</datatable>

* **Cancel Frame:** 35 (Big Air), 77 (Humming Top), 30 (Back Star), 10 (SA1 Box Art Pose)
* **Landing Lag:** 20

### Guard Cancel Attack

* Uses the animation of Jab 3.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>Adjusted to have his Smash 4 jab knockback data.</ovhl>

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Inner                | 2      | 361   | 20  | 0   | 20  |
| Vanilla | 3             | Outer (vs. fighters) | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 3             | Outer (vs. others)   | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 3             | Inner                | 2      | 361   | 0   | 18  | 100 |
| WuBor   | 3             | Middle               | 2      | 60    | 0   | 18  | 100 |
| WuBor   | 3             | Outer                | 2      | 92    | 0   | 18  | 100 |

</datatable>

* Jab 2 can be started from frame 8 (was frame 6).
* **Cancel Frame:** 20 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner  | 1.5    | 361   | 20  | 0   | 20  |
| Vanilla | 2             | Outer  | 1.5    | 361   | 15  | 0   | 20  |
| WuBor   | 2             | Inner  | 2      | 48    | 0   | 18  | 100 |
| WuBor   | 2             | Middle | 2      | 60    | 0   | 18  | 100 |
| WuBor   | 2             | Outer  | 2      | 80    | 0   | 18  | 100 |

</datatable>

* Jab 3 can be started from frame 7 (was frame 5).
* **Cancel Frame:** 22 (unchanged)

### Down Tilt

* <ovhl>No longer disables jostle during the move.</ovhl>
* <ovhl>**Cancel Frame:** 28 > 23</ovhl>

## Aerials

### Neutral Air

* <nerf>Animation adjusted to no longer shift his position during the spin.</nerf>
* <nerf>The early hit now shares knockback data with the middle hit.</nerf>
* The early hitbox is larger (size 5 > 6).

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-9           | Early  | 12     | 75    | 30  | 0   | 80  |
| Vanilla | 10-19         | Middle | 8      | 75    | 20  | 0   | 85  |
| Vanilla | 20-38         | Late   | 5      | 75    | 20  | 0   | 90  |
| WuBor   | 6-9           | Early  | 10     | 75    | 20  | 0   | 85  |
| WuBor   | 10-19         | Middle | 8      | 75    | 20  | 0   | 85  |
| WuBor   | 20-38         | Late   | 5      | 75    | 20  | 0   | 90  |

</datatable>

* **Cancel Frame:** 50 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Forward Air

* <ovhl>Animation changed to a spinning axe kick.</ovhl>

<datatable>

| Active Frames | Hitbox           | Damage | Angle | BKB | FKB | KBG |
|:------------- |:---------------- |:------ |:----- |:--- |:--- |:--- |
| 18-23         | Leg              | 10     | 361   | 50  | 0   | 80  |
| 18            | Foot (early)     | 10     | 361   | 50  | 0   | 80  |
| 19-21         | Foot (sweetspot) | 14     | 300   | 20  | 0   | 60  |
| 22-23         | Foot (late)      | 10     | 361   | 50  | 0   | 80  |

</datatable>

* **Cancel Frame:** 50
* **Landing Lag:** 18

### Back Air

* **Cancel Frame:** 38 (unchanged)
* <nerf>**Landing Lag:** 15 > 17</nerf>

### Up Air

* The second hit comes out 2 frames earlier and deals less damage.

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Hit 1 (inner) | 3      | 110   | 0   | 90  | 50  |
| Vanilla | 5-7           | Hit 1 (outer) | 3      | 123   | 0   | 120 | 50  |
| Vanilla | 14-15         | Hit 2         | 8      | 91    | 66  | 0   | 68  |
| WuBor   | 5-7           | Hit 1 (inner) | 3      | 110   | 0   | 90  | 50  |
| WuBor   | 5-7           | Hit 1 (outer) | 3      | 123   | 0   | 120 | 50  |
| WuBor   | 12-13         | Hit 2         | 6      | 91    | 66  | 0   | 68  |

</datatable>

* **Cancel Frame:** 40 > 38
* <nerf>**Landing Lag:** 13 > 15</nerf>
* **Autocancel Frame:** 16 > 14

### Down Air

* **Cancel Frame:** 46 (unchanged)
* <buff>**Landing Lag:** 21 > 20</buff>

## Specials

### Neutral Special

* <ovhl>No longer curves as it travels towards the opponent.</ovhl>
* <ovhl>Can be manually activated earlier (frame 13 > 10), but cannot be held for as long (automatically launches on frame 80 > 40).</ovhl>
* <ovhl>No longer gains power when charging.</ovhl>
* <ovhl>Travel speed reduced.</ovhl>
* <ovhl>Travel distance on whiff increased.</ovhl>
* <ovhl>Backwards speed given on hit removed.</ovhl>
* <ovhl>Can Trick if it connects.</ovhl>

### Side Special (Ground)

<ovhl>**Spin Dash (Ground) > Light Speed Dash**</ovhl>

* <ovhl>Sonic readies himself for a brief moment before dashing forwards, similar to Fox Illusion.</ovhl>
* <ovhl>Actionable very quickly after the move ends.</ovhl>
* <ovhl>Reference: DBFZ UI Goku - Godly Display (Whiff)</ovhl>
* Sonic passes through opponents during the dash.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 31-35         | 8      | 45    | 80  | 0   | 50  |

</datatable>

* **Cancel Frame:** 56

### Side Special (Air)

<ovhl>**Spin Dash (Air) > Light Speed Flurry**</ovhl>

* <ovhl>Sonic propels himself a short distance forwards with a flurry of kicks. Holding Special increases the amount of kicks Sonic performs, up to a set amount.</ovhl>
* <ovhl>If the move connects, Sonic will stall in place and continue kicking for a period of time, then transitions into a final, launching kick that gives Sonic a short boost upwards and forwards. Can be canceled with Trick if the launching kick connects.</ovhl>
* If the flurry does not connect (on whiff or on shield), Sonic still performs the launching kick once the flurry ends, but without the boost.
* <ovhl>Can only be perfomed once until Sonic touches the ground.</ovhl>
* <ovhl>Reference: DBFZ Teen Gokan - Flying Kick</ovhl>

<datatable>

| Active Frames                   | Hitbox                        | Damage | Angle | BKB | FKB | KBG |
|:------------------------------- |:----------------------------- |:------ |:----- |:--- |:--- |:--- |
| 1 frame per kick                | Flurry kick                   | 0.5    | 368   | 30  | 10  | 100 |
| 1 frame                         | Last flurry kick (on hit)     | 0.5    | 80    | 30  | 30  | 100 |
| 15-17 (of the launching kick)   | Launching kick                | 6      | 40    | 45  | 0   | 110 |

</datatable>

* **Cancel Frame:** 34 (launching kick)
* **Landing Lag:** 16

### Up Special

* <ovhl>Animation adjusted to the Sonic CD spinning jump pose.</ovhl>
* <ovhl>Increased startup (3 > 5).</ovhl>
* <ovhl>Reduced jump height.</ovhl>
* <ovhl>Can be canceled with Trick from frame 20.</ovhl>
* <ovhl>FAF increased, removing canceling it early with aerials.</ovhl>
* No longer has intangibility at the start of the jump (was frames 2-5).
* **Cancel Frame:** 16 > 49 (now lasts for the whole animation)

### Down Special (Ground)

* <ovhl>Can now only be performed on the ground.</ovhl>
* <ovhl>Now always deals 1 damage on each multihit (was 1.5-2.5).</ovhl>

### Down Special (Air)

<ovhl>**Spin Charge (Air) > Bound**</ovhl>

* <ovhl>Sonic hops upwards before descending with a powerful, spinning attack.</ovhl>
* <ovhl>The damage Bound does to the opponent scales depending on how fast he was falling (5% - 12%).</ovhl>
* <ovhl>Can grab ledges during the descent, but will not stop early in the air.</ovhl>
* <ovhl>If Sonic connects with anything - a hitbox, an opponent, the ground, etc, Sonic will bounce back up depending on how fast he was falling.</ovhl>
* <ovhl>If Sonic bounces off of the ground:</ovhl>
  * <ovhl>his used air resources will not be refreshed (double jump, air dash, Homing Attack, Light Speed Flurry).</ovhl>
  * <ovhl>his bounce trajectory will be altered if the surface he lands on is a slope.</ovhl>
* <ovhl>Bound can be canceled with Trick only if the hitbox connects with something.</ovhl>
* <ovhl>Can only be performed once-per-airtime, even if Sonic bounces off of the ground, unless used via Trick.</ovhl>

<datatable>

| Active Frames              | Damage | Angle | BKB | FKB | KBG |
|:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| 22 until the bounce        | 5-12   | 80    | 95  | 10  | 40  |

</datatable>

* The descent begins on frame 20.
* The bounce starts 5 frames after Sonic connects, and can be canceled with Trick from frame 10 of the bounce.
* **Cancel Frame:** 25 (of the bounce)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Pummel

* Uses a new animation.
* See [Pummels](../system/system.md#pummels) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 4             | 1.5    | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 10

### Forward Throw

* <ovhl>Sonic now shoves the opponent forwards. Has low FAF.</ovhl>
* Sonic lets go of the opponent on frame 3, then hits them with the shove.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | 6      | 25    | 65  | 30  | 80  |

</datatable>

* **Cancel Frame:** 25

### Up Throw

* <ovhl>Now has fixed knockback, always allowing follow-ups.</ovhl>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5      | 92    | 80  | 0   | 92  |
| WuBor   | 5      | 92    | 80  | 20  | 92  |

</datatable>

* **Cancel Frame:** 43 (unchanged)

### Down Throw

* <ovhl>Now transitions directly into Spin Charge (Down Special) after the opponent is thrown.</ovhl>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5      | 20    | 75  | 0   | 35  |
| WuBor   | 5      | 45    | 75  | 10  | 35  |

</datatable>

* The opponent is thrown on frame 42 (unchanged), and Spin Charge begins on frame 43.

## Taunts

### Down Taunt

* <funny>**D.Taunt:** Now rapidly shreds opponents trapped in sonic’s blender of kicks, has a finisher that spikes opponents, carefully ASDI down and away to hug the ground and avoid this hitbox!</funny>
  * <funny>Frame 11 - 55 / 57 - 60 / 61 - 65</funny>
  * <funny>Damage: 0.3, 0.4 / 6.5 / 6.5</funny>
  * <funny>Angle: 367 / 44 / 270</funny>
  * <funny>Base Knockback: 20 / 60 / 80</funny>
  * <funny>Knockback Growth: 20 / 60 / 60</funny>
  * <nerf>FAF: 50 > 76</nerf>
