use std::marker::PhantomData;

/// A finite partially ordered set on `{0, 1, ..., n - 1}`, stored as its strict
/// order relation.
///
/// Unlike a [`PartialOrdBasis`](crate::PartialOrdBasis), whose order is fixed
/// by its type, a `Poset` is chosen at runtime. This makes it suitable for
/// enumerating or searching over many posets of a given size.
///
/// # Invariant
/// `lt` has length `n * n`, and `lt[a * n + b]` holds exactly when `a < b`. The
/// relation is irreflexive and transitive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Poset {
  n: usize,
  lt: Vec<bool>,
}

impl Poset {
  /// The poset on `n` elements in which no two distinct elements are
  /// comparable.
  pub fn antichain(n: usize) -> Poset {
    Poset { n, lt: vec![false; n * n] }
  }

  /// The chain `0 < 1 < ... < n - 1`.
  pub fn chain(n: usize) -> Poset {
    let mut p = Poset::antichain(n);
    for a in 0..n {
      for b in a + 1..n {
        p.lt[a * n + b] = true;
      }
    }
    p
  }

  /// The smallest partial order on `n` elements in which `a < b` for each pair
  /// `(a, b)` in `relations` (that is, the transitive closure of `relations`).
  /// Returns `None` if the relations contain a cycle, including a pair `(a,
  /// a)`. Panics if any element is `>= n`.
  pub fn from_relations<I: IntoIterator<Item = (usize, usize)>>(
    n: usize,
    relations: I,
  ) -> Option<Poset> {
    let mut p = Poset::antichain(n);
    for (a, b) in relations {
      assert!(a < n && b < n, "element out of range");
      p.lt[a * n + b] = true;
    }
    // Warshall's algorithm.
    for k in 0..n {
      for a in 0..n {
        if p.lt[a * n + k] {
          for b in 0..n {
            if p.lt[k * n + b] {
              p.lt[a * n + b] = true;
            }
          }
        }
      }
    }
    (0..n).all(|a| !p.lt[a * n + a]).then_some(p)
  }

  /// The number of elements.
  pub fn len(&self) -> usize {
    self.n
  }

  /// Whether the poset has no elements.
  pub fn is_empty(&self) -> bool {
    self.n == 0
  }

  /// Whether `a < b`.
  pub fn lt(&self, a: usize, b: usize) -> bool {
    self.lt[a * self.n + b]
  }

  /// Whether `a <= b`.
  pub fn le(&self, a: usize, b: usize) -> bool {
    a == b || self.lt(a, b)
  }

  /// Whether `a` and `b` are comparable.
  pub fn comparable(&self, a: usize, b: usize) -> bool {
    self.le(a, b) || self.lt(b, a)
  }

  /// The poset with the order reversed.
  pub fn dual(&self) -> Poset {
    let n = self.n;
    let mut p = Poset::antichain(n);
    for a in 0..n {
      for b in 0..n {
        p.lt[a * n + b] = self.lt(b, a);
      }
    }
    p
  }

  /// All pairs `(a, b)` with `a < b`, in lexicographic order.
  pub fn relations(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
    let n = self.n;
    (0..n)
      .flat_map(move |a| (0..n).map(move |b| (a, b)))
      .filter(|&(a, b)| self.lt(a, b))
  }

  /// All pairs `(a, b)` for which `b` covers `a`: `a < b`, with nothing
  /// strictly between them. These are the edges of the Hasse diagram.
  pub fn covers(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
    self
      .relations()
      .filter(|&(a, b)| !(0..self.n).any(|c| self.lt(a, c) && self.lt(c, b)))
  }

  /// The elements strictly greater than `a`.
  pub fn upper_bounds(&self, a: usize) -> impl Iterator<Item = usize> + '_ {
    (0..self.n).filter(move |&b| self.lt(a, b))
  }

  /// The elements strictly less than `a`.
  pub fn lower_bounds(&self, a: usize) -> impl Iterator<Item = usize> + '_ {
    (0..self.n).filter(move |&b| self.lt(b, a))
  }

  /// The maximal elements.
  pub fn maximal(&self) -> impl Iterator<Item = usize> + '_ {
    (0..self.n).filter(|&a| self.upper_bounds(a).next().is_none())
  }

  /// The minimal elements.
  pub fn minimal(&self) -> impl Iterator<Item = usize> + '_ {
    (0..self.n).filter(|&a| self.lower_bounds(a).next().is_none())
  }

  /// Whether `s` is closed upwards: whenever `a` is in `s` and `a < b`, `b` is
  /// in `s` too.
  pub fn is_up_set(&self, s: &[usize]) -> bool {
    s.iter()
      .all(|&a| self.upper_bounds(a).all(|b| s.contains(&b)))
  }

  /// Every antichain all of whose elements lie in `elements`, including the
  /// empty one. Repeated elements are ignored. Panics if any element is `>=
  /// self.len()`.
  pub fn antichains_within(&self, elements: &[usize]) -> Vec<Antichain<'_>> {
    let elements = sorted_elements(self, elements.iter().copied());
    let mut result: Vec<Vec<usize>> = vec![vec![]];
    for &a in &elements {
      // Extend every antichain built from the smaller elements by `a`, if
      // possible. Elements are added in increasing order, so each antichain
      // stays sorted.
      let extended: Vec<Vec<usize>> = result
        .iter()
        .filter(|s| s.iter().all(|&b| !self.comparable(a, b)))
        .map(|s| {
          let mut s = s.clone();
          s.push(a);
          s
        })
        .collect();
      result.extend(extended);
    }
    result.into_iter().map(Antichain::from_sorted).collect()
  }

  /// Every antichain of the poset, including the empty one.
  pub fn antichains(&self) -> Vec<Antichain<'_>> {
    self.antichains_within(&(0..self.n).collect::<Vec<_>>())
  }
}

/// Collects `elements` into a sorted vector without repeats, panicking if any
/// element is out of range for `poset`.
fn sorted_elements<I: IntoIterator<Item = usize>>(
  poset: &Poset,
  elements: I,
) -> Vec<usize> {
  let mut elements: Vec<usize> = elements.into_iter().collect();
  assert!(elements.iter().all(|&a| a < poset.len()), "element out of range");
  elements.sort_unstable();
  elements.dedup();
  elements
}

/// An antichain of a [`Poset`]: a set of pairwise incomparable elements.
///
/// ```
/// use chalk::combo::Antichain;
/// use chalk::combo::Poset;
///
/// // The "V" poset: `0 < 2` and `1 < 2`.
/// let poset = Poset::from_relations(3, [(0, 2), (1, 2)]).unwrap();
/// let a = Antichain::new(&poset, [1, 0]).unwrap();
/// assert_eq!(a.elements(), &[0, 1]);
/// assert!(Antichain::new(&poset, [0, 2]).is_none());
/// ```
///
/// An antichain borrows the poset it came from, through a phantom lifetime,
/// so the poset cannot be modified or dropped while the antichain is alive:
///
/// ```compile_fail
/// use chalk::combo::Poset;
///
/// let mut poset = Poset::chain(3);
/// let antichains = poset.antichains();
/// poset = Poset::antichain(3); // error: `poset` is still borrowed.
/// assert_eq!(antichains.len(), 4);
/// ```
///
/// # Invariant
/// `elements` is sorted, has no repeats, and its elements are pairwise
/// incomparable in the poset.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Antichain<'a> {
  elements: Vec<usize>,
  poset: PhantomData<&'a Poset>,
}

impl<'a> Antichain<'a> {
  /// The antichain of `poset` consisting of `elements`, or `None` if two of
  /// them are comparable. Repeated elements are ignored. Panics if any element
  /// is `>= poset.len()`.
  pub fn new<I: IntoIterator<Item = usize>>(
    poset: &'a Poset,
    elements: I,
  ) -> Option<Antichain<'a>> {
    let elements = sorted_elements(poset, elements);
    let incomparable = elements.iter().enumerate().all(|(i, &a)| {
      elements[i + 1..].iter().all(|&b| !poset.comparable(a, b))
    });
    incomparable.then(|| Antichain::from_sorted(elements))
  }

  // The caller must ensure the invariant holds.
  fn from_sorted(elements: Vec<usize>) -> Antichain<'a> {
    Antichain { elements, poset: PhantomData }
  }

  /// The elements, in increasing order.
  pub fn elements(&self) -> &[usize] {
    &self.elements
  }

  /// The number of elements.
  pub fn len(&self) -> usize {
    self.elements.len()
  }

  /// Whether the antichain has no elements.
  pub fn is_empty(&self) -> bool {
    self.elements.is_empty()
  }

  /// Whether `a` is an element of the antichain.
  pub fn contains(&self, a: usize) -> bool {
    self.elements.binary_search(&a).is_ok()
  }

  /// An iterator over the elements, in increasing order.
  pub fn iter(&self) -> std::iter::Copied<std::slice::Iter<'_, usize>> {
    self.elements.iter().copied()
  }
}

impl<'b> IntoIterator for &'b Antichain<'_> {
  type Item = usize;
  type IntoIter = std::iter::Copied<std::slice::Iter<'b, usize>>;

  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  // The "diamond" 0 < 1, 0 < 2, 1 < 3, 2 < 3.
  fn diamond() -> Poset {
    Poset::from_relations(4, [(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap()
  }

  #[test]
  fn from_relations_takes_the_transitive_closure() {
    let p = Poset::from_relations(3, [(0, 1), (1, 2)]).unwrap();
    assert_eq!(p, Poset::chain(3));
    assert!(diamond().lt(0, 3));
    assert!(!diamond().lt(1, 2));
    assert!(!diamond().lt(3, 0));
  }

  #[test]
  fn from_relations_rejects_cycles() {
    assert!(Poset::from_relations(2, [(0, 1), (1, 0)]).is_none());
    assert!(Poset::from_relations(3, [(0, 1), (1, 2), (2, 0)]).is_none());
    assert!(Poset::from_relations(1, [(0, 0)]).is_none());
  }

  #[test]
  fn order_is_irreflexive_and_le_is_reflexive() {
    let p = diamond();
    for a in 0..4 {
      assert!(!p.lt(a, a));
      assert!(p.le(a, a));
    }
  }

  #[test]
  fn relations_and_covers() {
    let p = diamond();
    assert_eq!(
      p.relations().collect::<Vec<_>>(),
      vec![(0, 1), (0, 2), (0, 3), (1, 3), (2, 3)]
    );
    assert_eq!(
      p.covers().collect::<Vec<_>>(),
      vec![(0, 1), (0, 2), (1, 3), (2, 3)]
    );
    assert_eq!(
      Poset::chain(4).covers().collect::<Vec<_>>(),
      vec![(0, 1), (1, 2), (2, 3)]
    );
    assert_eq!(Poset::chain(4).relations().count(), 6);
  }

  #[test]
  fn bounds_and_extremal_elements() {
    let p = diamond();
    assert_eq!(p.upper_bounds(1).collect::<Vec<_>>(), vec![3]);
    assert_eq!(p.lower_bounds(3).collect::<Vec<_>>(), vec![0, 1, 2]);
    assert_eq!(p.maximal().collect::<Vec<_>>(), vec![3]);
    assert_eq!(p.minimal().collect::<Vec<_>>(), vec![0]);
    let a = Poset::antichain(3);
    assert_eq!(a.maximal().count(), 3);
    assert_eq!(a.minimal().count(), 3);
  }

  #[test]
  fn dual_reverses_the_order() {
    let p = diamond();
    let d = p.dual();
    for a in 0..4 {
      for b in 0..4 {
        assert_eq!(d.lt(a, b), p.lt(b, a));
      }
    }
    assert_eq!(d.dual(), p);
  }

  #[test]
  fn up_sets() {
    let p = diamond();
    assert!(p.is_up_set(&[1, 2, 3]));
    assert!(p.is_up_set(&[]));
    assert!(!p.is_up_set(&[1, 2]));
  }

  #[test]
  fn antichain_new_sorts_and_checks_incomparability() {
    let p = diamond();
    let a = Antichain::new(&p, [2, 1]).unwrap();
    assert_eq!(a.elements(), &[1, 2]);
    assert_eq!(a.len(), 2);
    assert!(a.contains(1) && a.contains(2) && !a.contains(0));
    assert_eq!(a.iter().collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!((&a).into_iter().sum::<usize>(), 3);
    assert!(Antichain::new(&p, [0, 2]).is_none());
    assert!(Antichain::new(&p, [3, 1]).is_none());
    // Repeated elements are ignored, so `{1}` is an antichain.
    assert_eq!(Antichain::new(&p, [1, 1]).unwrap().elements(), &[1]);
    let empty = Antichain::new(&p, []).unwrap();
    assert!(empty.is_empty());
  }

  #[test]
  #[should_panic(expected = "element out of range")]
  fn antichain_new_rejects_out_of_range_elements() {
    let p = diamond();
    let _ = Antichain::new(&p, [4]);
  }

  #[test]
  fn antichain_counts() {
    // A chain has the empty antichain and the singletons.
    assert_eq!(Poset::chain(5).antichains().len(), 6);
    // Every subset of an antichain is an antichain.
    assert_eq!(Poset::antichain(5).antichains().len(), 32);
    // Diamond: the empty set, four singletons, and {1, 2}.
    let p = diamond();
    let antichains = p.antichains();
    assert_eq!(antichains.len(), 6);
    assert!(antichains.contains(&Antichain::new(&p, [1, 2]).unwrap()));
    // Restricting to a subset of the elements, in any order and with repeats.
    assert_eq!(p.antichains_within(&[2, 1]).len(), 4);
    assert_eq!(p.antichains_within(&[0, 3, 0]).len(), 3);
  }

  #[test]
  fn enumerated_antichains_are_sorted_antichains() {
    let p = diamond();
    for a in p.antichains() {
      assert!(a.elements().is_sorted());
      assert_eq!(Antichain::new(&p, a.iter()), Some(a.clone()));
    }
  }
}
