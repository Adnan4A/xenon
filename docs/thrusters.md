# Thrusters

Arm from Car Care, then use an Xbox controller.

| Button | Action |
| --- | --- |
| Hold RB | Fire thrusters |
| RT / LT / left stick | Drive, brake or descend, steer or yaw |
| LB + D-pad left | Switch Thrust / Rocket mode |
| LB + D-pad right | Switch Air / Boost style (Boost adds flames, same physics) |

Keyboard fallbacks: E fires, G switches mode, H switches style.

* **Thrust:** rear jets launch forward while fan suction holds the car down. LT closes the jets and keeps suction.
* **Rocket:** downward jets lift and climb. LT descends gently, RT pushes forward, left stick yaws in the air.
* **Tank:** about 5 seconds of full flow, weaker near empty, about 30 seconds to refill.
* **Weight:** bigger vehicles accelerate less (estimated from size). Large trucks cannot hover.

This replaces the thruster description in the README. The older thruster code in `game.rs`
is no longer called and can be removed.
