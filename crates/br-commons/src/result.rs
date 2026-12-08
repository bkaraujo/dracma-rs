//! Erros como valores: `br.commons.Result` do Java é o [`std::result::Result`].
//!
//! | Java                    | Rust                                   |
//! |-------------------------|----------------------------------------|
//! | `Result.success(v)`     | `Ok(v)`                                |
//! | `Result.success()`      | `Ok(())`                               |
//! | `Result.failure(e)`     | `Err(e)`                               |
//! | `isSuccess`/`isFailure` | `is_ok`/`is_err`                       |
//! | `get`/`getOrThrow`      | `?` (ou `expect` só onde falha é bug)  |
//! | `getOrElse(v)`          | `unwrap_or(v)` / `unwrap_or_else(f)`   |
//! | `map`/`flatMap`         | `map`/`and_then`                       |
//! | `mapFailure`            | `map_err`                              |
//! | `ifSuccess`/`ifFailure` | `inspect`/`inspect_err`                |
//! | `recover`               | [`ResultExt::recover`]                 |

/// O que o [`Result`] do Java tinha e o da `std` não tem.
pub trait ResultExt<T, E> {
    /// Troca a falha por um sucesso calculado a partir do erro; o sucesso passa intacto.
    fn recover(self, recovery: impl FnOnce(E) -> T) -> Result<T, E>;
}

impl<T, E> ResultExt<T, E> for Result<T, E> {
    fn recover(self, recovery: impl FnOnce(E) -> T) -> Result<T, E> {
        Ok(self.unwrap_or_else(recovery))
    }
}

#[cfg(test)]
#[allow(
    clippy::unnecessary_literal_unwrap,
    clippy::unnecessary_lazy_evaluations,
    clippy::bind_instead_of_map
)]
mod tests {
    use super::ResultExt;
    use std::cell::Cell;

    fn failure() -> Result<i32, String> {
        Err("err".to_owned())
    }

    #[test]
    fn success_and_failure_are_told_apart() {
        let success: Result<i32, String> = Ok(42);
        assert!(success.is_ok() && !success.is_err());
        assert!(failure().is_err() && !failure().is_ok());
        let unit: Result<(), String> = Ok(());
        assert_eq!(unit, Ok(()));
    }

    #[test]
    fn fallbacks_apply_only_to_failures() {
        assert_eq!(Ok::<i32, String>(5).unwrap_or(99), 5);
        assert_eq!(failure().unwrap_or(99), 99);
        assert_eq!(Ok::<i32, String>(5).unwrap_or_else(|_| 99), 5);
        assert_eq!(failure().unwrap_or_else(|_| 99), 99);
    }

    #[test]
    fn map_and_and_then_keep_the_failure() {
        assert_eq!(
            Ok::<i32, String>(10).map(|v| v.to_string()),
            Ok("10".to_owned())
        );
        assert_eq!(failure().map(|v| v.to_string()), Err("err".to_owned()));
        assert_eq!(
            Ok::<i32, String>(10).and_then(|v| Ok::<String, String>(v.to_string())),
            Ok("10".to_owned())
        );
        assert!(
            failure()
                .and_then(|v| Ok::<String, String>(v.to_string()))
                .is_err()
        );
        assert_eq!(failure().map_err(|e| e.len()), Err(3));
    }

    #[test]
    fn recover_turns_a_failure_into_success() {
        assert_eq!(failure().recover(|_| -1), Ok(-1));
        assert_eq!(Ok::<i32, String>(42).recover(|_| -1), Ok(42));
    }

    #[test]
    fn inspections_run_on_their_side_only() {
        let called = Cell::new(0);
        let _ = Ok::<i32, String>(1).inspect(|_| called.set(called.get() + 1));
        let _ = failure().inspect(|_| called.set(called.get() + 10));
        let _ = failure().inspect_err(|_| called.set(called.get() + 100));
        let _ = Ok::<i32, String>(1).inspect_err(|_| called.set(called.get() + 1000));
        assert_eq!(called.get(), 101);
    }
}
