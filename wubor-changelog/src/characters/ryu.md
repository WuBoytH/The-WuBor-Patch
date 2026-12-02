# Ryu [NEW]

*WuBoy just wanted to give Ryu his Street Fighter 4 Focus Attack tech back. Bor wanted strong up tilt jump cancel and safe on block Hadouken. Together, Ryu is now a menace on the ground.*

*Street Fighter 6 Ryu my beloved*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 103 > 97
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.08
* **Initial Dash Speed:** 1.76 > 1.6
* **Run Speed:** 1.6 > 1.5
* **Run Acceleration (Additional):** 0.1 > 0.0998
* **Air Friction:** 0.015 > 0.01

## System

### Autoturn

* <ovhl>Autoturn only happens during Idle and Crouch.</ovhl>

### Command Inputs

* <ovhl>Command Inputs have been adjusted:</ovhl>

<datatable>

| **Attack Name** | **Old Input** | **New Input** |
|:--- |:--- |:--- |
| Hadoken | 236 A/B | 236 A |
| Tatsumaki Senpukyaku | 214 A/B | 214 B |
| Shoryuken | 623 A/B | 623 A |

</datatable>

* Dragon Punch and its adjacent inputs can be performed backwards to immediately turn yourself around. This applies to the following moves:
  * Shoryuken

### Proximity Normals

* <ovhl>Removed Proximity Normals.</ovhl>

### Guard Cancel Attack

* Uses a new animation.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab 1

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Pull-in (fighters only) | 1.5 | 180   | 20  | 0   | 0   |
| Vanilla | 2-3           | Inner   | 1.5    | 361   | 30  | 0   | 30  |
| Vanilla | 2-3           | Middle  | 1.5    | 361   | 25  | 0   | 28  |
| Vanilla | 2-3           | Outer   | 1.5    | 361   | 20  | 0   | 20  |
| WuBor   | 4-5           | Inner   | 2      | 361   | 30  | 0   | 30  |
| WuBor   | 4-5           | Middle  | 2      | 361   | 25  | 0   | 28  |
| WuBor   | 4-5           | Outer   | 2      | 361   | 20  | 0   | 20  |

</datatable>

* <nerf>**Cancel Frame:** 16 > 18</nerf>

### Jab 2

* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner  | 1.5    | 361   | 25  | 0   | 25  |
| Vanilla | 3-4           | Outer  | 1.5    | 361   | 20  | 0   | 25  |
| WuBor   | 5-6           | Inner  | 3      | 361   | 25  | 0   | 25  |
| WuBor   | 5-6           | Outer  | 3      | 361   | 20  | 0   | 25  |

</datatable>

* **Cancel Frame:** 28 > 30

### Forward Tilt (Light)

* <buff>Improved combo potential.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-11          | Far    | 6.8    | 55    | 66  | 0   | 46  |
| Vanilla | 8-11          | Close  | 6.8    | 72    | 66  | 0   | 46  |
| WuBor   | 8-11          | All    | 7      | 72    | 66  | 0   | 46  |

</datatable>

* **Cancel Frame:** 24 (unchanged)

### Forward Tilt (Heavy)

* <buff>Helps with connecting into the second hit when close up.</buff>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14            | First hit  | 3      | 270   | 0   | 15  | 100 |
| Vanilla | 16-17         | Second hit | 6      | 46    | 60  | 0   | 90  |
| WuBor   | 14            | First hit  | 5      | 295   | 0   | 15  | 100 |
| WuBor   | 16-17         | Second hit | 7      | 46    | 60  | 0   | 90  |

</datatable>

* **Cancel Frame:** 36 (unchanged)

### Up Tilt (Light)

* <nerf>Hitbox size decreased.</nerf>
* <nerf>No longer special-cancelable.</nerf>
* <nerf>SDI multiplier reduced (2.5 > 1).</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-6           | Grounded opponent | 2 | 90    | 19  | 0   | 75  |
| Vanilla | 3-6           | Airborne opponent | 2 | 75    | 19  | 0   | 75  |
| WuBor   | 5-8           | All    | 2      | 75    | 19  | 0   | 75  |

</datatable>

* <nerf>**Cancel Frame:** 15 > 17</nerf>

### Up Tilt (Heavy)

* <ovhl>First frame acts similarly to old Proximity Heavy Jab. If this frame hits the opponent, the rest of the move is special-cancelable - otherwise the rest of the move is no longer special-cancelable.</ovhl>

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7             | Close       | 8      | 80    | 70  | 0   | 70  |
| Vanilla | 7-11          | Arm         | 12     | 80    | 70  | 0   | 70  |
| WuBor   | 7             | First frame | 9      | 85    | 50  | 5   | 15  |
| WuBor   | 8-11          | Arm         | 12     | 80    | 70  | 0   | 70  |

</datatable>

* **Cancel Frame:** 38 (unchanged)

### Down Tilt (Light)

* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Grounded opponent (close) | 1.6 | 65 | 0 | 9  | 100 |
| Vanilla | 2-3           | Grounded opponent (far)   | 1.6 | 60 | 0 | 5  | 100 |
| Vanilla | 2-3           | Airborne opponent         | 1.6 | 65 | 0 | 11 | 100 |
| WuBor   | 5-6           | All    | 2      | 65    | 0   | 9   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 15 > 20</nerf>

### Down Tilt (Heavy)

* <ovhl>Received a new animation.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 7-8           | 7      | 55    | 66  | 0   | 16  |

</datatable>

* **Cancel Frame:** 28

## Smash Attacks

### Forward Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-17         | Leg    | 16     | 361   | 26  | 0   | 98  |
| Vanilla | 15-17         | Foot   | 17.5   | 361   | 26  | 0   | 98  |
| WuBor   | 15-17         | Leg    | 16     | 361   | 26  | 0   | 98  |
| WuBor   | 15-17         | Foot   | 18     | 361   | 26  | 0   | 98  |

</datatable>

* **Cancel Frame:** 46 (unchanged)

### Up Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9             | Early  | 17     | 83    | 32  | 0   | 82  |
| Vanilla | 10-12         | Late   | 13.5   | 83    | 32  | 0   | 86  |
| WuBor   | 9             | Early  | 17     | 83    | 32  | 0   | 82  |
| WuBor   | 10-12         | Late   | 14     | 83    | 32  | 0   | 86  |

</datatable>

* **Cancel Frame:** 45 (unchanged)

### Down Smash

* <nerf>Kara cancel window moved to the beginning of the move.</nerf>
* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Foot   | 16     | 35    | 50  | 0   | 47  |
| Vanilla | 5-6           | Leg    | 12     | 80    | 50  | 0   | 50  |
| WuBor   | 9-10          | All    | 14     | 35    | 50  | 0   | 50  |

</datatable>

* <nerf>**Cancel Frame:** 42 > 46</nerf>

## Aerials

### Neutral Air

* <buff>**Cancel Frame:** 36 > 28</buff>
* <nerf>**Landing Lag:** 5 > 9</nerf>

### Forward Air

* <ovhl>Given a new animation.</ovhl>
* <nerf>No longer special-cancelable.</nerf>

<datatable>

| Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| 12-15         | Early (sweet) | 14     | 61    | 70  | 0   | 56  |
| 12-15         | Early (sour)  | 9      | 70    | 65  | 0   | 25  |
| 16-26         | Late (sweet)  | 12     | 61    | 70  | 0   | 56  |
| 16-26         | Late (sour)   | 8      | 70    | 65  | 0   | 25  |

</datatable>

* **Cancel Frame:** 47
* **Landing Lag:** 11 > 13

### Back Air

* <nerf>No longer special-cancelable.</nerf>
* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* <nerf>Hitbox size decreased.</nerf>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | First hit  | 5      | 366   | 0   | 20  | 100 |
| Vanilla | 9-11          | Second hit | 6      | 75    | 0   | 0   | 172 |
| WuBor   | 8-9           | First hit  | 5      | 366   | 0   | 20  | 100 |
| WuBor   | 11-13         | Second hit | 6      | 75    | 0   | 0   | 172 |

</datatable>

* <nerf>**Cancel Frame:** 36 > 38</nerf>
* <nerf>**Landing Lag:** 11 > 13</nerf>
* <nerf>**Autocancel Frame:** 18 > 20</nerf>

### Down Air

* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-12          | Spike (airborne opponent) | 15     | 300   | 10  | 0   | 80  |
| Vanilla | 8-12          | Grounded opponent         | 12     | 84    | 60  | 0   | 14  |
| Vanilla | 8-12          | Sour (airborne opponent)  | 11     | 48    | 20  | 0   | 80  |
| WuBor   | 10-14         | Spike (airborne opponent) | 15     | 300   | 10  | 0   | 80  |
| WuBor   | 10-14         | Grounded opponent         | 12     | 84    | 60  | 0   | 14  |
| WuBor   | 10-14         | Sour (airborne opponent)  | 11     | 48    | 20  | 0   | 80  |

</datatable>

* <nerf>**Cancel Frame:** 46 > 48</nerf>
* <nerf>**Landing Lag:** 15 > 17</nerf>
* <nerf>**Autocancel Frame:** 33 > 35</nerf>

## Specials

### Neutral Special

<ovhl>**Hadoken/Denjin Hadoken (Neutral Special / 236 A)**</ovhl>

* <ovhl>Has varied startup based on the strength of the move.</ovhl>
* <ovhl>If Ryu spends Denjin Charge, he shoots a 2-hit electric Hadoken instead (though it’s still red for visual clarity). Denjin Hadoken sends inwards.</ovhl>
* <ovhl>Shield pushback increased (x2.2).</ovhl>

Projectile:

<datatable>

|         | Version                 | Damage | Angle                     | BKB | FKB | KBG |
|:------- |:----------------------- |:------ |:------------------------- |:--- |:--- |:--- |
| Vanilla | Light                   | 9      | 0 (grounded) / 60 (air)   | 67  | 0   | 10  |
| Vanilla | Medium                  | 9.5    | 0 (grounded) / 60 (air)   | 67  | 0   | 10  |
| Vanilla | Heavy                   | 10     | 0 (grounded) / 60 (air)   | 67  | 0   | 10  |
| WuBor   | Light / Medium / Heavy  | 6      | 65                        | 65  | 0   | 10  |
| WuBor   | Denjin (first hit)      | 6      | 361                       | 42  | 0   | 10  |
| WuBor   | Denjin (final hit)      | 6      | 100                       | 60  | 0   | 40  |

</datatable>

<datatable>

|         | Version | Projectile Fires | Cancel Frame |
|:------- |:------- |:---------------- |:------------ |
| Vanilla | All     | 13               | 57           |
| WuBor   | Light   | 16               | 47           |
| WuBor   | Medium  | 14               | 47           |
| WuBor   | Heavy   | 12               | 47           |

</datatable>

### Hashogeki

<ovhl>**Hashogeki (214 A)**</ovhl>

* <ovhl>Ryu gathers energy into his hands and thrusts it forward.</ovhl>
* <ovhl>The Light version is fastest and keeps the opponent close.</ovhl>
* <ovhl>The Medium version is best for KOs.</ovhl>
* <ovhl>The Heavy version is the slowest, but deals two hits, can be combo’d from, and deals a lot of blockstun.</ovhl>
* <ovhl>With Denjin Charge, it gains electric properties and functions like the Heavy version, but with less startup.</ovhl>

<datatable>

| Version | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG | Cancel Frame |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |:------------ |
| Light   | 13-17         |            | 10     | 361   | 50  | 0   | 50  | 35           |
| Medium  | 18-22         |            | 14     | 361   | 62  | 0   | 75  | 39           |
| Heavy   | 29-33         | First hit  | 8      | 367   | 0   | 30  | 40  | 54           |
| Heavy   | 34            | Second hit | 8      | 69    | 80  | 0   | 15  | 54           |
| Denjin  | 20-24         | First hit  | 8      | 367   | 0   | 30  | 40  | 44           |
| Denjin  | 25            | Second hit | 8      | 69    | 80  | 0   | 15  | 44           |

</datatable>

### Side Special

<ovhl>**Tatsumaki Senpukyaku (Side Special / 214 B)**</ovhl>

* <ovhl>In the air, Light and Medium Tatsu fall faster, and cancel upon landing on the ground.</ovhl>
* <ovhl>The launching hitbox at the start of the move was removed.</ovhl>
* <ovhl>Grounded Medium spins 3 > 2. Aerial Heavy spins 2 > 3.</ovhl>

Aerial Light and Medium:

<datatable>

| Hitbox                 | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------ |:----- |:--- |:--- |:--- |
| Each spin (two hits)   | 3      | 368   | 80  | 0   | 60  |
| Final spin, first hit  | 3      | 55    | 80  | 0   | 80  |
| Final spin, second hit | 3      | 75    | 50  | 0   | 80  |

</datatable>

* **Cancel Frame:** 27 (after the final spin)

### Up Special

**Shoryuken (Up Special / 623A)**

* <ovhl>Spending Denjin Charge has Ryu perform a two-hit Shoryuken with electric properties.</ovhl>
* <ovhl>Grounded Light Shoryuken is now an SNK-style combo DP.</ovhl>
* <ovhl>Medium and Heavy Shoryuken knockback reduced.</ovhl>
* <ovhl>The command input version is now intangible from frame 1 (was frame 4).</ovhl>

Grounded:

<datatable>

|         | Version        | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Light          | 6             | Clean  | 13     | 80    | 80  | 0   | 58  |
| Vanilla | Medium         | 6             | Clean  | 14     | 80    | 80  | 0   | 64  |
| Vanilla | Heavy          | 6             | Clean  | 15     | 80    | 80  | 0   | 69  |
| Vanilla | All            | 7-8           | Fist   | 12     | 80    | 80  | 0   | 64  |
| Vanilla | All            | 9-19          | Late   | 7      | 70    | 60  | 0   | 90  |
| WuBor   | Light          | 6             | Clean  | 10     | 80    | 60  | 0   | 60  |
| WuBor   | Medium         | 6             | Clean  | 14     | 80    | 70  | 0   | 60  |
| WuBor   | Heavy          | 6             | Clean  | 15     | 80    | 70  | 0   | 60  |
| WuBor   | Light          | 7             | Fist   | 10     | 80    | 70  | 0   | 60  |
| WuBor   | Medium / Heavy | 7-8           | Fist   | 10     | 80    | 70  | 0   | 60  |
| WuBor   | Light          | 8-14          | Late   | 7      | 80    | 70  | 0   | 60  |
| WuBor   | Medium / Heavy | 9-19          | Late   | 7      | 80    | 70  | 0   | 60  |
| WuBor   | Denjin         | 6-8           | First  | 8      | 80    | 0   | 100 | 100 |
| WuBor   | Denjin         | 9-11          | Second | 6      | 80    | 78  | 0   | 121 |
| WuBor   | Denjin         | 12-19         | Late   | 7      | 80    | 70  | 0   | 60  |

</datatable>

Aerial:

<datatable>

|         | Version | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Light   | 6             | Clean  | 12     | 80    | 80  | 0   | 49  |
| Vanilla | Medium  | 6             | Clean  | 13     | 80    | 80  | 0   | 54  |
| Vanilla | Heavy   | 6             | Clean  | 14     | 80    | 80  | 0   | 60  |
| Vanilla | All     | 7-8           | Fist   | 10     | 80    | 80  | 0   | 57  |
| Vanilla | All     | 9-19          | Late   | 7      | 70    | 60  | 0   | 70  |
| WuBor   | Light   | 6             | Clean  | 12     | 80    | 70  | 0   | 55  |
| WuBor   | Medium  | 6             | Clean  | 13     | 80    | 70  | 0   | 55  |
| WuBor   | Heavy   | 6             | Clean  | 14     | 80    | 70  | 0   | 55  |
| WuBor   | All     | 7-8           | Fist   | 10     | 80    | 70  | 0   | 55  |
| WuBor   | All     | 9-19          | Late   | 7      | 70    | 60  | 0   | 70  |
| WuBor   | Denjin  | 6-8           | First  | 7      | 80    | 80  | 0   | 54  |
| WuBor   | Denjin  | 9-11          | Second | 6      | 80    | 80  | 0   | 112 |
| WuBor   | Denjin  | 12-19         | Late   | 7      | 80    | 70  | 0   | 55  |

</datatable>

* **Landing Lag (Light):** 22 > 6
* **Landing Lag (Medium):** 22 > 16
* **Landing Lag (Heavy):** 22 (unchanged)

### Down Special

<ovhl>**Denjin Charge (Down Special)**</ovhl>

* <ovhl>Ryu focuses, giving certain special moves new properties.</ovhl>
* <ovhl>Can be used in the air to stall your fall.</ovhl>
* <ovhl>Denjin Charge can be spent on any of Ryu’s specials by pressing Attack and Special at the same time.</ovhl>
* **Cancel Frame:** 52 (the charge is gained on frame 51)

<ovhl>**Denjin Rush (Down Special w/ Denjin Charge)**</ovhl>

* <ovhl>Ryu rushes forward.</ovhl>
* <ovhl>If an opponent is nearby, they will be frozen for 10 frames during Denjin Rush’s startup.</ovhl>
* <ovhl>Certain normals have adjusted properties if performed out of Denjin Rush.</ovhl>
* Ryu can attack out of Denjin Rush from frame 19.
* **Cancel Frame:** 33

Normals performed out of Denjin Rush (only the differences are listed):

<datatable>

| Move                   | Damage | Angle           | BKB | FKB | KBG | Extra Hitstun |
|:---------------------- |:------ |:--------------- |:--- |:--- |:--- |:------------- |
| Jab 1                  | 2      | 361             |     |     |     | +4            |
| Heavy Jab              | 10     | 75              | 40  | 10  | 75  | +8            |
| Forward Tilt (Light)   | 7      | 72              | 66  | 20  | 46  | +4            |
| Forward Tilt (Heavy), second hit | 7 | 70         | 20  | 40  | 90  | +4            |
| Up Tilt (Light)        | 2      | 75              |     |     |     | +4            |
| Up Tilt (Heavy), arm   | 12     | 80              | 70  | 10  | 70  | +4            |
| Down Tilt (Light)      | 2      | 65              |     |     |     | +5            |
| Down Tilt (Heavy)      | 7      | 55              |     |     |     | +4            |
| Down Smash (grounded opponent) | 8 | 361          | 30  | 30  | 0   |               |
| Down Smash (airborne opponent) | 8 | 35           | 50  | 0   | 50  |               |
| Neutral Air (early)    | 8      | 361 / 45        | 20  | 10  | 100 |               |
| Neutral Air (late)     | 4.5    | 361 / 45        | 13  | 10  | 90  |               |
| Forward Air (sweet)    | 14 / 12 | 61             | 70  | 10  | 56  |               |
| Forward Air (sour)     | 9 / 8  | 70              | 65  | 10  | 25  |               |

</datatable>

<ovhl>**Denjin Impact/Denjin Reversal (Shield Special w/ Denjin Charge)**</ovhl>

* <ovhl>If performed when Ryu is not in blockstun, he performs Denjin Impact.</ovhl>
* <ovhl>He can absorb 2 hits before his super armor breaks.</ovhl>
* <ovhl>If he absorbs a hit, the move’s properties are updated to crumple the opponent, giving Ryu the ability to combo off of it.</ovhl>
* <ovhl>Ryu can cancel into Denjin Impact as if it was a normal Special move.</ovhl>

Denjin Impact:

<datatable>

| Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| 26-27         | No hit absorbed      | 10     | 361   | 65  | 10  | 100 |
| 26-27         | After absorbing a hit (crumples) | 12 | 361 | 65 | 10 | 100 |

</datatable>

* **Cancel Frame:** 63

## Final Smash

<ovhl>**Shinku Hadoken**</ovhl>

* <ovhl>Can now be performed with 236236A.</ovhl>
* <ovhl>Superflash adjusted so the projectile is fired on what is effectively frame 11.</ovhl>
* <ovhl>Ryu is only intangible during the superflash.</ovhl>
* <ovhl>Reduced base projectile lifetime (95 > 80).</ovhl>
* <ovhl>Reduced travel speed (1.3 > 1.1).</ovhl>
* <ovhl>Removed the windbox pulling you into the move. Adjusted the other hitboxes to compensate.</ovhl>
* <ovhl>Damage of the multihits adjusted (1.0 > 1.25).</ovhl>
* <nerf>Pull-in hitbox removed.</nerf>
* <nerf>Overall size reduced.</nerf>
* <ovhl>Can now be blocked and reflected.</ovhl>

<ovhl>**Shin Shoryuken**</ovhl>

* <ovhl>Can now be performed with 236236B</ovhl>
* <ovhl>Intangibility adjusted to disappear if the initial hit whiffs.</ovhl>
* <ovhl>Superflash adjusted so this is effectively a frame 1 super.</ovhl>
* <ovhl>Removed the initial hitbox locking you into the move.</ovhl>
* <ovhl>Can now be blocked.</ovhl>

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
