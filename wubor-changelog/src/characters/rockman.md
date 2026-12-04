# Mega Man [New]

*SUPER FIGHTING ROBOT*

*(due to the sheer number of changes I will simply let you mess around and find out).*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 102 > 97
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.094 > 0.08
* **Initial Dash Speed:** 1.958 > 1.8
* **Run Speed:** 1.602 > 1.5
* **Run Acceleration (Base):** 0.044 > 0.04
* **Run Acceleration (Additional):** 0.10978 > 0.0998
* **Air Friction:** 0.05 > 0.024

## System

### General

* <ovhl>Mega Man has a new jab, forward tilt, neutral air, and forward smash taken from Marvel vs Capcom as well as Mega Man Soccer.</ovhl>
* The Mega Buster shots that used to be his Jab, Forward Tilt and Neutral Air are now his Neutral Special.
* Metal Blade is now his Side Special, replacing Crash Bomber.

### Guard Cancel Attack

* Uses the animation of down-angled Forward Smash.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-13         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 56

## Normals

### Jab

* <ovhl>No longer fires the Mega Buster. Now a three-hit combo: a punch followed by two kicks.</ovhl>
* <ovhl>Jab 3 can be jump-canceled on hit.</ovhl>

Jab 1:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 6-9           | Inner  | 2      | 90    | 30  | 0   | 15  |
| 6-9           | Outer  | 2      | 100   | 30  | 0   | 15  |

</datatable>

* **Cancel Frame:** 28

Jab 2:

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 7-9           | Inner  | 3      | 80    | 30  | 0   | 15  |
| 7-9           | Outer  | 3      | 100   | 30  | 0   | 15  |

</datatable>

* **Cancel Frame:** 36

Jab 3:

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 10-12         | 5      | 74    | 70  | 0   | 70  |

</datatable>

* **Cancel Frame:** 35

### Forward Tilt

* <ovhl>No longer fires the Mega Buster while walking. Now a heavy punch that sends grounded opponents downwards and airborne opponents up and away.</ovhl>
* Deals 6 extra shield damage.

<datatable>

| Active Frames | Hitbox             | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------------------ |:------ |:----- |:--- |:--- |:--- |
| 17-18         | Grounded opponents | 14     | 295   | 55  | 0   | 70  |
| 17-18         | Airborne opponents | 14     | 55    | 55  | 0   | 70  |

</datatable>

* **Cancel Frame:** 48

## Smash Attacks

### Forward Smash

* <ovhl>No longer fires a Charge Shot (see Charge Shot under Specials). Now a kick.</ovhl>
* <ovhl>Forward Smash has angled variants.</ovhl>

<datatable>

| Version     | Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:----------- |:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| Forward     | 16-18         | Early  | 10     | 361   | 75  | 0   | 60  |
| Forward     | 19-24         | Late   | 7      | 361   | 75  | 0   | 60  |
| Angled up   | 15-18         | All    | 12     | 75    | 90  | 0   | 60  |
| Angled down | 16-18         | Early  | 9      | 361   | 75  | 0   | 40  |
| Angled down | 19-24         | Late   | 6      | 361   | 75  | 0   | 40  |

</datatable>

* **Cancel Frame:** 54 (Forward and Angled up), 48 (Angled down)

## Aerials

### Neutral Air

* <ovhl>No longer fires the Mega Buster. Now a kick.</ovhl>

<datatable>

| Active Frames | Hitbox | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:------ |:----- |:--- |:--- |:--- |
| 7-8           | Early  | 7      | 62    | 30  | 0   | 80  |
| 9-14          | Late   | 4.5    | 62    | 30  | 0   | 80  |

</datatable>

* **Cancel Frame:** 41
* **Landing Lag:** 9

### Forward Air

* <ovhl>Slight nerf to startup.</ovhl>
* The hitboxes are unchanged, but come out 2 frames later (first active frame 9 > 11).
* **Cancel Frame:** 41 > 43
* **Landing Lag:** 11 > 12
* **Autocancel Frame:** 39 > 41

### Back Air

* <ovhl>Slight nerf to startup.</ovhl>
* The hitboxes are unchanged, but come out 2 frames later (first active frame 4 > 6).
* **Cancel Frame:** 45 > 47
* **Landing Lag:** 20 > 22
* **Autocancel Frame:** 40 > 42

### Up Air

* <ovhl>Air Shooter (Up Air) has been reworked.</ovhl>
* The tornado now carries opponents along with weak hits every 3 frames, then launches them with a final hit.
* The tornado rises faster (initial speed 0.1 > 0.3, acceleration 0.07 > 0.1) but does not last as long (51 > 40 frames).

Tornado (frames counted from when it appears, on frame 11 of Up Air):

<datatable>

|         | Active Frames | Hitbox    | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:--------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 1-7           | Multi-hit | 3      | 92    | 0   | 70  | 100 |
| Vanilla | 8-21          | Multi-hit | 2      | 92    | 0   | 70  | 100 |
| Vanilla | 22-44         | Multi-hit | 1      | 92    | 0   | 80  | 100 |
| Vanilla | 45-51         | Final     | 2      | 92    | 5   | 0   | 260 |
| WuBor   | 1-29          | Multi-hit | 0.75   | 367   | 0   | 70  | 100 |
| WuBor   | 30-40         | Final     | 4      | 92    | 90  | 0   | 50  |

</datatable>

* **Cancel Frame:** 54 (unchanged)
* **Landing Lag:** 20 > 22

### Down Air

* **Landing Lag:** 14 > 16

## Specials

### Neutral Special

<ovhl>**Metal Blade > Mega Buster**</ovhl>

* <ovhl>**Mega Buster** is moved to **Neutral Special** and gains the ability to hold the Special button to charge a Charge Shot.</ovhl>
* Works like the old Jab, Forward Tilt and Neutral Air: Mega Man can shoot while standing, walking and jumping, and pressing Special again fires up to three shots.
* The shots travel slower (speed 2.5 > 1.77) but last longer (24 > 36 frames). Their hitboxes are unchanged.

### Charge Shot

* Performed by holding the Special button and releasing it once Mega Man's buster starts glowing, which takes 50 frames. Releasing the button earlier cancels the charge.
* The charge keeps building during almost any other action, but not during Down Special or while Leaf Shield is active.
* Reaches full charge after holding for 160 frames. Any Charge Shot released before that is a partial charge.
* If Mega Man is unable to fire within 6 frames of releasing the button, the charge is lost.

<datatable>

| Version        | Damage | Angle | BKB | FKB | KBG |
|:-------------- |:------ |:----- |:--- |:--- |:--- |
| Partial charge | 9      | 361   | 50  | 0   | 85  |
| Full charge    | 15     | 361   | 40  | 0   | 90  |

</datatable>

* The shot is fired on frame 12.
* A partial charge shot travels at speed 1.77 for 36 frames. A full charge shot is much larger and travels at speed 3 for 24 frames.
* **Cancel Frame:** 49

### Side Special

<ovhl>**Crash Bomber > Metal Blade**</ovhl>

* Metal Blade is moved to Side Special. Crash Bomber is no longer available.

### Up Special

* <ovhl>Rush stays out for longer.</ovhl>
* Rush now stays on the field for 360 frames (120 > 360).
* Rush falls faster (fall acceleration 0.05 > 0.07, maximum fall speed 0.7 > 1).

### Down Special

* <ovhl>Leaf Shield no longer fires automatically after a set time.</ovhl>
* <ovhl>Its leaves also disappear when they are used like in Smash 4.</ovhl>
* <ovhl>Air Dodging is not possible, but Air Dashing is.</ovhl>
* Slower startup: the leaves appear on frame 9 > 16.
* The shield is thrown by pressing the Special button. If the button is still held when the startup ends, it is thrown immediately.
* If the shield is not thrown within 120 frames of the startup ending, the leaves disappear.

## Grabs and Throws

*The changes to Grab, Dash Grab and Pivot Grab below are a universal system change. See [Grabs](../system/system.md#grabs) in System Changes.*

### Dash Grab

* The grab box now starts further back (Z 4.5 > 1.9).
* Grab and Pivot Grab are unchanged: Mega Man's grab boxes could already grab both grounded and airborne opponents.
