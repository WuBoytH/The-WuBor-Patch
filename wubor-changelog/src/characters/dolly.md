# Terry [NEW]

*We (read: WuBoy and LemonPunk) have a kind of crazy Terry update in mind, but due to how big it is we’re taking the changes bit by bit. In general, we (read: WuBoy and Lemonpunk) felt like Terry’s offense was too linear, so here’s (some of) our approach to remedying that problem.*

## Stats

* **Air Dash Tier:** Average
* **Weight:** 108 > 100
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.111 > 0.08
* **Walk Speed:** 0.85 > 0.76
* **Walk Acceleration (Base):** 0.03 > 1.06
* **Initial Dash Speed:** 1.65 > 1.5
* **Run Speed:** 1.72 > 1.57
* **Run Acceleration (Additional):** 0.12 > 0.1
* **Air Speed:** 0.95 > 0.977
* **Air Acceleration (Base):** 0.01 > 0.0
* **Air Acceleration (Additional):** 0.05 > 0.04
* **Gravity:** 0.09 > 0.095
* **Fall Speed:** 1.48 > 1.5
* **Fast Fall Speed:** 2.368 > 2.4

## System

### General

* Terry now has unique sound effects for blocking attacks and parrying.
* Now uses his SF6 voice clips (when applicable).

### Autoturn

* <ovhl>Autoturn only happens during Idle and Crouch.</ovhl>

### Command Inputs

* <ovhl>Command Inputs have been adjusted:</ovhl>

<datatable>

| **Attack Name** | **Old Input** | **New Input** |
|:--- |:--- |:--- |
| Power Wave | N/A | 236 A |
| Power Charge | N/A | 236 B |
| Burning Knuckle | 236 A/B | 214 A |
| Crack Shoot | 214 A/B | 214 B |
| Power Dunk | 623 A/B | 623 B |
| Rising Tackle | [2]8 A/B | [2]8 A |
| Power Geyser | 21416 A/B | 21416 A |
| Buster Wolf | 236236 A/B | 236236 B |

</datatable>

* For moves with Light and Heavy versions, releasing the button within 5 frames performs the Light version.

### Super Specials

* <ovhl>Terry now gains meter by attacking the opponent. When he deals 100%, he gains one use of his Super Specials, and he can hold up to two charges at a time. When you have 2 charges, Terry radiates a yellow-ish aura. When Super Specials are used, an audio and visual cue will play.</ovhl>
* Hits that are shielded build 10% of their damage as meter.
* <ovhl>His Super Special meter does not reset on death.</ovhl>
* <ovhl>Terry’s Super Specials are now treated the same as his Final Smash instead of as a normal Special move. This means that (most of) his attacks that can cancel into Final Smash can now cancel into his Super Specials.</ovhl>
* <ovhl>His Smash Attacks and Crack Shoot **cannot** cancel into his Super Specials at all.</ovhl>
* <ovhl>The ability to reverse your Super Special input has been removed.</ovhl>
* Terry does not gain meter from his Super Specials.
* In Training Mode, holding Shield and pressing Up Taunt gives Terry one charge.

### Special Cancels

* <nerf>All Special Cancels will deal 0.65x damage, with knockback adjusted to compensate. The purpose is so Terry can have all of his cool combos without killing you in three interactions. Now it’s four.</nerf>
* Special-canceled moves have 1.15x base knockback.
* Power Wave, Buster Wolf, and Power Geyser do not have this penalty.

### Spot Dodge Attack

* <nerf>Removed.</nerf>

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

* <ovhl>Animation slightly adjusted.</ovhl>
* <buff>Additionally now cancels into F.Tilt (High) and U.Tilt.</buff>

<datatable>

|         | Active Frames | Hitbox          | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Close           | 3      | 361   | 10  | 0   | 10  |
| Vanilla | 3-4           | Far (pull-in)   | 3      | 180   | 30  | 0   | 10  |
| WuBor   | 4-5           | Close           | 2.5    | 65    | 30  | 0   | 10  |
| WuBor   | 4-5           | Far             | 2.5    | 85    | 30  | 0   | 10  |

</datatable>

* <nerf>**Cancel Frame:** 14 > 15</nerf>

### Jab 2

* <buff>Now cancels into F.Tilt (High) and U.Tilt.</buff>
* <ovhl>Animation adjusted so that Terry’s position is considered moved forwards. Mostly affects Specials and Jab 3’s positioning, if canceled into.</ovhl>

<datatable>

|         | Active Frames | Hitbox                             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | Close                              | 1      | 361   | 15  | 0   | 15  |
| Vanilla | 3             | Far (pull-in, airborne opponent)   | 1      | 170   | 25  | 0   | 15  |
| Vanilla | 3             | Far (pull-in, grounded opponent)   | 1      | 180   | 28  | 0   | 15  |
| Vanilla | 4-7           | Close                              | 2      | 361   | 25  | 0   | 15  |
| Vanilla | 4-7           | Far (pull-in, airborne opponent)   | 2      | 170   | 35  | 0   | 15  |
| Vanilla | 4-7           | Far (pull-in, grounded opponent)   | 2      | 180   | 38  | 0   | 15  |
| WuBor   | 5             | Close                              | 1.5    | 60    | 15  | 0   | 10  |
| WuBor   | 5             | Far                                | 1.5    | 70    | 20  | 0   | 10  |
| WuBor   | 6-9           | Close                              | 1.5    | 70    | 45  | 0   | 10  |
| WuBor   | 6-9           | Far (airborne opponent only)       | 1.5    | 80    | 45  | 0   | 10  |

</datatable>

* <nerf>**Cancel Frame:** 25 > 28</nerf>

### Jab 3

* <ovhl>Hitbox adjusted to follow his leg instead of covering a large amount of space at once.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | 7      | 47    | 70  | 0   | 60  |
| WuBor   | 7-10          | 7      | 39    | 72  | 0   | 44  |

</datatable>

* **Cancel Frame:** 34 > 35

### Dash Attack

<ovhl>**Power Charge (Dash Attack / 236 B)**</ovhl>

* <ovhl>Now uses the SF6 animation. Can now be input using a Quarter Circle Forward motion + Special on the ground. Has a light and heavy variant, similar to his other specials, depending on how long you hold Attack.</ovhl>
* <ovhl>**Light:** Comes out faster than the Heavy version, but travels a shorter distance, deals less damage and launches at a lower angle with less knockback. Can be canceled into Power Geyser and Buster Wolf.</ovhl>
* <ovhl>**Heavy:** Starts slower, but deals more damage and can be special canceled into his other Special moves, as well as Power Geyser and Buster Wolf.</ovhl>
* The 236 B version turns Terry around to match the direction of the input.

<datatable>

| Version | Active Frames | Damage | Angle | BKB | FKB | KBG | Cancel Frame |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |:------------ |
| Light   | 12-25         | 9      | 40    | 51  | 0   | 30  | 38           |
| Heavy   | 15-28         | 14     | 50    | 67  | 0   | 30  | 41           |

</datatable>

### Forward Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-13          | Leg    | 12     | 37    | 53  | 0   | 40  |
| Vanilla | 8-13          | Foot   | 13     | 37    | 53  | 0   | 36  |
| WuBor   | 10-15         | Leg    | 9      | 37    | 47  | 0   | 40  |
| WuBor   | 10-15         | Foot   | 9      | 37    | 47  | 0   | 36  |

</datatable>

* <nerf>No longer has upper leg intangibility.</nerf>
* <nerf>**Cancel Frame:** 28 > 32</nerf>

### Forward Tilt (High)

* <ovhl>Based on his Hammer Punch from SF6. You can’t special-cancel it, but it deals bonus shield damage.</ovhl>
* Can be canceled into Super Specials.
* The right arm is intangible on frames 1-22, and the left arm on frames 19-22.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 18-22         | Arm    | 14     | 20    | 56  | 0   | 60  |
| 20-22         | Body   | 14     | 20    | 56  | 0   | 60  |

</datatable>

* **Cancel Frame:** 41

### Forward Tilt (Low)

* <ovhl>Based on his 5LK from SF6. Special Cancelable, Command Cancelable into Up Tilt and F.Tilt (High), and also true combos into forward tilt, but it has a very short range and only the lowest hitbox hits aerial opponents.</ovhl>

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 6-7           | 5.4    | 81    | 62  | 0   | 12  |

</datatable>

* **Cancel Frame:** 23

### Up Tilt

* <ovhl>Now deals two hits, one at the bottom and one at the top.</ovhl>

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-11          | Inner      | 11     | 78    | 72  | 0   | 18  |
| Vanilla | 7-11          | Outer      | 11     | 78    | 78  | 0   | 18  |
| WuBor   | 7-8           | First hit  | 3      | 90    | 72  | 40  | 18  |
| WuBor   | 9-11          | Second hit | 8      | 75    | 60  | 0   | 18  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

### Down Tilt

* <ovhl>Based on his 2MK from SF6. Has some knockback growth, but it pretty much always combos into something.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 8-10          | Close  | 6      | 45    | 30  | 0   | 40  |
| 8-10          | Middle | 6      | 62    | 30  | 0   | 40  |
| 8-10          | Far    | 6      | 77    | 30  | 0   | 40  |

</datatable>

* **Cancel Frame:** 30

### Down Tilt 2

* <ovhl>The Fire Kick target combo from SF6. Special cancellable.</ovhl>
* Performed by pressing Down Tilt again when Down Tilt hits or is shielded.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 11-13         | 7      | 42    | 45  | 0   | 50  |

</datatable>

* **Cancel Frame:** 39

## Smash Attacks

### Forward Smash

* <buff>Early leg intangibility altered to further reinforce Terry's “Low Evade Attack” from his series of games. additionally the intangibility now extends fully to the hip, rather than stopping at the knee.</buff>
* <buff>The leg is intangible on frames 3-21.</buff>
* **Cancel Frame:** 51 (unchanged)

### Up Smash

* <buff>Now contains a brief window of arm intangibility during startup — these alterations are made to further reinforce Terry's “High Evade Attack” from his series of games.</buff>
* <buff>Both arms and shoulders are intangible on frames 1-12.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10            | Early  | 16     | 83    | 32  | 0   | 89  |
| Vanilla | 11-14         | Late   | 18     | 90    | 32  | 0   | 83  |
| WuBor   | 8             | Early  | 12     | 83    | 32  | 0   | 115 |
| WuBor   | 9-12          | Late   | 14     | 90    | 32  | 0   | 119 |

</datatable>

* **Cancel Frame:** 42 (unchanged)

### Down Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-11          | Inner  | 12     | 32    | 36  | 0   | 82  |
| Vanilla | 8-11          | Outer  | 12     | 32    | 31  | 0   | 87  |
| WuBor   | 10-13         | Inner  | 16     | 32    | 36  | 0   | 64  |
| WuBor   | 10-13         | Outer  | 16     | 32    | 31  | 0   | 68  |

</datatable>

* <nerf>**Cancel Frame:** 41 > 43</nerf>

## Aerials

### Neutral Air

* <nerf>Hitbox size decreased.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-8           | Early  | 7      | 62    | 20  | 0   | 100 |
| Vanilla | 9-19          | Late   | 5      | 62    | 20  | 0   | 100 |
| WuBor   | 5-9           | Early  | 7      | 62    | 20  | 0   | 100 |
| WuBor   | 10-20         | Late   | 5      | 62    | 20  | 0   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 34 > 35</nerf>
* <nerf>**Landing Lag:** 6 > 9</nerf>
* <nerf>**Autocancel Frame:** 24 > 25</nerf>

### Forward Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | Early  | 11     | 48    | 45  | 0   | 60  |
| Vanilla | 11-17         | Late   | 8      | 48    | 45  | 0   | 60  |
| WuBor   | 9-12          | Early  | 11     | 48    | 45  | 0   | 60  |
| WuBor   | 13-15         | Late   | 8      | 48    | 45  | 0   | 60  |

</datatable>

* <buff>**Cancel Frame:** 40 > 38</buff>
* <nerf>**Landing Lag:** 11 > 13</nerf>
* <buff>**Autocancel Frame:** 26 > 24</buff>

### Back Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 11-13         | Early  | 15     | 38    | 30  | 0   | 83  |
| Vanilla | 14-15         | Late   | 12     | 38    | 30  | 0   | 67  |
| WuBor   | 14-18         | Foot   | 15     | 32    | 30  | 0   | 83  |
| WuBor   | 14-18         | Leg    | 12     | 32    | 30  | 0   | 67  |

</datatable>

* <nerf>**Cancel Frame:** 40 > 43</nerf>
* <nerf>**Landing Lag:** 10 > 12</nerf>
* <nerf>**Autocancel Frame:** 30 > 33</nerf>

### Up Air

* <ovhl>Changed to his j.HK from Capcom vs SNK 2.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 6             | Foot   | 9      | 72    | 30  | 0   | 77  |
| 6             | Knee   | 9      | 68    | 30  | 0   | 77  |
| 6             | Thigh  | 6      | 64    | 28  | 0   | 77  |
| 7-8           | Foot   | 9      | 68    | 30  | 0   | 77  |
| 7-13          | Knee   | 9      | 64    | 30  | 0   | 77  |
| 7-13          | Thigh  | 6      | 64    | 28  | 0   | 77  |
| 9-13          | Foot   | 9      | 64    | 30  | 0   | 77  |

</datatable>

* **Cancel Frame:** 33
* <nerf>**Landing Lag:** 6 > 14</nerf>
* <nerf>**Autocancel Frame:** 18 > 25</nerf>

### Down Air

* <ovhl>Can no longer be special canceled.</ovhl>

<datatable>

|         | Active Frames | Hitbox                   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-15         | Spike                    | 17     | 310   | 15  | 0   | 85  |
| Vanilla | 12-15         | Body (grounded opponent) | 15     | 85    | 30  | 0   | 60  |
| Vanilla | 12-15         | Body (airborne opponent) | 15     | 67    | 30  | 0   | 60  |
| WuBor   | 16-19         | Spike                    | 17     | 315   | 30  | 0   | 85  |
| WuBor   | 16-19         | Body                     | 15     | 76    | 30  | 0   | 60  |

</datatable>

* <nerf>**Cancel Frame:** 33 > 37</nerf>
* <nerf>**Landing Lag:** 15 > 17</nerf>
* <nerf>**Autocancel Frame:** 24 > 28</nerf>

## Specials

### Neutral Special

<ovhl>**Power Wave (Neutral Special / 236 A)**</ovhl>

* <buff>Light Power Wave now travels slower on the ground (speed 1.2 > 0.9), but lasts for a longer amount of time (68 > 104 frames).</buff>
* <buff>Heavy Power Wave on the ground is now Round Wave, hitting three times and enabling follow-ups.</buff>
* Round Wave stays in place and lasts for 20 frames.
* <buff>Power Wave can now be Feinted on the ground.</buff>
* The feint is performed by holding Shield during the first 7 frames, and its cancel frame is 20.
* Grounded Power Wave can be canceled into Super Specials as the wave is released.

Projectile:

<datatable>

|         | Version                           | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Light (ground)                    | 8      | 55    | 50  | 0   | 20  |
| Vanilla | Heavy (ground)                    | 9      | 55    | 50  | 0   | 20  |
| Vanilla | Light (air)                       | 10     | 45    | 85  | 0   | 30  |
| WuBor   | Light (ground)                    | 6      | 55    | 50  | 0   | 20  |
| WuBor   | Round Wave (first and second hit) | 3      | 361   | 0   | 30  | 40  |
| WuBor   | Round Wave (final hit)            | 3      | 80    | 60  | 0   | 30  |
| WuBor   | Light (air)                       | 8      | 45    | 85  | 0   | 30  |

</datatable>

<datatable>

|         | Version | Projectile Fires | Cancel Frame |
|:------- |:------- |:---------------- |:------------ |
| Vanilla | Light   | 18               | 50           |
| Vanilla | Heavy   | 21               | 53           |
| WuBor   | Light   | 22               | 54           |
| WuBor   | Heavy   | 26               | 54           |

</datatable>

### Side Special

<nerf>**Burn Knuckle (Side Special / 214 A)**</nerf>

* <buff>Can now be feinted on the ground if Shield is pressed during the move’s startup.</buff>
* <nerf>Startup increased by 2 frames to accommodate this feature.</nerf>
* <buff>The Command input now adds an additional knee hitbox.</buff>
* The window to cancel into Super Specials on hit now lasts for the entire attack.

<datatable>

|         | Version         | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Light           | Clean  | 13     | 40    | 67  | 0   | 74  |
| Vanilla | Heavy           | Clean  | 14     | 40    | 65  | 0   | 74  |
| Vanilla | Light / Heavy   | Late   | 12     | 40    | 50  | 0   | 78  |
| Vanilla | Command (Light) | Clean  | 16     | 40    | 55  | 0   | 72  |
| Vanilla | Command (Heavy) | Clean  | 17     | 40    | 65  | 0   | 67  |
| Vanilla | Command         | Late   | 14     | 40    | 52  | 0   | 78  |
| WuBor   | Light           | Clean  | 10     | 40    | 67  | 0   | 74  |
| WuBor   | Heavy           | Clean  | 12     | 40    | 65  | 0   | 74  |
| WuBor   | Light / Heavy   | Late   | 9      | 40    | 50  | 0   | 78  |
| WuBor   | Command (Light) | Clean  | 13     | 40    | 67  | 0   | 74  |
| WuBor   | Command (Heavy) | Clean  | 15     | 40    | 65  | 0   | 74  |
| WuBor   | Command         | Late   | 12     | 40    | 52  | 0   | 78  |

</datatable>

### Back Special

<ovhl>**Crack Shoot (Back Special / 214 B)**</ovhl>

* <nerf>Startup increased.</nerf>
* <nerf>Light Crack Shoot now travels roughly half the distance from before.</nerf>
* <ovhl>Grounded opponents now get spiked.</ovhl>
* <ovhl>Aerial opponents are popped upwards for aerial follow-ups.</ovhl>
* The 214 B version deals 1.2x the listed damage, as in vanilla.

<datatable>

| Version | Hitbox                        | Damage | Angle | BKB | FKB | KBG |
|:------- |:----------------------------- |:------ |:----- |:--- |:--- |:--- |
| Light   | Lead-in (first frame)         | 2      | 368   | 0   | 0   | 100 |
| Light   | Lead-in (second frame)        | 2      | 368   | 75  | 0   | 20  |
| Light   | Final hit (grounded opponent) | 8      | 270   | 95  | 0   | 10  |
| Light   | Final hit (airborne opponent) | 6      | 78    | 75  | 0   | 20  |
| Heavy   | Lead-in                       | 2      | 368   | 0   | 0   | 100 |
| Heavy   | Final hit (grounded opponent) | 10     | 270   | 95  | 0   | 10  |
| Heavy   | Final hit (airborne opponent) | 6      | 78    | 75  | 0   | 20  |

</datatable>

* <buff>**Landing Lag:** 20 > 15</buff>

### Up Special

<buff>**Rising Tackle (Up Special / [2]8 A)**</buff>

* <buff>Terry will now snap to ledge from frames 35 onward.</buff>
* <buff>Added an early hitbox before Terry begins to rise. Because this is considered grounded, Terry can cancel into Super Specials off of this hitbox on the ground.</buff>
* The first rising hit now deals 0.3 damage like the other multihits.
* The [2]8 A version deals 1.2x the listed damage, as in vanilla.

<datatable>

|         | Version | Active Frames | Hitbox           | Damage | Angle   | BKB | FKB | KBG |
|:------- |:------- |:------------- |:---------------- |:------ |:------- |:--- |:--- |:--- |
| Vanilla | Simple  | 10            | First rising hit | 4      | 98 / 75 | 30  | 110 | 110 |
| Vanilla | Command | 10            | First rising hit | 4.5    | 98 / 75 | 30  | 110 | 110 |
| WuBor   | Simple  | 7-8           | Early hit        | 4      | 80      | 30  | 30  | 100 |
| WuBor   | Command | 7-8           | Early hit        | 4.5    | 80      | 30  | 30  | 100 |
| WuBor   | Both    | 10            | First rising hit | 0.3    | 98 / 75 | 30  | 110 | 110 |

</datatable>

### Down Special

<buff>**Power Dunk (Down Special / 623 B)**</buff>

* <buff>Attempted to prevent the final hit of Power Dunk from missing.</buff>
* <nerf>Ground version startup increased.</nerf>
* <nerf>Can no longer be reversed when canceled from Power Charge.</nerf>
* Added a knee strike hitbox on frame 6 of the startup.
* The rising knee now deals 1 damage throughout (was 1, then 2 on later frames).
* The late 14 damage hit of the dunk was removed; the dunk now deals the same damage for its whole duration.
* The 623 B version deals 1.2x the listed damage, as in vanilla.

Startup knee strike:

<datatable>

| Version | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Light   | 4.5    | 72    | 73  | 30  | 30  |
| Heavy   | 5.5    | 72    | 73  | 30  | 50  |

</datatable>

Dunk:

<datatable>

|         | Version         | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Light           | Early        | 12     | 50    | 80  | 0   | 65  |
| Vanilla | Heavy           | Early        | 12     | 50    | 80  | 0   | 70  |
| Vanilla | Command (Light) | Early        | 11     | 50    | 80  | 0   | 70  |
| Vanilla | Command (Heavy) | Early        | 11     | 50    | 80  | 0   | 75  |
| Vanilla | All             | Late         | 14     | 50    | 60  | 0   | 80  |
| Vanilla | Command (Heavy) | Late (spike) | 14     | 310   | 30  | 0   | 95  |
| WuBor   | Light           | All          | 11     | 50    | 80  | 0   | 65  |
| WuBor   | Heavy           | All          | 12     | 50    | 80  | 0   | 70  |
| WuBor   | Command (Light) | All          | 11     | 50    | 80  | 0   | 70  |
| WuBor   | Command (Heavy) | Early        | 12     | 50    | 80  | 0   | 75  |
| WuBor   | Command (Heavy) | Late (spike) | 12     | 310   | 20  | 0   | 60  |

</datatable>

* <nerf>**Landing Lag (Light, “autocancel”):** 9 > 18</nerf>
* <nerf>**Landing Lag (Heavy, “autocancel”):** 11 > 20</nerf>

<ovhl>**Power Dunk Break**</ovhl>

* <ovhl>There is also a new option called **Power Dunk Break**, performed by pressing Shield during Power Dunk’s startup on the ground. This can only be done if the initial knee strike hits either the opponent or a shield.</ovhl>
* Terry is intangible on frames 1-4.
* **Cancel Frame:** 25

## Final Smash

<buff>**Power Geyser (21416 A)**</buff>

* <buff>Heavy Armor now lasts longer (frames 1-14 > 1-22). Power Geyser itself is also transcendent.</buff>
* <ovhl>Now has input priority over Buster Wolf.</ovhl>

<datatable>

|         | Geyser Erupts | Cancel Frame |
|:------- |:------------- |:------------ |
| Vanilla | 20            | 72           |
| WuBor   | 28            | 80           |

</datatable>

<ovhl>**Triple Geyser**</ovhl>

* <ovhl>Holding Attack and Special during startup with an extra bar of meter has Terry perform Triple Geyser.</ovhl>
* <ovhl>Triple Geyser spends the extra meter.</ovhl>
* The geysers erupt on frames 28, 48 and 78.

<datatable>

| Hitbox                   | Damage | Angle | BKB | FKB | KBG |
|:------------------------ |:------ |:----- |:--- |:--- |:--- |
| First and second geysers | 6      | 42    | 30  | 25  | 100 |
| Third geyser             | 18     | 70    | 100 | 0   | 65  |

</datatable>

* **Cancel Frame:** 115

<ovhl>**Buster Wolf (236236 B)**</ovhl>

* <ovhl>Terry can cancel Buster Wolf 2 to perform Rising Force by inputting 236B > [2]8A before the launcher occurs. Additionally, if Terry has another Super Special charge, he can cancel Buster Wolf 2 into Power Geyser. Neither of these follow-ups suffer from Special Cancel damage reduction.</ovhl>
* <nerf>The dash’s hitbox now comes out on frame 18 (was frame 14).</nerf>
* <buff>Heavy Armor now lasts longer (frames 1-15 > 1-19).</buff>
* <nerf>The punching arm is no longer intangible during the dash.</nerf>
* <nerf>**Cancel Frame (on whiff):** 66 > 70</nerf>

Rising Force (the 236B follow-up):

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 15-28         | 10     | 30    | 50  | 10  | 50  |

</datatable>

* Can only be canceled into Rising Tackle ([2]8A), on hit.
* **Cancel Frame:** 41

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.6).
* The grab box now starts further back (Z 5 > 2.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Pummel

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1             | 1.5    | 361   | 0   | 30  | 100 |
| WuBor   | 7             | 2.2    | 361   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 7 > 15

### Forward Throw / Back Throw

* <ovhl>Now throws the opponent downwards at a fixed distance, with Terry releasing the opponent before they reach the floor.</ovhl>
* The opponent is released on frame 18 (was frame 30).

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10     | 45    | 60  | 0   | 59  |
| WuBor   | 7      | 330   | 0   | 60  | 100 |

</datatable>

* <buff>**Cancel Frame (Forward Throw):** 50 > 37</buff>
* <buff>**Cancel Frame (Back Throw):** 54 > 37</buff>

### Up Throw

<datatable>

|         | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Hit    | 5      | 80    | 30  | 0   | 100 |
| Vanilla | Throw  | 1      | 80    | 70  | 0   | 105 |
| WuBor   | Hit    | 5      | 80    | 30  | 0   | 100 |
| WuBor   | Throw  | 1      | 84    | 78  | 0   | 66  |

</datatable>

* **Cancel Frame:** 34 (unchanged)

### Down Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8      | 100   | 80  | 0   | 60  |
| WuBor   | 8      | 100   | 52  | 0   | 46  |

</datatable>

* **Cancel Frame:** 48 (unchanged)

## Taunts

### Up Taunt

* <funny>**U.Taunt:** Now deals damage, reference to Ken’s taunt from SF III, likely to appear on Ken at a later point.</funny>
  * <funny>Frame 22 - 29 Early Hit, Frame 42 - 49 Late Hit</funny>
  * <funny>Damage: 3/5</funny>
  * <funny>Shield Damage Modifier: 5/15</funny>
  * <funny>Angle: 90</funny>
  * <funny>Base Knockback: 32</funny>
  * <funny>Knockback Growth: 32/64</funny>
* <nerf>**Cancel Frame:** 50 > 60</nerf>

### Side Taunt

* <nerf>**S.Taunt:** Endlag Increased, this move was far too powerful prior.</nerf>

### Down Taunt

* <funny>**D.Taunt:** Now deals damage with a multihit on terry’s spinning hat, reference to Yun’s taunt from SF III</funny>
  * <funny>Frame 24 - 64</funny>
  * <funny>Damage: 0.4 per hit</funny>
  * <funny>Shield Damage Modifier: 0.2 per hit</funny>
  * <funny>Angle: 367</funny>
  * <funny>Base Knockback: 10/5</funny>
  * <funny>Knockback Growth: 30/10</funny>
  * <funny>Fixed Knockback : 10/5</funny>
* <nerf>**Cancel Frame:** 50 > 84</nerf>
