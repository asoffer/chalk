use crate::AddCommutative;
use crate::AddMonoid;
use crate::Basis;
use crate::Binary;
use crate::Invertible;
use crate::MulAssociative;
use crate::MulCommutative;
use crate::MulIdentity;
use crate::MulMonoid;
use crate::PartiallyInvertible;
use crate::Sub;

trait_alias! {
  /// An "alias trait" representing groups with the operator `+`. Equivalent to
  /// [`AddMonoid`] and requiring implementations of [`std::ops::Neg`] and
  /// [`std::ops::Sub`]
  pub AddGroup = AddMonoid + std::ops::Neg<Output=Self> + Sub
}

trait_alias! {
  /// An "alias trait" representing groups with the operator `*`. Equivalent to
  /// [`MulMonoid`]` + `[`Invertible`]
  pub MulGroup = MulMonoid + Invertible
}

trait_alias! {
  /// An "alias trait" representing abelian groups with the operator `+`.
  /// Equivalent to [`AddGroup`]` + `[`AddCommutative`]
  pub AbelianAddGroup = AddGroup + AddCommutative
}

trait_alias! {
  /// An "alias trait" representing abelian groups with the operator `*`.
  /// Equivalent to [`AddGroup`]` + `[`AddCommutative`]
  pub AbelianMulGroup = MulGroup + MulCommutative
}

/// The free group on the generators of `B`: words in those generators and their
/// inverses, subject to no relations beyond a generator cancelling its own
/// inverse.
///
/// Elements are stored as *reduced* words, run-length encoded as a sequence of
/// `(generator, exponent)` pairs in which every exponent is nonzero and no two
/// adjacent pairs name the same generator. Every element has exactly one such
/// representation, so `==` is a comparison of the stored words, and
/// [`is_mul_id`](MulIdentity::is_mul_id) is a check for emptiness.
#[derive(Clone, Eq, PartialEq)]
pub struct FreeGroup<B: Basis>(Vec<(B, isize)>);

impl<B: Basis> From<B> for FreeGroup<B> {
  fn from(b: B) -> Self {
    Self(vec![(b, 1)])
  }
}

impl<B: Basis> std::fmt::Display for FreeGroup<B> {
  fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
    for (b, exponent) in &self.0 {
      write!(fmt, "{b}")?;
      if *exponent != 1 {
        write!(fmt, "^{exponent}")?
      }
    }
    Ok(())
  }
}

impl<B: Basis> Binary for FreeGroup<B> {
  type Rhs = Self;
  fn into_rhs(&self) -> &Self::Rhs {
    &self
  }
}

impl<'a, B: Basis> std::ops::MulAssign<&'a FreeGroup<B>> for FreeGroup<B> {
  fn mul_assign(&mut self, rhs: &'a FreeGroup<B>) {
    for (i, (b, exponent)) in rhs.0.iter().enumerate() {
      match self.0.last_mut() {
        // The incoming term extends or cancels the run at the end of `self`.
        // Cancelling it exposes the run before it, which the next term of
        // `rhs` may in turn cancel or extend.
        Some((last, e)) if last == b => {
          *e += exponent;
          if *e == 0 {
            self.0.pop();
          }
        }
        // This term neither extends nor cancels, so it settles the seam:
        // `rhs` is reduced, so no later term of it can touch this one either.
        // Everything from here on is copied without further inspection.
        _ => return self.0.extend_from_slice(&rhs.0[i..]),
      }
    }
  }
}

impl<'a, B: Basis> std::ops::DivAssign<&'a FreeGroup<B>> for FreeGroup<B> {
  /// Multiplies by the inverse of `rhs` without materializing that inverse,
  /// walking `rhs` backwards with negated exponents.
  fn div_assign(&mut self, rhs: &'a FreeGroup<B>) {
    for (i, (b, exponent)) in rhs.0.iter().enumerate().rev() {
      match self.0.last_mut() {
        Some((last, e)) if last == b => {
          *e -= exponent;
          if *e == 0 {
            self.0.pop();
          }
        }
        _ => {
          let rest = rhs.0[..=i].iter().rev();
          return self.0.extend(rest.map(|(b, e)| (b.clone(), -e)));
        }
      }
    }
  }
}

impl<B: Basis> MulAssociative for FreeGroup<B> {}

impl<B: Basis> MulIdentity for FreeGroup<B> {
  fn mul_id() -> Self {
    FreeGroup(vec![])
  }

  fn is_mul_id(&self) -> bool {
    self.0.is_empty()
  }
}

impl<B: Basis> PartiallyInvertible for FreeGroup<B> {
  /// Every element of a free group is invertible, so this never returns `None`.
  fn try_inverse(&self) -> Option<Self> {
    Some(self.inverse())
  }
}

impl<B: Basis> Invertible for FreeGroup<B> {
  /// Reverses the word and negates each exponent. The result is reduced
  /// whenever `self` is, so no further work is needed.
  fn inverse(&self) -> Self {
    Self(self.0.iter().rev().map(|(b, e)| (b.clone(), -e)).collect())
  }

  fn invert(&mut self) {
    self.0.reverse();
    for (_, e) in self.0.iter_mut() {
      *e = -*e;
    }
  }
}

impl<B: Basis> Default for FreeGroup<B> {
  fn default() -> Self {
    Self::mul_id()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Basis;
  use crate::MulIdentity;
  use crate::MulMonoid;
  use crate::MulSemigroup;
  use crate::PartiallyInvertible;
  use crate::StandardBasis;

  crate::basis! { E: "e", DIM = 3 }
  crate::basis! { Empty: "z", DIM = 0 }

  /// Builds a word by multiplying generator powers onto the identity, i.e.
  /// using only the public group API. A negative exponent multiplies by the
  /// inverse of the generator that many times.
  fn word<B: Basis>(
    powers: impl IntoIterator<Item = (B, isize)>,
  ) -> FreeGroup<B> {
    let mut g = FreeGroup::mul_id();
    for (b, e) in powers {
      let letter = FreeGroup::from(b);
      let letter = if e < 0 { letter.inverse() } else { letter };
      for _ in 0..e.abs() {
        g *= &letter;
      }
    }
    g
  }

  #[test]
  fn identity_is_the_empty_word() {
    let id = FreeGroup::<E>::mul_id();
    assert!(id.is_mul_id());
    assert_eq!(id.to_string(), "");
    assert!(id == FreeGroup::<E>::mul_id());
  }

  #[test]
  fn default_is_the_identity() {
    assert!(FreeGroup::<E>::default() == FreeGroup::<E>::mul_id());
    assert!(FreeGroup::<E>::default().is_mul_id());
  }

  #[test]
  fn from_produces_a_single_generator() {
    assert_eq!(FreeGroup::from(E(0)).to_string(), "e0");
    assert_eq!(FreeGroup::from(E(2)).to_string(), "e2");
    assert!(!FreeGroup::from(E(1)).is_mul_id());
  }

  #[test]
  fn display_omits_unit_exponents_and_shows_all_others() {
    assert_eq!(word([(E(0), 1)]).to_string(), "e0");
    assert_eq!(word([(E(0), 3)]).to_string(), "e0^3");
    assert_eq!(word([(E(0), -1)]).to_string(), "e0^-1");
    assert_eq!(word([(E(0), -2)]).to_string(), "e0^-2");
    assert_eq!(word([(E(0), 2), (E(1), -1)]).to_string(), "e0^2e1^-1");
  }

  #[test]
  fn multiplication_concatenates_distinct_generators() {
    let mut x = word([(E(0), 1), (E(1), 1)]);
    x *= &word([(E(2), 1), (E(0), 1)]);
    assert_eq!(x.to_string(), "e0e1e2e0");
    assert!(x == word([(E(0), 1), (E(1), 1), (E(2), 1), (E(0), 1)]));
  }

  #[test]
  fn repeated_generators_are_collected_into_one_exponent() {
    // Run-length encoding: `e0^2 * e0^3` is a single term, not five.
    let mut x = word([(E(0), 2)]);
    x *= &word([(E(0), 3)]);
    assert_eq!(x.to_string(), "e0^5");
    assert!(x == word([(E(0), 5)]));
  }

  #[test]
  fn adjacent_inverse_generators_cancel() {
    let mut x = word([(E(0), 1)]);
    x *= &word([(E(0), -1)]);
    assert!(x.is_mul_id());
    assert_eq!(x.to_string(), "");
  }

  #[test]
  fn partial_cancellation_leaves_the_surviving_exponent() {
    let mut x = word([(E(0), 1), (E(1), 1)]);
    x *= &word([(E(1), -3)]);
    assert_eq!(x.to_string(), "e0e1^-2");
  }

  #[test]
  fn cancellation_cascades_through_the_seam() {
    // (e0 e1) * (e1^-1 e0^-1 e2) == e2: two terms cancel before `e2` lands.
    let mut x = word([(E(0), 1), (E(1), 1)]);
    x *= &word([(E(1), -1), (E(0), -1), (E(2), 1)]);
    assert_eq!(x.to_string(), "e2");
    assert!(x == FreeGroup::from(E(2)));
  }

  #[test]
  fn cancellation_rejoins_the_generators_it_exposes() {
    // (e0 e1) * (e1^-1 e0) == e0^2: cancelling `e1` exposes an `e0` that must
    // then merge with the `e0` arriving from the right.
    let mut x = word([(E(0), 1), (E(1), 1)]);
    x *= &word([(E(1), -1), (E(0), 1)]);
    assert_eq!(x.to_string(), "e0^2");
    assert!(x == word([(E(0), 2)]));
  }

  #[test]
  fn a_word_times_its_inverse_is_the_identity() {
    let w = word([(E(0), 2), (E(1), -1), (E(2), 3)]);

    let mut left = w.clone();
    left *= &w.inverse();
    assert!(left.is_mul_id());

    let mut right = w.inverse();
    right *= &w;
    assert!(right.is_mul_id());
  }

  #[test]
  fn inverse_reverses_the_word_and_negates_its_exponents() {
    let w = word([(E(0), 2), (E(1), -1)]);
    assert_eq!(w.inverse().to_string(), "e1e0^-2");
  }

  #[test]
  fn inverse_of_the_identity_is_the_identity() {
    assert!(FreeGroup::<E>::mul_id().inverse().is_mul_id());
  }

  #[test]
  fn inverting_twice_is_the_identity_map() {
    let w = word([(E(0), 1), (E(2), -2), (E(1), 1)]);
    assert!(w.inverse().inverse() == w);
  }

  #[test]
  fn invert_replaces_in_place() {
    let w = word([(E(0), 2), (E(1), -1)]);
    let mut x = w.clone();
    x.invert();
    assert!(x == w.inverse());
    assert_eq!(x.to_string(), "e1e0^-2");
  }

  #[test]
  fn try_inverse_always_succeeds() {
    let w = word([(E(0), 1), (E(1), 1)]);
    assert!(w.try_inverse().unwrap() == w.inverse());
    assert!(FreeGroup::<E>::mul_id().try_inverse().unwrap().is_mul_id());
  }

  #[test]
  fn division_multiplies_by_the_inverse() {
    let a = word([(E(0), 1), (E(1), 2)]);
    let b = word([(E(2), 1), (E(1), 1)]);

    let mut quotient = a.clone();
    quotient /= &b;

    let mut expected = a.clone();
    expected *= &b.inverse();
    assert!(quotient == expected);
    assert_eq!(quotient.to_string(), "e0e1e2^-1");
  }

  #[test]
  fn dividing_a_word_by_itself_is_the_identity() {
    let w = word([(E(0), 3), (E(1), -1)]);
    let mut x = w.clone();
    x /= &w;
    assert!(x.is_mul_id());
  }

  #[test]
  fn identity_laws_hold_on_both_sides() {
    let w = word([(E(0), 1), (E(1), -2), (E(2), 1)]);

    let mut left = FreeGroup::mul_id();
    left *= &w;
    assert!(left == w);

    let mut right = w.clone();
    right *= &FreeGroup::mul_id();
    assert!(right == w);
  }

  #[test]
  fn multiplication_is_associative() {
    let a = word([(E(0), 1), (E(2), 1)]);
    let b = word([(E(2), -1), (E(1), 2)]);
    let c = word([(E(1), -2), (E(0), 1)]);

    let mut left = a.clone();
    left *= &b;
    left *= &c;

    let mut right = b.clone();
    right *= &c;
    let mut right_total = a.clone();
    right_total *= &right;

    assert!(left == right_total);
    assert_eq!(left.to_string(), "e0^2");
  }

  #[test]
  fn multiplication_is_not_commutative() {
    let mut ab = FreeGroup::from(E(0));
    ab *= &FreeGroup::from(E(1));

    let mut ba = FreeGroup::from(E(1));
    ba *= &FreeGroup::from(E(0));

    assert!(ab != ba);
    assert_eq!(ab.to_string(), "e0e1");
    assert_eq!(ba.to_string(), "e1e0");
  }

  #[test]
  fn the_group_is_free_of_relations() {
    // Distinct reduced words are distinct elements; only genuine cancellation
    // collapses anything.
    let words: Vec<FreeGroup<E>> = [
      vec![],
      vec![(E(0), 1)],
      vec![(E(0), -1)],
      vec![(E(1), 1)],
      vec![(E(0), 2)],
      vec![(E(0), 1), (E(1), 1)],
      vec![(E(1), 1), (E(0), 1)],
      vec![(E(0), 1), (E(1), -1)],
      vec![(E(0), 1), (E(1), 1), (E(0), -1)],
    ]
    .into_iter()
    .map(word)
    .collect();

    for (i, x) in words.iter().enumerate() {
      for (j, y) in words.iter().enumerate() {
        assert_eq!(i == j, x == y, "words {i} and {j} compared incorrectly");
      }
    }
  }

  #[test]
  fn conjugation_does_not_collapse() {
    // e0 e1 e0^-1 is not e1: the free group has no relations to make it so.
    let w = word([(E(0), 1), (E(1), 1), (E(0), -1)]);
    assert_eq!(w.to_string(), "e0e1e0^-1");
    assert!(w != FreeGroup::from(E(1)));
  }

  #[test]
  fn clones_are_independent() {
    let original = word([(E(0), 1), (E(1), 1)]);
    let mut copy = original.clone();
    copy *= &FreeGroup::from(E(2));

    assert_eq!(original.to_string(), "e0e1");
    assert_eq!(copy.to_string(), "e0e1e2");
    assert!(original != copy);
  }

  #[test]
  fn free_group_over_an_empty_basis_has_only_the_identity() {
    assert_eq!(Empty::elements().count(), 0);
    let w = word(Empty::elements().map(|b| (b, 1)));
    assert!(w.is_mul_id());
    assert!(w == FreeGroup::<Empty>::mul_id());
    assert_eq!(w.to_string(), "");
  }

  #[test]
  fn free_group_over_the_standard_basis() {
    let w = word(StandardBasis::<3>::elements().map(|b| (b, 1)));
    assert_eq!(w.to_string(), "e0e1e2");
    let mut x = w.clone();
    x *= &w.inverse();
    assert!(x.is_mul_id());
  }

  #[test]
  fn into_rhs_is_reflexive() {
    let w = word([(E(0), 1), (E(1), 1)]);
    let rhs: &FreeGroup<E> = w.into_rhs();
    assert!(std::ptr::eq(rhs, &w));
  }

  // Compile-time checks that the trait aliases in this module are wired up.
  #[test]
  fn free_group_satisfies_the_multiplicative_aliases() {
    fn assert_mul_group<T: MulGroup>() {}
    fn assert_mul_monoid<T: MulMonoid>() {}
    fn assert_mul_semigroup<T: MulSemigroup>() {}
    assert_mul_group::<FreeGroup<E>>();
    assert_mul_group::<FreeGroup<StandardBasis<5>>>();
    assert_mul_monoid::<FreeGroup<E>>();
    assert_mul_semigroup::<FreeGroup<E>>();
  }
}
