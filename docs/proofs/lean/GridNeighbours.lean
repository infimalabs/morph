import Init.Omega

namespace GridNeighbours

-- Nonnegative offsets from the same origin, in a common integer unit.
def within (x y radius : Nat) : Prop := x ≤ y + radius ∧ y ≤ x + radius

theorem adjacent {x y a b e f gap width : Nat} (positive : 0 < width)
    (left : within a x e) (right : within b y f) (sep : within x y gap)
    (budget : gap + e + f ≤ width) : within (a / width) (b / width) 1 := by
  have step {p q : Nat} (h : p ≤ q + width) : p / width ≤ q / width + 1 := by
    rw [← Nat.add_div_right q positive]
    exact Nat.div_le_div_right h
  unfold within at *
  constructor <;> apply step <;> omega

-- The upper endpoint can land exactly one cell away.
example : within (4 / 4) (8 / 4) 1 := by unfold within; decide

-- Either error alone fits the budget, but together they skip a cell.
example : within 3 4 1 ∧ within 8 7 1 ∧ within 4 7 3 ∧ 3 + 1 ≤ 4 ∧
    ¬ within (3 / 4) (8 / 4) 1 := by unfold within; decide

#print axioms adjacent

end GridNeighbours
