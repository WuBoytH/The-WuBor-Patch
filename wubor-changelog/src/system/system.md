# System Changes

## Main Menu

Pulls the faster Main Menu loading code from HDR.

## Character Select

Your previously selected character now stays when returning to the CSS. From HDR.

Reorganizes the character select screen to be based on series.

## Training Mode

Pulls the training mode music fix from HDR.

## Input Buffer

Hold Buffer is now limited to up to 24 frames.

Spotdodges and Rolls now must have both the Shield button pressed and the stick in the proper position to be considered held for Hold Buffer.

Lowered Tap Buffer from 9 frames to 6.

Inputs now persist on their current buffer state until the end of hitlag. This used to be exclusive to command inputs.

## C-Stick

Removes C-Stick drift.

Horizontal Jump Momentum no longer is affected by the C-Stick.

C-Stick lockout is removed.

C-Stick Aerials should no longer use the left stick position.

## Command Inputs

Dragon Punch and its adjacent inputs can now be performed backwards to immediately turn yourself around. The affected inputs will be listed in each fighter’s section.

Most command inputs now reset when an input is detected that is way off from the intended motion.

* For example, if the user performs a Quarter Circle Forward with 2386, the input will reset when Up is detected. In vanilla, that would be a valid input.

Leniency has been added to Quarter Circle motions:

* In vanilla, performing 26A (skipping 3 / Down Forward) will not complete a Quarter Circle Forward. Now it will.

## Rage

Removed

## 1v1 Damage Multiplier

Removed

## Attack Canceling

Removed

## Stale Moves

Removed

## Respawning

Your character now starts lying down, then they get up as the platform stops moving. This was actually how Smash 64 worked, but has since been removed.

You can also now Taunt while on the platform.

* Due to… surprising complexity, Sora’s Up Taunt will not produce any effects.
* Additional Taunt actions like held Taunts or pressing a button during Taunt won’t work as well.

## Falling

When falling, if you no longer have any jumps you’ll always use your double jump fall animation.

## Spotdodge

All spot dodges now have a base FAF of 27, and shared intangibility duration of frames 3 to 18 (with the exception of Bayonetta and Mythra). By popular demand, spot dodge’s attack cancel property has been fully removed. They all stale at the same pace as well, giving them a fully staled FAF of roughly 32. As an added feature, on the last frame of invulnerability, spot dodges can cancel into a fully stale roll with frame 1 invulnerability as a last resort defensive option.

## Ledge Slipoffs

The following actions now (properly) slide off ledges and platforms:

Initial Dash/Back Dash (for Ryu/Ken/Terry/Kazuya)

Run Brake

Landing/Light Landing/Special Fall Landing/Airdodge Landing

Taunt

## Platform Dropping

Shield Drop has been reintroduced, performed by tilting the control stick down and not triggering a spotdodge.

## Crouching

It is now possible to Crouch during the following states:

Dash

Run

Run Brake

Crouching out of Dash is specifically only possible when Attacking with moves other than Dash Attack, F Smash, and Up Smash are possible (11 frames after Dash starts).

It is now possible to dash backwards directly out of crouching.

In addition, Crouch Canceling no longer exists.

## Grounded Movement

Grounded Dash and Run speeds have all been slowed down by roughly 1/20 of their original value, reducing the impact of a global change made from Smash 4 to Ultimate increasing every character’s dash and run speeds by 1.1x. Read the full list of updated movement speeds [here](https://docs.google.com/spreadsheets/d/1lU76M6OZwvq9Qc9O2BGZrLjTQG3afqXien3I2u-f1F8/edit#gid=0) (the G column).

In addition, character traction was reduced across the board. Full changelog can be found [here](https://docs.google.com/spreadsheets/d/1JGVpWbQVECe-wuSgRjasI4r0rWtlNkqQLPdS6j8n8NM/edit#gid=0) (the F column).

## Dashing

The instant dashback window was reduced from 1 - 6 to 1 - 5.

Fox Trot, Back Dash, and Attack can be performed as early as frame 12.

Dash speed now uses your full dash speed when dashing back and forth instead of cutting it based on your current speed.

Dash smoke and sound effects now play on frame 1.

Turn Dash is removed. All instances of Turn Dash are now replaced by a regular Dash.

When attempting to perform a Turn Dash, you will now enter Turn for a frame before beginning your dash backwards. This matches behavior in previous Smash games, and enables pivoting.

* Ryu, Ken, Terry, and Kazuya will enter Back Walk for a frame before entering Back Dash, matching the above behavior.

## Dash Cancels

Certain characters are able to cancel a move into a dash. Dash cancels are locked into forwards dash unless otherwise specified. Dash canceling is completely inactionable until your character transitions into running.

## Jump Squat

Jump-Squat is now universally 4 frames (except Kazuya, who is unchanged).

In addition, in Vanilla (and previous Smash games), holding Up on the Control Stick, then Jumping, then releasing Jump, then pressing Attack will always perform Up Smash, even if you haven’t flicked the stick upwards. Up Smash now always requires an upwards stick flick to perform, making accidental Jump Cancel Up Smashes happen less.

## Jumping

Full Hops no longer have accelerated rising momentum, matching the momentum from previous games.

## Footstool

Removed.

## Fast Fall

The C-Stick is no longer capable of performing fast falls.

* While the C-Stick is active, you are no longer able to perform a fast fall with the left stick.

Fast Fall now gets canceled when using specials.

## Hyper Hops and Super Jumps

Flicking the stick down and jumping on the ground will perform a special jump.

Short Hops turn into **Hyper Hops**, which grants significantly more horizontal travel speed and distance.

Full Hops turn into **Super Jumps**, which grants more height at the cost of some horizontal speed.

The distance gained from a Hyper Hop or Super Jump is different per character - characters with high airspeed will gain less from Hyper Hops, while characters with low Gravity will gain more from Super Jumps.

## Shielding

You can now shield at any point during your dash. Ryu/Ken/Terry/Kazuya back-dash included.

Shield has been completely reworked:

* The Shield graphic now appears on frame 1 instead of after.
* Parry window reduced from 5 to 3 frames.
* Parrying is now input by pressing Shield, not by releasing it.
  * Parrying can only be buffered for 5 frames, otherwise Parry won’t happen at all.
* Shield pushback while parrying is now always 0.
* Shield Release reduced from 11 to 5 frames.
* It is impossible to Shield for 11 frames after beginning Shield Release (for 6 frames after you’re actionable).
* You can no longer directly perform actions out of shield. Performing any action while holding Shield will instead force a Shield Release first, and then buffer the action.
  * Spotdodges, Rolls, Grab, and Turn Grab can still be directly performed from Shield.
* Using the C-Stick will release shield and perform whatever the C-Stick is bound to.
* Performing angled Tilts or Smash Attacks will require moving the left stick up or down after inputting the C-Stick horizontally.
* Shield no longer gets smaller when it loses health. A smaller, inner circle will shrink instead, showing how much health you have left.
  * Yoshi’s shield still turns black, though it doesn’t turn completely black like before.
* Shield no longer breaks when simply held for too long, an attack must hit a shield to break it.
* Shield Health adjusted (50 > 72).
* Minimum Shield Frames before being allowed to drop shield increased (3 > 8).
* Damage > Shield Health multiplier removed (1.19 > 1).
* Removed Smash Attack, Aerial Attack, and Indirect Attack Shield Stun multipliers.
* Minimum blockstun increased (3 > 6).
* Shield health no longer regenerates naturally.
* When shield health is fully depleted, fighters now get Guard Crushed, entering the Burnout state and getting pushed away from the attacker.
* Shield can no longer be tilted.
* Shield locking no longer exists.
* Shield SDI no longer exists.
* Shield now has a hurtbox that is around 80% of the size of the shield box, making shield more susceptible to grabs.

Shield pushback is now adjusted:

* Old Formula: Shield Sun \* 0.09
* New Formula: Move Damage \* 0.05 + 0.5.
  * Move damage does not take into account shield damage modifiers. Ex. Marth Shield Breaker pushback only takes into account 8 - 22 damage, rather than 17 - 72.
* Maximum shield pushback speed increased (1.3 > 2.5).
* Shield pushback is now additive if your current shield pushback matches the direction of your incoming pushback. Otherwise it gets overwritten.
  * If you are blocking a true blockstring, the shield pushback gets multiplied by 0.4x.
* You can now be pushed off of ledges via shield pushback. This puts you into the edge slip state.

You can now drop through platforms during Shield Release.

## Guard Cancels [NEW]

While in Shield Stun, you can perform Guard Cancels.

* While holding Shield, pressing Special any time during shield stun performs a Guard Cancel. The direction held will change the type of Guard Cancel performed. All Guard Cancels cost shield health to perform.
  * Neutral: Guard Cancel Attack. Performs a quick attack to get the opponent off of you. Drains 20% shield health. The animations used for each character's Guard Cancel Attack are listed [here](https://docs.google.com/spreadsheets/d/1E0z5pAkLtwfIN13HhUNRyWtcm5PZuoCl0Gvz6Oa7IhA/edit?usp=sharing).
  * Side: Guard Cancel Roll. This roll is completely intangible until 6 frames before its FAF. Drains 40% shield health.
  * Down: Guard Cancel Platform Drop. This is only accessible on platforms. This will perform an inactionable platform drop with 20 frames of intangibility. Drains 40% shield health.
  * Taunt: Guard Cancel Taunt. Immediately drains 100% of your shield health and puts you into Burnout. But hey, it’s pretty funny.

All of these Guard Cancel actions will drain your Shield Health to 0 if you have less than what the guard cancel costs, with the exception of Guard Cancel Taunt.

## Burnout [New]

While in Burnout, your fighter will flash red and the following terrible, horrible, no-good, very bad things happen to you:

\- You can no longer use Directional Influence.

\- You can no longer Tech.

\- You can no longer Parry .

\- You take 4 extra frames of hitstun and shield stun.

\- You can no longer perform Guard Cancel actions (except for Guard Cancel Taunt).

\- If your shield health is depleted while in the Burnout state, your fighter performs the vanilla Smash Ultimate shield break.

Shield health will naturally regenerate while in Burnout. However, regeneration will pause if the fighter is currently in hitstun.

\- Being grabbed and thrown is not considered in hitstun until the grabbed fighter is released.

Once shield health is fully recovered, fighters exit the Burnout state.

In addition, Pokemon Trainer and Pyra & Mythra are unable to swap while in the Burnout state.

## Shield Break

While in Shield Break, fighters are still considered in Burnout, but their shield health is restored to 100%. Burnout will end once the fighter leaves the Shield Break animation and is no longer in hitstun.

## Parry

Parry is now actionable immediately after hitstop.

Parry now requires a new Shield press when performed consecutively.

Parry now gives 8 frames of intangibility in your next action.

Parry no longer gives an additional 3 frames of advantage to the defender.

Parry now regenerates 20% of your shield health.

Parry is now only intangible for the first 2 frames of the animation (not including hitlag).

If Parry is canceled into an action before the intangibility runs out, that action is granted 6 frames of intangibility.

## Dodges

Removes Dodge Staling.

Dodge framedata has been universalized:

<datatable>

| Dodge Type | Intangibility Start | Intangibility End | FAF |
|:--- |:--- |:--- |:--- |
| Spot Dodge | 3 | 19 | 27 |
| Roll | 4 | 16 | 32 |
| Air Dodge | 3 | 28 | 45 |

</datatable>

Bayonetta and Mythra no longer have Bat Within and Foresight attached to dodges.

Air Dodges no longer refresh upon getting hit - only upon touching the ground.

Air Dodge landing lag was increased (10 > 15).

## Air Dash [New]

Directional Air Dodging is now Air Dashing. They have no intangibility, and are fully actionable on frame 14. Vertical Air Dash distance is significantly less than horizontal Air Dash distance.

Landing during an Air Dash incurs 10 frames of landing lag.

Air Dashes are grouped into “tiers”, with each tier affecting Air Dash distance, with one exception. The tiers are as follows:

<datatable>

| **Bad** | **Good** | **Great** |
|:--- |:--- |:--- |
| Samus <br> Dark Samus <br> Marth <br> Young Link <br> Roy <br> Mr. Game & Watch <br> Wario <br> Ivysaur <br> Snake <br> Ike <br> Diddy Kong <br> Lucas <br> Sonic <br> Olimar <br> King Dedede <br> R.O.B. <br> Wolf <br> Mega Man <br> Little Mac <br> Pac-Man <br> Ken <br> Corrin <br> Simon <br> Richter <br> King K. Rool <br> Isabelle <br> Incineroar <br> Piranha Plant <br> Hero <br> Byleth <br> Steve <br> Pyra <br> Kazuya <br> Sora | Donkey Kong <br> Kirby <br> Captain Falcon <br> Daisy <br> Sheik <br> Dr. Mario <br> Pichu <br> Falco <br> Mewtwo <br> Chrom <br> Meta Knight <br> Pit <br> Lucario <br> Toon Link <br> Mii Swordfighter <br> Robin <br> Duck Hunt <br> Bayonetta <br> Banjo & Kazooie <br> Min Min | Ridley |

</datatable>

If a character isn’t listed here, they have an **Average** Air Dash.

## Grabs

Grabboxes can now hit if the opponent is behind you.

The grab lockout timer no longer exists. You can now get as many grabs in a row as you want, provided you can actually grab them.

In addition, all Command Grabs (anything that isn’t the basic standing, dashing, and turning grabs) are now untechable.

Grabs now retain some of your momentum upon use.

All grabs now use the larger of their previously ground-only or air-only grab boxes as their only ground-and-air grab box.

All characters’s Dash Grabs, aside from those with tether grabs, now extend one unit behind the character’s center.

## Throws

All throws now force the opponent into tumble.

## Weight

All fighters have received a blanket weight reduction, and have been grouped into weight tiers. This should make it so that, on average, fighters take more knockback at high percent values across the board, resulting in the majority of KO options being slightly more potent.

[WuBor Patch v0.17.0 Weight Update](https://docs.google.com/spreadsheets/d/1WlhDy163mMDpr_Oi64xotZB4gRJ0Vj-SsX3r-B28Uz0/edit?usp=sharing)

## Jostling

The mechanic of pushing other fighters away from you by being within each others’ hurtbox has been reverted to Smash 4.

## Knockback

Maximum DI angle increased (12.0321 > 13).

LSI Removed.

Knockback smoke now starts mostly transparent and becomes less transparent the faster you get launched.

Upwards knockback no longer uses universalized knockback gravity and fall speed, instead using the fighter’s current gravity and fall speed.

When getting launched at 6.0 speed or more, fighters now enter the spinning knockback animation.

Characters now use their own fall speed and gravity stat during all knockback. These values are clamped so they will never be outside of these ranges:

* Fall speed: 1.5 to 1.8
* Gravity: 0.125 to 0.15

Wallsplats now reduce knockback speed and hitstun by 0.7x instead of 0.8x.

Wallsplat hitstop now scales from 10 frames to 30 frames.

The killing zoom effect now behaves closer to attacks during throws.

The killing zoom now triggers in Training Mode.

## Hitstun

Removed Hitstun Canceling.

Electric Hitstop now only applies to the player getting hit.

Spikes no longer use a higher “spike blast zone”.

## Smash Directional Influence

Completely removed in favor of Auto Smash Directional Influence.

## Auto Smash Directional Influence

ASDI now works on non-electric property attacks.

ASDI Base Distance increased (1.3 > 3.0).

## Teching

The tech window has been increased to 20 frames, instead of 12.

It is no longer possible to hold Shield to tech.

Normal knockback can no longer be considered Untechable.

* Certain moves still disable the ability to tech, such as Ike’s Aether, or Byleth’s Sword of the Creator.

## Ledges

Removed the ledge grab limit.

* Only applies to normal ledge grabs, tether ledge grabs are still limited to 3 per airtime.
* Intangibility still only occurs with the first ledge grab.

Ledge Intangibility is now a constant 30 frames (after becoming actionable on the ledge).

Ledge Regrab frame timer reduced (48 > 30).

All ledge actions can be performed faster upon grabbing ledge (20 > 12).

Ledge action intangibility no longer scales based on how many times ledge has been grabbed.

Ledge Jump startup increased (13 > 18).

It is now possible to perform a Ledge Short-Hop.

Every character had their ledge grab boxes reduced in size.

Tethers now snap to the ledge on the frame (or two) before they have a hitbox. This means that the earliest a tether can grab ledge is usually around frame 7 or 8.

Tethers now take twice as long to pull back to ledge.

Dropping from ledge no longer clears your intangibility, like in Melee. Ledge Intangibility goes away when you are no longer in the falling or double jump states.

Ledge Trumping now applies to the last player to grab the ledge instead of the first.

Actions are no longer bufferable while being Ledge Trumped.

Ledge Trump now pushes every character a fixed distance away from the ledge.

You can no longer drift during a Ledge Trump until you become actionable.

Fighters will now always be Ledge Trumped if another fighter is already grabbing the ledge.

<funny>It is now possible to Ledge Trump yourself by pressing Up Taunt. Why? I don’t know, it’s kind of funny.</funny>

## Jab

All characters’ jabs were reworked to be similar to previous Smash titles, with some exceptions.

It is no longer possible to use Tilt, Smash, and Grab inputs to continue a jab combo, including starting a rapid jab.

All jabs can now transition into tilts if your character is capable of transitioning into the next step in the jab combo. Tilts cannot be performed backwards this way.

* While Kazuya has this change, he can only cancel into Up, Forward, Back, and Down Tilt.
* While Min Min has this change, she cannot cancel into Side + B, only Side + A.

## Aerials

Jump + Attack at the same time still forces an aerial, but holding Jump will cause a Full Hop to happen, instead of always forcing a Short Hop.

All aerials’ landing lag has been slightly raised across the board.

Increased the aerial shieldstun multiplier (0.33 > 0.75).

## Pummels

Various characters had their pummels reworked to be similar to previous Smash titles.

The rest of the roster will receive this change at some point in the future.

## Misc Changes

Removed the flashing effect that occurs when a store-able special move is fully charged. Most characters have a unique effect for this anyway.
