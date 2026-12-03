# Kirby

*These may not seem so, but they’re major changes. Kirby had received round after round of buffs in the original game that never did anything significant. These buffs aim right at where Kirby is lacking, and also add a little bonus from the main series Kirby games. (Plus, a good airdash. Because why not?)*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 79 > 75
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.116 > 0.07
* **Initial Dash Speed:** 1.9 > 1.75
* **Run Speed:** 1.727 > 1.62
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10494 > 0.0954
* <buff>**Air Speed:** 0.84 > 0.935</buff>

## System

### Guard Cancel Attack

* Uses the animation of Forward Tilt.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-13         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

Jab 1:

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2             | Inner                | 1.8    | 361   | 20  | 0   | 25  |
| Vanilla | 2             | Outer (vs. fighters) | 1.8    | 180   | 20  | 0   | 20  |
| Vanilla | 2             | Outer (vs. others)   | 1.8    | 361   | 20  | 0   | 20  |
| WuBor   | 3             |                      | 2      | 55    | 8   | 0   | 30  |

</datatable>

* **Cancel Frame:** 15 > 16

Jab 2:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3             | 1.6    | 361   | 25  | 0   | 15  |
| WuBor   | 3             | 3      | 70    | 15  | 0   | 30  |

</datatable>

* **Cancel Frame:** 16 (unchanged)

### Dash Attack

* <ovhl>Is now a multi-hit attack, hitting up to five times before the final hit.</ovhl>
* <ovhl>It can also go past edges, allowing Kirby to keep his current height until the move ends, in which case he starts to fall.</ovhl>
* <ovhl>Distance traveled and movement speed during the attack greatly increased.</ovhl>

<datatable>

|         | Active Frames | Hitbox                         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-17          | Early                          | 12     | 46    | 82  | 0   | 71  |
| Vanilla | 18-26         | Mid                            | 9      | 76    | 80  | 0   | 50  |
| Vanilla | 27-34         | Late                           | 6      | 76    | 80  | 0   | 50  |
| WuBor   | 13-30         | Multi-hit (grounded opponents) | 1      | 361   | 55  | 40  | 50  |
| WuBor   | 13-30         | Multi-hit (airborne opponents) | 1      | 5     | 50  | 40  | 50  |
| WuBor   | 31-32         | Final                          | 8      | 46    | 71  | 0   | 74  |

</datatable>

The multi-hit can hit again every 4 frames.

* **Cancel Frame:** 52 > 50

### Up Tilt

* <nerf>Startup increased via motion rate. The hitboxes are now active on frames 6-12 instead of frames 4-10.</nerf>
* The hitbox values are unchanged from vanilla.
* <nerf>Leg intangibility removed.</nerf>
* <nerf>**Cancel Frame:** 21 > 23</nerf>

### Down Tilt

* <ovhl>Now references the slide from Kirby’s home games.</ovhl>
* <ovhl>Kirby slides along the ground, and if he hits someone, he’ll bounce off of them.</ovhl>
* <ovhl>Kirby will still bounce off of the opponent if they Shield it, but Kirby will be inactionable for longer.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 7-14          | Early  | 8      | 60    | 80  | 0   | 20  |
| 15-21         | Late   | 6      | 60    | 80  | 0   | 20  |

</datatable>

* **Cancel Frame:** 40

## Aerials

### Neutral Air

* **Cancel Frame:** 53 (unchanged)
* <nerf>**Landing Lag:** 6 > 9</nerf>

### Forward Air

* **Cancel Frame:** 48 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Back Air

* **Cancel Frame:** 41 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Up Air

* <buff>Three frames of startup shaved off. The hitboxes are now active on frames 5-10 instead of frames 8-13.</buff>
* The hitbox values are unchanged from vanilla.
* <buff>**Cancel Frame:** 36 > 33</buff>
* <nerf>**Landing Lag:** 7 > 9</nerf>
* <buff>**Autocancel Frame:** 20 > 17</buff>

### Down Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 16 > 18</nerf>

## Specials

### Side Special (Ground)

* <buff>Some frames of startup shaved off. The uncharged swing now hits on frame 20 instead of frame 26.</buff>
* The hitbox values are unchanged from vanilla.
* <buff>**Cancel Frame:** 70 > 64 (uncharged)</buff>

### Side Special (Air)

* <buff>Some frames of startup shaved off.</buff>
* <buff>The air version’s base damage was increased.</buff>

<datatable>

|         | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 28-29         | First swing  | 16     | 50    | 60  | 0   | 78  |
| Vanilla | 42-43         | Second swing | 16     | 50    | 60  | 0   | 78  |
| WuBor   | 20-21         | First swing  | 19     | 50    | 60  | 0   | 78  |
| WuBor   | 34-35         | Second swing | 19     | 50    | 60  | 0   | 78  |

</datatable>

* <buff>**Cancel Frame:** 72 > 64</buff>

### Up Special

* <buff>Some frames of startup shaved off. The first hit now comes out on frame 16 instead of frame 23.</buff>
* The hitbox values are unchanged from vanilla.

### Down Special

* <buff>Exiting Stone is faster by 7 frames.</buff>
* <buff>**Cancel Frame:** 32 > 25 (when exiting Stone)</buff>

## Copy Abilities

*Copied Neutral Specials follow the changes made to the fighter they were copied from. The abilities below needed Kirby-specific work to do so.*

### Bowser

* <ovhl>Fire Breath is now Fireball.</ovhl>
* Matches [Bowser](koopa.md)’s Neutral Special.

### Bowser Jr.

* **Cancel Frame (firing):** 40 > 32, matching Bowser Jr.’s Neutral Special.

### Captain Falcon

* Matches [Captain Falcon](captain.md)’s Neutral Special.

### Dark Samus

* **Cancel Frame (firing):** 32 (ground) / 33 (air) > 43, and 48 > 43 for the fully charged shot on the ground, matching Dark Samus’s Neutral Special.

### Ganondorf

* <ovhl>Warlock Punch is now Dark Deception, a short-ranged teleport.</ovhl>
* Matches [Ganondorf](ganondorf.md)’s Neutral Special, including the one use per airtime.

### Ike

* <ovhl>Charging Eruption on the ground moves the flame pillar further out instead of creating multiple pillars, and Eruption in the air spikes.</ovhl>
* Matches [Ike](ike.md)’s Neutral Special.

### Incineroar

* <ovhl>Darkest Lariat can be canceled into a jump on hit on the ground.</ovhl>
* Matches [Incineroar](gaogaen.md)’s Neutral Special.

### Jigglypuff

* <buff>Rollout can be canceled 8 frames after landing a hit.</buff>
* Matches Jigglypuff’s Neutral Special.

### Joker

* <ovhl>Gun uses Joker’s reworked Gun, Gun Dodge and Gun Jump.</ovhl>
* Matches [Joker](jack.md)’s Neutral Special. Gun Special is not available to Kirby.

### Ken

* Matches [Ken](ken.md)’s Neutral Special.

### Lucario

* <ovhl>Aura Sphere is fired quickly and is no longer a chargeable projectile.</ovhl>
* Matches Lucario’s Neutral Special, except that Aura Bomb is not available to Kirby.

### Lucina

* **Cancel Frame (release):** 40 > 56, matching Lucina’s Neutral Special.

### Pikachu

* **Cancel Frame:** 61 > 46, matching Pikachu’s Neutral Special.

### Richter

<ovhl>**Axe > Holy Water**</ovhl>

* <ovhl>Kirby now throws Holy Water downwards.</ovhl>
* Matches Richter’s Neutral Special.

### Ryu

* Hadoken can still be performed with its command input (236 + Attack/Special), and matches [Ryu](ryu.md)’s Neutral Special.
* <ovhl>Kirby can also use Hashogeki (214 + Attack/Special).</ovhl>
* Hashogeki matches [Ryu](ryu.md)’s Hashogeki, with the hitbox placed lower and closer to fit Kirby.

### Simon

* <ovhl>Trying to use Axe while holding an item will throw that item instead.</ovhl>
* <ovhl>Throwing an Axe while one already exists throws nothing instead.</ovhl>
* Matches Simon’s Neutral Special.

### Terry

* <ovhl>Power Wave can now also be performed with a command input (236 + Attack/Special).</ovhl>
* The projectile follows the changes on [Terry](dolly.md)’s page. The Power Wave feint is not available to Kirby.

### Wolf

* <ovhl>Holding Up or Down before frame 8 allows Kirby to angle the Blaster.</ovhl>
* <ovhl>On the ground, pressing Shield before frame 8 has Kirby only perform the bayonet swipe.</ovhl>
* Matches Wolf’s Neutral Special.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).
* The grab box now starts further back (Z 4 > 1.5).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).

## Taunts

### Side Taunt

* <ovhl>Can now be held.</ovhl>
* <funny>**…?...?**</funny>
