# Dr. Mario

## Stats

* **Air Dash Tier:** Good
* <buff>**Weight:** 98 > 100</buff>
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.106 > 0.07
* **Initial Dash Speed:** 1.936 > 1.5
* **Run Speed:** 1.76 > 1.4
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998
* <ovhl>**Walk Speed:** 1.155 > 0.93</ovhl>
* <buff>**Walk Acceleration (Base):** 0.105 > 0.18</buff>
* **Walk Acceleration (Additional):** 0.105 > 0.05
* **Walk Middle Ratio:** 0.5 > 0.38
* <ovhl>**Air Speed:** 1.208 > 0.93</ovhl>
* **Air Acceleration (Additional):** 0.07 > 0.053
* <ovhl>**Gravity:** 0.087 > 0.111</ovhl>
* <buff>**Fall Speed:** 1.5 > 1.68</buff>
* <buff>**Fast Fall Speed:** 2.4 > 2.688</buff>
* **Initial Jump Height:** 16.9843 > 19.9815
* <ovhl>**Full Hop Height:** 30.8805 > 31</ovhl>
* **Ledge Jump Height:** 35.4402 > 38.165

The vanilla values above are the raw parameters, before vanilla's hidden movement modifier (see below).

## System

### Damage and Movement Modifiers

* <ovhl>**Damage and Movement modifiers removed.** Unless specified, Dr. Mario’s stats match vanilla Mario’s.</ovhl>
* The vanilla rows in the tables on this page show the raw damage values, before vanilla's hidden damage modifier.

### Guard Cancel Attack

* Uses the animation of Jab 3.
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

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Inner                | 2.5    | 361   | 25  | 0   | 50  |
| Vanilla | 2-3           | Middle               | 2.5    | 361   | 20  | 0   | 33  |
| Vanilla | 2-3           | Outer (vs. fighters) | 2.5    | 180   | 10  | 0   | 20  |
| Vanilla | 2-3           | Outer (vs. others)   | 2.5    | 361   | 10  | 0   | 20  |
| WuBor   | 3-4           | Shoulder             | 2.5    | 60    | 0   | 30  | 100 |
| WuBor   | 3-4           | Chest                | 2.5    | 70    | 0   | 30  | 100 |
| WuBor   | 3-4           | Hand                 | 2.5    | 80    | 0   | 30  | 100 |

</datatable>

* <nerf>**Cancel Frame:** 20 > 21</nerf>
* <nerf>Jab 2 can come out from frame 10 at the earliest (vanilla: frame 4).</nerf>

Jab 2:

<datatable>

|         | Active Frames | Hitbox   | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 2-3           | Inner    | 1.5    | 361   | 30  | 0   | 35  |
| Vanilla | 2-3           | Middle   | 1.5    | 361   | 20  | 0   | 25  |
| Vanilla | 2-3           | Outer    | 1.5    | 361   | 15  | 0   | 15  |
| WuBor   | 3-4           | Shoulder | 1.5    | 70    | 0   | 30  | 100 |
| WuBor   | 3-4           | Chest    | 1.5    | 78    | 0   | 30  | 100 |
| WuBor   | 3-4           | Arm      | 1.5    | 88    | 0   | 30  | 100 |

</datatable>

* <nerf>**Cancel Frame:** 22 > 23</nerf>
* <nerf>Jab 3 can come out from frame 10 at the earliest (vanilla: frame 5).</nerf>

Jab 3:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | 4      | 361   | 60  | 0   | 80  |
| WuBor   | 5-6           | 4.5    | 361   | 60  | 0   | 80  |

</datatable>

* **Cancel Frame:** 34 > 36

### Dash Attack

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-9           | Early  | 9.8    | 90    | 90  | 0   | 38  |
| Vanilla | 10-25         | Late   | 6      | 90    | 90  | 0   | 42  |
| WuBor   | 6-9           | Early  | 10.5   | 90    | 90  | 0   | 38  |
| WuBor   | 10-25         | Late   | 7      | 90    | 90  | 0   | 42  |

</datatable>

* **Cancel Frame:** 38 (unchanged)

### Forward Tilt

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | 9      | 361   | 55  | 0   | 65  |
| WuBor   | 5-7           | 10.5   | 361   | 55  | 0   | 65  |

</datatable>

* **Cancel Frame:** 26 (unchanged)

### Up Tilt

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-11          | 6.3    | 96    | 28  | 0   | 130 |
| WuBor   | 5-11          | 7.5    | 96    | 28  | 0   | 130 |

</datatable>

* **Cancel Frame:** 30 (unchanged)

### Down Tilt

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-7           | Knee   | 7      | 80    | 35  | 0   | 55  |
| Vanilla | 5-7           | Foot   | 5      | 80    | 35  | 0   | 55  |
| WuBor   | 5-7           | Knee   | 8      | 80    | 35  | 0   | 55  |
| WuBor   | 5-7           | Foot   | 6      | 80    | 35  | 0   | 55  |

</datatable>

* **Cancel Frame:** 28 (unchanged)

## Smash Attacks

### Forward Smash

* <ovhl>No sweet or sour spots. Angling makes no difference in properties.</ovhl>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG                                        |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:------------------------------------------ |
| Vanilla | 15-17         | Sweetspot | 17.8   | 361   | 25  | 0   | 94 (96 angled up, 95 angled down)          |
| Vanilla | 15-17         | Sourspot  | 14.7   | 361   | 25  | 0   | 100                                        |
| WuBor   | 15-17         | All       | 19     | 361   | 25  | 0   | 94                                         |

</datatable>

* **Cancel Frame:** 48 (unchanged)

### Up Smash

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 9-13          | 14     | 120   | 0   | 0   | 117 |
| WuBor   | 9-13          | 16.5   | 120   | 0   | 0   | 117 |

</datatable>

* **Cancel Frame:** 40 (unchanged)

### Down Smash

* <ovhl>Back hit sound effect strength & active duration now matches the front hit.</ovhl>

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 5-6           | Front  | 10     | 32    | 30  | 0   | 100 |
| Vanilla | 14            | Back   | 12     | 30    | 30  | 0   | 100 |
| WuBor   | 5-6           | Front  | 12     | 32    | 30  | 0   | 100 |
| WuBor   | 14-15         | Back   | 14     | 30    | 30  | 0   | 100 |

</datatable>

* **Cancel Frame:** 44 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 46 (unchanged)
* **Landing Lag:** 7 > 10

### Forward Air

* <ovhl>No sweet or sour spots. The initial frame of the attack is removed.</ovhl>

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 16            | Early     | 10     | 50    | 30  | 0   | 95  |
| Vanilla | 17-20         | Sweetspot | 15     | 50    | 30  | 0   | 102 |
| Vanilla | 21            | Late      | 9      | 50    | 20  | 0   | 95  |
| WuBor   | 17-21         | All       | 17     | 50    | 30  | 0   | 102 |

</datatable>

* **Cancel Frame:** 60 (unchanged)
* **Landing Lag:** 17 > 19

### Back Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 6-8           | Early  | 12     | 361   | 10  | 0   | 95  |
| Vanilla | 9-13          | Late   | 7      | 361   | 7   | 0   | 90  |
| WuBor   | 6-8           | Early  | 12     | 361   | 10  | 0   | 95  |
| WuBor   | 9-13          | Late   | 8      | 361   | 7   | 0   | 90  |

</datatable>

* **Cancel Frame:** 34 (unchanged)
* **Landing Lag:** 10 > 12

### Up Air

* <ovhl>No sweet or sour spots.</ovhl>

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-7           | 10.2   | 45    | 10  | 0   | 100 |
| WuBor   | 6-9           | 12     | 45    | 10  | 0   | 100 |

</datatable>

* <nerf>**Cancel Frame:** 31 > 33</nerf>
* <nerf>**Landing Lag:** 8 > 12</nerf>
* <nerf>**Autocancel Frame:** 17 > 19</nerf>

### Down Air

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 14-17         | Lower  | 12     | 270   | 10  | 0   | 100 |
| Vanilla | 14-17         | Upper  | 12     | 361   | 10  | 0   | 100 |
| WuBor   | 14-17         | Lower  | 14     | 270   | 10  | 0   | 100 |
| WuBor   | 14-17         | Upper  | 14     | 361   | 10  | 0   | 100 |

</datatable>

* **Cancel Frame:** 43 (unchanged)
* **Landing Lag:** 13 > 15

## Specials

### Neutral Special

Megavitamin:

<datatable>

|         | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1-4           | 5      | 65    | 60  | 0   | 40  |
| Vanilla | 5-29          | 5      | 65    | 55  | 0   | 40  |
| Vanilla | 30 onwards    | 4      | 65    | 50  | 0   | 40  |
| WuBor   | 1-4           | 6      | 65    | 60  | 0   | 40  |
| WuBor   | 5-29          | 6      | 65    | 55  | 0   | 40  |
| WuBor   | 30 onwards    | 5      | 65    | 50  | 0   | 40  |

</datatable>

### Side Special

* <nerf>Unchanged from its original pre-equipment damage values.</nerf>

### Up Special

<datatable>

|         | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-5           | Early  | 12     | 50    | 30  | 0   | 105 |
| Vanilla | 6-19          | Late   | 6      | 74    | 64  | 0   | 66  |
| WuBor   | 3-5           | Early  | 14     | 50    | 30  | 0   | 105 |
| WuBor   | 6-19          | Late   | 7      | 74    | 64  | 0   | 66  |

</datatable>

* <buff>**Landing Lag:** 30 > 24</buff>

### Down Special

* <nerf>Unchanged from its original pre-equipment damage values.</nerf>
* <ovhl>Can be canceled into Super Jump Punch from frame 55 onwards, and into an airdash from frame 55 onwards in the air.</ovhl>
* The looping hits' hitboxes against airborne opponents have more fixed knockback (15 > 45).
* The aerial version no longer disables the button-mash rise for the rest of the airtime.
* **Cancel Frame:** 75 (unchanged)

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Dash Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 2.6).
* The grab box now starts further back (Z 4 > 1.6).

### Pivot Grab

* The ground-only and air-only grab boxes are now a single ground-and-air grab box, using the larger of the two (size 3.3).

### Back Throw

* <funny>Now takes twice as long to throw the opponent. Because it’s funny.</funny>
