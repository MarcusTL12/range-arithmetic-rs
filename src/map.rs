use std::ops::Index;

#[derive(Debug, Clone, Default)]
pub struct RangeMap {
    pub ranges: Vec<([i64; 2], i64)>,
}

impl RangeMap {
    pub fn new() -> Self {
        RangeMap {
            ranges: vec![([i64::MIN, i64::MAX], 0)],
        }
    }

    pub fn clear(&mut self) {
        self.ranges.clear();
        self.ranges.push(([i64::MIN, i64::MAX], 0));
    }

    fn find_point(&self, x: i64) -> usize {
        use std::cmp::Ordering::*;
        self.ranges
            .binary_search_by(|&([a, b], _)| {
                if x < a {
                    Greater
                } else if b < x {
                    Less
                } else {
                    Equal
                }
            })
            .unwrap()
    }

    pub fn set_range(&mut self, [mut a, mut b]: [i64; 2], v: i64) {
        let mut i = self.find_point(a);
        let mut j = self.find_point(b);

        if self.ranges[i].1 == v {
            a = self.ranges[i].0[0];
        }
        if let Some(k) = i.checked_sub(1)
            && self.ranges[k].1 == v
            && a == self.ranges[i].0[0]
        {
            i = k;
            a = self.ranges[i].0[0];
        }

        if self.ranges[j].1 == v {
            b = self.ranges[j].0[1];
        }
        if let Some(([_, rend], rv)) = self.ranges.get(j + 1)
            && *rv == v
            && b == self.ranges[j].0[1]
        {
            j += 1;
            b = *rend;
        }

        if i == j {
            let ([r1, r2], rv) = self.ranges[i];

            self.ranges[i] = ([a, b], v);
            if b < r2 && rv != v {
                self.ranges.insert(i + 1, ([b + 1, r2], rv));
            }
            if a > r1 && rv != v {
                self.ranges.insert(i, ([r1, a - 1], rv));
            }
        } else {
            debug_assert!(i < j);

            let ([r1, _], r1v) = self.ranges[i];
            let ([_, r2], r2v) = self.ranges[j];

            self.ranges[i] = ([a, b], v);

            if b < r2 && r2v != v {
                self.ranges[i + 1] = ([b + 1, r2], r2v);
                self.ranges.drain(i + 2..=j);
            } else {
                self.ranges.drain(i + 1..=j);
            }

            if a > r1 && r1v != v {
                self.ranges.insert(i, ([r1, a - 1], r1v));
            }
        }
    }

    pub fn add_range(&mut self, [a, b]: [i64; 2], v: i64) {
        let i = self.find_point(a);
        let j = self.find_point(b);

        if i == j {
            let ([r1, r2], rv) = self.ranges[i];

            self.ranges[i] = ([a, b], rv + v);
            if b < r2 {
                self.ranges.insert(i + 1, ([b + 1, r2], rv));
            } else if let Some(([_, rend], rv)) = self.ranges.get(j + 1)
                && *rv == self.ranges[j].1
            {
                self.ranges[j].0[1] = *rend;
                self.ranges.remove(j + 1);
            }
            if a > r1 {
                self.ranges.insert(i, ([r1, a - 1], rv));
            } else if let Some(([_, _], rv)) =
                i.checked_sub(1).map(|k| self.ranges[k])
                && rv == self.ranges[i].1
            {
                self.ranges[i - 1].0[1] = self.ranges[i].0[1];
                self.ranges.remove(i);
            }
        } else {
            debug_assert!(i < j);

            let ([r1, _], r1v) = self.ranges[i];
            let ([_, r2], r2v) = self.ranges[j];

            self.ranges[i].0[0] = a;
            self.ranges[j].0[1] = b;

            for (_, rv) in &mut self.ranges[i..=j] {
                *rv += v;
            }

            if b < r2 {
                if r2v == self.ranges[j].1 {
                    self.ranges[j].0[1] = r2;
                } else {
                    self.ranges.insert(j + 1, ([b + 1, r2], r2v));
                }
            } else if let Some(([_, rend], rv)) = self.ranges.get(j + 1)
                && *rv == self.ranges[j].1
            {
                self.ranges[j].0[1] = *rend;
                self.ranges.remove(j + 1);
            }
            if a > r1 {
                if r1v == self.ranges[i].1 {
                    self.ranges[i].0[0] = r1;
                } else {
                    self.ranges.insert(i, ([r1, a - 1], r1v));
                }
            } else if let Some(([_, _], rv)) =
                i.checked_sub(1).map(|k| self.ranges[k])
                && rv == self.ranges[i].1
            {
                self.ranges[i - 1].0[1] = self.ranges[i].0[1];
                self.ranges.remove(i);
            }
        }
    }

    pub fn simplify(&mut self) {
        for i in (1..self.ranges.len()).rev() {
            if self.ranges[i - 1].1 == self.ranges[i].1 {
                self.ranges[i - 1].0[1] = self.ranges[i].0[1];
                self.ranges.remove(i);
            }
        }
    }
}

impl Index<i64> for RangeMap {
    type Output = i64;

    fn index(&self, x: i64) -> &i64 {
        &self.ranges[self.find_point(x)].1
    }
}

#[cfg(test)]
mod tests {
    use crate::map::RangeMap;

    #[test]
    fn test1() {
        let mut m = RangeMap::new();

        m.set_range([-3, 5], 7);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -4], 0),
                ([-3, 5], 7),
                ([6, 9223372036854775807], 0)
            ]
        );
        m.set_range([10, 20], 3);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -4], 0),
                ([-3, 5], 7),
                ([6, 9], 0),
                ([10, 20], 3),
                ([21, 9223372036854775807], 0)
            ]
        );
        m.set_range([3, 12], 5);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -4], 0),
                ([-3, 2], 7),
                ([3, 12], 5),
                ([13, 20], 3),
                ([21, 9223372036854775807], 0)
            ]
        );
        m.set_range([-1, 10], 7);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -4], 0),
                ([-3, 10], 7),
                ([11, 12], 5),
                ([13, 20], 3),
                ([21, 9223372036854775807], 0)
            ]
        );
        m.set_range([-1, 15], 3);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -4], 0),
                ([-3, -2], 7),
                ([-1, 20], 3),
                ([21, 9223372036854775807], 0)
            ]
        );
        m.set_range([-5, 25], 0);
        assert_eq!(
            m.ranges,
            vec![([-9223372036854775808, 9223372036854775807], 0)]
        );
    }

    #[test]
    fn test_merge() {
        let mut m = RangeMap::new();

        m.set_range([-3, 5], 7);
        m.set_range([6, 10], 7);
        m.set_range([-10, -2], 7);
        assert_eq!(
            m.ranges,
            vec![
                ([-9223372036854775808, -11], 0),
                ([-10, 10], 7),
                ([11, 9223372036854775807], 0)
            ]
        );
    }

    #[test]
    fn test2() {
        let mut m = RangeMap::new();

        m.add_range([-3, 5], 2);
        println!("{m:?}");
        m.add_range([-1, 10], 3);
        println!("{m:?}");
        m.add_range([-10, 20], 7);
        println!("{m:?}");
        m.add_range([-10, -2], 3);
        println!("{m:?}");
        m.add_range([-3, 5], -2);
        println!("{m:?}");
    }
}
