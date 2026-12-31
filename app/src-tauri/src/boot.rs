//! How the app starts (AUDIT S4, task R.16.3): a list of named steps, run in
//! order. A step that fails ends the start and says which one it was. The
//! runner knows nothing of Tauri, so the order and each failure are tested
//! with a plain context; the real steps are in `steps.rs`.

mod steps;

pub use steps::start;

use tracker_store::StoreError;

use crate::startup;

/// Why a step failed.
#[derive(Debug)]
pub enum Failure {
    /// The database could not be backed up or opened: the user gets the
    /// message box of `startup.rs`.
    Database(startup::Step, StoreError),
    /// Anything else; Tauri shows it.
    Other(Box<dyn std::error::Error>),
}

pub type StepResult = Result<(), Failure>;

impl<E: std::error::Error + 'static> From<E> for Failure {
    fn from(e: E) -> Self {
        Failure::Other(Box::new(e))
    }
}

/// What a step does: something that can fail, or something that cannot.
pub enum Action<C> {
    Try(fn(&mut C) -> StepResult),
    Do(fn(&mut C)),
}

/// One named step of the start, working on the context `C`.
pub struct Step<C> {
    pub name: &'static str,
    pub action: Action<C>,
}

/// A failed start: the step and why.
#[derive(Debug)]
pub struct Failed {
    pub step: &'static str,
    pub failure: Failure,
}

/// Runs the steps in order; the first that fails ends the start, so the
/// steps after it never run.
pub fn run_all<C>(steps: &[Step<C>], ctx: &mut C) -> Result<(), Failed> {
    for step in steps {
        tracing::info!(step = step.name, "starting");
        let result = match step.action {
            Action::Try(run) => run(ctx),
            Action::Do(run) => {
                run(ctx);
                Ok(())
            }
        };
        result.map_err(|failure| Failed {
            step: step.name,
            failure,
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names of the steps that ran.
    type Ran = Vec<&'static str>;

    fn ok(name: &'static str) -> Step<Ran> {
        Step {
            name,
            action: Action::Do(|ran| ran.push("ok")),
        }
    }

    fn failing(name: &'static str) -> Step<Ran> {
        Step {
            name,
            action: Action::Try(|ran| {
                ran.push("failed");
                Err(Failure::Other("broken".into()))
            }),
        }
    }

    #[test]
    fn steps_run_in_the_order_of_the_list() {
        let steps = [
            Step::<Ran> {
                name: "one",
                action: Action::Do(|r| r.push("one")),
            },
            Step::<Ran> {
                name: "two",
                action: Action::Do(|r| r.push("two")),
            },
            Step::<Ran> {
                name: "three",
                action: Action::Do(|r| r.push("three")),
            },
        ];
        let mut ran = Ran::new();
        run_all(&steps, &mut ran).expect("all pass");
        assert_eq!(ran, ["one", "two", "three"]);
    }

    #[test]
    fn a_failing_step_ends_the_start_and_is_named() {
        for bad in 0..4 {
            let steps: Vec<_> = ["a", "b", "c", "d"]
                .into_iter()
                .enumerate()
                .map(|(i, n)| if i == bad { failing(n) } else { ok(n) })
                .collect();
            let mut ran = Ran::new();
            let failed = run_all(&steps, &mut ran).expect_err("must fail");
            assert_eq!(failed.step, steps[bad].name);
            assert_eq!(ran.len(), bad + 1, "nothing after the failing step runs");
            assert_eq!(ran.last(), Some(&"failed"));
        }
    }

    #[test]
    fn a_database_failure_keeps_its_step_for_the_message() {
        let steps = [Step::<Ran> {
            name: "database",
            action: Action::Try(|_| {
                let e = StoreError::from(tracker_base::Error::Invariant("disk".into()));
                Err(Failure::Database(startup::Step::Open, e))
            }),
        }];
        let failed = run_all(&steps, &mut Ran::new()).expect_err("fails");
        assert!(matches!(
            failed.failure,
            Failure::Database(startup::Step::Open, _)
        ));
    }

    #[test]
    fn the_real_start_goes_in_this_order() {
        let names: Vec<_> = steps::steps().iter().map(|s| s.name).collect();
        assert_eq!(
            names,
            [
                "data folder",
                "old folder",
                "logging",
                "backup",
                "database",
                "autostart",
                "browser",
                "overlay",
                "live",
                "tray",
                "window",
                "restart"
            ]
        );
    }
}
