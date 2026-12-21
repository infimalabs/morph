import Lean

namespace Continuations

-- An enumeration counts exactly the members of a predicate, without repeats.
def Size {X : Type} (p : X → Prop) (n : Nat) : Prop :=
  ∃ xs : List X, xs.Nodup ∧ (∀ x, x ∈ xs ↔ p x) ∧ xs.length = n

variable {X I : Type} {m n : Nat} {p : X → Prop}

private theorem uniqueSize (a : Size p m) (b : Size p n) : m = n := by
  classical
  obtain ⟨xs, dx, hx, rfl⟩ := a
  obtain ⟨ys, dy, hy, rfl⟩ := b
  apply List.Perm.length_eq
  apply List.perm_iff_count.mpr
  intro x
  simp only [dx.count, dy.count, hx, hy]

private theorem imageSize (a : Size p n) (f : X → I)
    (inj : ∀ x y, p x → p y → f x = f y → x = y) {q : I → Prop}
    (image : ∀ y, (∃ x, p x ∧ f x = y) ↔ q y) : Size q n := by
  obtain ⟨xs, d, h, rfl⟩ := a
  refine ⟨xs.map f, List.pairwise_map.mpr ?_, ?_, List.length_map f⟩
  · exact List.pairwise_iff_getElem.mpr fun i j hi hj lt eq =>
      List.pairwise_iff_getElem.mp d i j hi hj lt
        (inj _ _ ((h _).mp (List.getElem_mem hi)) ((h _).mp (List.getElem_mem hj)) eq)
  · intro y
    simp only [List.mem_map, h, image]

-- Count a disjoint union, without assuming the size of the union.
private theorem blocks {index : I → Prop} (indices : Size index m) (row : I → X → Prop)
    (size : ∀ i, index i → Size (row i) n)
    (apart : ∀ i j x, index i → index j → row i x → row j x → i = j)
    (cover : ∀ x, p x ↔ ∃ i, index i ∧ row i x) : Size p (m*n) := by
  obtain ⟨is, nd, hi, rfl⟩ := indices
  have build (l : List I) (d : l.Nodup) (sub : ∀ i ∈ l, index i) :
      Size (fun x => ∃ i ∈ l, row i x) (l.length*n) := by
    induction l with
    | nil => exact ⟨[], by simp⟩
    | cons i l ih =>
      obtain ⟨fresh, tail⟩ := List.nodup_cons.mp d
      have first := sub i (by simp)
      have rest : ∀ j ∈ l, index j := fun j hj => sub j (List.mem_cons_of_mem _ hj)
      obtain ⟨xs, dx, hx, nx⟩ := size i first
      obtain ⟨ys, dy, hy, ny⟩ := ih tail rest
      refine ⟨xs ++ ys, List.nodup_append.mpr ⟨dx, dy, ?_⟩, ?_, ?_⟩
      · intro x ax y ay eq
        subst y
        obtain ⟨j, hj, hit⟩ := (hy x).mp ay
        exact fresh ((apart i j x first (rest j hj) ((hx x).mp ax) hit).symm ▸ hj)
      · intro x
        simp [hx, hy, or_and_right, exists_or]
      · simp only [List.length_append, nx, ny, List.length_cons, Nat.succ_mul, Nat.add_comm]
  have e : p = (fun x => ∃ i ∈ is, row i x) := by
    funext x
    simp only [hi, ← cover]
  rw [e]
  exact build is nd (fun i h => (hi i).mp h)

variable {S R : Type} [Zero S] [Add S] [Sub S] [Add R] [Sub R] {C : S → R → Prop}

-- Subtract the chosen word first. Closure under differences followed by
-- translation also applies when the chosen word is in a nonzero coset.
structure Code (C : S → R → Prop) : Prop where
  selfSub : ∀ s : S, s - s = 0
  zeroAdd : ∀ s : S, 0 + s = s
  subAdd : ∀ x y : R, x - y + y = x
  addSub : ∀ x y : R, x + y - y = x
  closed : ∀ {s t u x y z}, C s x → C t y → C u z → C (s - t + u) (x - y + z)

private theorem shift (h : Code C) {s t : S} {x y z : R}
    (a : C s x) (b : C s y) (c : C t z) : C t (x - y + z) := by
  simpa only [h.selfSub, h.zeroAdd] using h.closed a b c

theorem sameRow (h : Code C) {s t : S} {r : R} (hs : C s r) (ht : C t r) : C s = C t := by
  funext x
  exact propext ⟨fun hx => h.subAdd x r ▸ shift h hx hs ht,
    fun hx => h.subAdd x r ▸ shift h hx ht hs⟩

-- The anchor (s₀,r₀) need not be zero. Each row is the anchor row
-- translated first by -r₀, then by a suffix in the destination row.
theorem cutCount (h : Code C) {s₀ : S} {r₀ : R} (anchor : C s₀ r₀)
    {words seen remaining states : Nat}
    (wc : Size (fun w : S × R => C w.1 w.2) words)
    (sc : Size (fun s => ∃ r, C s r) seen)
    (rc : Size (fun r => ∃ s, C s r) remaining)
    (dc : Size (fun row => ∃ s r, C s r ∧ C s = row) states) :
    states = seen * remaining / words := by
  classical
  obtain ⟨rs, dr, hr, nr⟩ := rc
  let base := rs.filter (fun r => decide (C s₀ r))
  have zeroRow : Size (C s₀) base.length := by
    refine ⟨base, List.Pairwise.filter _ dr, ?_, rfl⟩
    intro r
    simp only [base, List.mem_filter, decide_eq_true_eq, hr]
    exact ⟨And.right, fun a => ⟨⟨s₀, a⟩, a⟩⟩
  have each (s : S) (viable : ∃ r, C s r) : Size (C s) base.length := by
    obtain ⟨r, hit⟩ := viable
    apply imageSize zeroRow (fun x => x - r₀ + r)
    · intro x y _ _ eq
      simpa only [h.addSub, h.subAdd] using congrArg (fun z => z - r + r₀) eq
    · intro y
      constructor
      · rintro ⟨x, ax, rfl⟩
        exact shift h ax anchor hit
      · intro ay
        exact ⟨y - r + r₀, shift h ay hit anchor, by rw [h.addSub, h.subAdd]⟩
  have total : words = seen * base.length := by
    apply uniqueSize wc
    apply blocks sc (fun s w => w.1 = s ∧ C s w.2)
    · intro s viable
      apply imageSize (each s viable) (fun r => (s, r))
      · exact fun _ _ _ _ eq => congrArg Prod.snd eq
      · rintro ⟨t, y⟩
        simp [eq_comm (a := s), and_comm]
    · exact fun _ _ _ _ _ a b => a.1.symm.trans b.1
    · rintro ⟨s, r⟩
      exact ⟨fun a => ⟨s, ⟨r, a⟩, rfl, a⟩, by rintro ⟨_, _, rfl, a⟩; exact a⟩
  have suffix : remaining = states * base.length := by
    apply uniqueSize (show Size (fun r => ∃ s, C s r) remaining from ⟨rs, dr, hr, nr⟩)
    apply blocks dc (fun row r => row r)
    · rintro _ ⟨s, r, hit, rfl⟩
      exact each s ⟨r, hit⟩
    · rintro _ _ r ⟨s, _, _, rfl⟩ ⟨t, _, _, rfl⟩ a b
      exact sameRow h a b
    · intro r
      constructor
      · rintro ⟨s, a⟩
        exact ⟨C s, ⟨s, r, a, rfl⟩, a⟩
      · rintro ⟨_, ⟨s, _, _, rfl⟩, a⟩
        exact ⟨s, a⟩
  have pos : 0 < words := by
    obtain ⟨ws, _, hw, rfl⟩ := wc
    exact List.length_pos_of_mem ((hw (s₀, r₀)).mpr anchor)
  have product : seen * remaining = states * words := by
    rw [total, suffix, Nat.mul_left_comm]
  rw [product, Nat.mul_div_cancel _ pos]

-- With arbitrary input prefixes, all failed prefixes share the empty row.
theorem withRejection {T U : Type} {legal : T → U → Prop}
    (live : Size (fun row => ∃ t u, legal t u ∧ legal t = row) n)
    {bad : T} (dead : ∀ u, ¬legal bad u) :
    Size (fun row => ∃ t, legal t = row) (n + 1) := by
  classical
  obtain ⟨rows, nd, hit, rfl⟩ := live
  refine ⟨legal bad :: rows, List.nodup_cons.mpr ⟨?_, nd⟩, ?_, rfl⟩
  · intro present
    obtain ⟨t, u, ok, eq⟩ := (hit _).mp present
    exact dead u (eq ▸ ok)
  · intro row
    rw [List.mem_cons, hit]
    constructor
    · rintro (eq | ⟨t, _, _, eq⟩)
      · exact ⟨bad, eq.symm⟩
      · exact ⟨t, eq⟩
    · rintro ⟨t, rfl⟩
      by_cases h : ∃ u, legal t u
      · obtain ⟨u, ok⟩ := h
        exact Or.inr ⟨t, u, ok, rfl⟩
      · exact Or.inl (funext fun u => propext
          ⟨fun ok => (h ⟨u, ok⟩).elim, fun ok => (dead u ok).elim⟩)

#print axioms sameRow
#print axioms cutCount
#print axioms withRejection

namespace Graph

open Lean.Grind

variable {V A : Type} [DecidableEq V] [CommRing A]
abbrev Edges (V : Type) := V → V → Prop

-- An edge can carry any residue, with either sign.
def transfer (u v : V) (a : A) (i : V) : A :=
  (if i = v then a else 0) - (if i = u then a else 0)

inductive Reach (E : Edges V) : (V → A) → Prop where
  | zero : Reach E (fun _ => 0)
  | edge {u v} (h : E u v) (a : A) : Reach E (transfer u v a)
  | add {x y} : Reach E x → Reach E y → Reach E (fun i => x i + y i)
  | sub {x y} : Reach E x → Reach E y → Reach E (fun i => x i - y i)

inductive Path (E : Edges V) : V → V → Prop where
  | refl (u) : Path E u u
  | edge {u v} : E u v → Path E u v
  | rev {u v} : Path E u v → Path E v u
  | join {u v w} : Path E u v → Path E v w → Path E u w

-- A spanning forest certificate: build from isolates, then admit chords.
-- Each leaf step joins two components. Parallel copies have the same image.
inductive Forest : Edges V → Nat → Prop where
  | empty : Forest (fun _ _ => False) 0
  | leaf {E k} (u v : V) (prev : Forest E k) (diff : u ≠ v)
      (fresh : ∀ i j, E i j → i ≠ v ∧ j ≠ v) :
      Forest (fun i j => E i j ∨ i = u ∧ j = v) (k + 1)
  | span {E F : Edges V} {k} (prev : Forest E k)
      (forward : ∀ i j, E i j → Path F i j)
      (back : ∀ i j, F i j → Path E i j) : Forest F k

variable {E F : Edges V} {k : Nat}

private theorem route {u v : V} (h : Path E u v) (a : A) : Reach E (transfer u v a) := by
  induction h with
  | refl u =>
    have eq : transfer u u a = fun _ => 0 := by funext i; unfold transfer; grind
    rw [eq]; exact .zero
  | edge h => exact .edge h a
  | @rev u v _ ih =>
    have eq : transfer v u a = fun i => 0 - transfer u v a i := by
      funext i; unfold transfer; grind
    rw [eq]; exact .sub .zero ih
  | @join u v w _ _ l r =>
    have eq : transfer u w a = fun i => transfer u v a i + transfer v w a i := by
      funext i; unfold transfer; grind
    rw [eq]; exact .add l r

private theorem reroute (paths : ∀ i j, E i j → Path F i j)
    {x : V → A} (h : Reach E x) : Reach F x := by
  induction h with
  | zero => exact .zero
  | edge h a => exact route (paths _ _ h) a
  | add _ _ l r => exact .add l r
  | sub _ _ l r => exact .sub l r

-- Strip the last leaf. Its inventory determines its entire edge transfer.
private theorem forestSize (alphabet : Size (fun _ : A => True) m) (tree : Forest E k) :
    Size (Reach E : (V → A) → Prop) (m^k) := by
  induction tree with
  | empty =>
    refine ⟨[fun _ => 0], by simp, ?_, by simp⟩
    intro x
    simp only [List.mem_singleton]
    constructor
    · rintro rfl; exact .zero
    · intro h
      induction h with
      | zero => rfl
      | edge h _ => contradiction
      | add _ _ l r | sub _ _ l r => rw [l, r]; funext i; grind
  | span _ f g ih =>
    have eq : (Reach _ : (V → A) → Prop) = Reach _ :=
      funext fun _ => propext ⟨reroute g, reroute f⟩
    rw [eq]; exact ih
  | @leaf E k u v _ diff fresh ih =>
    let G : Edges V := fun i j => E i j ∨ i = u ∧ j = v
    have old {x : V → A} (h : Reach E x) : x v = 0 := by
      induction h with
      | zero => rfl
      | edge h _ => have := fresh _ _ h; unfold transfer; grind
      | add _ _ l r | sub _ _ l r => grind
    let strip := fun (x : V → A) (a : A) i => x i - transfer u v a i
    have remove {x : V → A} (h : Reach G x) : Reach E (strip x (x v)) := by
      induction h with
      | zero =>
        have eq : strip (fun _ => 0) (0 : A) = fun _ => 0 := by
          funext i; simp only [strip, transfer]; grind
        rw [eq]; exact .zero
      | @edge i j h a =>
        rcases h with h | ⟨rfl, rfl⟩
        · have eq : strip (transfer i j a) (transfer i j a v) = transfer i j a := by
            rw [old (.edge h a)]; funext z; simp only [strip, transfer]; grind
          rw [eq]; exact .edge h a
        · have eq : strip (transfer i j a) (transfer i j a j) = fun _ => 0 := by
            funext z; simp only [strip, transfer]; grind
          rw [eq]; exact .zero
      | @add x y _ _ l r =>
        have eq : strip (fun i => x i + y i) (x v + y v) =
            fun i => strip x (x v) i + strip y (y v) i := by
          funext i; simp only [strip, transfer]; grind
        rw [eq]; exact .add l r
      | @sub x y _ _ l r =>
        have eq : strip (fun i => x i - y i) (x v - y v) =
            fun i => strip x (x v) i - strip y (y v) i := by
          funext i; simp only [strip, transfer]; grind
        rw [eq]; exact .sub l r
    rw [Nat.pow_succ, Nat.mul_comm]
    apply blocks alphabet (fun a x => Reach G x ∧ x v = a)
    · intro a _
      apply imageSize ih (fun y i => y i + transfer u v a i)
      · intro y z _ _ eq; funext i; have := congrFun eq i; grind
      · intro x
        constructor
        · rintro ⟨y, hy, rfl⟩
          exact ⟨.add (reroute (fun _ _ h => .edge (.inl h)) hy)
            (.edge (.inr ⟨rfl, rfl⟩) a), by have := old hy; unfold transfer; grind⟩
        · rintro ⟨h, rfl⟩
          exact ⟨_, remove h, by funext i; dsimp [strip]; grind⟩
    · exact fun _ _ _ _ _ a b => a.2.symm.trans b.2
    · exact fun x => ⟨fun h => ⟨x v, trivial, h, rfl⟩, fun ⟨_, _, h, _⟩ => h⟩

def both (E F : Edges V) : Edges V := fun i j => E i j ∨ F i j

def splitAt (E F : Edges V) (b : V → A) (p : (V → A) × (V → A)) : Prop :=
  Reach E p.1 ∧ Reach F p.2 ∧ (fun i => p.1 i + p.2 i) = b

private theorem decompose {b : V → A} (h : Reach (both E F) b) :
    ∃ p, splitAt E F b p := by
  induction h with
  | zero => exact ⟨(_, _), .zero, .zero, by funext i; grind⟩
  | edge h a =>
    rcases h with h | h
    · exact ⟨(_, _), .edge h a, .zero, by funext i; exact AddCommMonoid.add_zero _⟩
    · exact ⟨(_, _), .zero, .edge h a, by funext i; exact AddCommMonoid.zero_add _⟩
  | add _ _ l r =>
    obtain ⟨p, a, b, rfl⟩ := l
    obtain ⟨q, c, d, rfl⟩ := r
    exact ⟨(_, _), .add a c, .add b d, by funext i; grind⟩
  | sub _ _ l r =>
    obtain ⟨p, a, b, rfl⟩ := l
    obtain ⟨q, c, d, rfl⟩ := r
    exact ⟨(_, _), .sub a c, .sub b d, by funext i; grind⟩

private theorem translate {b d : V → A} {p q : (V → A) × (V → A)}
    (hp : splitAt E F b p) (hq : splitAt E F d q)
    (count : Size (splitAt E F b) k) : Size (splitAt E F d) k := by
  let move := fun (x y z : (V → A) × (V → A)) =>
    (fun i => x.1 i - y.1 i + z.1 i, fun i => x.2 i - y.2 i + z.2 i)
  have undo (x y z) : move (move x y z) z y = x := by
    apply Prod.ext <;> funext i <;> dsimp [move] <;> grind
  have shift {u v : V → A} {x y z} (hx : splitAt E F u x) (hy : splitAt E F u y)
      (hz : splitAt E F v z) : splitAt E F v (move x y z) := by
    refine ⟨.add (.sub hx.1 hy.1) hz.1, .add (.sub hx.2.1 hy.2.1) hz.2.1, ?_⟩
    funext i
    have a := congrFun hx.2.2 i
    have b' := congrFun hy.2.2 i
    have c := congrFun hz.2.2 i
    dsimp [move] at *
    grind
  apply imageSize count (fun x => move x p q)
  · intro x y _ _ eq
    simpa only [undo] using congrArg (fun z => move z q p) eq
  · intro y
    exact ⟨by rintro ⟨x, h, rfl⟩; exact shift h hp hq,
      fun h => ⟨_, shift h hq hp, undo y q p⟩⟩

-- Count components by a spanning forest on the same vertex set, isolates included.
def Components (E : Edges V) (vertices roots : Nat) : Prop :=
  Size (fun _ : V => True) vertices ∧ roots ≤ vertices ∧ Forest E (vertices - roots)

-- The raw prefix and suffix maps may have repeated images. Only their
-- ranges are needed; no cardinality or uniformity of their fibres is assumed.
theorem completionCount {P Q : Type} {c cs cr : Nat}
    (alphabet : Size (fun _ : A => True) m) (modulus : 2 ≤ m)
    (whole : Components (both E F) n c) (seen : Components E n cs)
    (remaining : Components F n cr) (b : V → A) (feasible : Reach (both E F) b)
    (s : P → V → A) (r : Q → V → A)
    (hs : ∀ x, Reach E x ↔ ∃ p, s p = x) (hr : ∀ y, Reach F y ↔ ∃ q, r q = y) :
    Size (fun row : Q → Prop => ∃ p, (∃ q, row q) ∧
      row = fun q => (fun i => s p i + r q i) = b) (m^(n+c-cs-cr)) := by
  classical
  have ss := forestSize alphabet seen.2.2
  have rs := forestSize alphabet remaining.2.2
  have es := forestSize alphabet whole.2.2
  let pairs := fun p : (V → A) × (V → A) => Reach E p.1 ∧ Reach F p.2
  have count : Size pairs (m^(n-cs) * m^(n-cr)) := by
    apply blocks ss (fun x p => p.1 = x ∧ Reach F p.2)
    · intro x _
      apply imageSize rs (fun y => (x,y))
      · exact fun _ _ _ _ eq => congrArg Prod.snd eq
      · rintro ⟨a,d⟩; simp [and_comm, eq_comm (a := x)]
    · exact fun _ _ _ _ _ a d => a.1.symm.trans d.1
    · intro p
      exact ⟨fun h => ⟨_, h.1, rfl, h.2⟩, by rintro ⟨_, h, rfl, d⟩; exact ⟨h,d⟩⟩
  obtain ⟨p₀, anchor⟩ := decompose feasible
  obtain ⟨ps, nd, hp, length⟩ := count
  let live := ps.filter fun p => decide (splitAt E F b p)
  have one : Size (splitAt E F b) live.length := by
    refine ⟨live, List.Pairwise.filter _ nd, ?_, rfl⟩
    intro p
    simp only [live, List.mem_filter, decide_eq_true_eq, hp]
    exact ⟨And.right, fun h => ⟨⟨h.1,h.2.1⟩,h⟩⟩
  have all : Size pairs (m^(n-c) * live.length) := by
    apply blocks es (splitAt E F)
    · intro d hd
      obtain ⟨q,hq⟩ := decompose hd
      exact translate anchor hq one
    · exact fun _ _ _ _ _ a d => a.2.2.symm.trans d.2.2
    · intro p
      constructor
      · rintro ⟨l,h⟩
        exact ⟨_, .add (reroute (fun _ _ e => .edge (.inl e)) l)
          (reroute (fun _ _ e => .edge (.inr e)) h), l, h, rfl⟩
      · exact fun ⟨_,_,h⟩ => ⟨h.1,h.2.1⟩
  have eq := uniqueSize all ⟨ps, nd, hp, length⟩
  rw [← Nat.pow_add] at eq
  have le : n-c ≤ n-cs + (n-cr) := by
    have pos := List.length_pos_of_mem ((show p₀ ∈ live from
      List.mem_filter.mpr ⟨(hp _).mpr ⟨anchor.1,anchor.2.1⟩, decide_eq_true anchor⟩))
    have bound := Nat.mul_le_mul_left (m^(n-c)) (show 1 ≤ live.length from pos)
    rw [Nat.mul_one, eq] at bound
    exact Nat.le_of_not_gt fun lt => Nat.not_le_of_lt (Nat.pow_lt_pow_right modulus lt) bound
  have exp : n-cs + (n-cr) = n-c + (n+c-cs-cr) := by
    have := seen.2.1
    have := remaining.2.1
    have := whole.2.1
    omega
  rw [exp, Nat.pow_add] at eq
  have total := Nat.eq_of_mul_eq_mul_left (Nat.pow_pos (by omega : 0 < m)) eq
  rw [← total]
  apply imageSize one (fun p q => r q = p.2)
  · intro x y hx hy eq'
    obtain ⟨q,hq⟩ := (hr _).mp hx.2.1
    have same : r q = y.2 := (congrFun eq' q).mp hq
    apply Prod.ext
    · funext i
      have a := congrFun hx.2.2 i
      have d := congrFun hy.2.2 i
      have e := congrFun (hq.symm.trans same) i
      grind
    · exact hq.symm.trans same
  · intro row
    constructor
    · rintro ⟨x,hx,rfl⟩
      obtain ⟨p,he⟩ := (hs _).mp hx.1
      refine ⟨p,(hr _).mp hx.2.1,?_⟩
      rw [he, ← hx.2.2]
      funext q
      apply propext
      constructor
      · intro h; rw [h]
      · intro h; funext i; have := congrFun h i; grind
    · rintro ⟨p,⟨q,hq⟩,rfl⟩
      refine ⟨(s p,r q),⟨(hs _).mpr ⟨p,rfl⟩,(hr _).mpr ⟨q,rfl⟩,hq⟩,?_⟩
      funext y
      apply propext
      constructor
      · intro h; change r y = r q at h; rw [h]; exact hq
      · intro h; change r y = r q; funext i
        have a := congrFun h i
        have d := congrFun hq i
        grind

#print axioms completionCount

end Graph

end Continuations
