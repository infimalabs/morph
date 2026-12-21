import Lean

namespace OrderedScores

open Lean.Grind

private theorem chain {R : Type} {rel : R → R → Prop} (trans : ∀ a b c, rel a b → rel b c → rel a c)
    (f : Nat → R) (a b : Nat) (ab : a < b)
    (edge : ∀ k, a ≤ k → k < b → rel (f k) (f (k + 1))) : rel (f a) (f b) := by
  induction b with
  | zero => omega
  | succ b ih =>
    by_cases eq : a = b
    · subst a
      exact edge b (by omega) (by omega)
    · exact trans _ _ _ (ih (by omega) (fun k lo hi => edge k lo (by omega)))
        (edge b (by omega) (by omega))

variable {R : Type} [CommRing R] [LE R] [LT R] [Std.IsLinearOrder R]
  [Std.LawfulOrderLT R] [OrderedRing R]

def score (x t : Nat → R) (z : R) (i : Nat) : R := t i + x i * z

-- A crossing is an equality of scores, written without division. The strict
-- slope hypothesis decides the sign on either side of that equality.
theorem unique_between_crossings (n i : Nat) (x t c : Nat → R) (z : R) (inside : i < n)
    (slopes : ∀ k, k + 1 < n → x k < x (k + 1))
    (ordered : ∀ a b, a < b → b + 1 < n → c a < c b)
    (crosses : ∀ k, k + 1 < n → t (k + 1) - t k = -(x (k + 1) - x k) * c k)
    (lower : ∀ k, k + 1 = i → c k < z)
    (upper : i + 1 < n → z < c i) :
    ∀ j, j < n → j ≠ i → score x t z j < score x t z i := by
  have delta (k : Nat) (hk : k + 1 < n) :
      score x t z (k + 1) - score x t z k = (x (k + 1) - x k) * (z - c k) := by
    calc
      _ = (t (k + 1) - t k) + (x (k + 1) - x k) * z := by unfold score; grind
      _ = _ := by rw [crosses k hk]; grind
  have rises (k : Nat) (hk : k + 1 < n) (right : c k < z) :
      score x t z k < score x t z (k + 1) := by
    have pos := OrderedRing.mul_pos (show 0 < x (k + 1) - x k by have := slopes k hk; grind)
      (show 0 < z - c k by grind)
    have := delta k hk
    grind
  have falls (k : Nat) (hk : k + 1 < n) (left : z < c k) :
      score x t z (k + 1) < score x t z k := by
    have pos : 0 < x (k + 1) - x k := by have := slopes k hk; grind
    have neg : z - c k < 0 := by grind
    have product := OrderedRing.mul_lt_mul_of_pos_left neg pos
    have := delta k hk
    grind
  intro j admitted different
  by_cases before : j < i
  · apply chain (rel := (· < ·)) (fun _ _ _ ab bc => by grind) (score x t z) j i before
    intro k _ ki
    apply rises k (by omega)
    by_cases last : k + 1 = i
    · exact lower k last
    · have a := ordered k (i - 1) (by omega) (by omega)
      have b := lower (i - 1) (by omega)
      grind
  · have after : i < j := by omega
    apply chain (rel := fun a b => b < a) (fun _ _ _ ab bc => by grind) (score x t z) i j after
    intro k ik kj
    apply falls k (by omega)
    have a := upper (by omega)
    by_cases first : i = k
    · simpa [first] using a
    · have b := ordered i k (by omega) (by omega)
      grind

#print axioms unique_between_crossings

end OrderedScores
