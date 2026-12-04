# Ken [NEW]

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 103 > 97
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.08
* **Initial Dash Speed:** 1.936 > 1.75
* **Run Speed:** 1.76 > 1.65
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.11 > 0.1
* **Air Friction:** 0.015 > 0.01

## System

### General

* Voice changed to David Matranga’s Street Fighter 6 voice.
* <ovhl>Idle animation updated to his Street Fighter 6 animation.</ovhl>

### Autoturn

* <ovhl>Autoturn only happens during Idle and Crouch.</ovhl>

### Command Inputs

* <ovhl>Command Inputs have been adjusted:</ovhl>
* Half Circle Forward and Quarter Circle Down kicks were removed.

<datatable>

| **Attack Name** | **Old Input** | **New Input** |
|:--- |:--- |:--- |
| Hadoken | 236 A/B | 236 A |
| Tatsumaki Senpukyaku | 214 A/B | 214 B |
| Shoryuken | 623 A/B | 623 A |
| Nata Otoshi Geri | 632 A | **Removed** |
| Oosoto Mawashi Geri | 41236 A | **Removed** |

</datatable>

* Dragon Punch and its adjacent inputs can be performed backwards to immediately turn yourself around. This applies to the following moves:
  * Shoryuken
  * Dragonlash Kick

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

* <ovhl>Changed to his 5LK.</ovhl>
* <ovhl>Special-cancelable, but cannot cancel into itself early like Ryu’s Jab 1.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 3-4           | 2      | 361   | 0   | 20  | 100 |

</datatable>

* **Cancel Frame:** 16

### Jab 2

* <ovhl>Changed to 5MK.</ovhl>

<datatable>

| Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| 7-9           | Grounded opponent          | 3      | 75    | 0   | 50  | 100 |
| 7-9           | Airborne opponent (close)  | 3      | 361   | 0   | 50  | 100 |
| 7-9           | Airborne opponent (far)    | 3      | 90    | 0   | 50  | 100 |

</datatable>

* **Cancel Frame:** 30

### Jab 3

* <ovhl>Changed to the final attack from his 5MK MK HK target combo.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 12-14         | 5      | 45    | 70  | 0   | 60  |

</datatable>

* **Cancel Frame:** 43

### Jab (Heavy)

* <ovhl>Second hitbox updated so that it properly follows his leg going downwards.</ovhl>
* <ovhl>Special-cancelable.</ovhl>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-12          | First hit  | 6      | 90    | 0   | 30  | 120 |
| Vanilla | 16-17         | Second hit | 10     | 361   | 30  | 0   | 92  |
| WuBor   | 9-12          | First hit  | 6      | 90    | 0   | 30  | 120 |
| WuBor   | 15-19         | Second hit | 10     | 361   | 30  | 0   | 92  |

</datatable>

* **Cancel Frame:** 33 (unchanged)

### Forward Tilt (Light) 1

* <ovhl>Changed to 5MP and has the Chin Buster target combo follow-up.</ovhl>
* <ovhl>Special-cancelable.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 5-8           | 6      | 65    | 20  | 20  | 46  |

</datatable>

* **Cancel Frame:** 22

### Forward Tilt (Light) 2

* <ovhl>The Chin Buster target combo follow-up.</ovhl>
* <ovhl>Special-cancelable.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 6      | 50    | 50  | 0   | 30  |

</datatable>

* **Cancel Frame:** 40

### Forward Tilt (Heavy)

* <ovhl>Is now special-cancelable.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-13         | Close  | 5      | 34    | 47  | 0   | 104 |
| Vanilla | 10-13         | Far    | 10     | 34    | 47  | 0   | 104 |
| WuBor   | 10-13         | All    | 12     | 45    | 45  | 0   | 40  |

</datatable>

* **Cancel Frame:** 35 (unchanged)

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

* <buff>Knockback normalized.</buff>
* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Grounded opponent (close) | 1.6 | 65 | 0 | 9  | 100 |
| Vanilla | 2-3           | Grounded opponent (far)   | 1.6 | 60 | 0 | 5  | 100 |
| Vanilla | 2-3           | Airborne opponent         | 1.6 | 65 | 0 | 11 | 100 |
| WuBor   | 5-6           | All    | 2      | 65    | 0   | 9   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 15 > 18</nerf>

### Down Tilt (Heavy)

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Foot   | 7      | 55    | 66  | 0   | 16  |
| Vanilla | 6-7           | Leg    | 5.5    | 55    | 66  | 0   | 16  |
| WuBor   | 6-7           | All    | 6      | 55    | 66  | 0   | 16  |

</datatable>

* **Cancel Frame:** 28 (unchanged)

## Smash Attacks

### Up Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9             | Early  | 17     | 83    | 32  | 0   | 82  |
| Vanilla | 10-12         | Late   | 13.5   | 83    | 32  | 0   | 86  |
| WuBor   | 9             | Early  | 16     | 83    | 32  | 0   | 82  |
| WuBor   | 10-12         | Late   | 12     | 83    | 32  | 0   | 86  |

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
| WuBor   | 9-10          | Foot   | 16     | 35    | 50  | 0   | 47  |
| WuBor   | 9-10          | Leg    | 12     | 80    | 50  | 0   | 50  |

</datatable>

* <nerf>**Cancel Frame:** 42 > 46</nerf>

## Aerials

### Neutral Air

* <nerf>Now reverse-hits instead of always sending in front of Ken.</nerf>

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Early (close) | 6.5    | 361   | 20  | 0   | 100 |
| Vanilla | 6-8           | Early (far)   | 8      | 361   | 20  | 0   | 100 |
| Vanilla | 9-17          | Late (close)  | 4      | 361   | 20  | 0   | 90  |
| Vanilla | 9-17          | Late (far)    | 6.5    | 361   | 20  | 0   | 90  |
| WuBor   | 6-8           | Early         | 6      | 361   | 20  | 0   | 100 |
| WuBor   | 9-17          | Late          | 4      | 361   | 20  | 0   | 90  |

</datatable>

* **Cancel Frame:** 28 (unchanged)
* <nerf>**Landing Lag:** 5 > 10</nerf>

### Forward Air

* <nerf>No longer special-cancelable.</nerf>
* **Cancel Frame:** 37 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

### Back Air

* <nerf>No longer special-cancelable.</nerf>
* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* <nerf>Adjusted hitbox shape.</nerf>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-9           | 6.5    | 75    | 20  | 0   | 100 |
| WuBor   | 5-9           | 6      | 75    | 20  | 0   | 100 |

</datatable>

* **Cancel Frame:** 36 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

### Down Air

* <nerf>No longer special-cancelable.</nerf>

<datatable>

|         | Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-12          | Spike (airborne opponent) | 15     | 300   | 10  | 0   | 80  |
| Vanilla | 8-12          | Grounded opponent         | 12     | 84    | 60  | 0   | 14  |
| Vanilla | 8-12          | Sour (airborne opponent)  | 11     | 48    | 20  | 0   | 80  |
| WuBor   | 12-16         | Spike (airborne opponent) | 15     | 300   | 10  | 0   | 80  |
| WuBor   | 12-16         | Grounded opponent         | 12     | 84    | 60  | 0   | 14  |
| WuBor   | 12-16         | Sour (airborne opponent)  | 11     | 48    | 20  | 0   | 80  |

</datatable>

* <nerf>**Cancel Frame:** 46 > 50</nerf>
* <nerf>**Landing Lag:** 15 > 17</nerf>

## Specials

### Neutral Special

<ovhl>**Hadoken (Neutral Special / 236 A)**</ovhl>

* <ovhl>Has varied startup based on the strength of the move.</ovhl>
* <ovhl>Shield pushback increased (x2.2).</ovhl>

Projectile:

<datatable>

|         | Version                | Damage | Angle                   | BKB | FKB | KBG |
|:------- |:---------------------- |:------ |:----------------------- |:--- |:--- |:--- |
| Vanilla | Light                  | 4.5    | 0 (grounded) / 60 (air) | 45 (grounded) / 65 (air) | 0 | 10 |
| Vanilla | Medium                 | 5      | 0 (grounded) / 60 (air) | 50 (grounded) / 65 (air) | 0 | 10 |
| Vanilla | Heavy                  | 5.5    | 0 (grounded) / 60 (air) | 55 (grounded) / 65 (air) | 0 | 10 |
| WuBor   | Light / Medium / Heavy | 6      | 65                      | 65  | 0   | 10  |

</datatable>

<datatable>

|         | Version | Projectile Fires | Cancel Frame |
|:------- |:------- |:---------------- |:------------ |
| Vanilla | All     | 13               | 58           |
| WuBor   | Light   | 16               | 49           |
| WuBor   | Medium  | 14               | 49           |
| WuBor   | Heavy   | 12               | 49           |

</datatable>

### Jinrai Kick

<ovhl>**Jinrai Kick (236 B) (Ground Only)**</ovhl>

* <ovhl>Ken spins, delivering a flaming kick. Pressing Special and a direction performs various follow-ups:</ovhl>
  * <ovhl>Holding Down has Ken deliver a shin kick, popping opponents upwards.</ovhl>
  * <ovhl>Holding Up has Ken deliver an axe kick, dealing heavy shield damage.</ovhl>
  * <ovhl>Holding Forward has Ken perform another roundhouse kick, launching opponents away.</ovhl>

<datatable>

| Version                  | Active Frames | Damage | Angle   | BKB | FKB | KBG | Cancel Frame |
|:------------------------ |:------------- |:------ |:------- |:--- |:--- |:--- |:------------ |
| Jinrai Kick              | 16-19         | 6      | 80 / 90 | 0   | 50  | 100 | 41           |
| Follow-up: Down (shin)   | 6-9           | 6      | 80      | 60  | 0   | 60  | 25           |
| Follow-up: Up (axe)      | 15-19         | 10     | 361     | 60  | 0   | 60  | 38           |
| Follow-up: Forward (roundhouse) | 10-13  | 8      | 45      | 80  | 0   | 80  | 37           |

</datatable>

### Dragonlash Kick

<ovhl>**Dragonlash Kick (623 B)**</ovhl>

* <ovhl>Ken leaps forwards and delivers a flying roundhouse kick. He can influence his jump distance by holding forwards or backwards.</ovhl>
* <ovhl>Has different properties depending on move strength:</ovhl>
  * <ovhl>Light and Medium: Always launches outwards.</ovhl>
  * <ovhl>Heavy: Spikes airborne opponents slightly behind Ken, otherwise launches outwards.</ovhl>
* <ovhl>If performed during Quick Dash, Ken delivers an extra knee strike to aerial opponents before the roundhouse kick. The roundhouse has the same properties as the Heavy version.</ovhl>

<datatable>

| Version            | Active Frames | Hitbox                        | Damage | Angle | BKB | FKB | KBG |
|:------------------ |:------------- |:----------------------------- |:------ |:----- |:--- |:--- |:--- |
| Light              | 29-31         |                               | 9      | 361   | 60  | 0   | 40  |
| Medium             | 29-31         |                               | 11     | 361   | 60  | 0   | 40  |
| Heavy / Quick Dash | 25-31         | Airborne opponent             | 7      | 250   | 60  | 0   | 40  |
| Heavy / Quick Dash | 29-31         | Grounded opponent             | 12     | 361   | 60  | 0   | 40  |
| Quick Dash         | 17-20         | Knee (airborne opponent only) | 5      | 361   | 0   | 60  | 100 |

</datatable>

### Side Special

<ovhl>**Tatsumaki Senpukyaku (Side Special / 214 B)**</ovhl>

* <ovhl>Now uses the animations from SF6.</ovhl>
* <ovhl>Now has a proper finisher hitbox.</ovhl>
* <ovhl>The amount of loops performed have been updated for both the ground and air versions:</ovhl>
  * <ovhl>Light: 0 (skips straight to the finisher hitbox)</ovhl>
  * <ovhl>Medium: 1</ovhl>
  * <ovhl>Heavy: 2</ovhl>
* <ovhl>If performed during Quick Dash, Ken rises and deals multiple hits before spiking the opponent outwards.</ovhl>

<datatable>

| Hitbox                            | Damage | Angle | BKB | FKB | KBG |
|:--------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Startup                           | 3      | 361   | 0   | 100 | 50  |
| Loop (grounded opponent)          | 3      | 55    | 55  | 0   | 20  |
| Loop (airborne opponent)          | 3      | 31    | 64  | 0   | 25  |
| Finisher, grounded (Light)        | 2      | 60    | 60  | 0   | 30  |
| Finisher, grounded (Medium)       | 2      | 50    | 80  | 0   | 30  |
| Finisher, grounded (Heavy)        | 2      | 40    | 90  | 0   | 30  |
| Finisher, aerial (Light)          | 2      | 50    | 70  | 0   | 30  |
| Finisher, aerial (Medium)         | 2      | 45    | 80  | 0   | 30  |
| Finisher, aerial (Heavy)          | 2      | 40    | 90  | 0   | 30  |
| Quick Dash version: startup       | 3      | 45    | 40  | 50  | 30  |
| Quick Dash version: loop          | 2      | 35 / 30 | 40 / 55 | 60 | 30 / 20 |
| Quick Dash version: final spin    | 2      | 50    | 40  | 50  | 30  |
| Quick Dash version: spike         | 5      | 340   | 50  | 0   | 70  |

</datatable>

* **Cancel Frame (after the finisher):** 25 grounded, 35 aerial

### Up Special

<ovhl>**Shoryuken (Up Special / 623 A)**</ovhl>

* <ovhl>Light Shoryuken on the ground now jumps lower than before.</ovhl>
* <ovhl>No longer has fire effects.</ovhl>
* <ovhl>If performed during Quick Dash, it regains its fire and always acts like the Heavy version, but deals two extra hits.</ovhl>
* <ovhl>The late hit (frames 12-19) of the Medium and Heavy versions now uses the Light version’s late hit (7 damage, angle 70, BKB 60, KBG 90 grounded / 70 aerial).</ovhl>
* <ovhl>The command input version is now intangible from frame 1 (was frame 4).</ovhl>
* <nerf>Performing the command input no longer reduces his landing lag.</nerf>
* <nerf>**Landing Lag (Light):** 12 > 18</nerf>
* <nerf>**Landing Lag (Medium):** 16 > 22</nerf>
* <nerf>**Landing Lag (Heavy):** 18 > 26</nerf>

Quick Dash version:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 5             | First  | 2.2    | 100 (grounded) / 90 (aerial) | 0 | 100 (grounded) / 90 (aerial) | 100 |
| 6-8           | Second | 3      | 366   | 95 (grounded) / 0 (aerial) | 0 (grounded) / 100 (aerial) | 10 (grounded) / 100 (aerial) |
| 9-19          | Launch | 6.5 (grounded) / 6 (aerial) | 70 | 80 (grounded) / 76 (aerial) | 0 | 126 (grounded) / 107 (aerial) |

</datatable>

### Down Special

<ovhl>**Quick Dash (Down Special)**</ovhl>

* <ovhl>Ken does a dash forwards with his feet on fire. Can transition into the following after frame 12:</ovhl>
  * <ovhl>Press Attack for Quick Dash Kick</ovhl>
  * <ovhl>Press Shield for Quick Dash Cancel</ovhl>
  * <ovhl>Shoryuken</ovhl>
  * <ovhl>Tatsumaki Senpukyaku</ovhl>
  * <ovhl>Dragonlash Kick (Pressing Down Special during Quick Dash also counts as Dragonlash Kick)</ovhl>
* <ovhl>Autocancels if Ken lands during Quick Dash, Quick Dash Kick, or Quick Dash Cancel.</ovhl>
* The follow-ups are available from frame 12 to frame 29.
* **Cancel Frame (Quick Dash):** 45
* **Cancel Frame (Quick Dash Cancel):** 12

Quick Dash Kick:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-13         | 10     | 45    | 70  | 0   | 10  |

</datatable>

* **Cancel Frame:** 33

## Final Smash

* <ovhl>The simple input Final Smashes were swapped - Shippu Jinraikyaku is now the “far” Final Smash, while Shinryuken is the close one.</ovhl>

<ovhl>**Shinryuken**</ovhl>

* <ovhl>Can now be performed with 236236A.</ovhl>
* <ovhl>Removed the initial pull-in hitboxes.</ovhl>
* <ovhl>Intangibility adjusted to last until the launcher hitbox ends.</ovhl>
* <ovhl>Can now be blocked.</ovhl>

<ovhl>**Shippu Jinraikyaku**</ovhl>

* <ovhl>Can now be performed with 236236B.</ovhl>
* <ovhl>Removed the initial hitbox locking you into the move.</ovhl>
* <ovhl>Intangibility adjusted to disappear after the first kick hitbox, even if the full move connects.</ovhl>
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
