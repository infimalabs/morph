namespace AdaptiveViews

universe s f v r
variable {Scene : Type s} {First : Type f} {View : Type v} {Second : Type r}

-- A policy needs an action only for first readings that can arrive.
def Observed (first : Scene → First) := {r // ∃ x, first x = r}

def readFirst (first : Scene → First) (x : Scene) : Observed first :=
  ⟨first x, ⟨x, rfl⟩⟩

def Separates (first : Scene → First) (second : View → Scene → Second)
    (seen : Observed first) (view : View) : Prop :=
  ∀ ⦃x y⦄, first x = seen.val → first y = seen.val → second view x = second view y → x = y

def Recovers {Report : Type _} (read : Scene → Report) : Prop :=
  ∀ ⦃x y⦄, read x = read y → x = y

theorem adaptive_iff (first : Scene → First) (second : View → Scene → Second) :
    (∃ choose : Observed first → View,
      Recovers (fun x => (first x, second (choose (readFirst first x)) x))) ↔
      ∀ seen : Observed first, ∃ view, Separates first second seen view := by
  constructor
  · rintro ⟨choose, recover⟩ seen
    refine ⟨choose seen, ?_⟩
    intro x y hx hy hs
    have ax : readFirst first x = seen := Subtype.ext hx
    have ay : readFirst first y = seen := Subtype.ext hy
    apply recover
    change (first x, second (choose (readFirst first x)) x) =
      (first y, second (choose (readFirst first y)) y)
    rw [ax, ay, hx, hy, hs]
  · intro each
    let choose := fun seen => Classical.choose (each seen)
    refine ⟨choose, ?_⟩
    intro x y h
    have hf : first x = first y := congrArg Prod.fst h
    have group : readFirst first x = readFirst first y := Subtype.ext hf
    have hs := congrArg Prod.snd h
    change second (choose (readFirst first x)) x = second (choose (readFirst first y)) y at hs
    rw [← group] at hs
    exact Classical.choose_spec (each (readFirst first x)) rfl hf.symm hs

theorem fixed_iff (first : Scene → First) (second : View → Scene → Second) :
    (∃ view, Recovers (fun x => (first x, second view x))) ↔
      ∃ view, ∀ seen : Observed first, Separates first second seen view := by
  constructor
  · rintro ⟨view, recover⟩
    refine ⟨view, ?_⟩
    intro seen x y hx hy hs
    exact recover (Prod.ext (hx.trans hy.symm) hs)
  · rintro ⟨view, all⟩
    refine ⟨view, ?_⟩
    intro x y h
    exact all (readFirst first x) rfl (congrArg Prod.fst h).symm (congrArg Prod.snd h)

#print axioms adaptive_iff
#print axioms fixed_iff

end AdaptiveViews
