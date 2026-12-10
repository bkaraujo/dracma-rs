//! A porta da transação de banco: os casos de uso que escrevem rodam o trabalho dentro de uma, sem saber de SQL.

use crate::domain::AccountingResult;
use br_commons::business::BusinessError;

/// Roda trabalho numa transação: abre uma ou participa da aberta (propagação REQUIRED). `Err` reverte.
pub trait Transactions: Send + Sync {
    /// Roda `work` numa transação.
    ///
    /// # Errors
    /// O erro de `work`, ou falha ao abrir ou comitar.
    fn run(&self, work: &mut dyn FnMut() -> AccountingResult<()>) -> AccountingResult<()>;
}

/// [`Transactions::run`] com valor de retorno.
///
/// # Errors
/// O erro de `work`, ou falha ao abrir ou comitar.
pub fn in_transaction<T>(
    transactions: &dyn Transactions,
    work: impl FnOnce() -> AccountingResult<T>,
) -> AccountingResult<T> {
    let mut work = Some(work);
    let mut value = None;
    transactions.run(&mut || match work.take() {
        Some(work) => work().map(|result| value = Some(result)),
        None => Ok(()),
    })?;
    value.ok_or_else(|| {
        BusinessError::Infrastructure("the transaction did not run its work".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Roda o trabalho direto, contando as transações.
    struct Direct(std::sync::atomic::AtomicUsize);

    impl Transactions for Direct {
        fn run(&self, work: &mut dyn FnMut() -> AccountingResult<()>) -> AccountingResult<()> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            work()
        }
    }

    #[test]
    fn the_value_of_the_work_comes_back_and_its_error_too() {
        let direct = Direct(Default::default());
        assert_eq!(in_transaction(&direct, || Ok(7)), Ok(7));
        let failed: AccountingResult<i32> = in_transaction(&direct, || {
            Err(BusinessError::Infrastructure("x".to_owned()))
        });
        assert_eq!(failed, Err(BusinessError::Infrastructure("x".to_owned())));
        assert_eq!(direct.0.load(std::sync::atomic::Ordering::Relaxed), 2);
    }

    #[test]
    fn work_that_never_ran_is_an_error() {
        struct Skip;
        impl Transactions for Skip {
            fn run(&self, _: &mut dyn FnMut() -> AccountingResult<()>) -> AccountingResult<()> {
                Ok(())
            }
        }
        let ran = Cell::new(false);
        assert!(
            in_transaction(&Skip, || {
                ran.set(true);
                Ok(())
            })
            .is_err()
        );
        assert!(!ran.get());
    }
}
