# Ike

*Eruption actually makes the ground erupt? We decided mutually that Ike could make a little more use of that aspect of the move, rather than it being a big attack that you’ll never see used in a match ever. (Then WuBoy decided to make Quick Draw cracked more fun, too.)*

## Stats

* **Air Dash Tier:** Bad
* **Weight:** 107 > 105
* **Jump Squat:** 3 > 4 frames
* **Ground Friction:** 0.112 > 0.07
* **Initial Dash Speed:** 1.815 > 1.65
* **Run Speed:** 1.507 > 1.43
* **Run Acceleration (Base):** 0.02 > 0.01

## System

### Guard Cancel Attack

* Uses the animation of Jab 3.
* See [Guard Cancels](../system/system.md#guard-cancels-new) in System Changes.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 11-14         | 8      | 361   | 80  | 0   | 0   |

</datatable>

* **Cancel Frame:** 57

## Normals

### Jab

Jab 1:

* Jab 2 can be started from frame 10 (8 in vanilla), and Jab 1 can be repeated from frame 20 (16 in vanilla).

<datatable>

|         | Active Frames | Hitbox               | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:-------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 4-5           | Inner                | 2.5    | 361   | 35  | 0   | 15  |
| Vanilla | 4-5           | Outer (vs. fighters) | 2.5    | 180   | 25  | 0   | 12  |
| Vanilla | 4-5           | Outer (vs. others)   | 2.5    | 361   | 25  | 0   | 12  |
| WuBor   | 4-5           | All                  | 3      | 65    | 0   | 50  | 100 |

</datatable>

* **Cancel Frame:** 24 (unchanged)

Jab 2:

* Jab 3 can be started from frame 11 (8 in vanilla).

<datatable>

|         | Active Frames | Hitbox      | Damage | Angle | BKB | FKB | KBG |
|:------- |:------------- |:----------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 3-4           | Inner       | 2.5    | 361   | 35  | 0   | 25  |
| Vanilla | 3-4           | Outer       | 2.5    | 361   | 30  | 0   | 15  |
| WuBor   | 3-4           | Inner       | 3      | 65    | 0   | 50  | 100 |
| WuBor   | 3-4           | Outer       | 3      | 65    | 0   | 40  | 80  |
| WuBor   | 3-4           | Outer (top) | 3      | 80    | 0   | 25  | 80  |

</datatable>

* **Cancel Frame:** 28 (unchanged)

## Aerials

### Neutral Air

* **Cancel Frame:** 60 (unchanged)
* <nerf>**Landing Lag:** 8 > 10</nerf>

### Forward Air

* **Cancel Frame:** 52 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

### Back Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 11 > 13</nerf>

### Up Air

* **Cancel Frame:** 57 (unchanged)
* <nerf>**Landing Lag:** 9 > 11</nerf>

### Down Air

* **Cancel Frame:** 55 (unchanged)
* <nerf>**Landing Lag:** 14 > 16</nerf>

## Specials

### Neutral Special (Ground)

* <ovhl>Charging Eruption no longer creates multiple pillars. Instead, the longer you charge Eruption, the further out the flame pillar spawns.</ovhl>
* <ovhl>The flame pillar will never spawn off the stage, instead appearing near the ledge if it would go off normally.</ovhl>
* <ovhl>There is still a hitbox on Ike himself that confirms into the distant Eruption.</ovhl>
* <ovhl>In addition, the max charge time is reduced (210 frames > 120 frames of charging).</ovhl>
* <ovhl>(Oh, also, Kirby gets these changes as well.)</ovhl>
* The charge is split into 8 levels, one for every 15 frames of charging.
* Each level moves the pillar 12 units further away (from 22 units in front of Ike at level 1 up to 106 units at level 8) and adds 1.5 damage to it.
* If there is no ground in front of Ike at all, the pillar erupts on Ike instead, on the earlier timing.
* At charge level 6 or higher, the pillar triggers the critical hit zoom when it connects.
* Ike keeps more of his horizontal momentum when starting the move (speed multiplier 0.8 > 1, deceleration 0.02 > 0.01).

<datatable>

| Version                    | Active Frames | Hitbox           | Damage   | Angle | BKB | FKB | KBG |
|:-------------------------- |:------------- |:---------------- |:-------- |:----- |:--- |:--- |:--- |
| Uncharged                  | 11-13         | Pillar (on Ike)  | 8        | 80    | 60  | 0   | 70  |
| Charged                    | 11-13         | Ike              | 8        | 368   | 50  | 10  | 90  |
| Charged                    | 21-23         | Pillar (distant) | 9.5 - 20 | 80    | 60  | 0   | 70  |
| Charged (no ground ahead)  | 11-13         | Pillar (on Ike)  | 9.5 - 20 | 80    | 60  | 0   | 70  |

</datatable>

The hitbox on Ike pulls opponents towards the spot where the pillar will erupt.

* **Cancel Frame:** 60 > 45

### Neutral Special (Air)

* <ovhl>Doesn’t create any flame pillars, but it spikes.</ovhl>
* Charging still adds 1.5 damage per charge level.

<datatable>

| Active Frames | Damage | Angle | BKB | FKB | KBG |
|:------------- |:------ |:----- |:--- |:--- |:--- |
| 11-13         | 8 - 20 | 275   | 45  | 0   | 70  |

</datatable>

* **Cancel Frame:** 60 > 45

### Side Special

* <buff>Charge startup reduced (15 > 13).</buff>
* <ovhl>Adjusted to not travel as fast as before. Instead, Ike dashes for 6 frames longer than previously. (12 frames > 18 frames).</ovhl>
* The grounded dash’s base speed is lower (4.2 > 4), and charging adds less speed per frame for both the grounded and aerial dash (0.07 > 0.03).
* <ovhl>No longer automatically attacks when detecting an opponent.</ovhl>
* <ovhl>Jostle is disabled during the dash.</ovhl>
* <ovhl>Attack or Special triggers the attack.</ovhl>
* <ovhl>Pressing Shield skips to the ending animation early.</ovhl>
* <ovhl>In the air, the ending animation can now be cancelled, but still transitions into Special Fall if nothing is pressed, similarly to the attack.</ovhl>
* <ovhl>The attack’s hitbox has been extended so Ike can hit opponents slightly behind him. This sends the opponents behind Ike. (Isn’t that anime as heck?)</ovhl>
* <ovhl>Can only be used once in the air, even if he gets hit.</ovhl>
* The first frames of the attack animation are sped up, making the attack 6 frames shorter overall.
* <buff>The aerial attack now deals the same damage as the grounded one.</buff>

<datatable>

|         | Version        | Damage | Angle | BKB | FKB | KBG |
|:------- |:-------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | Ground         | 9      | 60    | 70  | 0   | 88  |
| Vanilla | Air            | 6      | 60    | 70  | 0   | 88  |
| WuBor   | Ground and Air | 9      | 60    | 70  | 0   | 88  |

</datatable>

* <buff>**Cancel Frame (Attack, Ground):** 35 > 29</buff>
* <buff>**Cancel Frame (Attack, Air):** 45 > 39</buff>
* <buff>**Cancel Frame (Ending, Ground):** 28 > 20</buff>
* <buff>**Cancel Frame (Ending, Air):** 18 (could not be cancelled in vanilla)</buff>

### Up Special

* <buff>Fixed an issue where the first frame of the sword toss does not have a hitbox.</buff>
* <buff>Ike now heals back 1.5x of the damage he took during the super armor portion of the attack, but only if the final landing hit connects with the opponent.</buff>
* <buff>The starting launcher hit now deals 4 frames of extra hitstun.</buff>
* <buff>The spinning portion at the top of the jump is slowed down slightly.</buff>
* The spin hits every 10 frames instead of every 7.
* Ike has more horizontal control while rising (1.5x air acceleration and no drift speed limit).
* <nerf>Grounded Aether’s startup animation no longer plays faster than normal as it does in vanilla, so the sword toss comes out roughly 3 frames later (15 > 18).</nerf>
* <nerf>Landing hitbox knockback nerfed slightly.</nerf>

<datatable>

|         | Active Frames         | Hitbox                       | Damage | Angle | BKB | FKB | KBG |
|:------- |:--------------------- |:---------------------------- |:------ |:----- |:--- |:--- |:--- |
| Vanilla | 30-40 (of the rise)   | Spin                         | 1      | 367   | 0   | 50  | 100 |
| Vanilla | During the descent    | Descent (airborne opponents) | 3      | 270   | 0   | 150 | 100 |
| Vanilla | 1-4 (after landing)   | Landing                      | 6      | 50    | 70  | 0   | 155 |
| WuBor   | 30-44 (of the rise)   | Spin                         | 1      | 367   | 0   | 50  | 100 |
| WuBor   | During the descent    | Descent (airborne opponents) | 3      | 274   | 0   | 150 | 100 |
| WuBor   | 1-4 (after landing)   | Landing                      | 6      | 50    | 55  | 0   | 160 |

</datatable>

* **Cancel Frame:** 37 (after landing, unchanged)

### Down Special

<ovhl>**Counter > Distant Counter**</ovhl>

* <ovhl>Instead of just a sword slash, Ike now fires a blade beam towards the attacker.</ovhl>
* <ovhl>Like Scintilla and Revenge, Ike also fires this attack even if the counter is not triggered, though if he does so he does not have intangibility and suffers significantly more endlag.</ovhl>
* <ovhl>The blade beam gets weaker during its travel time.</ovhl>
* <ovhl>This gives Ike a way to defensively counter-zone against projectiles - something he always struggled with. The Black Knight had those. They killed his father. Maybe? Possibly?</ovhl>
* If the counter is not triggered, Ike starts the attack on his own about 30 frames into the stance.
* The blade beam is fired on frame 5 of the attack and lasts for 40 frames.
* When the counter is triggered, Ike is intangible from the start of the attack until the blade beam is fired.
* The full-body intangibility early in the counter stance is removed.

<datatable>

| Version                | Active Frames | Damage | Angle | BKB | FKB | KBG |
|:---------------------- |:------------- |:------ |:----- |:--- |:--- |:--- |
| Counter not triggered  | 1-10          | 10     | 70    | 50  | 0   | 40  |
| Counter not triggered  | 11-40         | 6      | 70    | 50  | 0   | 40  |
| Counter triggered      | 1-10          | 16     | 70    | 50  | 0   | 40  |
| Counter triggered      | 11-40         | 12     | 70    | 50  | 0   | 40  |

</datatable>

Active frames are counted from when the blade beam is fired.

* **Cancel Frame (Counter triggered):** 45 > 30
* **Cancel Frame (Counter not triggered):** 50 (after Ike starts the attack)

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

### Up Taunt

* <funny>**U.Taunt:** Now deals damage along the sword’s travel path, spikes during the late portion of the animation, does not hit ledge.</funny>
  * <funny>Frame 20 - 21</funny>
  * <funny>Damage: 12.0</funny>
  * <funny>Angle: 361</funny>
  * <funny>Base Knockback: 40</funny>
  * <funny>Knockback Growth: 40</funny>
  * <funny>Fixed Knockback : 5</funny>
  * <funny>Air Only</funny>
    * <funny>Frame 22 - 23</funny>
    * <funny>Angle: 24</funny>
    * <funny>Air Only</funny>
      * <funny>Frame 24 - 25</funny>
      * <funny>Damage: 16.0</funny>
      * <funny>Angle: 278</funny>
      * <funny>Base Knockback: 20</funny>
      * <funny>Knockback Growth: 80</funny>
* <nerf>FAF: 50 > 80</nerf>

### Down Taunt

* <funny>**D.Taunt:** Now deals damage along the sword’s travel path, spikes during the late portion of the animation, can hit ledge.</funny>
  * <funny>Frame 11 - 18</funny>
  * <funny>Damage: 4/6/10</funny>
  * <funny>Hitbox information omitted due to complexity.</funny>
* <nerf>FAF: 50 > 86</nerf>
