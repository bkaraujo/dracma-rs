//! Operações numéricas sobre fatias (`br.commons.Math`).
//!
//! No Java havia duas estratégias, SIMD (Vector API) e escalar. Aqui as reduções usam [`LANES`] acumuladores
//! independentes, que o compilador vetoriza sem `unsafe` nem `std::arch`; [`scalar`] é o laço sequencial de
//! referência. Reduções de ponto flutuante somam em outra ordem, então o último dígito pode diferir do escalar;
//! `i32` segue a aritmética do Java, com estouro silencioso. `min`/`max` de ponto flutuante ignoram `NaN`.

use std::fmt;

/// Acumuladores independentes das reduções.
pub const LANES: usize = 8;

/// Argumentos que nenhuma operação aceita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    /// Fatia vazia em `min`/`max`.
    Empty,
    /// Fatias de tamanhos diferentes.
    LengthMismatch,
}

impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MathError::Empty => "fatia vazia",
            MathError::LengthMismatch => "fatias de tamanhos diferentes",
        })
    }
}

impl std::error::Error for MathError {}

/// Os tipos das operações: `f64`, `f32` e `i32`.
pub trait Element: Copy + PartialOrd + private::Sealed {
    /// Zero.
    const ZERO: Self;
    /// Soma (com estouro silencioso nos inteiros).
    fn add(self, other: Self) -> Self;
    /// Subtração (com estouro silencioso nos inteiros).
    fn sub(self, other: Self) -> Self;
    /// Produto (com estouro silencioso nos inteiros).
    fn mul(self, other: Self) -> Self;
    /// O menor.
    fn min(self, other: Self) -> Self;
    /// O maior.
    fn max(self, other: Self) -> Self;
}

mod private {
    pub trait Sealed {}
    impl Sealed for f64 {}
    impl Sealed for f32 {}
    impl Sealed for i32 {}
}

macro_rules! float_element {
    ($($t:ty),*) => {$(
        impl Element for $t {
            const ZERO: Self = 0.0;
            fn add(self, other: Self) -> Self { self + other }
            fn sub(self, other: Self) -> Self { self - other }
            fn mul(self, other: Self) -> Self { self * other }
            fn min(self, other: Self) -> Self { <$t>::min(self, other) }
            fn max(self, other: Self) -> Self { <$t>::max(self, other) }
        }
    )*};
}

float_element!(f64, f32);

impl Element for i32 {
    const ZERO: Self = 0;
    fn add(self, other: Self) -> Self {
        self.wrapping_add(other)
    }
    fn sub(self, other: Self) -> Self {
        self.wrapping_sub(other)
    }
    fn mul(self, other: Self) -> Self {
        self.wrapping_mul(other)
    }
    fn min(self, other: Self) -> Self {
        Ord::min(self, other)
    }
    fn max(self, other: Self) -> Self {
        Ord::max(self, other)
    }
}

fn reduce<T: Element>(values: &[T], init: T, step: impl Fn(T, T) -> T) -> T {
    let mut lanes = [init; LANES];
    let (chunks, rest) = values.as_chunks::<LANES>();
    for chunk in chunks {
        for (lane, &value) in lanes.iter_mut().zip(chunk) {
            *lane = step(*lane, value);
        }
    }
    let total = lanes.into_iter().fold(init, &step);
    rest.iter().fold(total, |acc, &value| step(acc, value))
}

fn same(lengths: &[usize]) -> Result<(), MathError> {
    if lengths.windows(2).all(|pair| pair[0] == pair[1]) {
        Ok(())
    } else {
        Err(MathError::LengthMismatch)
    }
}

fn zip_into<T: Element>(
    a: &[T],
    b: &[T],
    out: &mut [T],
    op: impl Fn(T, T) -> T,
) -> Result<(), MathError> {
    same(&[a.len(), b.len(), out.len()])?;
    for ((target, &x), &y) in out.iter_mut().zip(a).zip(b) {
        *target = op(x, y);
    }
    Ok(())
}

/// A soma de `values`.
pub fn sum<T: Element>(values: &[T]) -> T {
    reduce(values, T::ZERO, T::add)
}

/// O menor de `values`.
pub fn min<T: Element>(values: &[T]) -> Result<T, MathError> {
    let first = *values.first().ok_or(MathError::Empty)?;
    Ok(reduce(values, first, T::min))
}

/// O maior de `values`.
pub fn max<T: Element>(values: &[T]) -> Result<T, MathError> {
    let first = *values.first().ok_or(MathError::Empty)?;
    Ok(reduce(values, first, T::max))
}

/// O produto escalar de `a` e `b`.
pub fn dot<T: Element>(a: &[T], b: &[T]) -> Result<T, MathError> {
    same(&[a.len(), b.len()])?;
    let mut lanes = [T::ZERO; LANES];
    let (chunks_a, rest_a) = a.as_chunks::<LANES>();
    let (chunks_b, rest_b) = b.as_chunks::<LANES>();
    for (ca, cb) in chunks_a.iter().zip(chunks_b) {
        for ((lane, &x), &y) in lanes.iter_mut().zip(ca).zip(cb) {
            *lane = lane.add(x.mul(y));
        }
    }
    let total = lanes.into_iter().fold(T::ZERO, T::add);
    Ok(rest_a
        .iter()
        .zip(rest_b)
        .fold(total, |acc, (&x, &y)| acc.add(x.mul(y))))
}

/// `out[i] = a[i] + b[i]`.
pub fn add<T: Element>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), MathError> {
    zip_into(a, b, out, T::add)
}

/// `out[i] = a[i] - b[i]`.
pub fn sub<T: Element>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), MathError> {
    zip_into(a, b, out, T::sub)
}

/// `out[i] = a[i] * b[i]`.
pub fn mul<T: Element>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), MathError> {
    zip_into(a, b, out, T::mul)
}

/// `out[i] = a[i] * k`.
pub fn scale<T: Element>(a: &[T], k: T, out: &mut [T]) -> Result<(), MathError> {
    same(&[a.len(), out.len()])?;
    for (target, &x) in out.iter_mut().zip(a) {
        *target = x.mul(k);
    }
    Ok(())
}

/// Laços sequenciais de referência, na ordem em que os valores aparecem.
pub mod scalar {
    use super::{Element, MathError};

    /// A soma de `values`, da esquerda para a direita.
    pub fn sum<T: Element>(values: &[T]) -> T {
        values.iter().fold(T::ZERO, |acc, &x| acc.add(x))
    }

    /// O menor de `values`.
    pub fn min<T: Element>(values: &[T]) -> Result<T, MathError> {
        let first = *values.first().ok_or(MathError::Empty)?;
        Ok(values.iter().fold(first, |acc, &x| acc.min(x)))
    }

    /// O maior de `values`.
    pub fn max<T: Element>(values: &[T]) -> Result<T, MathError> {
        let first = *values.first().ok_or(MathError::Empty)?;
        Ok(values.iter().fold(first, |acc, &x| acc.max(x)))
    }

    /// O produto escalar de `a` e `b`, da esquerda para a direita.
    pub fn dot<T: Element>(a: &[T], b: &[T]) -> Result<T, MathError> {
        super::same(&[a.len(), b.len()])?;
        Ok(a.iter()
            .zip(b)
            .fold(T::ZERO, |acc, (&x, &y)| acc.add(x.mul(y))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [usize; 7] = [1, 3, 7, 16, 17, 100, 1003];

    /// Gerador determinístico (LCG) para os testes.
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as u32
        }

        fn int(&mut self, bound: i32) -> i32 {
            (self.next() % (2 * bound as u32)) as i32 - bound
        }
    }

    #[test]
    fn doubles_match_the_scalar_loop() {
        let mut random = Random(1);
        for n in SIZES {
            let a: Vec<f64> = (0..n).map(|_| f64::from(random.int(100)) + 0.25).collect();
            let b: Vec<f64> = (0..n).map(|_| f64::from(random.int(100)) - 0.5).collect();
            assert!((sum(&a) - scalar::sum(&a)).abs() < 1e-6);
            assert!((dot(&a, &b).unwrap() - scalar::dot(&a, &b).unwrap()).abs() < 1e-6);
            assert_eq!(min(&a), scalar::min(&a));
            assert_eq!(max(&a), scalar::max(&a));
            let mut out = vec![0.0; n];
            add(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x + y)
            );
            sub(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x - y)
            );
            mul(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x * y)
            );
            scale(&a, 2.5, &mut out).unwrap();
            assert!(out.iter().zip(&a).all(|(o, x)| *o == x * 2.5));
        }
    }

    /// Números inteiros: a ordem da redução não muda o resultado.
    #[test]
    fn floats_agree_exactly_with_whole_numbers() {
        let mut random = Random(2);
        for n in SIZES {
            let a: Vec<f32> = (0..n).map(|_| random.int(100) as f32).collect();
            let b: Vec<f32> = (0..n).map(|_| random.int(100) as f32).collect();
            assert_eq!(sum(&a), scalar::sum(&a));
            assert_eq!(dot(&a, &b), scalar::dot(&a, &b));
            assert_eq!(min(&a), scalar::min(&a));
            assert_eq!(max(&a), scalar::max(&a));
            let mut out = vec![0.0; n];
            add(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x + y)
            );
            mul(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x * y)
            );
        }
    }

    #[test]
    fn ints_overflow_like_java() {
        let mut random = Random(3);
        for n in SIZES {
            let a: Vec<i32> = (0..n).map(|_| random.next() as i32).collect();
            let b: Vec<i32> = (0..n).map(|_| random.next() as i32).collect();
            assert_eq!(sum(&a), scalar::sum(&a));
            assert_eq!(min(&a), scalar::min(&a));
            assert_eq!(max(&a), scalar::max(&a));
            let mut out = vec![0; n];
            add(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x.wrapping_add(*y))
            );
            mul(&a, &b, &mut out).unwrap();
            assert!(
                out.iter()
                    .zip(a.iter().zip(&b))
                    .all(|(o, (x, y))| *o == x.wrapping_mul(*y))
            );
        }
        assert_eq!(sum(&[i32::MAX, 1]), i32::MIN);
    }

    #[test]
    fn rejects_empty_and_mismatched() {
        assert_eq!(min::<f64>(&[]), Err(MathError::Empty));
        assert_eq!(max::<i32>(&[]), Err(MathError::Empty));
        assert_eq!(dot(&[0.0; 2], &[0.0; 3]), Err(MathError::LengthMismatch));
        assert_eq!(dot(&[0.0f32; 1], &[0.0; 2]), Err(MathError::LengthMismatch));
        assert_eq!(
            add(&[0; 2], &[0; 2], &mut [0; 3]),
            Err(MathError::LengthMismatch)
        );
        assert_eq!(sum::<f64>(&[]), 0.0);
    }
}
