import Init.Omega

namespace Credit

def denominator : Nat := 2 ^ 64

private theorem denominator_pos : 0 < denominator := by decide

/-- The word, offer and represented share are admitted before the grant. -/
def GrantStep : Prop :=
  ∀ (b n p : Nat), b < denominator → n < denominator → p ≤ denominator →
    let s := b + n * p
    let g := s / denominator
    let next := s % denominator
    g ≤ n ∧ next < denominator ∧ s = denominator * g + next

theorem grant_step : GrantStep := by
  intro b n p hb _ hp
  have scaled := Nat.mul_le_mul_left n hp
  have bound : b + n * p < (n + 1) * denominator := by
    rw [Nat.add_mul, Nat.one_mul]
    omega
  exact ⟨Nat.lt_succ_iff.mp ((Nat.div_lt_iff_lt_mul denominator_pos).mpr bound),
    Nat.mod_lt _ denominator_pos, (Nat.div_add_mod _ _).symm⟩

-- A request is (whole units, represented share numerator). The caller
-- supplies it on the same recipient order and unit before and after restart.
abbrev Request := Nat × Nat

/-- First recipient's grant and outgoing exact word. -/
def step (b : Nat) (request : Request) : Nat × Nat :=
  let s := b + request.1 * request.2
  (s / denominator, s % denominator)

def checkpoint : Nat → List Request → Nat
  | b, [] => b
  | b, request :: rest => checkpoint (step b request).2 rest

def trace : Nat → List Request → List (Nat × Nat)
  | _, [] => []
  | b, request :: rest => step b request :: trace (step b request).2 rest

/-- Keep the exact word and resume at the same position. Every grant and
outgoing word from the suffix agrees, not just the sum or closing word. -/
theorem exact_restore_suffix (opening saved : Nat) (issued suffix : List Request)
    (exactWord : saved = checkpoint opening issued) :
    trace opening (issued ++ suffix) = trace opening issued ++ trace saved suffix := by
  induction issued generalizing opening with
  | nil =>
    simpa only [checkpoint, trace, List.nil_append] using
      congrArg (fun b => trace b suffix) exactWord.symm
  | cons request rest ih =>
    simp only [checkpoint, trace, List.cons_append] at exactWord ⊢
    exact congrArg (List.cons (step opening request)) (ih _ exactWord)

-- The quotient/remainder bound reaches both machine-word limits.
example : step (denominator - 1) (denominator - 1, denominator) =
    (denominator - 1, denominator - 1) := by decide

-- Adjacent words straddle the first grant threshold; the second grant is
-- reversed although the total is one in both runs. Rust checks the display.
example : trace (3 * denominator / 4) [(1, denominator / 4), (1, 3 * denominator / 4)] =
    [(1, 0), (0, 3 * denominator / 4)] := by decide
example : trace (3 * denominator / 4 - 1) [(1, denominator / 4), (1, 3 * denominator / 4)] =
    [(0, denominator - 1), (1, 3 * denominator / 4 - 1)] := by decide

#print axioms grant_step
#print axioms exact_restore_suffix

end Credit
