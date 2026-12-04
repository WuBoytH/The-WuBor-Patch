# Lucario [NEW]

*Lucario’s Aura has been reworked from a passive comeback mechanic into an intentional meter-management mechanic. This gives us some freedom to modify his special moves in various ways depending on if he’s got Aura or not.*

## Stats

* **Air Dash Tier:** Good
* **Weight:** 92 > 90
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.116 > 0.096
* **Initial Dash Speed:** 2.255 > 2.05
* **Run Speed:** 1.705 > 1.6
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.165 > 0.15
* **Air Friction:** 0.004 > 0.006

## System

### Aura

* <ovhl>Lucario starts the game at base 1.0 strength.</ovhl>
* <ovhl>He is capable of building Aura by using his **Down Special - Aura Charge**.</ovhl>
* <ovhl>He can hold up to three stacks of Aura in this way, with each stack increasing his power up to 1.3x strength.</ovhl>
* <ovhl>Aura stacks are treated like a bar of meter - and Special Moves that consume Aura stacks are essentially EX moves.</ovhl>
* <ovhl>When an Aura stack is consumed, Lucario’s power will not decrease until the move ends or is interrupted.</ovhl>
* <ovhl>In addition, an audio and visual cue play when aura is consumed.</ovhl>
* <nerf>Lucario received various damage/knockback nerfs to account for being able to manually charge Aura.</nerf>
* Aura no longer depends on Lucario's damage, his stock count or the stock difference.
* **Aura Multiplier Range:** 0.66x–1.67x > 1.0x–1.3x
* **Aura Multiplier per Stack:** 1.0x (no stacks), 1.1x (1 stack), 1.2x (2 stacks), 1.3x (3 stacks)
* **Maximum Aura Stacks:** 3
* **Charge Time per Stack:** 60 frames of charging (see Down Special)
* The aura effect on Lucario's hands grows with his Aura stacks (scale 0.6 with no stacks, up to 1.2 with three).
* Moves that can consume Aura: Aura Bomb (all three stacks), Force Palm (one stack) and Extreme Speed (one stack). See the individual moves below.
* All Aura stacks are lost when Lucario is KO'd.

The following moves no longer count as Aura attacks, and no longer get boosted by the Aura damage multiplier:

* Jab 1, 2, and 3
* Dash Attack
* Forward Tilt 1 (The first hit)
* Up Tilt
* Down Tilt
* Forward Aerial

### Guard Cancel Attack

* Uses the animation of Forward Smash.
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

* The hitboxes are now attached to Lucario's hand and arm.
* No longer deals 6 extra frames of hitstun.
* Jab 2 can now be started from frame 12 instead of frame 9.

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Body                 | 2.5    | 361   | 35  | 0   | 20  |
| Vanilla | 5-6           | Arm                  | 2.5    | 361   | 25  | 0   | 20  |
| Vanilla | 5-6           | Hand (vs. fighters)  | 2.5    | 180   | 15  | 0   | 20  |
| Vanilla | 5-6           | Hand (vs. others)    | 2.5    | 361   | 15  | 0   | 20  |
| WuBor   | 5-7           | Hand                 | 2.5    | 80    | 33  | 0   | 10  |
| WuBor   | 5-7           | Arm                  | 2.5    | 55    | 33  | 0   | 10  |

</datatable>

* **Cancel Frame:** 25 > 27

Jab 2:

* No longer deals 6 extra frames of hitstun.
* Jab 3 can now be started from frame 10 instead of frame 7.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Inner  | 2      | 361   | 35  | 0   | 20  |
| Vanilla | 5-6           | Outer  | 2      | 361   | 20  | 0   | 20  |
| WuBor   | 5-6           | Inner  | 2      | 45    | 50  | 0   | 20  |
| WuBor   | 5-6           | Middle | 2      | 60    | 50  | 0   | 20  |
| WuBor   | 5-6           | Outer  | 2      | 90    | 50  | 0   | 20  |

</datatable>

* **Cancel Frame:** 27 > 33

Jab 3:

* <ovhl>Jab 3 is now jump cancellable on hit for the rest of the animation.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-10          | 3      | 60    | 50  | 0   | 120 |
| WuBor   | 9-10          | 3      | 70    | 50  | 0   | 90  |

</datatable>

* <buff>**Cancel Frame:** 36 > 34</buff>

### Dash Attack

* <buff>The inner hitbox is no longer a sourspot.</buff>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | Body   | 8.5    | 50    | 79  | 0   | 59  |
| Vanilla | 7-10          | Foot   | 10     | 50    | 74  | 0   | 79  |
| Vanilla | 11-15         | Body   | 6      | 60    | 74  | 0   | 69  |
| Vanilla | 11-15         | Foot   | 7      | 60    | 74  | 0   | 74  |
| WuBor   | 7-10          | All    | 9      | 50    | 74  | 0   | 79  |
| WuBor   | 11-15         | All    | 6      | 60    | 74  | 0   | 74  |

</datatable>

* **Cancel Frame:** 42 (unchanged)

### Forward Tilt

* Applies to all three angles.

<datatable>

|         | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 12-14         | Hit 1 (grounded opponents)   | 4      | 361   | 0   | 25  | 100 |
| Vanilla | 12-14         | Hit 1 (airborne opponents)   | 4      | 366   | 0   | 30  | 100 |
| Vanilla | 15-16         | Hit 2                        | 6      | 361   | 57  | 0   | 105 |
| WuBor   | 12-14         | Hit 1 (grounded opponents)   | 3      | 361   | 0   | 25  | 100 |
| WuBor   | 12-14         | Hit 1 (airborne opponents)   | 3      | 366   | 0   | 30  | 100 |
| WuBor   | 15-16         | Hit 2                        | 6      | 361   | 57  | 0   | 105 |

</datatable>

* **Cancel Frame:** 33 (unchanged)

### Up Tilt

* <buff>Hitboxes adjusted to share damage and knockback.</buff>
* The attack now comes out 1 frame later.

<datatable>

|         | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-13          | Leg / Knee | 5      | 96    | 45  | 0   | 110 |
| Vanilla | 6-13          | Foot       | 6      | 96    | 50  | 0   | 110 |
| WuBor   | 7-13          | All        | 7      | 96    | 45  | 0   | 120 |

</datatable>

* **Cancel Frame:** 33 (unchanged)

### Down Tilt

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-10          | 5      | 60    | 37  | 0   | 110 |
| WuBor   | 7-10          | 5      | 65    | 34  | 0   | 55  |

</datatable>

* **Cancel Frame:** 21 (unchanged)

## Smash Attacks

### Forward Smash

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 19-20         | Early  | 16     | 361   | 40  | 0   | 106 |
| Vanilla | 21-22         | Late   | 13     | 361   | 40  | 0   | 106 |
| WuBor   | 19-20         | Early  | 13     | 361   | 40  | 0   | 81  |
| WuBor   | 21-22         | Late   | 10     | 361   | 40  | 0   | 81  |

</datatable>

* <buff>**Cancel Frame:** 55 > 49</buff>

### Up Smash

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-17         | Hit 1         | 4      | 100   | 24  | 100 | 100 |
| Vanilla | 19-20         | Hit 2 (upper) | 14     | 83    | 32  | 0   | 103 |
| Vanilla | 19-20         | Hit 2 (lower) | 12     | 83    | 32  | 0   | 103 |
| Vanilla | 21-23         | Late (both)   | 9      | 83    | 32  | 0   | 103 |
| WuBor   | 15-17         | Hit 1         | 2      | 100   | 24  | 100 | 100 |
| WuBor   | 19-20         | Hit 2 (upper) | 12     | 83    | 32  | 0   | 103 |
| WuBor   | 19-20         | Hit 2 (lower) | 9      | 83    | 32  | 0   | 103 |
| WuBor   | 21-23         | Late (upper)  | 8      | 83    | 32  | 0   | 103 |
| WuBor   | 21-23         | Late (lower)  | 6      | 83    | 32  | 0   | 103 |

</datatable>

* **Cancel Frame:** 64 (unchanged)

### Down Smash

* Now deals 6 extra shield damage.

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16-18         | 14     | 33    | 30  | 0   | 99  |
| WuBor   | 16-18         | 12     | 33    | 30  | 0   | 85  |

</datatable>

* **Cancel Frame:** 52 (unchanged)

## Aerials

### Neutral Air

* <buff>Is now a two-hit attack.</buff>
* <buff>The first hit uses the autolink angle.</buff>
* <buff>All attack sound effects raised to medium level.</buff>

<datatable>

|         | Active Frames | Hitbox                             | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-14         | Hit 1                              | 8      | 361   | 20  | 0   | 100 |
| Vanilla | 18-21         | Hit 2                              | 6      | 361   | 15  | 0   | 100 |
| WuBor   | 10-14         | Hit 1 (arms)                       | 3      | 367   | 20  | 0   | 100 |
| WuBor   | 10-14         | Hit 1 (body, grounded opponents)   | 3      | 80    | 20  | 0   | 100 |
| WuBor   | 18-21         | Hit 2                              | 5      | 361   | 30  | 0   | 100 |

</datatable>

* <buff>**Cancel Frame:** 43 > 38</buff>
* <nerf>**Landing Lag:** 5 > 14</nerf>

### Forward Air

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7-8           | 6      | 64    | 80  | 0   | 70  |
| WuBor   | 7-8           | 5      | 64    | 70  | 0   | 70  |

</datatable>

* **Cancel Frame:** 28 (unchanged)
* <nerf>**Landing Lag:** 9 > 10</nerf>

### Back Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 13-14         | Outer  | 14     | 361   | 30  | 0   | 100 |
| Vanilla | 13-16         | Inner  | 13     | 361   | 30  | 0   | 100 |
| WuBor   | 13-14         | Outer  | 12     | 361   | 30  | 0   | 95  |
| WuBor   | 13-16         | Inner  | 11     | 361   | 30  | 0   | 95  |

</datatable>

* **Cancel Frame:** 50 (unchanged)
* **Landing Lag:** 14 (unchanged)

### Up Air

* Now deals 4 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-11         | Early  | 11     | 90    | 30  | 0   | 110 |
| Vanilla | 12-13         | Late   | 6      | 90    | 30  | 0   | 110 |
| WuBor   | 10-11         | Early  | 10     | 90    | 30  | 0   | 100 |
| WuBor   | 12-13         | Late   | 5      | 90    | 30  | 0   | 50  |

</datatable>

* **Cancel Frame:** 39 (unchanged)
* <nerf>**Landing Lag:** 13 > 14</nerf>

### Down Air

* <buff>Hitbox sizes normalized to the larger hitbox in each pair, making it easier to hit.</buff>
* <buff>The attack now comes out 1 frame earlier.</buff>
* <buff>Momentum stall timing adjusted (frame 2 > 3).</buff>

<datatable>

|         | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Hit 1 (lower)                | 5      | 100   | 20  | 0   | 30  |
| Vanilla | 4-5           | Hit 1 (airborne opponents)   | 5      | 367   | 0   | 50  | 100 |
| Vanilla | 4-5           | Hit 1 (grounded opponents)   | 5      | 150   | 0   | 25  | 100 |
| Vanilla | 11-12         | Hit 2                        | 6      | 361   | 60  | 0   | 100 |
| WuBor   | 3-4           | Hit 1 (lower)                | 4.5    | 100   | 20  | 0   | 30  |
| WuBor   | 3-4           | Hit 1 (airborne opponents)   | 4.5    | 367   | 0   | 50  | 100 |
| WuBor   | 3-4           | Hit 1 (grounded opponents)   | 4.5    | 150   | 0   | 25  | 100 |
| WuBor   | 10-11         | Hit 2                        | 5.5    | 40    | 48  | 0   | 100 |

</datatable>

* <buff>**Cancel Frame:** 31 > 30</buff>
* <nerf>**Landing Lag:** 12 > 14</nerf>
* **Autocancel Frame:** 25 > 24

## Specials

### Neutral Special

<ovhl>**Aura Sphere**</ovhl>

* <ovhl>Now quickly fires an Aura Sphere.</ovhl>
* <ovhl>Aura Sphere is no longer a chargeable projectile, meaning you can no longer cancel the charge, store your charge progress, or deal damage with the charge hitbox, however it does not cost Aura to fire.</ovhl>
* <ovhl>After firing Aura Sphere, he can cancel into Extreme Speed.</ovhl>
* After the startup animation, Lucario holds the sphere for 8 frames and then fires it on frame 9 of the firing animation.
* The cancel into Extreme Speed is available from frame 12 of the firing animation.
* The sphere always has the same damage, knockback, size and speed.
* **Projectile Damage Multiplier:** 0.69 > 1
* **Projectile Speed:** 1.0–2.5 (based on charge) > 2.0
* **Projectile Lifetime:** 60 > 48 frames

<datatable>

|         | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Uncharged     | 10     | 361   | 14  | 0   | 42  |
| Vanilla | Fully charged | 25     | 47    | 35  | 0   | 69  |
| WuBor   | Aura Sphere   | 10     | 47    | 40  | 0   | 69  |

</datatable>

* <nerf>**Cancel Frame (firing animation):** 44 > 50</nerf>

### Neutral Special (Aura Bomb)

<ovhl>**Aura Bomb**</ovhl>

* <ovhl>If Lucario has the maximum Aura stacks and you hold Special during Aura Sphere’s startup, Lucario will consume all Aura charges and charge the Aura Sphere into an Aura Bomb, a powerful multi-hitting attack similar to the Super Spirit Bomb.</ovhl>
* <ovhl>If fired from the ground, it will travel forwards, but if fired in the air it will travel downwards at a steep 45 degree angle and explode on contact with any surface.</ovhl>
* <ovhl>It also has a hitbox while it’s charging, made to link into the rest of the attack.</ovhl>
* <ovhl>Upon hitting the opponent or a shield, it will deal approximately 15 hits before exploding in a final launching hit.</ovhl>
* <ovhl>If its lifetime runs out before colliding with something, it will explode as well.</ovhl>
* The Special button must be held when the startup animation ends, with three Aura stacks.
* The charge lasts 24 frames, and the Aura Bomb is fired on frame 12 of the firing animation.
* The multi-hit can hit every 2 frames, both while charging and while travelling.
* After the Aura Bomb hits an opponent or a shield, it explodes 30 frames later.
* It explodes immediately on contact with the floor or a wall.
* **Projectile Speed:** 0.9 (ground), 0.8 (air)
* **Projectile Lifetime:** 600 frames
* In the air, Lucario hovers in place while charging, and starts falling again on frame 34 of the firing animation.

<datatable>

| Active Frames              | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:-------------------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| While charging and flying  | Multi-hit | 0.5    | 366   | 60  | 20  | 49  |
| 1-4 (of the explosion)     | Explosion | 12     | 70    | 80  | 0   | 70  |

</datatable>

* **Cancel Frame (firing animation):** 44

### Side Special

<ovhl>**Force Palm**</ovhl>

* <ovhl>Now can grab opponents in the air.</ovhl>
* <ovhl>No longer shoots the “Qigong” projectile.</ovhl>
* <ovhl>Lucario dashes forwards while performing the grab.</ovhl>
* <ovhl>Force Palm can be used continually in the air - that is, until you whiff the grab.</ovhl>
* <ovhl>Force Palm has four follow-up throws, depending on if you’re grounded and if you have aura: Ground (No Aura), Ground (Aura), Air (No Aura), Air (Aura).</ovhl>
* <ovhl>If you have Aura stacks, holding Special will have Lucario consume one and enhance the throw.</ovhl>
* <ovhl>**Ground (No Aura):** Performs a one-inch punch that launches the opponent away. Doesn’t kill, but has follow-up opportunities.</ovhl>
* <ovhl>**Ground (Aura):** Performs the previous one-inch punch, then blasts the opponent with the old “Qigong” projectile.</ovhl>
* <ovhl>**Air (No Aura):** Throws the opponent outwards with fixed knockback. Depending on positioning, this can give follow-up opportunities.</ovhl>
* <ovhl>**Air (Aura):** Throws the opponent directly upwards with fixed knockback. Has true combo opportunities.</ovhl>
* The grab is active on frames 11-20, on the ground and in the air (the vanilla grab came out on frame 9, on the ground only).
* The Special button must be held on frame 9 to enhance the throw. This consumes one Aura stack even if the grab misses.
* After a missed Force Palm in the air, the move cannot be used again until Lucario lands.
* Lucario is invincible during each throw until the opponent is released (until the blast comes out for the Ground (Aura) version).

<datatable>

|                         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:----------------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| WuBor (Ground)          | 29            | Throw  | 4      | 20    | 60  | 40  | 50  |
| WuBor (Ground, Aura)    | 29            | Throw  | 4      | 361   | 50  | 40  | 50  |
| WuBor (Ground, Aura)    | 49-50         | Blast  | 10     | 361   | 60  | 0   | 68  |
| WuBor (Air)             | 22            | Throw  | 4      | 345   | 60  | 40  | 50  |
| WuBor (Air, Aura)       | 27            | Throw  | 4      | 80    | 70  | 40  | 50  |

</datatable>

The active frames count from the start of the throw. For the throws, it is the frame the opponent is released.

* **Cancel Frame (Ground):** 38
* **Cancel Frame (Ground, Aura):** 95
* **Cancel Frame (Air):** 32
* **Cancel Frame (Air, Aura):** 48

### Up Special

<ovhl>**Extreme Speed**</ovhl>

* <ovhl>Distance shortened.</ovhl>
* <ovhl>You can no longer turn during the movement.</ovhl>
* <ovhl>You can no longer cling to walls during the movement.</ovhl>
* <ovhl>With no Aura, there is no hitbox.</ovhl>
* <ovhl>With Aura, holding Special spends a stack and Lucario gains a hitbox during flight.</ovhl>
* <ovhl>If this hitbox connects, Lucario transitions directly to the end of Extreme Speed’s animation.</ovhl>
* <ovhl>If he doesn’t bounce off of the ground or ceiling, Extreme Speed no longer puts Lucario into Special Fall.</ovhl>
* <ovhl>If no hitbox connects (even if no Aura is used), Lucario will land on the ground with Extreme Speed’s landing lag, even if he is performing an aerial.</ovhl>
* <ovhl>If Lucario hits the opponent during Extreme Speed, he can use Extreme Speed again, though it will be forced to not consume any Aura.</ovhl>
* The startup is faster (the startup animation's motion rate is 1 > 0.75, about 30 > 23 frames).
* The Special button must be held when the movement starts to spend an Aura stack.
* The hit at the end of the movement (vanilla: 6 damage, angle 38, BKB 70, KBG 100) has been removed.
* If the Aura hitbox hits an opponent, Lucario hops upwards, can act from frame 12 of the ending animation, and lands normally.
* If the Aura hitbox hits a shield, Lucario also goes to the ending animation, but gets none of the benefits above.

<datatable>

|              | Active Frames        | Damage | Angle | BKB | FKB | KBG |
|:------------ |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| WuBor (Aura) | During the movement  | 6      | 70    | 0   | 100 | 100 |

</datatable>

* <buff>**Cancel Frame (ending animation, ground):** 30 > 24</buff>
* **Cancel Frame (ending animation, air):** 24 (in vanilla, Lucario entered special fall when the animation ended)
* <buff>**Landing Lag:** 35 > 24</buff>

### Down Special

<ovhl>**Double Team > Aura Charge**</ovhl>

* <ovhl>Lucario takes a stance and charges Aura.</ovhl>
* <ovhl>Aura Charge has a hitbox that covers Lucario, similar in use and function to Aura Sphere’s charging hitbox.</ovhl>
* <ovhl>Lucario can cancel Aura Charge by pressing Shield or Grab, though doing so will not store his charge progress.</ovhl>
* <ovhl>You can *also* press Jump to cancel Aura Charge, doing so will buffer a jump during the cancel’s endlag.</ovhl>
* <ovhl>Using Aura Charge in the air will halt your vertical momentum once-per-airtime - any time after that and Lucario will preserve his vertical momentum instead.</ovhl>
* <ovhl>Pressing Attack while charging will cause Lucario to perform a stomp, spiking his opponents.</ovhl>
* <ovhl>You can hold backwards on the stick to turn Lucario around during Charge Cancel or Charge Stomp.</ovhl>
* No longer a counter, and no longer has invincibility.
* The startup animation lasts 24 frames. Lucario then charges for 60 frames, gains one Aura stack and ends the move.
* Each use of Aura Charge grants one Aura stack.
* The Charge Cancel and Charge Stomp are available from frame 6.
* The charge hitbox comes out on frame 8, lasts until the charge ends and can hit every 5 frames.
* The Charge Stomp deals 8 extra shield damage.
* The aerial Charge Stomp deals 8 extra frames of hitstun to airborne opponents.

<datatable>

|                           | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------------------------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| WuBor (Charge)            | 8 onwards     | All                  | 0.5    | 83    | 10  | 0   | 93  |
| WuBor (Charge Stomp)      | 21-23         | Grounded opponents   | 12     | 279   | 60  | 0   | 30  |
| WuBor (Charge Stomp)      | 21-23         | Airborne opponents   | 12     | 81    | 60  | 0   | 30  |
| WuBor (Air Charge Stomp)  | 21-23         | Grounded opponents   | 12     | 279   | 60  | 0   | 30  |
| WuBor (Air Charge Stomp)  | 21-23         | Airborne opponents   | 12     | 279   | 45  | 0   | 20  |

</datatable>

The Charge Stomp's active frames count from the start of the stomp.

* **Cancel Frame (after gaining a stack):** 32
* **Cancel Frame (Charge Cancel):** 5
* **Cancel Frame (Charge Stomp):** 41

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.8).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3).
* The grab box now starts further back (Z 4 > 2).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.8).

### Down Throw

* <buff>Down throw is intended to combo forward, while up throw combos upwards.</buff>

<datatable>

|         | Damage | Angle | BKB | FKB | KBG |
|:------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 7      | 80    | 100 | 0   | 30  |
| WuBor   | 7      | 70    | 75  | 0   | 30  |

</datatable>

* **Cancel Frame:** 51 (unchanged)
