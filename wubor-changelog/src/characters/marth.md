# Marth [NEW]

*A crazy idea conceptualized over a year ago (as of June 2022), finally coming to fruition. This is probably one of the most extreme ways to replace a Counter, and while it’s technically demanding to pull off the crazy stuff, the reward definitely feels worth it.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 90 > 86
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.114 > 0.075
* <nerf>**Initial Dash Speed:** 2.255 > 2.0</nerf>
* <nerf>**Run Speed:** 1.964 > 1.77</nerf>
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.0902 > 0.082
* <nerf>**Walk Speed:** 1.575 > 1.486</nerf>
* **Air Friction:** 0.00375 > 0.006

## System

### General

* <ovhl>Incredibly minor damage changes made across the board (talking a difference of 0.5 damage at most).</ovhl>
* <ovhl>Incredibly minor hitlag reductions on tippers (usually going from 1.2x to 1.0x, or 1.5x to 1.25x).</ovhl>
* Moves with separate tipper hitboxes list them as "Tipper" in the tables below; "Blade" is the rest of the sword.

### Air of Nobility

* <ovhl>**Down Special:** Activates **Air of Nobility**, which puts Marth into **Noble Stance**. Air of Nobility can be disabled with a Down Special or Shield input, and is the basis for **Unstance Canceling**.</ovhl>
* Down Special no longer performs an attack by itself. It toggles Air of Nobility at any time, even in the middle of another action; Marth then enters Noble Stance as soon as he is able to act.
* Air of Nobility cannot be activated during Dancing Blade or Dolphin Slash.
* After toggling Air of Nobility on or off, it cannot be toggled again for 20 frames.
* Shield only disables Air of Nobility if Grab is not held.
* <buff>**Jabs and Tilts** are special-cancelable into **Noble Stance.**</buff>
* With Air of Nobility active, Jab, Forward Tilt, Up Tilt, Down Tilt and all aerials cancel into Noble Stance on hit or block. On the ground, a Noble attack or Noble special can be input directly instead; in the air, a Noble special.
* Marth can act out of the Noble Stance entry animation from frame 7 (ground and air).
* The first time Marth enters Noble Stance in the air while falling, his fall is halted. This happens once per airtime.
* Air of Nobility is lost when Marth leaves Noble Stance for any other action, such as being hit.

### Noble Stance

* <ovhl>**Noble Stance:** While in Noble Stance, Marth cannot Run, Walk, Jump, Shield, or Dodge. Instead, Marth can dash forwards and backwards. In addition, Marth has a new set of normals and specials. In the air, Marth can only perform Noble Specials while in Noble Stance.</ovhl>
* Marth can still crouch while in Noble Stance.
* In the air, Marth's horizontal air speed is reduced to 0.3x while in Noble Stance.
* <ovhl>Noble Stance moves will have a **N.** in front of them. For example, **Jab 1** means his normal Jab 1, while **N.Jab** means his Noble Stance Jab.</ovhl>
* Disabling Air of Nobility while standing or crouching in Noble Stance makes Marth perform the Stance Drop animation, which he can act out of from frame 7.

### Target Combo

* <ovhl>Noble Stance’s jabs and tilts have their own “target combo”.</ovhl>
* <ovhl>**N.Jab** > **N.DTilt (Tap/Hold)** > **N.UTilt (Tap/Hold)** > **N.BTilt** > **N.FTilt (Tap/Hold)** > **N.Specials.**</ovhl>
* <ovhl>You can skip certain parts of the target combo, so **N.Jab** > **N.UTilt** > **N.Special** is valid.</ovhl>
* <ovhl>All of Noble Stance’s cancels happen on hit or block.</ovhl>
* Each Noble attack can only cancel into attacks later in the order, or into a Noble special. Only N.Jab can also cancel into N.Dash.
* N.DTilt, N.UTilt and N.FTilt check whether Attack is still held a few frames into the move to choose between the Tap and Hold versions.

### Unstance Canceling

* <ovhl>**Unstance Canceling:** Canceling your stance during a cancel window allows you to perform any of Marth’s normal attacks without needing to go through the Stance Drop animation first.</ovhl>
* The cancel windows are the same ones used for the Noble Stance cancels: a Noble attack that has hit or been blocked, N.Dash after its first 8 frames, and a successful Parry.
* An Unstance Cancel can go into Marth's normal ground attacks, grab, specials or taunts.
* Jabs, tilts, smash attacks, Shield Breaker and Dolphin Slash performed out of an Unstance Cancel have a red sword trail and fire hit effects. This is visual only.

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

Jab 1:

* <buff>The tipper was given Smash 4’s knockback data.</buff>

<datatable>

|         | Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Arm                   | 3      | 361   | 30  | 0   | 15  |
| Vanilla | 5-6           | Blade                 | 3      | 361   | 30  | 0   | 12  |
| Vanilla | 5-6           | Tipper (vs. fighters) | 5      | 180   | 30  | 0   | 12  |
| Vanilla | 5-6           | Tipper (vs. others)   | 5      | 361   | 30  | 0   | 12  |
| WuBor   | 5-7           | Arm                   | 3      | 65    | 55  | 0   | 30  |
| WuBor   | 5-7           | Blade                 | 3      | 78    | 55  | 0   | 30  |
| WuBor   | 5-7           | Tipper                | 5      | 90    | 55  | 0   | 30  |

</datatable>

* **Cancel Frame:** 26 (unchanged)
* Jab 2 can now be started from frame 17 instead of frame 10.

### Dash Attack

* <ovhl>Now sends opponents behind Marth.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-16         | Blade  | 10     | 45    | 70  | 0   | 55  |
| Vanilla | 13-16         | Tipper | 13     | 45    | 93  | 0   | 58  |
| Vanilla | 13-16         | Arm    | 9      | 361   | 35  | 0   | 60  |
| Vanilla | 13-16         | Body   | 9      | 361   | 35  | 0   | 60  |
| WuBor   | 11-13         | Blade  | 7      | 70    | 65  | 0   | 55  |
| WuBor   | 11-13         | Tipper | 10     | 70    | 65  | 0   | 58  |
| WuBor   | 11-14         | Arm    | 7      | 70    | 65  | 0   | 55  |
| WuBor   | 11-14         | Body   | 7      | 70    | 50  | 0   | 65  |
| WuBor   | 14            | Blade  | 10     | 70    | 65  | 0   | 55  |
| WuBor   | 14            | Tipper | 13     | 70    | 65  | 0   | 58  |

</datatable>

* <buff>**Cancel Frame:** 50 > 38</buff>

### Forward Tilt

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-11          | Blade / Arm  | 9      | 361   | 30  | 0   | 70  |
| Vanilla | 8-11          | Tipper       | 12     | 361   | 55  | 0   | 85  |
| WuBor   | 8-11          | Blade / Arm  | 9      | 45    | 62  | 0   | 75  |
| WuBor   | 8-11          | Tipper       | 12     | 45    | 62  | 0   | 75  |

</datatable>

* **Cancel Frame:** 34 (unchanged)

### Up Tilt

<datatable>

|         | Active Frames | Hitbox                 | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6             | Blade (extra hitbox)   | 6      | 100   | 65  | 0   | 100 |
| Vanilla | 6-8           | Blade                  | 6      | 100   | 65  | 0   | 100 |
| Vanilla | 6-8           | Arm / Body             | 5      | 100   | 65  | 0   | 100 |
| Vanilla | 6-8           | Tipper                 | 10     | 100   | 65  | 0   | 100 |
| Vanilla | 9-12          | Blade                  | 6      | 85    | 52  | 0   | 100 |
| Vanilla | 9-12          | Arm / Body             | 5      | 100   | 52  | 0   | 100 |
| Vanilla | 9-12          | Tipper                 | 10     | 85    | 52  | 0   | 100 |
| WuBor   | 6             | Blade (extra hitbox)   | 5      | 100   | 65  | 0   | 100 |
| WuBor   | 6-8           | Blade                  | 6      | 100   | 65  | 0   | 100 |
| WuBor   | 6-8           | Arm / Body             | 5      | 100   | 65  | 0   | 100 |
| WuBor   | 6-8           | Tipper                 | 10     | 100   | 65  | 0   | 100 |
| WuBor   | 9-12          | Blade                  | 6      | 85    | 52  | 0   | 100 |
| WuBor   | 9-12          | Arm / Body             | 5      | 85    | 52  | 0   | 100 |
| WuBor   | 9-12          | Tipper                 | 10     | 85    | 52  | 0   | 100 |

</datatable>

* **Cancel Frame:** 34 (unchanged)

## Aerials

### Neutral Air

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Blade       | 3.5    | 75    | 45  | 0   | 50  |
| Vanilla | 6-7           | Arm         | 3.5    | 80    | 45  | 0   | 50  |
| Vanilla | 6-7           | Tipper      | 5      | 90    | 35  | 0   | 50  |
| Vanilla | 15-21         | Blade / Arm | 7      | 361   | 50  | 0   | 90  |
| Vanilla | 15-21         | Tipper      | 9.5    | 361   | 60  | 0   | 100 |
| WuBor   | 6-7           | Blade       | 3      | 75    | 45  | 0   | 50  |
| WuBor   | 6-7           | Arm         | 3      | 80    | 45  | 0   | 50  |
| WuBor   | 6-7           | Tipper      | 5      | 90    | 35  | 0   | 50  |
| WuBor   | 15-21         | Blade / Arm | 7      | 361   | 50  | 0   | 90  |
| WuBor   | 15-21         | Tipper      | 9      | 361   | 60  | 0   | 100 |

</datatable>

* **Cancel Frame:** 50 (unchanged)
* <nerf>**Landing Lag:** 7 > 10</nerf>

### Forward Air

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Blade / Arm | 8      | 361   | 40  | 0   | 80  |
| Vanilla | 6-8           | Tipper      | 11.5   | 361   | 40  | 0   | 80  |
| WuBor   | 6-8           | Blade / Arm | 9      | 361   | 20  | 0   | 70  |
| WuBor   | 6-8           | Tipper      | 13     | 67    | 42  | 0   | 70  |

</datatable>

* **Cancel Frame:** 38 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Back Air

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-11          | Blade / Arm | 9      | 361   | 40  | 0   | 85  |
| Vanilla | 7-11          | Tipper      | 12.5   | 361   | 40  | 0   | 94  |
| WuBor   | 7-11          | Blade / Arm | 9      | 361   | 40  | 0   | 85  |
| WuBor   | 7-11          | Tipper      | 13     | 361   | 40  | 0   | 94  |

</datatable>

* **Cancel Frame:** 40 (unchanged)
* <nerf>**Landing Lag:** 10 > 13</nerf>

### Up Air

<datatable>

|         | Active Frames | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-9           | Blade / Arm / Body | 9.5    | 80    | 40  | 0   | 80  |
| Vanilla | 5-9           | Tipper             | 13     | 90    | 40  | 0   | 84  |
| WuBor   | 5-9           | Blade / Arm / Body | 9      | 80    | 40  | 0   | 80  |
| WuBor   | 5-9           | Tipper             | 13     | 90    | 40  | 0   | 84  |

</datatable>

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 8 > 12</nerf>

### Down Air

* <buff>Animation adjusted. The tipper now always spikes until frame 13.</buff>

<datatable>

|         | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-13          | Arm                     | 12     | 361   | 30  | 0   | 70  |
| Vanilla | 9-13          | Blade                   | 12     | 80    | 40  | 0   | 70  |
| Vanilla | 9-13          | Tipper                  | 14     | 361   | 20  | 0   | 80  |
| Vanilla | 11            | Spike (below Marth)     | 15     | 270   | 20  | 0   | 80  |
| WuBor   | 9-15          | Arm                     | 12     | 361   | 30  | 0   | 70  |
| WuBor   | 9-15          | Blade                   | 12     | 361   | 40  | 0   | 70  |
| WuBor   | 9-12          | Tipper                  | 14     | 270   | 20  | 0   | 70  |
| WuBor   | 13-15         | Tipper                  | 14     | 361   | 40  | 0   | 70  |

</datatable>

* **Cancel Frame:** 60 (unchanged)
* <nerf>**Landing Lag:** 14 > 18</nerf>

## Specials

### Side Special

* <ovhl>**Dancing Blade:** Is now only three stages. The fourth stage now happens on the third stage. Dancing Blade 3 Low is now on the second stage.</ovhl>
* **Stage 1:** Dancing Blade 1.
* **Stage 2:** Dancing Blade 2 (Neutral), Dancing Blade 2 (Up), or, when holding down, Dancing Blade 3 (Down).
* **Stage 3:** Dancing Blade 4 (Neutral), Dancing Blade 4 (Up) or Dancing Blade 4 (Down).
* Dancing Blade 3 (Neutral) and Dancing Blade 3 (Up) are no longer used.
* The hitbox data of each of these attacks is unchanged from vanilla.

### Up Special

* The lower blade hitbox of the late hit now uses the same angle as the upper blade hitbox.
* Marth can now grab ledges from frame 12 instead of frame 7.

<datatable>

|         | Active Frames | Hitbox              | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Early (outer)       | 11     | 361   | 70  | 0   | 74  |
| Vanilla | 5-6           | Early (inner)       | 11     | 74    | 70  | 0   | 74  |
| Vanilla | 6-11          | Late (upper blade)  | 7      | 361   | 20  | 0   | 90  |
| Vanilla | 6-11          | Late (lower blade)  | 7      | 74    | 20  | 0   | 90  |
| WuBor   | 5-6           | Early (outer)       | 11     | 361   | 70  | 0   | 74  |
| WuBor   | 5-6           | Early (inner)       | 11     | 74    | 70  | 0   | 74  |
| WuBor   | 6-11          | Late (upper blade)  | 7      | 361   | 20  | 0   | 90  |
| WuBor   | 6-11          | Late (lower blade)  | 7      | 361   | 20  | 0   | 90  |

</datatable>

### Down Special

* See [Air of Nobility](#air-of-nobility) and [Noble Stance](#noble-stance) under System, and the Noble Stance moveset below.
* Counter itself is now **N.Neutral Special - Parry**.

## Noble Stance

* Noble Stance moves are listed in target combo order, followed by the Noble specials and N.Dash.
* See [Noble Stance](#noble-stance) and [Target Combo](#target-combo) under System for the stance rules.

### N.Jab

* <ovhl>A quick sword swipe downwards. Pushes the opponent very slightly away. Is additionally cancellable into **N.Dash**.</ovhl>
* Deals 1 less frame of hitstun.

<datatable>

| Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| 7-8           | Blade / Arm | 3      | 361   | 45  | 0   | 12  |
| 7-8           | Tipper      | 6      | 361   | 38  | 0   | 12  |

</datatable>

* **Cancel Frame:** 27

### N.Down Tilt (Tap)

* <ovhl>A low sword swipe upwards. Sends the opponent slightly upwards.</ovhl>
* Marth ends the move in his Noble Stance crouch.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 10-16         | Blade  | 3      | 85    | 60  | 0   | 12  |
| 10-16         | Tipper | 6      | 98    | 60  | 0   | 12  |

</datatable>

* **Cancel Frame:** 42

### N.Down Tilt (Hold)

* <ovhl>If Attack is held by frame 6 of **N.DTilt**, Marth instead transitions into a jump, then falls down with a low-hitting slash. This slash spikes grounded opponents, while popping aerial opponents upwards. Marth can influence the direction of his jump by holding the stick Left or Right before he leaves the ground.</ovhl>
* Marth's legs are intangible from the start of the jump until the slash comes out.
* The frames below are counted from the start of the jump, which begins on frame 6 of N.Down Tilt.

<datatable>

| Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| 28-30         | Blade (grounded opponents)   | 3      | 270   | 90  | 0   | 10  |
| 28-30         | Blade (airborne opponents)   | 3      | 90    | 60  | 0   | 10  |
| 28-30         | Tipper (grounded opponents)  | 6      | 270   | 90  | 0   | 10  |
| 28-30         | Tipper (airborne opponents)  | 6      | 90    | 60  | 0   | 10  |

</datatable>

* **Cancel Frame:** 52

### N.Up Tilt (Tap)

* <ovhl>An overhead swipe downwards. Sends the opponent out and away from Marth and has synergy with **N.FTilt** and **N.Side Special**.</ovhl>

<datatable>

| Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| 14-19         | Blade / Arm | 3      | 0     | 60  | 20  | 12  |
| 14-19         | Tipper      | 6      | 0     | 60  | 20  | 12  |

</datatable>

* **Cancel Frame:** 40

### N.Up Tilt (Hold)

* <ovhl>Quickly brings his sword low to the ground to slash upwards.</ovhl>
* Performed if Attack is held by frame 6 of N.Up Tilt.

<datatable>

| Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| 16-18         | Blade       | 3      | 80    | 70  | 20  | 12  |
| 16-18         | Tipper      | 6      | 80    | 70  | 20  | 12  |
| 19-21         | Blade / Arm | 3      | 80    | 60  | 20  | 12  |
| 19-21         | Tipper      | 6      | 80    | 60  | 20  | 12  |

</datatable>

* **Cancel Frame:** 48

### N.Back Tilt

* <ovhl>A horizontal swipe while stepping backwards. Unlike the other tilts, this one does not have a **(Hold)** variant.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 12-15         | Blade  | 3      | 361   | 0   | 80  | 100 |
| 12-15         | Tipper | 6      | 361   | 0   | 80  | 100 |
| 12-15         | Leg    | 3      | 361   | 0   | 80  | 100 |

</datatable>

* **Cancel Frame:** 35

### N.Forward Tilt (Tap)

* <ovhl>A lunging stab. Holding the Attack button causes this move to deal more damage and launch the opponent.</ovhl>

<datatable>

| Active Frames | Hitbox              | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------------- |:------ |:----- |:--- |:--- |:--- |
| 16-17         | Early (Blade / Arm) | 4      | 361   | 70  | 0   | 12  |
| 16-17         | Early (Tipper)      | 8      | 361   | 70  | 0   | 12  |
| 18-24         | Late (Blade / Arm)  | 3      | 361   | 60  | 0   | 12  |
| 18-24         | Late (Tipper)       | 6      | 361   | 60  | 0   | 12  |

</datatable>

* **Cancel Frame:** 56

### N.Forward Tilt (Hold)

* Performed if Attack is held on frame 7 of N.Forward Tilt.
* Marth lunges 1.5x as far, and the stab comes out later.

<datatable>

| Active Frames | Hitbox              | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------------- |:------ |:----- |:--- |:--- |:--- |
| 21-23         | Early (Blade / Arm) | 6      | 361   | 75  | 0   | 54  |
| 21-23         | Early (Tipper)      | 12     | 361   | 75  | 0   | 54  |
| 24-33         | Late (Blade / Arm)  | 4      | 361   | 60  | 0   | 54  |
| 24-33         | Late (Tipper)       | 8      | 361   | 60  | 0   | 54  |

</datatable>

* **Cancel Frame:** 65

### N.Neutral Special - Parry

* <ovhl>What was his old Down Special is now his Noble Neutral Special. Marth parries an attack, and if successful… does nothing. However, he becomes actionable immediately after the attack connects, and if he cancels into any Noble Stance move within 10 frames he will gain full invulnerability on that move until the move either ends or the move’s hitboxes are cleared. If canceling into Parry, Parry’s detection window happens on frame 1.</ovhl>
* The parry window is frames 6-27, the same as vanilla Counter.
* A successful Parry can also be canceled into N.Dash or an Unstance Cancel. N.Dash is invulnerable on frames 1-14 when canceled into this way.
* When canceled into from a successful Parry, the parry window is frames 1-23.
* **Cancel Frame:** 65 (61 when canceled into from a successful Parry)

### N.Side Special - Close Call

* <ovhl>Marth dashes forwards with some invulnerability. In the air, Marth can angle his dash slightly up or down, but he goes into Special Fall afterwards. On the ground, Marth can only angle the dash upwards. Disables Air of Nobility and forces Marth out of Noble Stance.</ovhl>
* <ovhl>During the startup and the dash, Marth can press Special again to cancel Close Call into a different Noble Stance special. When pressing Side Special during this, Marth will perform Flashing Blade instead of Close Call.</ovhl>
* Has no hitbox.
* The dash starts on frame 12 and ends on frame 28. Marth is intangible on frames 14-27.
* When angled, the dash travels 15 degrees up or down.
* Close Call can be canceled into Parry, Flashing Blade or Divine Fang from frame 8 until the dash ends.
* N.Dash can be canceled into Close Call at any time.
* **Cancel Frame:** 39 (ground)
* **Landing Lag:** 14

### N.Side Special 2 - Flashing Blade

* <ovhl>Marth dashes forwards with a barrage of stabs.</ovhl>
* <ovhl>On the Ground, Marth can hold Special to perform up to 5 sets of 3 stabs. Pressing Attack performs a finishing stab that deals a lot of shield damage and has high knockback.</ovhl>
* <ovhl>In the Air, Marth can hold Special to perform up to 4 sets of 3 stabs. Releasing Special performs a finishing stab that launches the opponent for a combo extension.</ovhl>
* Can only be performed by canceling Close Call.
* Disables Air of Nobility and forces Marth out of Noble Stance.
* The startup before the first set lasts 24 frames on the ground and 16 frames in the air.
* Each set lasts 16 frames, with a stab on frames 1, 6 and 11 of the set.
* On the ground, each set moves Marth forwards less than the previous one. If Special is released without pressing Attack, Marth simply stops.
* In the air, the finishing stab is also performed after the fourth set.

Ground:

<datatable>

| Active Frames               | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:--------------------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| 1, 6, 11 (each set)         | Stab (tip)    | 1      | 0     | 20  | 60  | 12  |
| 1, 6, 11 (each set)         | Stab (middle) | 1      | 0     | 60  | 100 | 12  |
| 1, 6, 11 (each set)         | Stab (low)    | 1      | 30    | 60  | 100 | 12  |
| 1, 6, 11 (each set)         | Stab (high)   | 1      | 350   | 60  | 100 | 12  |
| 14-15 (of the finisher)     | Finisher      | 14     | 361   | 90  | 0   | 50  |

</datatable>

* **Cancel Frame:** 48 (finisher)

Air:

<datatable>

| Active Frames               | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:--------------------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| 1, 6, 11 (each set)         | Stab (front)  | 1      | 367   | 60  | 20  | 30  |
| 1, 6, 11 (each set)         | Stab (body)   | 1      | 305   | 60  | 60  | 30  |
| 1-2 (of the finisher)       | Finisher      | 4      | 30    | 65  | 0   | 12  |

</datatable>

* **Cancel Frame:** 16 (finisher)
* **Landing Lag:** 10

### N.Up Special - Divine Fang

* <ovhl>Similar to Dolphin Slash, but it instead launches upwards. The first active frame is a powerful shield-breaking attack, but afterwards the move becomes relatively weak.</ovhl>
* Marth is intangible on frames 6-14.
* Disables Air of Nobility and forces Marth out of Noble Stance.
* Marth goes into Special Fall afterwards.

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 14            | Early  | 12     | 80    | 120 | 0   | 30  |
| 15-22         | Late   | 8      | 80    | 110 | 0   | 30  |

</datatable>

### N.Dash

* <ovhl>A quick dash forwards or backwards. Marth can cancel this dash early into **Noble Attacks/Specials** or **Unstance Cancel** it. Dashing again requires waiting until frame 15.</ovhl>
* The early cancel into Noble attacks, Noble specials and Unstance Cancels is available after the first 8 frames. Close Call can be canceled into at any time.
* Can also be performed with the left and right Side Taunt inputs.
* **Cancel Frame:** 15

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* The grab box now starts further back (Z 4 > 2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
