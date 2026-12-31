use std::collections::HashMap;

use magnus::{function, method, prelude::*, Error, Ruby};
use rgsafemath_core::{
    beta_inc_certified, beta_quantile_certified, dot2 as rgsm_dot2, exp_certified, fused_norm_dot,
    ln1p_certified, ln_beta_certified, ln_certified, normal_quantile_certified, repro_dot,
    repro_sum,
};

const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;

/// FNV-1a as `LinearModel.bucket`: process-stable, not `String#hash`.
fn bucket(feature: String, buckets: i64) -> Result<i64, Error> {
    let n = usize_arg(buckets, "buckets")?;
    if n == 0 {
        return Err(Error::new(
            exception_arg_error(),
            "buckets must be positive",
        ));
    }
    Ok((fnv1a(feature.as_bytes()) as usize % n) as i64)
}

/// Order-independent reproducible inner product via `rgsafemath-core`.
fn dot(left: Vec<f64>, right: Vec<f64>) -> Result<f64, Error> {
    check_equal_len(left.len(), right.len())?;
    Ok(repro_dot(&left, &right))
}

/// Compensated `dot2` inner product via `rgsafemath-core`.
fn dot2(left: Vec<f64>, right: Vec<f64>) -> Result<f64, Error> {
    check_equal_len(left.len(), right.len())?;
    Ok(rgsm_dot2(&left, &right))
}

/// Single-pass overflow-free cosine similarity via `fused_norm_dot`.
fn cosine(left: Vec<f64>, right: Vec<f64>) -> Result<f64, Error> {
    check_equal_len(left.len(), right.len())?;
    if left.is_empty() {
        return Ok(0.0);
    }
    let (norm_left, norm_right, inner) = fused_norm_dot(&left, &right);
    if norm_left == 0.0 || norm_right == 0.0 {
        return Ok(0.0);
    }
    Ok((inner / norm_left) / norm_right)
}

/// Certified log-beta function `ln B(a, b)` via `rgsafemath-core`.
fn ln_beta(a: f64, b: f64) -> f64 {
    ln_beta_certified(a, b)
}

/// Certified incomplete-beta front factor `x^a * (1 - x)^b / B(a, b)`.
fn beta_front_factor(x: f64, a: f64, b: f64) -> f64 {
    let exponent = repro_sum(&[
        a * ln_certified(x),
        b * ln1p_certified(-x),
        -ln_beta_certified(a, b),
    ]);
    exp_certified(exponent)
}

/// Certified regularized incomplete beta function `I_x(a, b)`.
fn beta_cdf(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    beta_inc_certified(a, b, x, 1.0 - x).0
}

/// Certified Beta distribution quantile `I_x^{-1}(a, b) = p`.
fn beta_quantile(p: f64, a: f64, b: f64) -> f64 {
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    beta_quantile_certified(a, b, p, 1.0 - p).0
}

/// Certified standard normal quantile `Phi^{-1}(p)`.
fn normal_quantile(p: f64) -> f64 {
    normal_quantile_certified(p)
}

fn check_equal_len(left: usize, right: usize) -> Result<(), Error> {
    if left != right {
        return Err(Error::new(
            exception_arg_error(),
            format!("vectors of different lengths ({left} != {right})"),
        ));
    }
    Ok(())
}

fn fnv1a(bytes: &[u8]) -> u32 {
    fnv1a_from(FNV_OFFSET, bytes)
}

fn fnv1a_from(mut hash: u32, bytes: &[u8]) -> u32 {
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[magnus::wrap(class = "Vangrail::Native::Table")]
struct Table {
    weights: Vec<f64>,
}

impl Table {
    fn new(weights: Vec<f64>) -> Self {
        Self { weights }
    }

    /// Hashed bag + reproducible dot product. `words` are already stemmed;
    /// `normalised` is already NFKC-folded. Those stay in Ruby so train and
    /// serve cannot drift.
    fn score(
        &self,
        bias: f64,
        buckets: i64,
        stride: i64,
        words: Vec<String>,
        normalised: String,
    ) -> Result<f64, Error> {
        let buckets = usize_arg(buckets, "buckets")?;
        let stride = usize_arg(stride, "stride")?;
        if buckets == 0 || self.weights.len() != buckets {
            return Err(Error::new(
                exception_arg_error(),
                format!(
                    "weights.size ({}) != buckets ({buckets})",
                    self.weights.len()
                ),
            ));
        }
        if stride == 0 {
            return Err(Error::new(exception_arg_error(), "stride must be positive"));
        }

        let mut acc = HashMap::<usize, f64>::new();
        let mut word_counts = HashMap::<&str, u8>::with_capacity(words.len());
        for word in &words {
            let count = word_counts.entry(word.as_str()).or_insert(0);
            if *count < 3 {
                *count += 1;
                add_bucket(&mut acc, fnv1a(word.as_bytes()) as usize % buckets);
            }
        }

        let mut pair_counts = HashMap::<(&str, &str), u8>::with_capacity(words.len());
        for pair in words.windows(2) {
            let key = (pair[0].as_str(), pair[1].as_str());
            let count = pair_counts.entry(key).or_insert(0);
            if *count < 3 {
                *count += 1;
                add_bucket(&mut acc, pair_bucket(key.0, key.1, buckets));
            }
        }

        let chars: Vec<char> = normalised.chars().collect();
        if chars.len() > 4 {
            let mut gram_counts = HashMap::<[char; 4], u8>::with_capacity(chars.len() / stride);
            for window in chars.windows(4).step_by(stride) {
                let gram = [window[0], window[1], window[2], window[3]];
                let count = gram_counts.entry(gram).or_insert(0);
                if *count < 3 {
                    *count += 1;
                    add_bucket(&mut acc, character_bucket(gram, buckets));
                }
            }
        }

        let mut active_weights = Vec::with_capacity(acc.len() + 1);
        let mut active_values = Vec::with_capacity(acc.len() + 1);
        active_weights.push(bias);
        active_values.push(1.0);
        for (index, value) in acc {
            active_weights.push(self.weights[index]);
            active_values.push(value);
        }
        Ok(repro_dot(&active_weights, &active_values))
    }
}

fn add_bucket(acc: &mut HashMap<usize, f64>, index: usize) {
    *acc.entry(index).or_insert(0.0) += 1.0;
}

fn pair_bucket(left: &str, right: &str, buckets: usize) -> usize {
    let hash = fnv1a_from(FNV_OFFSET, left.as_bytes());
    let hash = fnv1a_from(hash, b" ");
    fnv1a_from(hash, right.as_bytes()) as usize % buckets
}

fn character_bucket(gram: [char; 4], buckets: usize) -> usize {
    let mut hash = fnv1a_from(FNV_OFFSET, b"c:");
    let mut buffer = [0_u8; 4];
    for character in gram {
        hash = fnv1a_from(hash, character.encode_utf8(&mut buffer).as_bytes());
    }
    hash as usize % buckets
}

fn exception_arg_error() -> magnus::ExceptionClass {
    Ruby::get()
        .expect("not on a Ruby thread")
        .exception_arg_error()
}

fn usize_arg(value: i64, name: &str) -> Result<usize, Error> {
    usize::try_from(value).map_err(|_| {
        Error::new(
            exception_arg_error(),
            format!("{name} must be a non-negative integer"),
        )
    })
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Vangrail")?.define_module("Native")?;
    module.define_singleton_method("bucket", function!(bucket, 2))?;
    module.define_singleton_method("dot", function!(dot, 2))?;
    module.define_singleton_method("dot2", function!(dot2, 2))?;
    module.define_singleton_method("cosine", function!(cosine, 2))?;
    module.define_singleton_method("ln_beta", function!(ln_beta, 2))?;
    module.define_singleton_method("beta_front_factor", function!(beta_front_factor, 3))?;
    module.define_singleton_method("beta_cdf", function!(beta_cdf, 3))?;
    module.define_singleton_method("beta_quantile", function!(beta_quantile, 3))?;
    module.define_singleton_method("normal_quantile", function!(normal_quantile, 1))?;

    let class = module.define_class("Table", ruby.class_object())?;
    class.define_singleton_method("new", function!(Table::new, 1))?;
    class.define_method("score", method!(Table::score, 5))?;
    Ok(())
}
