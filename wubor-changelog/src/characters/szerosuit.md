# Zero Suit Samus

*This is an attempt at making Zero Suit Samus not quite as nimble, to make up for the mobility that Flip Jump lends to ZSS- …wait, you want her to be EVEN MORE of a glass cannon? Well, I might just be able to justify that… as long as you don’t mind me buffing more moves while nerfing her stats even further.*

## Stats

* **Air Dash Tier:** Average
* <nerf>**Weight:** 80 > 72</nerf>
* **Jump Squat:** 3 > 4 frames
* <buff>**Ground Friction:** 0.116 > 0.093</buff>
* <nerf>**Initial Dash Speed:** 2.42 > 2.1</nerf>
* <nerf>**Run Speed:** 2.31 > 1.91</nerf>
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10362 > 0.0942
* <nerf>**Walk Speed:** 1.47 > 1.4</nerf>
* <nerf>**Air Speed:** 1.26 > 1.23</nerf>
* <nerf>**Short Hop Height:** 21.35 > 18</nerf>
* <nerf>**Full Hop Height:** 44.5 > 37</nerf>
* <nerf>**Air Jump Height:** 44.2 > 37</nerf>

## System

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

Jab 1:

* <nerf>Hitbox is now active on frame 2 instead of 1. (It’ll look a little weird, but it’s okay.)</nerf>
* The hitboxes no longer add extra hitstun.
* The transition to Jab 2 is now possible from frame 8 instead of frame 5.
* Holding the button repeats Jab 1 from frame 11 instead of frame 8.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1             | Inner                | 1.5    | 361   | 20  | 0   | 50  |
| Vanilla | 1             | Middle               | 1.5    | 361   | 15  | 0   | 33  |
| Vanilla | 1             | Outer (vs. fighters) | 1.5    | 180   | 10  | 0   | 20  |
| Vanilla | 1             | Outer (vs. others)   | 1.5    | 361   | 10  | 0   | 20  |
| WuBor   | 2             | Inner                | 1.5    | 90    | 0   | 23  | 100 |
| WuBor   | 2             | Outer                | 1.5    | 61    | 0   | 23  | 100 |

</datatable>

* **Cancel Frame:** 24 (unchanged)

Jab 2:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner  | 1.5    | 361   | 30  | 0   | 40  |
| Vanilla | 2             | Middle | 1.5    | 361   | 25  | 0   | 40  |
| Vanilla | 2             | Outer  | 1.5    | 361   | 20  | 0   | 30  |
| WuBor   | 2             | All    | 1.5    | 45    | 0   | 34  | 100 |

</datatable>

* **Cancel Frame:** 26 (unchanged)

### Dash Attack

* <buff>**Cancel Frame:** 52 > 46</buff>

### Forward Tilt

* <ovhl>The startup is slower and the recovery is faster: the hitboxes are active on frames 9-11 instead of frames 6-8.</ovhl>
* <ovhl>Added 3 frames of hitstun. Affects all angles.</ovhl>
* The hitbox values are unchanged from vanilla.
* **Cancel Frame:** 29 > 28

### Down Tilt

* <buff>Now moves ZSS forward during the attack, making it a stronger combo tool.</buff>
* <ovhl>Sweetspot removed.</ovhl>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-9           | Sweetspot | 8      | 70    | 60  | 0   | 85  |
| Vanilla | 8-9           | Sourspot  | 6      | 70    | 60  | 0   | 85  |
| WuBor   | 10-11         | All       | 8      | 70    | 60  | 0   | 85  |

</datatable>

* <nerf>**Cancel Frame:** 30 > 32</nerf>

## Smash Attacks

### Forward Smash

Up angled second hit:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 26-28         | Tip    | 11     | 36    | 28  | 0   | 106 |
| Vanilla | 26-28         | Leg    | 11     | 361   | 28  | 0   | 97  |
| WuBor   | 26-28         | Tip    | 13     | 50    | 28  | 0   | 106 |
| WuBor   | 26-28         | Leg    | 13     | 50    | 28  | 0   | 97  |

</datatable>

Down angled second hit:

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 26-28         | Tip    | 11     | 36    | 28  | 0   | 106 |
| Vanilla | 26-28         | Leg    | 11     | 361   | 28  | 0   | 97  |
| WuBor   | 26-28         | Tip    | 8      | 13    | 28  | 0   | 106 |
| WuBor   | 26-28         | Leg    | 8      | 13    | 28  | 0   | 97  |

</datatable>

* **Cancel Frame:** 65 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 52 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Forward Air

* <buff>First hit air-only angle 361 > 367.</buff>
* <buff>Adjusted the autocancel frame so that it still autocancels in a short hop.</buff>
* **Cancel Frame:** 47 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>
* <buff>**Autocancel Frame:** 38 > 33</buff>

### Back Air

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 10 > 14</nerf>

### Up Air

* <ovhl>The startup is slower and the recovery is faster: the hitboxes are active on frames 8-15 instead of frames 6-12.</ovhl>
* The hitbox values are unchanged from vanilla.
* **Cancel Frame:** 35 > 34
* <nerf>**Landing Lag:** 5 > 10</nerf>
* **Autocancel Frame:** 25 > 24

### Down Air

* **Cancel Frame:** 68 (unchanged)
* <nerf>**Landing Lag:** 24 > 26</nerf>

### Air Grab (Plasma Whip)

* The ledge tether check now happens on frame 8 instead of on frames 1-5.
* Tether rewind time: 9 > 18 frames
* The hitbox values are unchanged from vanilla.

## Specials

### Side Special

* <buff>**Cancel Frame (Hold):** 63 > 60</buff>

### Up Special

* <ovhl>The first four multihits deal less damage, and the final kick deals more damage but has less knockback growth.</ovhl>
* <ovhl>In addition, holding Special on frame 25 now activates an alternate version of this move where Zero Suit Samus performs a falling axe kick, spiking the opponent downwards.</ovhl>
* <ovhl>If she hits this axe kick, her landing lag is reduced to 10, allowing her to tech chase the opponent.</ovhl>

Boost Kick:

<datatable>

|         | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-24         | Multihit                | 1.3    | 367   | 0   | 50  | 100 |
| Vanilla | 28            | Upper (ground version)  | 1.3    | 90    | 0   | 12  | 100 |
| Vanilla | 28            | Lower (ground version)  | 1.3    | 290   | 0   | 10  | 100 |
| Vanilla | 28            | Upper (air version)     | 1.3    | 90    | 0   | 10  | 100 |
| Vanilla | 28            | Lower (air version)     | 1.3    | 290   | 0   | 16  | 100 |
| Vanilla | 34-35         | Kick (ground version)   | 4      | 48    | 50  | 0   | 209 |
| Vanilla | 34-35         | Kick (air version)      | 4      | 48    | 50  | 0   | 184 |
| WuBor   | 12-24         | Multihit                | 0.8    | 367   | 0   | 50  | 100 |
| WuBor   | 28            | Upper                   | 1.3    | 90    | 0   | 12  | 100 |
| WuBor   | 28            | Lower                   | 1.3    | 290   | 0   | 10  | 100 |
| WuBor   | 34-35         | Kick (ground version)   | 6      | 48    | 50  | 0   | 149 |
| WuBor   | 34-35         | Kick (air version)      | 6      | 48    | 50  | 0   | 135 |

</datatable>

The multihit can hit again every 4 frames. The first hit on frame 6 is unchanged from vanilla.

Axe kick (replaces the hits from frame 28 onwards):

<datatable>

| Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| 28            | Upper                     | 1.3    | 60    | 0   | 35  | 100 |
| 28            | Lower                     | 1.3    | 361   | 0   | 20  | 100 |
| 50-53         | Axe kick (ground version) | 4      | 290   | 80  | 0   | 40  |
| 50-53         | Axe kick (air version)    | 4      | 290   | 80  | 0   | 45  |

</datatable>

The frame 28 hit of the axe kick version adds 21 frames of hitstun.

* <buff>**Landing Lag:** 30 > 24 (10 if the axe kick version hits)</buff>

### Down Special

* <nerf>No longer intangible at any point.</nerf>

## Grabs and Throws

### Grab

* Zero Suit Samus’ Plasma Whip already used ground-and-air grab boxes in vanilla, so the grab boxes of Grab, Dash Grab and Pivot Grab are unchanged. See [Grabs](../system/system.md#grabs) in System Changes for the universal change.

### Down Throw

* <buff>**Cancel Frame:** 52 > 46</buff>

## Taunts

### Down Taunt

* <funny>Now has actual movement during the motion.</funny>
