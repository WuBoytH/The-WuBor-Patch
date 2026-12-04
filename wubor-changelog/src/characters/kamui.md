# Corrin

*Let’s be real - Corrin’s character design is sick. Obviously, I wanted to implement their dragon form more into their moveset, so we’ve replaced Counter Surge with pretty much an install mechanic. Ultimately, Corrin was already a good (or at least decent) character, but counters were too aplenty so we got rid of yet another one. Is this a healthy change for this character? Soon we shall see...*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 98 > 94
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.129 > 0.088
* **Initial Dash Speed:** 1.892 > 1.7
* **Run Speed:** 1.595 > 1.5
* **Run Acceleration (Base):** 0.011 > 0.01
* **Run Acceleration (Additional):** 0.07964 > 0.0724

## System

### Dragon Install

* <ovhl>Upon landing Ancestral Surge, Corrin will gain Lucy Dragon Install, which will make their sword moves become multihits (because it’s a freakin’ chainsaw).</ovhl>
* <ovhl>Dragon Install lasts for 10 seconds, but the timer won’t count down while hitting the opponent, and you can refresh the timer by landing another Ancestral Surge.</ovhl>
* The timer is 600 frames. On any frame where one of Corrin's attacks connects (on hit or on shield), it gains 2 frames instead of counting down.
* Dragon Install is lost when Corrin is KO'd.
* <ovhl>Jab 2, Jab 3, Forward Tilt, Up Tilt and Down Tilt are now multi-hit attacks.</ovhl>
* <ovhl>Forward Air and Up Air become multi-hit attacks that deal extra shield damage if the Attack button is held.</ovhl>
* See the individual moves below for the Dragon Install versions.

### Guard Cancel Attack

* Uses the animation of the Rapid Jab Finisher.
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

<datatable>

|         | Active Frames | Hitbox                     | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Body                       | 2      | 361   | 25  | 0   | 25  |
| Vanilla | 5             | Tip (vs. fighters)         | 2.5    | 180   | 20  | 0   | 20  |
| Vanilla | 5             | Tip (vs. others)           | 2.5    | 361   | 20  | 0   | 20  |
| Vanilla | 6             | Tip (vs. fighters)         | 2.5    | 180   | 25  | 0   | 20  |
| Vanilla | 6             | Tip (vs. others)           | 2.5    | 361   | 25  | 0   | 20  |
| WuBor   | 5-6           | Body (grounded opponents)  | 2      | 60    | 0   | 35  | 100 |
| WuBor   | 5-6           | Body (airborne opponents)  | 2      | 60    | 0   | 20  | 100 |
| WuBor   | 5             | Tip (fighters only)        | 3      | 92    | 0   | 30  | 100 |
| WuBor   | 6             | Tip                        | 3      | 110   | 0   | 30  | 100 |

</datatable>

* **Cancel Frame:** 28 (unchanged)
* Jab 2 can now be started from frame 10 instead of frame 8.
* No longer deals 2 extra frames of hitstun.

Jab 2:

* <ovhl>During Dragon Install, Jab 2 no longer transitions into Rapid Jab.</ovhl>
* During Dragon Install, the hitboxes can hit on every active frame (up to 2 hits).
* No longer deals 2 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox        | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Body          | 2      | 361   | 35  | 0   | 22  |
| Vanilla | 4-5           | Sword         | 2      | 361   | 30  | 0   | 22  |
| WuBor   | 4-5           | Body          | 2      | 64    | 35  | 0   | 22  |
| WuBor   | 4-5           | Sword (inner) | 2      | 79    | 30  | 0   | 22  |
| WuBor   | 4-5           | Sword (outer) | 2      | 90    | 30  | 0   | 22  |

</datatable>

* **Cancel Frame:** 30 (unchanged)

Jab 3:

* <ovhl>During Dragon Install, Jab 3 now transitions into Rapid Jab.</ovhl>
* During Dragon Install, the hitboxes can hit on every active frame (up to 2 hits) and deal 2 extra frames of hitstun.
* Unchanged outside of Dragon Install.

<datatable>

|                        | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 6-7           | Inner  | 3      | 50    | 50  | 0   | 160 |
| Vanilla                | 6-7           | Outer  | 4      | 50    | 50  | 0   | 150 |
| WuBor (Dragon Install) | 6-7           | All    | 2      | 180   | 20  | 0   | 22  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

### Forward Tilt

* Unchanged outside of Dragon Install.

<datatable>

|                        | Active Frames | Hitbox     | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:---------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 8-9           | All        | 10.5   | 45    | 30  | 0   | 100 |
| WuBor (Dragon Install) | 8             | First hit  | 5.5    | 367   | 35  | 0   | 22  |
| WuBor (Dragon Install) | 9             | Second hit | 6      | 45    | 30  | 0   | 100 |

</datatable>

* **Cancel Frame:** 35 (unchanged)

### Up Tilt

* The attack now comes out 1 frame later.
* During Dragon Install, the multi-hit can hit every 3 frames.

<datatable>

|                        | Active Frames | Hitbox       | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:------------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 7-16          | Sword        | 9      | 88    | 65  | 0   | 53  |
| Vanilla                | 7-8           | Body (early) | 9      | 88    | 65  | 0   | 53  |
| Vanilla                | 9-16          | Body (late)  | 6      | 88    | 65  | 0   | 53  |
| WuBor                  | 8-17          | Sword        | 9      | 88    | 65  | 0   | 53  |
| WuBor                  | 8-9           | Body (early) | 9      | 88    | 65  | 0   | 53  |
| WuBor                  | 10-17         | Body (late)  | 6      | 88    | 65  | 0   | 53  |
| WuBor (Dragon Install) | 8-9           | Sword        | 2      | 367   | 65  | 0   | 53  |
| WuBor (Dragon Install) | 8-9           | Body         | 2      | 92    | 65  | 0   | 53  |
| WuBor (Dragon Install) | 10-16         | Multi-hit    | 2      | 367   | 35  | 0   | 22  |
| WuBor (Dragon Install) | 17            | Final hit    | 4      | 88    | 65  | 0   | 53  |

</datatable>

* **Cancel Frame:** 36 (unchanged)

### Down Tilt

* During Dragon Install, the first hitbox can hit on every active frame (up to 2 hits).
* Unchanged outside of Dragon Install.

<datatable>

|                        | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 5-7           | All       | 7.5    | 100   | 50  | 0   | 80  |
| WuBor (Dragon Install) | 5-6           | Multi-hit | 2      | 367   | 22  | 0   | 35  |
| WuBor (Dragon Install) | 7             | Final hit | 4      | 100   | 50  | 0   | 80  |

</datatable>

* **Cancel Frame:** 31 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 47 (unchanged)
* <nerf>**Landing Lag:** 10 > 12</nerf>

### Forward Air

* <ovhl>During Dragon Install, holding the Attack button will cause this move to turn into a multihit (simply tapping will still perform the normal forward air).</ovhl>
* <ovhl>Dragon Install Forward Air takes longer to start up, and doesn't have a hitbox above and in front of Corrin anymore, but they will keep their sword held in place at the bottom of their swing, allowing the Yato to rip-n-tear into their enemies.</ovhl>
* <ovhl>Deals extra shield damage.</ovhl>
* The Attack button must be held on frame 7.
* The multi-hit can hit on every active frame (up to 4 hits), and every hit of the Dragon Install version deals 3 extra shield damage.
* The normal version's hitbox is unchanged.

<datatable>

|                        | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 9-12          | All       | 9      | 65    | 40  | 0   | 87  |
| WuBor (Dragon Install) | 15-18         | Multi-hit | 2      | 367   | 22  | 0   | 35  |
| WuBor (Dragon Install) | 19-20         | Final hit | 3      | 65    | 60  | 0   | 87  |

</datatable>

* **Cancel Frame:** 36 (unchanged), 44 for the Dragon Install version
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Back Air

* <ovhl>During Dragon Install, now adds momentum instead of setting Corrin’s speed.</ovhl>
* **Cancel Frame:** 42 (unchanged)
* <nerf>**Landing Lag:** 13 > 15</nerf>

### Up Air

* <ovhl>During Dragon Install, this move also becomes a multihit by holding the Attack button.</ovhl>
* <ovhl>Dragon Install Up Air starts a frame earlier than usual, and still covers the same area, but missing the first hit will result in the move doing less damage than a normal Up Air.</ovhl>
* <ovhl>Deals extra shield damage.</ovhl>
* The Attack button must be held on frame 6.
* The multi-hit can hit on every active frame (up to 4 hits), and every hit of the Dragon Install version deals 3 extra shield damage.
* The normal version's hitbox is unchanged.

<datatable>

|                        | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla                | 7-12          | All       | 10     | 70    | 55  | 0   | 97  |
| WuBor (Dragon Install) | 6-9           | Multi-hit | 2      | 367   | 22  | 0   | 35  |
| WuBor (Dragon Install) | 10-15         | Final hit | 4      | 70    | 55  | 0   | 97  |

</datatable>

* **Cancel Frame:** 38 (unchanged), 41 for the Dragon Install version
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Down Air

* **Cancel Frame:** 52 (unchanged)
* <nerf>**Landing Lag:** 26 > 28</nerf>

## Specials

### Side Special

* <ovhl>During Dragon Install, by holding special, the initial jump turns into a command jump that you can cancel into anything except for airdodge.</ovhl>
* The Special button must be held on frame 8 of the jump.

### Up Special

* <ovhl>During Dragon Install, can now be wall-jump canceled.</ovhl>
* The end of the move is slightly faster (the animation plays at 1.25x speed from frame 49 onwards).
* <buff>**Landing Lag:** 30 > 20</buff>

### Down Special

<ovhl>**Counter Surge > Ancestral Surge**</ovhl>

* <ovhl>Corrin unleashes the full power of the First Dragon to crush blocking opponents and leave them vulnerable to a follow-up.</ovhl>
* <ovhl>This move is no longer a counter and is no longer invincible, but while it can still be parried, it completely ignores shield.</ovhl>
* <ovhl>Upon landing Ancestral Surge, Corrin will gain Dragon Install.</ovhl>
* The attack now always comes out, using Counter Surge's counterattack.
* Deals 14 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 26-30         | Lower  | 8      | 80    | 87  | 0   | 68  |
| Vanilla | 27-30         | Upper  | 8      | 90    | 85  | 0   | 66  |
| WuBor   | 26-30         | Lower  | 8      | 361   | 60  | 0   | 30  |
| WuBor   | 27-30         | Upper  | 8      | 361   | 60  | 0   | 30  |

</datatable>

The vanilla rows are the counterattack, whose active frames count from when the counter is triggered.

* **Cancel Frame:** 68

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.5).
* The grab box now starts further back (Z 4 > 1.5).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.1).
