import Lean

namespace ScaledMinor

abbrev Matrix := Nat → Nat → Rat

private def alternating (f : Nat → Rat) : List Nat → Rat
  | [] => 0
  | j :: js => f j - alternating f js

-- Expand along row n of rows n,...,0. Reversing both index orders
-- in the square case leaves the determinant sign unchanged.
private def expand (A : Matrix) : Nat → List Nat → Rat
  | 0, _ => 1
  | n + 1, cols => alternating (fun j => A n j * expand A n (cols.erase j)) cols

def det (n : Nat) (A : Matrix) : Rat := expand A n (List.range n).reverse

def perturb (A : Matrix) (M : Int) (B : Nat → Nat → Int) : Matrix :=
  fun i j => A i j + ↑(M * B i j)

/-- The witnesses are the first integer and the quotient of the difference. -/
def Agree (M : Int) (x y : Rat) : Prop :=
  ∃ a k : Int, x = ↑a ∧ y = ↑(a + M * k)

variable {M : Int} {x y u v : Rat}

private theorem Agree.mul (h : Agree M x y) (g : Agree M u v) : Agree M (x*u) (y*v) := by
  obtain ⟨a, k, rfl, rfl⟩ := h
  obtain ⟨b, l, rfl, rfl⟩ := g
  refine ⟨a*b, a*l + k*(b + M*l), (Rat.intCast_mul ..).symm, ?_⟩
  rw [← Rat.intCast_mul, Rat.intCast_inj]
  grind

private theorem Agree.sub (h : Agree M x y) (g : Agree M u v) : Agree M (x-u) (y-v) := by
  obtain ⟨a, k, rfl, rfl⟩ := h
  obtain ⟨b, l, rfl, rfl⟩ := g
  refine ⟨a-b, k-l, (Rat.intCast_sub ..).symm, ?_⟩
  rw [← Rat.intCast_sub, Rat.intCast_inj]
  grind

private theorem sum_agrees (f g : Nat → Rat) (cols : List Nat) (c : Rat)
    (h : ∀ j ∈ cols, Agree M (c * f j) (c * g j)) :
    Agree M (c * alternating f cols) (c * alternating g cols) := by
  induction cols with
  | nil => exact ⟨0, 0, by simp [alternating], by simp [alternating]⟩
  | cons j js ih =>
    have step := (h j (by simp)).sub (ih fun k hk => h k (by simp [hk]))
    simpa only [alternating, Rat.sub_eq_add_neg, Rat.mul_add, Rat.mul_neg] using step

private theorem split_scale (w t a b : Rat) :
    (w*t)*(a*b) = (w*a)*(t*b) := by
  rw [Rat.mul_assoc, ← Rat.mul_assoc t, Rat.mul_comm t a, Rat.mul_assoc a, Rat.mul_assoc w]

/-- One common denominator per marked row, not one per column. -/
def Clears (d : Int) (rows : List Nat) (A : Matrix) (n : Nat) (cols : List Nat) : Prop :=
  ∀ i < n, ∀ j ∈ cols, ∃ a : Int, ↑(if i ∈ rows then d else (1 : Int)) * A i j = (a : Rat)

private theorem expand_agrees (A : Matrix) (B : Nat → Nat → Int) (d M : Int)
    (n s : Nat) (cols rows : List Nat) (budget : rows.length ≤ s)
    (clears : Clears d rows A n cols) :
    Agree M ((d : Rat)^s * expand A n cols) ((d : Rat)^s * expand (perturb A M B) n cols) := by
  induction n generalizing cols rows s with
  | zero => exact ⟨d^s, 0, by simp [expand], by simp [expand]⟩
  | succ n ih =>
    let w : Int := if n ∈ rows then d else 1
    let t := if n ∈ rows then s-1 else s
    have left : (rows.erase n).length ≤ t := by
      by_cases h : n ∈ rows
      · simp only [t, if_pos h, List.length_erase_of_mem h]; omega
      · simpa [t, h, List.erase_of_not_mem h] using budget
    have scale : (d : Rat)^s = (w : Rat) * (d : Rat)^t := by
      by_cases h : n ∈ rows
      · have pos : 0 < rows.length := List.length_pos_of_mem h
        have eq : s = t+1 := by simp only [t, if_pos h]; omega
        conv => lhs; rw [eq, Rat.pow_succ, Rat.mul_comm]
        simp [w, h]
      · simp [w, t, h]
    rw [expand, expand, scale]
    apply sum_agrees
    intro j hj
    obtain ⟨a, ha⟩ := clears n (by omega) j hj
    have entry : Agree M ((w : Rat) * A n j) ((w : Rat) * perturb A M B n j) := by
      refine ⟨a, w * B n j, ha, ?_⟩
      rw [perturb, Rat.mul_add, show (w : Rat) * A n j = ↑a from ha,
        ← Rat.intCast_mul, ← Rat.intCast_add, Rat.intCast_inj]
      grind
    have rest : Clears d (rows.erase n) A n (cols.erase j) := by
      intro i hi k hk
      simpa only [List.mem_erase_of_ne (Nat.ne_of_lt hi)] using
        clears i (by omega) k (List.mem_of_mem_erase hk)
    rw [split_scale, split_scale (w : Rat) ((d : Rat)^t)]
    exact entry.mul (ih t _ _ left rest)

theorem scaled_minor (A : Matrix) (B : Nat → Nat → Int) (d M : Int)
    (n s : Nat) (rows : List Nat) (budget : rows.length ≤ s)
    (clears : Clears d rows A n (List.range n).reverse) :
    Agree M ((d : Rat)^s * det n A) ((d : Rat)^s * det n (perturb A M B)) :=
  expand_agrees A B d M n s _ rows budget clears

theorem survives (h : Agree M x y) (nz : x ≠ 0) (lo : -(M : Rat) < x)
    (hi : x < (M : Rat)) : y ≠ 0 := by
  obtain ⟨a, k, rfl, rfl⟩ := h
  rw [← Rat.intCast_neg, Rat.intCast_lt_intCast] at lo
  rw [Rat.intCast_lt_intCast] at hi
  rw [Ne, Rat.intCast_eq_zero_iff] at nz ⊢
  intro cancel
  by_cases pos : 0 < a
  · have := Int.le_of_dvd pos (show M ∣ a from ⟨-k, by rw [Int.mul_neg]; omega⟩)
    omega
  · have := Int.le_of_dvd (show 0 < -a by omega) (show M ∣ -a from ⟨k, by omega⟩)
    omega

-- At the excluded endpoint even a one-by-one integer determinant can vanish.
theorem cancellation (m : Int) : det 1 (fun _ _ => ↑m) = (m : Rat) ∧
    det 1 (perturb (fun _ _ => ↑m) m (fun _ _ => -1)) = 0 := by
  simp [det, show List.range 1 = [0] by rfl, expand, alternating, perturb,
    Rat.sub_eq_add_neg, Rat.add_neg_cancel, Rat.add_zero, show -(0 : Rat) = 0 by rfl]

#print axioms scaled_minor
#print axioms survives
#print axioms cancellation

end ScaledMinor
