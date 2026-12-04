# Toon Link

*You know, Toon Link could really just be any old small hero with a sword and gadgets… not like any of his sword moves are actually something that Toon Link does. (So Bor decided to have a little fun with that.)*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 91 > 86
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.086 > 0.074
* **Initial Dash Speed:** 1.914 > 1.74
* **Run Speed:** 1.906 > 1.81
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998

## System

### Guard Cancel Attack

* Uses the animation of Forward Throw.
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

* All hitboxes now launch upwards; the hitbox that pulled fighters in was removed.
* The earliest transition into Jab 2 is later (frame 7 > 9).

<datatable>

|         | Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Near / Middle         | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 5-6           | Far (vs. fighters)    | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 5-6           | Far (vs. others)      | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 5-6           | All                   | 2      | 70    | 25  | 0   | 25  |

</datatable>

* **Cancel Frame:** 19 (unchanged)

Jab 2:

* All hitboxes now launch upwards; the hitbox that pulled fighters in was removed.
* The earliest transition into Jab 3 is later (frame 8 > 10).

<datatable>

|         | Active Frames | Hitbox                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Near / Middle         | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 6-7           | Far (vs. fighters)    | 2      | 180   | 20  | 0   | 15  |
| Vanilla | 6-7           | Far (vs. others)      | 2      | 361   | 20  | 0   | 15  |
| WuBor   | 6-7           | All                   | 2      | 70    | 25  | 0   | 25  |

</datatable>

* **Cancel Frame:** 21 (unchanged)

### Dash Attack

* <buff>Inner hitbox is no longer a sourspot.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-9           | Sword  | 8      | 65    | 70  | 0   | 70  |
| Vanilla | 7-9           | Arm    | 6      | 65    | 70  | 0   | 70  |
| WuBor   | 7-9           | All    | 8      | 82    | 55  | 0   | 70  |

</datatable>

* **Cancel Frame:** 29 (unchanged)

## Aerials

### Neutral Air

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-7           | Front hit  | 8.5    | 361   | 20  | 0   | 100 |
| Vanilla | 13-14         | Back hit   | 7      | 361   | 20  | 0   | 100 |
| WuBor   | 6-7           | Front hit  | 8.5    | 361   | 45  | 0   | 80  |
| WuBor   | 13-14         | Back hit   | 7      | 361   | 45  | 0   | 80  |

</datatable>

* <ovhl>**Cancel Frame:** 42 > 39</ovhl>
* <nerf>**Landing Lag:** 7 > 9</nerf>
* <ovhl>**Autocancel Frame:** 41 > 39</ovhl>

### Forward Air

* **Cancel Frame:** 39 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

### Back Air

* <nerf>**Landing Lag:** 8 > 10</nerf>

### Up Air

* <buff>Active for significantly less time; endlag after the hitbox unchanged.</buff>
* <buff>Shaved off two frames of startup.</buff>
* Active frames: 11-40 > 9-21. The damage drops from 14 to 11 on frame 12 (vanilla: frame 14).
* The hitbox values are unchanged from vanilla.
* <buff>**Cancel Frame:** 60 > 41</buff>
* <nerf>**Landing Lag:** 13 > 15</nerf>
* **Autocancel Frame:** 47 > 28

### Down Air

* <buff>On hit, downwards momentum stops, air control is returned, and Toon Link skips to the end of his down air animation.</buff>
* After the bounce, the rest of the animation plays at 0.4x speed.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 17-25         | Spike  | 16     | 268   | 40  | 0   | 80  |
| Vanilla | 26-64         | Late   | 14     | 50    | 40  | 0   | 98  |
| WuBor   | 17-25         | Spike  | 16     | 268   | 30  | 0   | 60  |
| WuBor   | 26-64         | Late   | 14     | 50    | 40  | 0   | 98  |

</datatable>

* **Cancel Frame:** 80 (unchanged)
* <nerf>**Landing Lag:** 23 > 25</nerf>

### Air Grab (Hookshot)

* The ledge tether check now happens on frame 10 instead of on frames 1-5.
* Tether rewind time: 9 > 18 frames
* The hitbox values are unchanged from vanilla.

## Specials

### Neutral Special

* <buff>Uncharged arrows now fly even slower through the air (2.0 > 1.7), turning them into an initiation tool.</buff>
* <nerf>Added three frames of startup to the move (18 > 21).</nerf>
* <buff>Reduced the amount of time it takes to fully charge the attack (bow_charge_max 60 > 52).</buff>
* <nerf>Reduced the amount of time Toon Link can hold the full charge for (180 > 100).</nerf>

<datatable>

|         | Damage (uncharged - full charge) | Angle | BKB | FKB | KBG |
|:------- |:-------------------------------- |:----- |:--- |:--- |:--- |
| Vanilla | 4 - 12                           | 361   | 8   | 0   | 50  |
| WuBor   | 5 - 10                           | 361   | 20  | 0   | 35  |

</datatable>

### Side Special

* <nerf>Has no hitbox on the way out, but it can still get reflected/neutralized.</nerf>
* The hitbox appears 10 frames after the boomerang turns around.
* <buff>Returns to Toon Link at a much faster speed.</buff>
* Flight speed: 2.3 > 4.2, acceleration: 0.04 > 0.11
* <nerf>Throw angles narrowed (35 > 20 degrees).</nerf>
* <nerf>Always travels the same distance, ignoring the smash attack input.</nerf>
* The smash input no longer changes speed (2.8 > 4.2, same as a normal throw), lifetime or damage (damage multiplier 1.2 > 1.0).
* Lifetime: 147 > 120 frames (smash input: 185 > 120)

<datatable>

|         | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Outgoing (first 9 frames)  | 8      | 70    | 50  | 0   | 50  |
| Vanilla | Outgoing (late)            | 5      | 65    | 50  | 0   | 50  |
| Vanilla | Returning                  | 3      | 60    | 0   | 70  | 100 |
| WuBor   | Returning                  | 6      | 30    | 0   | 70  | 100 |

</datatable>

### Up Special (Ground)

* <buff>Reduced the amount of time it takes to fully charge the attack (60f > 44f).</buff>
* <ovhl>Toon Link now moves forwards while spinning. The speed he moves depends on how long he charges the attack, and he can drift in either direction after the move starts. However, uncharged he cannot move at all.</ovhl>
* The movement speed at full charge is 1.5.
* All of the spinning hits now use the autolink angle (366). In vanilla the sword hitboxes use 180 and the body hitboxes use 80 and 355.
* **Cancel Frame:** 75 (unchanged)

### Up Special (Air)

* <buff>Maximum horizontal speed increased, improving recovery.</buff>
* Horizontal speed multiplier (rslash_air_spd_x_mul): 0.4 > 1.0
* Toon Link can no longer grab ledges between frames 19 and 33 (in vanilla he can from frame 19). From frame 34 he can grab ledges on both sides, as in vanilla.
* <buff>**Landing Lag:** 30 > 24</buff>

### Down Special

* <ovhl>Now automatically throws the bomb upwards with a slight arc.</ovhl>
* <ovhl>Can be b-reversed.</ovhl>
* The bomb is pulled out on frame 17 (unchanged) and thrown on frame 33.
* The air version uses a new animation and ends with it instead of at a cancel frame.
* **Cancel Frame:** 37 > 51 (ground)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The Hookshot tip's ground-only grab box (size 4) and smaller ground-and-air grab box (size 1.5) are now a single ground-and-air grab box (size 4). The grab box at Toon Link's body is unchanged.

### Dash Grab

* The Hookshot tip's ground-only grab box (size 4) and smaller ground-and-air grab box (size 1.5) are now a single ground-and-air grab box (size 4). The grab box at Toon Link's body is unchanged.

### Pivot Grab

* The Hookshot tip's ground-only grab box (size 4) and smaller ground-and-air grab box (size 1.5) are now a single ground-and-air grab box (size 4). The grab box at Toon Link's body is unchanged.

### Down Throw

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4      | 110   | 60  | 0   | 110 |
| WuBor   | 4      | 150   | 60  | 0   | 70  |

</datatable>

* **Cancel Frame:** 50 > 40
