import Init.Data.BitVec.Lemmas
import Init.Omega

namespace TwoOfThree

inductive Missing where
  | first | second | third

abbrev Shares (a b c : Nat) := BitVec a × BitVec b × BitVec c

def Surviving (a b c : Nat) : Missing → Type
  | .first => BitVec b × BitVec c
  | .second => BitVec a × BitVec c
  | .third => BitVec a × BitVec b

def read {a b c : Nat} (s : Shares a b c) : (m : Missing) → Surviving a b c m
  | .first => (s.2.1, s.2.2)
  | .second => (s.1, s.2.2)
  | .third => (s.1, s.2.1)

-- Remove input zero and its image, then close the gap in the output indices.
private theorem finCapacity {m n : Nat} (f : Fin m → Fin n)
    (inj : ∀ {x y}, f x = f y → x = y) : m ≤ n := by
  induction n generalizing m with
  | zero =>
    cases m with
    | zero => exact Nat.le_refl 0
    | succ m => exact Fin.elim0 (f 0)
  | succ n ih =>
    cases m with
    | zero => exact Nat.zero_le _
    | succ m =>
      let hole := (f 0).val
      let close (x : Nat) := if x < hole then x else x - 1
      have avoids (i : Fin m) : (f i.succ).val ≠ hole := by
        intro h
        have e := inj (Fin.ext h)
        have e' := congrArg Fin.val e
        change i.val + 1 = 0 at e'
        omega
      let g (i : Fin m) : Fin n := ⟨close (f i.succ).val, by
        have := avoids i
        have := (f i.succ).isLt
        have := (f 0).isLt
        dsimp [close, hole] at *
        split <;> omega⟩
      apply Nat.succ_le_succ (ih g ?_)
      intro i j h
      have e : close (f i.succ).val = close (f j.succ).val := congrArg Fin.val h
      have ai := avoids i
      have aj := avoids j
      dsimp [close] at e
      have ev : (f i.succ).val = (f j.succ).val := by split at e <;> split at e <;> omega
      exact Fin.succ_inj.mp (inj (Fin.ext ev))

private def pairRank {a b : Nat} (x : BitVec a) (y : BitVec b) : Nat :=
  2^b * x.toNat + y.toNat

private theorem pairCapacity {m a b : Nat} (f : Fin m → BitVec a × BitVec b)
    (inj : ∀ {x y}, f x = f y → x = y) : m ≤ 2^(a + b) := by
  let g (i : Fin m) : Fin (2^(a + b)) := ⟨pairRank (f i).1 (f i).2, by
    rw [pairRank, Nat.pow_add, Nat.mul_comm (2^a)]
    calc
      _ < 2^b * ((f i).1.toNat + 1) := by
        rw [Nat.mul_succ]
        exact Nat.add_lt_add_left (f i).2.isLt _
      _ ≤ _ := Nat.mul_le_mul_left _ (f i).1.isLt⟩
  apply finCapacity g
  intro i j h
  have e : pairRank (f i).1 (f i).2 = pairRank (f j).1 (f j).2 := congrArg Fin.val h
  apply inj
  apply Prod.ext <;> apply BitVec.eq_of_toNat_eq
  · have q : pairRank (f i).1 (f i).2 / 2^b = pairRank (f j).1 (f j).2 / 2^b :=
      congrArg (· / 2^b) e
    simpa only [pairRank, Nat.mul_add_div (Nat.two_pow_pos b), Nat.div_eq_of_lt (f i).2.isLt,
      Nat.div_eq_of_lt (f j).2.isLt, Nat.add_zero] using q
  · have r : pairRank (f i).1 (f i).2 % 2^b = pairRank (f j).1 (f j).2 % 2^b :=
      congrArg (· % 2^b) e
    simpa only [pairRank, Nat.mul_add_mod, Nat.mod_eq_of_lt (f i).2.isLt,
      Nat.mod_eq_of_lt (f j).2.isLt] using r

-- The decoder may reject invalid reports, but it must recover every valid label.
theorem minimumBits {m k a b c : Nat}
    (least : ∀ w, m ≤ 2^w → k ≤ w)
    (encode : Fin m → Shares a b c)
    (decode : (tag : Missing) → Surviving a b c tag → Option (Fin m))
    (recovers : ∀ (tag : Missing) (i : Fin m), decode tag (read (encode i) tag) = some i) :
    (3*k + 1)/2 ≤ a + b + c := by
  have injective (tag : Missing) {i j : Fin m} (h : read (encode i) tag = read (encode j) tag) :
      i = j := by
    have e := congrArg (decode tag) h
    simpa only [recovers, Option.some.injEq] using e
  have h₁ : k ≤ b+c := least _ (pairCapacity (fun i => read (encode i) .first) (injective .first))
  have h₂ : k ≤ a+c := least _ (pairCapacity (fun i => read (encode i) .second) (injective .second))
  have h₃ : k ≤ a+b := least _ (pairCapacity (fun i => read (encode i) .third) (injective .third))
  omega

def splitCode {m : Nat} (k : Nat) (i : Fin m) : Shares (k/2) ((k+1)/2) ((k+1)/2) :=
  let hi := BitVec.ofNat (k/2) (i.val / 2^((k+1)/2))
  let lo := BitVec.ofNat ((k+1)/2) i.val
  (hi, lo, hi.setWidth ((k+1)/2) ^^^ lo)

private def joinLabel {m a b : Nat} (hi : BitVec a) (lo : BitVec b) : Option (Fin m) :=
  if h : pairRank hi lo < m then some ⟨pairRank hi lo, h⟩ else none

def splitDecode {m : Nat} (k : Nat) :
    (tag : Missing) → Surviving (k/2) ((k+1)/2) ((k+1)/2) tag → Option (Fin m)
  | .first, (lo, parity) => joinLabel ((parity ^^^ lo).setWidth (k/2)) lo
  | .second, (hi, parity) => joinLabel hi (hi.setWidth ((k+1)/2) ^^^ parity)
  | .third, (hi, lo) => joinLabel hi lo

theorem split_erase {m k : Nat} (fits : m ≤ 2^k) (tag : Missing) (i : Fin m) :
    splitDecode k tag (read (splitCode k i) tag) = some i := by
  let hi := BitVec.ofNat (k/2) (i.val / 2^((k+1)/2))
  let lo := BitVec.ofNat ((k+1)/2) i.val
  have divBound : i.val / 2^((k+1)/2) < 2^(k/2) := by
    apply Nat.div_lt_of_lt_mul
    rw [← Nat.pow_add, show (k+1)/2 + k/2 = k by omega]
    exact Nat.lt_of_lt_of_le i.isLt fits
  have rank : pairRank hi lo = i.val := by
    rw [pairRank, show hi.toNat = i.val / 2^((k+1)/2) by
      simp only [hi, BitVec.toNat_ofNat, Nat.mod_eq_of_lt divBound],
      show lo.toNat = i.val % 2^((k+1)/2) by exact BitVec.toNat_ofNat _ _]
    exact (Nat.add_comm _ _).trans (Nat.mod_add_div _ _)
  have joined : joinLabel hi lo = some i := by
    simp [joinLabel, rank, i.isLt]
  have widths : k/2 ≤ (k+1)/2 := by omega
  cases tag with
  | first =>
    change joinLabel (((hi.setWidth ((k+1)/2) ^^^ lo) ^^^ lo).setWidth (k/2)) lo = _
    simpa [BitVec.xor_assoc, BitVec.setWidth_setWidth_of_le hi widths] using joined
  | second =>
    change joinLabel hi (hi.setWidth ((k+1)/2) ^^^ (hi.setWidth ((k+1)/2) ^^^ lo)) = _
    rw [← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]
    exact joined
  | third => exact joined

theorem splitCost (k : Nat) : k/2 + (k+1)/2 + (k+1)/2 = (3*k + 1)/2 := by
  rw [show 3*k + 1 = 2*k + (k+1) by omega, Nat.mul_add_div (by decide : 0 < 2)]
  omega

-- A valid 17-way label loses its three low bits when reader two is absent.
example : splitDecode 5 .second (read (splitCode 5 (13 : Fin 17)) .second) =
    some (13 : Fin 17) := by decide

#print axioms minimumBits
#print axioms split_erase
#print axioms splitCost

end TwoOfThree
