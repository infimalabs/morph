import Init.Omega

namespace GrantThreshold

-- Rows are openings; columns include the final, always-refused query.
def weak {n : Nat} (i : Fin n) (j : Fin (n + 1)) : Int :=
  if j.val ≤ i.val then 1 else 0

def strict {n : Nat} (i : Fin n) (j : Fin (n + 1)) : Int :=
  if j.val < i.val then 1 else 0

theorem weakDifference {n : Nat} (i j : Fin n) :
    weak i j.castSucc - weak i j.succ = (if i.val = j.val then 1 else 0) := by
  change (if j.val ≤ i.val then (1 : Int) else 0) -
    (if j.val + 1 ≤ i.val then 1 else 0) = _
  split <;> split <;> split <;> omega

theorem strictDifference {n : Nat} (i j : Fin n) :
    strict i j.castSucc - strict i j.succ = (if i.val = j.val + 1 then 1 else 0) := by
  change (if j.val < i.val then (1 : Int) else 0) -
    (if j.val + 1 < i.val then 1 else 0) = _
  split <;> split <;> split <;> omega

theorem boundaryGrant {n : Nat} (i : Fin n) :
    weak i i.castSucc = 1 ∧ strict i i.castSucc = 0 := by
  simp [weak, strict]

theorem finalColumn {n : Nat} (i : Fin n) :
    weak i (Fin.last n) = 0 ∧ strict i (Fin.last n) = 0 := by
  simp [weak, strict]

example : weak (0 : Fin 1) 1 = 0 := by decide
example : weak (0 : Fin 1) 0 - weak (0 : Fin 1) 1 = 1 := by decide
example : strict (0 : Fin 1) 0 - strict (0 : Fin 1) 1 ≠ 1 := by decide

#print axioms weakDifference
#print axioms strictDifference
#print axioms boundaryGrant
#print axioms finalColumn

end GrantThreshold
