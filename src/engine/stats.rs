//! The data set behind Sta, Dat, Ave, Sum and s.

#[derive(Debug, Default)]
pub struct Stats {
    data: Vec<f64>,
}

impl Stats {
    pub fn add(&mut self, x: f64) {
        self.data.push(x);
    }

    pub fn data(&self) -> &[f64] {
        &self.data
    }

    fn n(&self) -> f64 {
        self.data.len() as f64
    }

    pub fn sum(&self) -> f64 {
        self.data.iter().sum()
    }

    pub fn sum_sq(&self) -> f64 {
        self.data.iter().map(|x| x * x).sum()
    }

    pub fn mean(&self) -> Option<f64> {
        (!self.data.is_empty()).then(|| self.sum() / self.n())
    }

    pub fn mean_sq(&self) -> Option<f64> {
        (!self.data.is_empty()).then(|| self.sum_sq() / self.n())
    }

    /// Sum of squared distances from the mean; two passes keep it accurate for values far from zero.
    fn spread(&self, mean: f64) -> f64 {
        self.data.iter().map(|x| (x - mean).powi(2)).sum()
    }

    /// Standard deviation of a sample (n - 1); needs two values.
    pub fn std_sample(&self) -> Option<f64> {
        let mean = self.mean().filter(|_| self.data.len() > 1)?;
        Some((self.spread(mean) / (self.n() - 1.0)).sqrt())
    }

    /// Standard deviation of a population (n); needs one value.
    pub fn std_pop(&self) -> Option<f64> {
        let mean = self.mean()?;
        Some((self.spread(mean) / self.n()).sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_four_six() -> Stats {
        let mut s = Stats::default();
        for x in [2.0, 4.0, 6.0] {
            s.add(x);
        }
        s
    }

    #[test]
    fn sums_and_means() {
        let s = two_four_six();
        assert_eq!((s.sum(), s.sum_sq()), (12.0, 56.0));
        assert_eq!(s.mean(), Some(4.0));
        assert!((s.mean_sq().unwrap() - 56.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn deviations() {
        let s = two_four_six();
        assert!((s.std_sample().unwrap() - 2.0).abs() < 1e-12);
        assert!((s.std_pop().unwrap() - (8.0f64 / 3.0).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn small_data_sets() {
        let mut s = Stats::default();
        assert_eq!((s.sum(), s.mean(), s.mean_sq(), s.std_pop()), (0.0, None, None, None));
        s.add(5.0);
        assert_eq!((s.mean(), s.std_pop()), (Some(5.0), Some(0.0)));
        assert_eq!(s.std_sample(), None);
    }
}
