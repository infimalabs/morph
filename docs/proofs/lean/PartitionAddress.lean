import Init.Omega

namespace PartitionAddress

-- The head is the current exclusive end; lo is the preceding end.
def Ordered : Nat → List Nat → Prop
  | _, [] => True
  | lo, hi :: ends => lo ≤ hi ∧ Ordered hi ends

def totalFrom : Nat → List Nat → Nat
  | lo, [] => lo
  | _, hi :: ends => totalFrom hi ends

def widthFrom : Nat → List Nat → Nat → Option Nat
  | _, [], _ => none
  | lo, hi :: _, 0 => some (hi - lo)
  | _, hi :: ends, i + 1 => widthFrom hi ends i

private def nextCell (a : Nat × Nat) : Nat × Nat := (a.1.succ, a.2)

def locateFrom (r : Nat) : Nat → List Nat → Option (Nat × Nat)
  | _, [] => none
  | lo, hi :: ends =>
    if r < hi then
      if lo ≤ r then some (0, r - lo) else none
    else
      (locateFrom r hi ends).map nextCell

def rankFrom (o : Nat) : Nat → List Nat → Nat → Option Nat
  | _, [], _ => none
  | lo, hi :: _, 0 => if o < hi - lo then some (lo + o) else none
  | _, hi :: ends, i + 1 => rankFrom o hi ends i

def locate (ends : List Nat) (r : Nat) := locateFrom r 0 ends

def rank (ends : List Nat) (a : Nat × Nat) := rankFrom a.2 0 ends a.1

def width (ends : List Nat) (i : Nat) := widthFrom 0 ends i

def total (ends : List Nat) := totalFrom 0 ends

@[simp] private theorem next_ne_zero (a : Option (Nat × Nat)) (o : Nat) :
    a.map nextCell ≠ some (0, o) := by
  cases a <;> simp [nextCell]

private theorem next_eq_succ (a : Option (Nat × Nat)) (i o : Nat) :
    a.map nextCell = some (i.succ, o) ↔ a = some (i, o) := by
  cases a with
  | none => simp
  | some a =>
    rcases a with ⟨j, v⟩
    simp [nextCell]

private theorem next_ne_none (a : Option (Nat × Nat)) :
    a.map nextCell ≠ none ↔ a ≠ none := by
  cases a <;> simp

private theorem start_le_rank {ends : List Nat} {lo i o r : Nat}
    (ordered : Ordered lo ends) (hr : rankFrom o lo ends i = some r) : lo ≤ r := by
  induction ends generalizing lo i with
  | nil => simp [rankFrom] at hr
  | cons hi ends ih =>
    have h : lo ≤ hi ∧ Ordered hi ends := ordered
    cases i with
    | zero =>
      simp only [rankFrom] at hr
      split at hr
      · have eq := Option.some.inj hr
        omega
      · contradiction
    | succ i =>
      exact Nat.le_trans h.1 (ih h.2 hr)

private theorem locate_iff_rank_from {ends : List Nat} {lo r i o : Nat}
    (ordered : Ordered lo ends) :
    locateFrom r lo ends = some (i, o) ↔ rankFrom o lo ends i = some r := by
  induction ends generalizing lo i with
  | nil => simp [locateFrom, rankFrom]
  | cons hi ends ih =>
    have h : lo ≤ hi ∧ Ordered hi ends := ordered
    cases i with
    | zero =>
      have width_eq : lo + (hi - lo) = hi := Nat.add_sub_of_le h.1
      by_cases hlo : lo ≤ r
      · have offset_eq : lo + (r - lo) = r := Nat.add_sub_of_le hlo
        by_cases hhi : r < hi
        · by_cases ho : o < hi - lo
          · simp only [locateFrom, rankFrom, if_pos hlo, if_pos hhi, if_pos ho,
              Option.some.injEq, Prod.mk.injEq, true_and]
            constructor <;> intro eq <;> omega
          · simp only [locateFrom, rankFrom, if_pos hlo, if_pos hhi, if_neg ho,
              Option.some.injEq, Prod.mk.injEq, true_and, reduceCtorEq, iff_false]
            intro eq
            omega
        · by_cases ho : o < hi - lo
          · simp only [locateFrom, rankFrom, if_neg hhi, if_pos ho, next_ne_zero,
              Option.some.injEq, false_iff]
            intro eq
            omega
          simp only [locateFrom, rankFrom, if_neg hhi, if_neg ho, next_ne_zero, reduceCtorEq,
            iff_self]
      · by_cases hhi : r < hi <;> by_cases ho : o < hi - lo <;>
          simp [locateFrom, rankFrom, hlo, hhi, ho] <;> omega
    | succ i =>
      by_cases hu : r < hi
      · have hr : rankFrom o hi ends i ≠ some r := fun eq =>
          Nat.not_le_of_gt hu (start_le_rank h.2 eq)
        by_cases hl : lo ≤ r <;> simp [locateFrom, rankFrom, hu, hl, hr]
      · simpa only [locateFrom, if_neg hu, next_eq_succ, rankFrom] using
          (ih (lo := hi) (i := i) h.2)

private theorem start_le_total {ends : List Nat} {lo : Nat} (h : Ordered lo ends) :
    lo ≤ totalFrom lo ends := by
  induction ends generalizing lo with
  | nil => exact Nat.le_refl lo
  | cons hi ends ih =>
    have step : lo ≤ hi ∧ Ordered hi ends := h
    exact Nat.le_trans step.1 (ih step.2)

private theorem locate_domain_from {ends : List Nat} {lo r : Nat} (ordered : Ordered lo ends) :
    locateFrom r lo ends ≠ none ↔ lo ≤ r ∧ r < totalFrom lo ends := by
  induction ends generalizing lo with
  | nil => simp [locateFrom, totalFrom] <;> omega
  | cons hi ends ih =>
    have h : lo ≤ hi ∧ Ordered hi ends := ordered
    by_cases hu : r < hi
    · have htop : r < totalFrom hi ends := Nat.lt_of_lt_of_le hu (start_le_total h.2)
      by_cases hl : lo ≤ r <;> simp [locateFrom, totalFrom, hu, hl, htop]
    · have hhi : hi ≤ r := Nat.le_of_not_gt hu
      have hlo := Nat.le_trans h.1 hhi
      simpa [locateFrom, totalFrom, hu, next_ne_none, hlo, hhi] using (ih (lo := hi) h.2)

theorem locate_domain (ends : List Nat) (r : Nat) (ordered : Ordered 0 ends) :
    locate ends r ≠ none ↔ r < total ends := by
  simpa [locate, total] using (locate_domain_from (r := r) ordered)

theorem rank_domain (ends : List Nat) (i o : Nat) :
    rank ends (i, o) ≠ none ↔ ∃ w, width ends i = some w ∧ o < w := by
  suffices h : ∀ lo, rankFrom o lo ends i ≠ none ↔
      ∃ w, widthFrom lo ends i = some w ∧ o < w by
    exact h 0
  induction ends generalizing i with
  | nil => simp [rankFrom, widthFrom]
  | cons hi ends ih =>
    intro lo
    cases i with
    | zero => by_cases ho : o < hi - lo <;> simp [rankFrom, widthFrom, ho]
    | succ i => exact ih (i := i) hi

theorem rank_after_locate (ends : List Nat) (r i o : Nat) (ordered : Ordered 0 ends)
    (h : locate ends r = some (i, o)) : rank ends (i, o) = some r :=
  (locate_iff_rank_from ordered).mp h

theorem locate_after_rank (ends : List Nat) (r i o : Nat) (ordered : Ordered 0 ends)
    (h : rank ends (i, o) = some r) : locate ends r = some (i, o) :=
  (locate_iff_rank_from ordered).mpr h

example : Ordered 0 [2, 2, 7] := by simp [Ordered]
example : ¬ Ordered 0 [2, 1] := by simp [Ordered]
example : locate [2, 2, 7] 2 = some (2, 0) := by decide
example : rank [2, 2, 7] (2, 0) = some 2 := by decide
example : rank [2, 2, 7] (1, 0) = none := by decide
example : locate [2, 2, 7] 7 = none := by decide
example : locate [0, 0] 0 = none := by decide
example : rank [] (0, 0) = none := by decide
example : locate [] 0 = none := by decide

#print axioms locate_domain
#print axioms rank_domain
#print axioms rank_after_locate
#print axioms locate_after_rank

end PartitionAddress
