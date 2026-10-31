/// A partition of the set `{0, 1, ..., n - 1}`, represented as a restricted
/// growth string: element `i` belongs to block `self.0[i]`, where the first
/// element is always in block `0` and each element's block index is at most one
/// more than the largest block index appearing before it.
#[derive(Eq, PartialEq)]
pub struct SetPartition(Vec<usize>);

impl SetPartition {
  /// Returns an iterator over all partitions of a set with `n` elements, in
  /// lexicographic order of their restricted growth strings.
  pub fn all(n: usize) -> impl Iterator<Item = SetPartition> {
    SetPartitionIter {
      data: Some(SetPartitionIterData {
        current: vec![0; n],
        prefix_max: vec![0; n],
      }),
    }
  }
}

struct SetPartitionIterData {
  // The restricted growth string to be yielded next.
  current: Vec<usize>,
  // `prefix_max[i]` is the maximum of `current[0..=i]`.
  prefix_max: Vec<usize>,
}

struct SetPartitionIter {
  data: Option<SetPartitionIterData>,
}

impl Iterator for SetPartitionIter {
  type Item = SetPartition;

  fn next(&mut self) -> Option<Self::Item> {
    let data = self.data.as_mut()?;
    let result = SetPartition(data.current.clone());

    // Find the right-most position that can be incremented. Position `i` may be
    // incremented if `current[i]` does not exceed the maximum of the elements
    // before it. Position 0 can never be incremented.
    let mut i = data.current.len();
    loop {
      if i <= 1 {
        self.data = None;
        break;
      }
      i -= 1;

      if data.prefix_max[i] == data.prefix_max[i - 1] {
        data.current[i] += 1;
        let m = data.prefix_max[i].max(data.current[i]);
        data.prefix_max[i] = m;
        for j in i + 1..data.current.len() {
          data.current[j] = 0;
          data.prefix_max[j] = m;
        }
        break;
      }
    }

    Some(result)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn all(n: usize) -> Vec<SetPartition> {
    SetPartition::all(n).collect()
  }

  fn is_restricted_growth_string(v: &[usize]) -> bool {
    let mut max: Option<usize> = None;
    for &x in v {
      if x > max.map_or(0, |m| m + 1) {
        return false;
      }
      max = Some(max.map_or(x, |m| m.max(x)));
    }
    true
  }

  // Independently enumerates every partition of an `n`-element set by
  // filtering all `n^n` block assignments down to restricted growth strings,
  // in lexicographic order.
  fn brute_force(n: usize) -> Vec<SetPartition> {
    (0..n.pow(n as u32))
      .map(|mut k| {
        let mut v = vec![0; n];
        for slot in v.iter_mut().rev() {
          *slot = k % n;
          k /= n;
        }
        v
      })
      .filter(|v| is_restricted_growth_string(v))
      .map(SetPartition)
      .collect()
  }

  #[test]
  fn small_instances() {
    assert!(all(0) == vec![SetPartition(vec![])]);
    assert!(all(1) == vec![SetPartition(vec![0])]);
    assert!(all(2) == vec![SetPartition(vec![0, 0]), SetPartition(vec![0, 1])]);
    assert!(
      all(3)
        == vec![
          SetPartition(vec![0, 0, 0]),
          SetPartition(vec![0, 0, 1]),
          SetPartition(vec![0, 1, 0]),
          SetPartition(vec![0, 1, 1]),
          SetPartition(vec![0, 1, 2]),
        ]
    );
    assert!(
      all(4)
        == vec![
          SetPartition(vec![0, 0, 0, 0]),
          SetPartition(vec![0, 0, 0, 1]),
          SetPartition(vec![0, 0, 1, 0]),
          SetPartition(vec![0, 0, 1, 1]),
          SetPartition(vec![0, 0, 1, 2]),
          SetPartition(vec![0, 1, 0, 0]),
          SetPartition(vec![0, 1, 0, 1]),
          SetPartition(vec![0, 1, 0, 2]),
          SetPartition(vec![0, 1, 1, 0]),
          SetPartition(vec![0, 1, 1, 1]),
          SetPartition(vec![0, 1, 1, 2]),
          SetPartition(vec![0, 1, 2, 0]),
          SetPartition(vec![0, 1, 2, 1]),
          SetPartition(vec![0, 1, 2, 2]),
          SetPartition(vec![0, 1, 2, 3]),
        ]
    );
  }

  #[test]
  fn matches_brute_force_enumeration() {
    for n in 0..=6 {
      assert!(all(n) == brute_force(n), "n = {n}");
    }
  }

  #[test]
  fn counts_are_bell_numbers() {
    const BELL: [usize; 11] =
      [1, 1, 2, 5, 15, 52, 203, 877, 4140, 21147, 115975];
    for (n, &expected) in BELL.iter().enumerate() {
      assert_eq!(SetPartition::all(n).count(), expected, "n = {n}");
    }
  }

  #[test]
  fn first_and_last_partitions() {
    for n in 1..=8 {
      let partitions = all(n);
      assert!(partitions.first() == Some(&SetPartition(vec![0; n])));
      assert!(partitions.last() == Some(&SetPartition((0..n).collect())));
    }
  }

  #[test]
  fn iterator_is_fused_after_exhaustion() {
    let mut it = SetPartition::all(3);
    assert_eq!(it.by_ref().count(), 5);
    assert!(it.next().is_none());
    assert!(it.next().is_none());
  }
}
