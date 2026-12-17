import Lean

namespace Waypoint

-- Multiplying the energy difference by the total duration clears the
-- denominator. The identity itself does not require positive durations.
theorem adjacent_leg_gap (a b u v : Int) :
    (a + b) * (a * u ^ 2 + b * v ^ 2) - (a * u + b * v) ^ 2 =
      a * b * (u - v) ^ 2 := by
  grind

-- A zero duration can hide a different velocity; a signed duration can
-- reverse the gap even with strictly positive total duration.
example : (0 + 1) * (0 * 1 ^ 2 + 1 * 0 ^ 2) - (0 * 1 + 1 * 0) ^ 2 = (0 : Int) := by
  decide
example : ((-1 : Int) + 2) * ((-1) * 1 ^ 2 + 2 * 0 ^ 2) - ((-1) * 1 + 2 * 0) ^ 2 < 0 := by
  decide

#print axioms adjacent_leg_gap

end Waypoint
