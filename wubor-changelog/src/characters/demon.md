# Kazuya

*We’d like to keep Kazuya’s highly technical, all-or-nothing playstyle intact, while providing an opportunity for the opponent to play the same game right back at him. As it turned out, we didn’t really need to change much to accomplish that at first… but when a character has this many moves to mess around with, why not try a few changes out?*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 113 > 105
* **Ground Friction:** 0.115 > 0.087
* **Walk Speed:** 0.66 > 0.8
* **Initial Dash Speed:** 1.58 > 1.41
* **Run Speed:** 1.55 > 1.46
* **Run Acceleration (Additional):** 0.11 > 0.1

## System

### Autoturn

* Fully removed. Kazuya will still face the opponent during back dash or back walk.

### Command Inputs

* Dragon Punch and its adjacent inputs can be performed backwards to immediately turn yourself around. This applies to the following moves:
  * Crouch Dash
  * Wind God Fist
  * Electric Wind God Fist
  * Spinning Demon to Left Hook
  * Lightning Screw Uppercut
  * Gates of Hell

### Angled Tilts

* All angled tilts are now moved to different inputs to make up for the loss of autoturn.

<datatable>

| **Attack Name** | **Old Input** | **New Input** |
|:--- |:--- |:--- |
| Flash Tornado | Back Tilt | Forward Tilt (Up Angled) |
| Stature Smash | Stand Down-Back Tilt | Forward Tilt (Down Angled) |
| Tsunami Kick | Stand Down-Forward Tilt | Double Dash Attack |
| Left Splits Kick | Double Dash Attack | **Removed** |
| Crouch Spin Kick | Crouch Down-Back Tilt | Down-Back Tilt during Nejiri Uraken / Nejiri Uraken Cancel |
| Tombstone Crusher | Crouch Down-Forward Tilt | Down-Forward Tilt during Nejiri Uraken / Nejiri Uraken Cancel |
| Jump Side Kick | Up-Back Tilt | Up-Back Tilt during Nejiri Uraken / Nejiri Uraken Cancel |
| Roundhouse to Triple Spin Kicks | Up-Forward Tilt | Up-Forward Tilt during Nejiri Uraken / Nejiri Uraken Cancel |

</datatable>

### Rage

* Rage Drive can no longer be activated off of a normal grab.
* Rage Drive can now only be attempted once before it wears off.
* Rage is now always removed after taking 50%.

### Tough Body

* Tough Body no longer ignores weak hits (knockback threshold 14 > 0).

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-14         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>Made it easier to stop his Jab combo intentionally.</ovhl>
* From Jab 3 onwards, the combo only continues if Attack is held during the 5 frames right after each hit. Previously the input was accepted from the start of each jab.
* SDI multiplier of Jab 3 to Jab 8 reduced to 1 (was 5 / 4.5 / 4.5 / 3.5 / 3.5 / 3.5).
* Jab 1’s innermost hitbox now sits on Kazuya’s body (Z 9 > 0).

Jab 3:

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6             | Grounded opponent | 2      | 361   | 35  | 0   | 10  |
| Vanilla | 6             | Airborne opponent | 2      | 33    | 35  | 0   | 15  |
| WuBor   | 9             | Grounded opponent | 2      | 361   | 35  | 0   | 10  |
| WuBor   | 9             | Airborne opponent | 2      | 33    | 35  | 0   | 15  |

</datatable>

* **Cancel Frame:** 30 > 33

Jab 4:

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-11         | Grounded opponent | 3      | 361   | 35  | 0   | 10  |
| Vanilla | 10-11         | Airborne opponent | 3      | 36    | 30  | 0   | 15  |
| WuBor   | 10-11         | Grounded opponent | 3      | 361   | 35  | 0   | 10  |
| WuBor   | 10-11         | Airborne opponent | 3      | 33    | 35  | 0   | 15  |

</datatable>

* **Cancel Frame:** 40 (unchanged)

Jab 7:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13            | 1.5    | 0     | 30  | 0   | 10  |
| WuBor   | 13            | 1.5    | 0     | 30  | 0   | 5   |

</datatable>

* **Cancel Frame:** 41 (unchanged)

Jab 8:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 18            | 1.5    | 0     | 30  | 0   | 10  |
| WuBor   | 18            | 1.5    | 0     | 30  | 0   | 5   |

</datatable>

* **Cancel Frame:** 47 (unchanged)

### Forward Tilt (Up Angled)

* Now performs Flash Tornado (previously Back Tilt).

### Forward Tilt (Down Angled)

* Now performs Stature Smash (previously Stand Down-Back Tilt).
* When cancelled into from a jab, Stature Smash comes out faster, but with a weaker hitbox that does not trip.

<datatable>

|         | Version  | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Normal   | 12-14         | 9      | 0     | 35  | 0   | 2   |
| WuBor   | Normal   | 12-14         | 9      | 0     | 35  | 0   | 2   |
| WuBor   | From Jab | 10-12         | 6      | 361   | 35  | 0   | 100 |

</datatable>

* **Cancel Frame:** 39 (unchanged)
* **Cancel Frame (From Jab):** 37

### Up Tilt

**Twin Pistons**

* Can now be turned around by tilting the stick behind Kazuya.

### Down Tilt

**Nejiri Uraken**

* Can now be turned around by tilting the stick behind Kazuya.
* Nejiri Uraken and its Cancel are now considered a crouching state, so pressing Down Tilt will perform Crouch Jab.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-18         | 15     | 85    | 85  | 0   | 15  |
| WuBor   | 16-18         | 9      | 85    | 85  | 0   | 15  |

</datatable>

* **Cancel Frame:** 46 (unchanged)

### Nejiri Uraken Cancel

* <buff>Now intangible until it’s actionable (frames 1-9).</buff>
* Inputting an angled tilt during the first 12 frames of Nejiri Uraken, or during Nejiri Uraken Cancel (Stand Down Tilt + Shield), will perform the following:
  * Down-Back Tilt: Crouch Spin Kick
  * Down-Forward Tilt: Tombstone Crusher
  * Up-Back Tilt: Jump Side Kick
  * Up-Forward Tilt: Roundhouse to Triple Spin Kicks
* **Cancel Frame:** 9 (unchanged)

### Crouch Jab

* Can now be turned around by tilting the stick behind Kazuya.
* No longer has arm intangibility.

<datatable>

|         | Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Normal                | 5      | 77    | 40  | 0   | 12  |
| Vanilla | 6-7           | Downed opponents only | 5      | 270   | 0   | 60  | 10  |
| WuBor   | 6-7           | Normal                | 3      | 77    | 40  | 0   | 12  |
| WuBor   | 6-7           | Downed opponents only | 3      | 270   | 0   | 60  | 12  |

</datatable>

* **Cancel Frame:** 26 (unchanged)

### Tombstone Crusher

* <ovhl>Instead of being a kill move, it deals less damage but trips the opponent.</ovhl>

<datatable>

|         | Active Frames | Hitbox                    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-15         | All                       | 16.5   | 48    | 70  | 0   | 64  |
| WuBor   | 13-15         | Grounded opponent (trips) | 9      | 0     | 50  | 0   | 0   |
| WuBor   | 13-15         | Airborne opponent         | 9      | 48    | 70  | 0   | 64  |

</datatable>

* **Cancel Frame:** 50 (unchanged)

### Roundhouse to Triple Spin Kicks

* Pressing Special instead of Attack during the string skips to a finisher. After the first kick, Kazuya performs a new finisher that uses Flash Tornado’s animation. After the second kick, he skips straight to the final kick.

Final kick:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-15         | 10.5   | 53    | 83  | 0   | 86  |
| WuBor   | 13-15         | 10.5   | 53    | 83  | 0   | 50  |

</datatable>

* **Cancel Frame:** 47 (unchanged)

Special finisher after the first kick:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 13-15         | 14.5   | 44    | 75  | 0   | 65  |

</datatable>

* **Cancel Frame:** 37

### Tsunami Kick

* Now performed with Double Dash Attack (previously Stand Down-Forward Tilt).
* <ovhl>The follow-up attack now launches opponents towards the ground.</ovhl>

Follow-up attack:

<datatable>

|         | Active Frames | Hitbox                  | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13            | Airborne opponents only | 10.5   | 50    | 78  | 0   | 67  |
| Vanilla | 14-15         | All                     | 10.5   | 50    | 78  | 0   | 67  |
| WuBor   | 13            | Airborne opponents only | 9      | 350   | 79  | 0   | 5   |
| WuBor   | 14-15         | All                     | 9      | 350   | 79  | 0   | 5   |

</datatable>

* **Cancel Frame:** 43 (unchanged)

### Left Splits Kick

* Removed. Its input now performs Tsunami Kick.

### Crouch Dash

* No longer intangible on frames 1-4.

### Wind God Fist

<ovhl>**Wind God Fist and Electric Wind God Fist**</ovhl>

* <ovhl>Both are now frame 10.</ovhl>
* <ovhl>Both launch the opponent lower than before, with significantly less hitstun.</ovhl>
* <ovhl>Both moves have similar knockback, but Electric Wind God Fist has more hitstun, allowing for true combos.</ovhl>
* Extra hitstun removed (was +15 to +17 frames against grounded opponents and +13 against airborne opponents).
* Shieldstun multiplier removed (1.2 > 1).
* Upper body intangibility now lasts until frame 9 (was frame 6).

<datatable>

|         | Active Frames | Hitbox            | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | Grounded opponent | 13.5   | 88    | 102 | 0   | 5   |
| Vanilla | 7             | Airborne opponent | 13     | 73    | 90  | 0   | 5   |
| Vanilla | 8-10          | Airborne opponent | 13     | 73    | 92  | 0   | 5   |
| WuBor   | 10-13         | Grounded opponent | 9      | 80    | 80  | 0   | 0   |
| WuBor   | 10-13         | Airborne opponent | 7      | 80    | 80  | 0   | 10  |

</datatable>

* **Cancel Frame:** 35 > 38

### Electric Wind God Fist

* <ovhl>Electric Wind God Fist only paralyzes grounded opponents.</ovhl>
* Extra hitstun reduced to +8 frames (was +19 against grounded opponents and +14 against airborne opponents).
* Shieldstun multiplier removed (1.2 > 1).
* No longer fully intangible on frames 3-11. Upper body intangibility now lasts until frame 9 (was frame 6).

<datatable>

|         | Active Frames | Hitbox                        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | Grounded opponent (paralyzes) | 14.5   | 88    | 102 | 0   | 5   |
| Vanilla | 7-10          | Airborne opponent (paralyzes) | 14     | 81    | 92  | 0   | 5   |
| WuBor   | 10            | Grounded opponent (paralyzes) | 14     | 80    | 90  | 0   | 0   |
| WuBor   | 11-13         | Grounded opponent (paralyzes) | 14     | 80    | 80  | 0   | 0   |
| WuBor   | 10-13         | Airborne opponent             | 9      | 80    | 80  | 0   | 10  |

</datatable>

* **Cancel Frame:** 31 > 34

### Dragon Uppercut

* <ovhl>Intangibility has been replaced with upper body Invincibility.</ovhl>
* <nerf>Knockback reduced.</nerf>
* Kazuya is no longer fully intangible on frames 13-22. His upper body is invincible from frame 7 to frame 24 instead.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 21            | 22     | 60    | 80  | 0   | 65  |
| Vanilla | 22            | 18     | 70    | 80  | 0   | 60  |
| Vanilla | 23            | 16     | 70    | 60  | 0   | 50  |
| Vanilla | 24-26         | 14     | 70    | 60  | 0   | 50  |
| WuBor   | 22            | 22     | 60    | 60  | 0   | 60  |
| WuBor   | 23            | 18     | 70    | 60  | 0   | 60  |
| WuBor   | 24            | 16     | 70    | 60  | 0   | 60  |
| WuBor   | 25-27         | 14     | 70    | 60  | 0   | 60  |

</datatable>

* **Cancel Frame:** 53 > 55

### Spinning Demon to Left Hook

* <ovhl>Holding Special during the startup of Spinning Demon to Left Hook has Kazuya transition into **Lightning Screw Uppercut**.</ovhl>
* <ovhl>Inputting 623 + A just before the Left Hook connects performs **Spinning Demon to Left Hook to Heaven’s Gate**.</ovhl>

<datatable>

|         | Active Frames | Hitbox                             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-11          | Spinning Demon (grounded opponent) | 7      | 80    | 0   | 55  | 100 |
| Vanilla | 9-11          | Spinning Demon (airborne opponent) | 7      | 65    | 0   | 55  | 100 |
| Vanilla | 33-35         | Left Hook                          | 14.5   | 44    | 75  | 0   | 65  |
| WuBor   | 9-11          | Spinning Demon (grounded opponent) | 5      | 80    | 0   | 55  | 100 |
| WuBor   | 9-11          | Spinning Demon (airborne opponent) | 5      | 65    | 0   | 55  | 100 |
| WuBor   | 33-35         | Left Hook                          | 10     | 55    | 35  | 60  | 50  |

</datatable>

* <ovhl>**Cancel Frame:** 66 > 58</ovhl>

### Lightning Screw Uppercut

* <ovhl>Performs an extra spin into an electric uppercut. The spins don’t have hitboxes, but the uppercut completely ignores shields. You just gotta react…</ovhl>
* Kazuya transitions into this move on frame 8 of Spinning Demon to Left Hook. The frames below are counted from that transition.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 34            | 32     | 60    | 50  | 0   | 50  |
| 35            | 24     | 70    | 50  | 0   | 50  |
| 36            | 21     | 70    | 50  | 0   | 50  |
| 37-39         | 17     | 70    | 50  | 0   | 50  |

</datatable>

* **Cancel Frame:** 87

### Spinning Demon to Left Hook to Heaven’s Gate

* <ovhl>Kazuya quickly crouch-dashes forwards and performs Heaven’s Gate (Down Special). If Rage Drive is available, Kazuya will use it.</ovhl>
* <ovhl>If Heaven’s Gate’s usage is currently being restricted, this follow-up will not happen.</ovhl>
* Heaven’s Gate starts 15 frames into the crouch dash.

## Smash Attacks

### Forward Smash

**Glorious Demon God Fist**

* <nerf>No longer has armor.</nerf>
* **Cancel Frame:** 67 (unchanged)

### Up Smash

**Devil Twister**

* <nerf>No longer has armor.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-14         | Early  | 19     | 90    | 65  | 0   | 62  |
| Vanilla | 15-17         | Late   | 15     | 90    | 65  | 0   | 62  |
| WuBor   | 17-19         | Early  | 19     | 90    | 65  | 0   | 62  |
| WuBor   | 20-22         | Late   | 15     | 90    | 65  | 0   | 62  |

</datatable>

* <nerf>**Cancel Frame:** 48 > 53</nerf>

### Down Smash

**Lion Slayer**

* <ovhl>Has infinite Super Armor from frame 4 until the hitbox disappears.</ovhl>
* <ovhl>He also takes 1.5x hitstop for dramatic effect.</ovhl>
* The last active frame no longer deals reduced damage to airborne opponents.

<datatable>

|         | Active Frames | Hitbox            | Damage  | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------------- |:------- |:----- |:--- |:--- |:--- |
| Vanilla | 17-19         | Grounded opponent | 17 / 15 | 277   | 100 | 0   | 10  |
| Vanilla | 17-18         | Airborne opponent | 17 / 15 | 277   | 20  | 0   | 80  |
| Vanilla | 19            | Airborne opponent | 13 / 11 | 277   | 20  | 0   | 80  |
| WuBor   | 26-28         | Grounded opponent | 17 / 15 | 277   | 100 | 0   | 10  |
| WuBor   | 26-28         | Airborne opponent | 17 / 15 | 277   | 20  | 0   | 80  |

</datatable>

* **Cancel Frame:** 47 > 56

## Aerials

### Neutral Air

* **Cancel Frame:** 29 (unchanged)
* <nerf>**Landing Lag:** 7 > 11</nerf>

### Forward Air

**Searing Edge**

* <nerf>Late hit sound strength reduced from L to M.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 8-9           | Early  | 13     | 45    | 42  | 0   | 64  |
| Vanilla | 10-14         | Late   | 10     | 45    | 42  | 0   | 59  |
| WuBor   | 8-9           | Early  | 10     | 45    | 42  | 0   | 64  |
| WuBor   | 10-14         | Late   | 7      | 45    | 42  | 0   | 59  |

</datatable>

* **Cancel Frame:** 31 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Back Air

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

**Rising Toe Kick**

* <nerf>No longer has leg intangibility.</nerf>
* <nerf>Ground-only toe hitbox removed.</nerf>

<datatable>

|         | Active Frames | Hitbox                           | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Grounded opponent                | 12     | 77    | 65  | 0   | 73  |
| Vanilla | 4-5           | Airborne opponent                | 12     | 77    | 50  | 0   | 73  |
| Vanilla | 6             | Grounded opponent                | 12     | 70    | 50  | 0   | 70  |
| Vanilla | 6             | Airborne opponent                | 12     | 70    | 40  | 0   | 70  |
| Vanilla | 7-9           | Grounded opponent                | 9      | 70    | 50  | 0   | 70  |
| Vanilla | 7-9           | Airborne opponent                | 9      | 70    | 40  | 0   | 70  |
| Vanilla | 4-6           | Toe (grounded opponents only)    | 12     | 77    | 65  | 0   | 73  |
| Vanilla | 7-9           | Toe (grounded opponents only)    | 9      | 77    | 65  | 0   | 75  |
| WuBor   | 4-6           | Grounded opponent                | 9      | 77    | 65  | 0   | 73  |
| WuBor   | 4-6           | Airborne opponent                | 9      | 77    | 50  | 0   | 73  |
| WuBor   | 7-9           | Grounded opponent                | 9      | 70    | 65  | 0   | 75  |
| WuBor   | 7-9           | Airborne opponent                | 9      | 70    | 50  | 0   | 75  |

</datatable>

* **Cancel Frame:** 34 (unchanged)
* <nerf>**Landing Lag:** 8 > 12</nerf>

### Down Air

**Demon Scissors**

* <ovhl>Now is treated as laying down after landing on the ground without an autocancel.</ovhl>
* **Landing Lag:** 35 > 24 (Kazuya is left lying down afterwards)

## Specials

### Up Special

**Devil Wings**

* Now uses its own ledge-grab box.
* Can only grab ledges in front of Kazuya until frame 20. Previously it could grab ledges on both sides from frame 7.

### Down Special

<nerf>**Heaven’s Gate/Rage Drive**</nerf>

* <nerf>Damage and knockback reduced.</nerf>

Heaven’s Gate:

<datatable>

|         | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Throw  | 17     | 60    | 80  | 0   | 60  |
| WuBor   | Throw  | 14     | 60    | 70  | 0   | 60  |

</datatable>

Rage Drive:

<datatable>

|         | Hitbox              | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Uppercut (each hit) | 13     | 100   | 50  | 100 | 100 |
| Vanilla | Throw               | 16     | 60    | 55  | 0   | 95  |
| WuBor   | Uppercut (each hit) | 11     | 100   | 50  | 100 | 100 |
| WuBor   | Throw               | 11     | 60    | 70  | 0   | 95  |

</datatable>

* **Cancel Frame (Rage Drive):** 54 (unchanged)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.6).
* The grab box now starts further back (Z 5 > 2.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Gates of Hell

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 4).

### Pummel

* Received a new animation.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5             | 3.4    | 361   | 0   | 30  | 100 |
| WuBor   | 11            | 3.4    | 361   | 0   | 30  | 100 |

</datatable>

* <nerf>**Cancel Frame:** 18 > 24</nerf>
