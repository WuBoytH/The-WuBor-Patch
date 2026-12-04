# Sora

*These changes are primarily made to make Sora less linear, by removing his Forward Tilt/Air follow-ups and giving him follow-up options out of his Jab and Neutral Air instead.*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 85 > 81
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.086 > 0.06
* **Initial Dash Speed:** 1.78 > 1.6
* **Run Speed:** 1.58 > 1.48
* <buff>**Fast Fall Speed:** 2.304 > 2.736 (60% > 90%)</buff>

## System

### Guard Cancel Attack

* Uses the animation of Down Special (Counterattack).
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-14         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <buff>Sora is now able to transition into his **other tilts from Jab 1 and 2.** The transition happens when Jab would normally transition into the next in the string. This can happen on hit or whiff.</buff>
* <ovhl>**Jab 1:** The first three frames of the move now send aerial opponents outwards, instead of setting up for the rest of the Jab combo.</ovhl>

Jab 1 (the later part of the swing, frames 8-12, is unchanged):

<datatable>

|         | Active Frames | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Base of the Keyblade         | 2.8    | 361   | 26  | 0   | 16  |
| Vanilla | 5-7           | Middle and tip               | 2.8    | 320   | 26  | 0   | 16  |
| WuBor   | 5-7           | All (grounded opponents)     | 2.8    | 361   | 26  | 0   | 16  |
| WuBor   | 5-7           | All (airborne opponents)     | 2.8    | 361   | 50  | 0   | 16  |

</datatable>

* The window to continue the string without hitting anything now opens on frame 17, the same frame as on hit (previously frame 19).
* **Cancel Frame:** 37 (unchanged)

### Forward Tilt

* <ovhl>No longer has follow-ups, instead always performing the strong swing.</ovhl>
* **Cancel Frame:** 42 (unchanged)

## Aerials

### Neutral Air

* <buff>Sora can now transition into his **other aerials from Neutral Air 1 and 2.** Like Jabs, this happens when the next Neutral Air would normally come out. This can happen on hit or whiff.</buff>
* **Landing Lag (Neutral Air 1):** 9 > 11
* **Landing Lag (Neutral Air 2):** 10 > 12

Neutral Air 3:

* <ovhl>Now has 8 extra frames of hitstun.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-13          | 6.8    | 68    | 68  | 0   | 88  |
| WuBor   | 9-13          | 6.8    | 73    | 56  | 0   | 48  |

</datatable>

* **Cancel Frame:** 42 (unchanged)
* **Landing Lag:** 11 > 13

### Forward Air

* <ovhl>No longer has follow-ups.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 10-11         | Base   | 4.8    | 55    | 64  | 0   | 4   |
| Vanilla | 10-11         | Middle | 4.8    | 35    | 42  | 0   | 4   |
| Vanilla | 10-11         | Tip    | 4.8    | 30    | 38  | 0   | 4   |
| Vanilla | 12-13         | Base   | 4.8    | 60    | 68  | 0   | 4   |
| Vanilla | 12-13         | Middle | 4.8    | 76    | 68  | 0   | 4   |
| Vanilla | 12-13         | Tip    | 4.8    | 88    | 68  | 0   | 4   |
| Vanilla | 14-15         | Base   | 4.8    | 62    | 74  | 0   | 4   |
| Vanilla | 14-15         | Middle | 4.8    | 74    | 74  | 0   | 4   |
| Vanilla | 14-15         | Tip    | 4.8    | 82    | 74  | 0   | 4   |
| WuBor   | 10-15         | All    | 7      | 45    | 66  | 0   | 90  |

</datatable>

* No longer adds extra hitstun (the vanilla first hit added 4/6/8 frames on its base/middle/tip hitboxes).
* **Cancel Frame:** 44 (unchanged)
* **Landing Lag:** 12 > 14

### Back Air

* **Cancel Frame:** 38 (unchanged)
* **Landing Lag:** 11 > 13

### Up Air

* **Cancel Frame:** 42 (unchanged)
* **Landing Lag:** 10 > 12

### Down Air

* <ovhl>No longer stalls Sora and drops down. Instead, it’s now a multi-hit attack that starts combos at low percent (if you autocancel it).</ovhl>

<datatable>

|         | Active Frames | Hitbox                                | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------------------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 15-44         | Dive                                  | 9.8    | 58    | 66  | 0   | 90  |
| Vanilla | 1-2 (landing) | Landing (grounded opponents only)     | 5.5    | 38    | 54  | 0   | 82  |
| WuBor   | 15-33         | Multi-hit                             | 0.8    | 367   | 10  | 40  | 50  |
| WuBor   | 34-40         | Final hit                             | 6      | 58    | 66  | 0   | 90  |
| WuBor   | 1-2 (landing) | Landing (grounded opponents only)     | 5.5    | 38    | 54  | 0   | 82  |
| WuBor   | 1-2 (landing) | Landing (airborne opponents only)     | 5.5    | 58    | 66  | 0   | 90  |

</datatable>

* The multi-hit is refreshed three times (frames 15, 22 and 28).
* The landing hit gains a second, larger hitbox centred on Sora (size 7.5) that only hits airborne opponents.
* **Cancel Frame:** 58 > 54
* <buff>**Landing Lag:** 28 > 20</buff>
* **Autocancel Frame:** 46 > 42

## Specials

### Neutral Special

* <ovhl>You can change magic while in Shield by pressing Special.</ovhl>

### Up Special

* <nerf>Sora can only grab ledges from frame 34 onwards (previously frame 23).</nerf>
* <nerf>**Landing Lag:** 21 > 28</nerf>

### Down Special

* <ovhl>No longer deals damage depending on the move countered. Instead, the move always deals 5% and launches upwards and starts combos.</ovhl>
* Now has 10 extra frames of hitstun.

<datatable>

|         | Active Frames | Hitbox   | Damage                                  | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------- |:--------------------------------------- |:----- |:--- |:--- |:--- |
| Vanilla | 7-11          | All      | 9 (scales with the countered attack)    | 361   | 74  | 0   | 67  |
| WuBor   | 7-11          | All      | 5                                       | 86    | 100 | 0   | 20  |

</datatable>

* **Cancel Frame:** 32 (unchanged)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4.6 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

## Taunts

### Side Taunt

* <funny>**S.Taunt:** Now deals damage during keyblade spin, Identical to Dair in most ways except timing, lacks a finisher hitbox.</funny>
  * <funny>Frame 14 - 34</funny><br><funny>Damage: 0.8 per hit</funny>
  * <funny>Angle: 367</funny>
  * <funny>Base Knockback: 10</funny>
  * <funny>Knockback Growth: 50</funny>
  * <funny>Fixed Knockback: 40</funny>
