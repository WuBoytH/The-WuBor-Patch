# Hero

*I removed his RNG. But I didn’t remove it? It’s complicated.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 101 > 97
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.11 > 0.06
* **Initial Dash Speed:** 1.88 > 1.75
* **Run Speed:** 1.84 > 1.72

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt 2.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| 10-11         | Normal                | 8      | 361   | 80  | 0   | 0   |
| 10-11         | Psyche Up (critical)  | 10     | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

* The hitboxes are now only on the sword.
* No longer adds 7 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Body (inner)               | 3      | 361   | 25  | 0   | 25  |
| Vanilla | 6-7           | Body (outer, vs. fighters) | 3      | 180   | 20  | 0   | 15  |
| Vanilla | 6-7           | Body (outer, vs. others)   | 3      | 361   | 20  | 0   | 15  |
| Vanilla | 6-7           | Sword base                 | 3      | 361   | 25  | 0   | 25  |
| Vanilla | 6-7           | Sword tip (vs. fighters)   | 3      | 180   | 15  | 0   | 15  |
| Vanilla | 6-7           | Sword tip (vs. others)     | 3      | 361   | 20  | 0   | 15  |
| WuBor   | 5-8           | Sword base                 | 3      | 80    | 40  | 0   | 25  |
| WuBor   | 5-8           | Sword tip                  | 3      | 90    | 40  | 0   | 25  |

</datatable>

* **Cancel Frame:** 26 > 27

Jab 2:

* The hitboxes are now only on the sword.
* No longer adds 7 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Body (inner)               | 3      | 361   | 25  | 0   | 25  |
| Vanilla | 6-7           | Body (outer, vs. fighters) | 3      | 180   | 20  | 0   | 15  |
| Vanilla | 6-7           | Body (outer, vs. others)   | 3      | 361   | 20  | 0   | 15  |
| Vanilla | 6-7           | Sword                      | 3      | 361   | 25  | 0   | 25  |
| WuBor   | 5-8           | Sword base                 | 3      | 280   | 40  | 0   | 25  |
| WuBor   | 5-8           | Sword tip                  | 3      | 290   | 40  | 0   | 25  |

</datatable>

* **Cancel Frame:** 26 > 27

Jab 3:

* The hitboxes are now only on the sword.
* The hitbox stays out for one more frame (active frames 7-9 > 7-10).
* **Cancel Frame:** 38 > 39

## Aerials

### Neutral Air

* **Cancel Frame:** 46 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Forward Air

* **Cancel Frame:** 43 (unchanged)
* <nerf>**Landing Lag:** 12 > 14</nerf>

### Back Air

* **Cancel Frame:** 48 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

### Up Air

* <buff>Animation adjusted so he kicks in an arc instead of straight up.</buff>
* **Cancel Frame:** 33 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Down Air

* **Cancel Frame:** 63 (unchanged)
* <nerf>**Landing Lag:** 18 > 20</nerf>

## Specials

### Up Special

**Woosh/Swoosh/Kaswoosh**

* <buff>Woosh and the no-MP variant no longer transitions into Special Fall.</buff>
* <buff>Up Special is disabled until Hero gets hit or touches the ground.</buff>
* Woosh and the no-MP variant use new animations.
* Woosh can now only grab the ledge while Hero is falling.
* <buff>**Cancel Frame (Woosh and the no-MP variant):** 20 (counted from the start of the jump)</buff>
* <buff>**Landing Lag (Woosh):** 12 > 4</buff>
* <buff>**Landing Lag (Swoosh):** 22 > 16</buff>
* <buff>**Landing Lag (Kaswoosh):** 29 > 24</buff>

### Down Special

<ovhl>**Command Selection**</ovhl>

* <ovhl>Spells no longer get rerolled when the menu closes, with one exception. The last highlighted spell in the menu will be the spell that’s selected when opening the menu again.</ovhl>
* <ovhl>All spells are now placed into a spell pool. When a spell is attempted to be used, it gets removed from the spell pool.</ovhl>
* <ovhl>Certain spells are "paired". Rolling a spell that has a pair will additionally remove the paired spell from the pool. Ex. Sizz and Sizzle are paired. Rolling Sizz removes Sizzle from the spell pool. The paired spells are as follows:</ovhl>
  * <ovhl>Sizz | Sizzle</ovhl>
  * <ovhl>Bang | Kaboom</ovhl>
  * <ovhl>Whack | Thwack</ovhl>
  * <ovhl>Magic Burst | Kamikazee</ovhl>
  * <ovhl>Acceleratle | Oomph</ovhl>
  * <ovhl>Flame Slash | Kacrackle Slash</ovhl>
* <ovhl>After using a spell, its slot is freed up and rolled again when the menu is opened.</ovhl>
* <ovhl>Hocus Pocus is treated differently from every other spell.</ovhl>
  * <ovhl>There is a 50% chance for Hocus Pocus to be considered at all for getting rolled.</ovhl>
  * <ovhl>Hocus Pocus begins with a 0% chance of being rolled at all. This chance increases for every unpaired spell already used from the spell pool.</ovhl>
  * <ovhl>Hocus Pocus can show up multiple times in the command menu.</ovhl>
  * <ovhl>Hocus Pocus is the only spell that gets rerolled when the menu is opened again.</ovhl>
* <ovhl>The spell pool resets on death or after every spell has been used. Hocus Pocus needs to be used at least once.</ovhl>

### Psyche Up

<ovhl>**Psyche Up**</ovhl>

* <ovhl>No longer gives a damage buff on the next melee attack.</ovhl>
* **Damage Multiplier:** 1.2 > 1.0
* **Knockback Multiplier:** 1.2 > 1.0
* **Shield Damage Multiplier:** 1.65 > 1.0
* <ovhl>Now forces a critical hit on any of Hero’s sword attacks, including:</ovhl>
  * <ovhl>Jab</ovhl>
    * <ovhl>All three jabs can crit on a single Psyche Up, leading to hilarious results.</ovhl>
  * Dash Attack
  * <ovhl>Forward Tilt 2</ovhl>
  * <ovhl>Up Tilt</ovhl>
  * <ovhl>Forward Smash</ovhl>
  * <ovhl>Up Smash</ovhl>
  * <ovhl>Down Smash</ovhl>
    * <ovhl>These still have their usual critical hit chance.</ovhl>
  * <ovhl>Neutral Air</ovhl>
  * <ovhl>Forward Air</ovhl>
  * <ovhl>Back Air</ovhl>
  * <ovhl>Down Air</ovhl>
  * <ovhl>Flame Slash</ovhl>
  * <ovhl>Kacrackle Slash</ovhl>
  * <ovhl>Metal Slash (for the extra funny)</ovhl>
  * <ovhl>Hatchet Man</ovhl>
  * Guard Cancel Attack
* Outside of the Smash Attacks (which use their vanilla critical hits), a forced critical hit deals double the attack’s normal damage. The Guard Cancel Attack is the exception, see its table above.

### Acceleratle

* <nerf>**Walk Speed Multiplier:** 2.0 > 1.5</nerf>
* <nerf>**Initial Dash Speed Multiplier:** 2.2 > 1.6</nerf>
* <nerf>**Run Speed Multiplier:** 2.3 > 1.7</nerf>
* <nerf>**Air Speed Multiplier:** 2.1 > 1.6</nerf>

### Kamikazee

<ovhl>**Kamikazee**</ovhl>

* <ovhl>No longer kills Hero. He takes 999 damage instead.</ovhl>
* <ovhl>When cast normally, spends all of your MP.</ovhl>
* <ovhl>Now deals massive damage to the opponent with fixed knockback. Both players now must fight without getting hit or you will suffer instantaneous death.</ovhl>

Explosion (frames counted from when the explosion appears):

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10            | Inner  | 50     | 60    | 30  | 0   | 45  |
| Vanilla | 10            | Outer  | 35     | 60    | 40  | 0   | 60  |
| WuBor   | 10            | Inner  | 999    | 60    | 80  | 10  | 70  |
| WuBor   | 10            | Outer  | 499.5  | 60    | 80  | 10  | 70  |

</datatable>

### Flame Slash

<nerf>**Flame/Kacrackle Slash**</nerf>

* <nerf>Startup increased.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Sword  | 22     | 46    | 68  | 0   | 67  |
| Vanilla | 6-8           | Flame  | 17     | 50    | 68  | 0   | 62  |
| WuBor   | 12-14         | Sword  | 22     | 46    | 68  | 0   | 67  |
| WuBor   | 12-14         | Flame  | 17     | 50    | 68  | 0   | 62  |

</datatable>

* <nerf>**Cancel Frame:** 39 > 45</nerf>

### Kacrackle Slash

* <nerf>Startup increased.</nerf>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Sword  | 17     | 50    | 70  | 0   | 7   |
| Vanilla | 6-8           | Ice    | 13     | 60    | 70  | 0   | 7   |
| WuBor   | 12-14         | Sword  | 17     | 50    | 70  | 0   | 7   |
| WuBor   | 12-14         | Ice    | 13     | 60    | 70  | 0   | 7   |

</datatable>

* <nerf>**Cancel Frame:** 36 > 42</nerf>

### Hatchet Man

<ovhl>**Hatchet Man**</ovhl>

* <ovhl>Hatchet Man’s base damage was reduced, and it no longer causes a critical hit zoom-in.</ovhl>
* <ovhl>Psyche Up Hatchet Man has full super armor and brings back the one-shot capability. And ignores shields. Have fun!</ovhl>
* The super armor on Psyche Up Hatchet Man lasts from frame 1 until the hitbox ends (frame 41).
* **Bonus Shield Damage:** 10 > 20 (without Psyche Up)

<datatable>

|         | Active Frames | Hitbox          | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 37-40         | Sword           | 35     | 55    | 110 | 0   | 46  |
| Vanilla | 37-40         | Arm             | 30     | 55    | 110 | 0   | 46  |
| WuBor   | 37-40         | Normal          | 25     | 55    | 110 | 0   | 46  |
| WuBor   | 37-40         | With Psyche Up  | 50     | 55    | 110 | 0   | 46  |

</datatable>

* **Cancel Frame:** 88 (unchanged)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).
