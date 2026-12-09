//! Ciclo de vida e árvore de módulos (`br.commons.module`).
//!
//! `Lifecycle` vira trait; a composição é explícita: o [`Module`] é dono das dependências e do ciclo de vida.

use crate::business::BusinessError;
use crate::chrono::time;
use std::sync::atomic::{AtomicU64, Ordering};

/// Algo que sobe e desce com a aplicação.
pub trait Lifecycle: Send {
    /// Sobe; o padrão não faz nada.
    fn initialize(&mut self) -> Result<(), BusinessError> {
        Ok(())
    }

    /// Desce; o padrão não faz nada.
    fn terminate(&mut self) -> Result<(), BusinessError> {
        Ok(())
    }

    /// Nome para o log.
    fn name(&self) -> String {
        std::any::type_name_of_val(self).to_owned()
    }
}

/// Identifica um módulo anexado, para [`Module::detach`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModuleId(u64);

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Árvore de [`Lifecycle`]s: as dependências sobem em ordem e depois o próprio ciclo de vida; [`Module::terminate`]
/// desfaz só o que subiu, em ordem inversa. A primeira falha de `initialize` interrompe o resto; `terminate`
/// continua após uma falha e devolve a primeira.
pub struct Module {
    id: ModuleId,
    lifecycle: Option<Box<dyn Lifecycle>>,
    dependencies: Vec<Dependency>,
    running: bool,
}

struct Dependency {
    module: Module,
    /// `initialize` rodou, mesmo que tenha falhado: um módulo termina só o que ele mesmo subiu.
    started: bool,
}

impl Default for Module {
    fn default() -> Self {
        Self {
            id: ModuleId(NEXT_ID.fetch_add(1, Ordering::Relaxed)),
            lifecycle: None,
            dependencies: Vec::new(),
            running: false,
        }
    }
}

impl Module {
    /// Módulo sem ciclo de vida próprio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Módulo que roda `lifecycle` depois das dependências.
    pub fn of(lifecycle: impl Lifecycle + 'static) -> Self {
        let mut module = Self::new();
        module.set_lifecycle(lifecycle);
        module
    }

    /// Identidade deste módulo.
    pub fn id(&self) -> ModuleId {
        self.id
    }

    /// Anexa uma dependência (sobe antes deste módulo).
    pub fn attach(&mut self, module: Module) -> ModuleId {
        let id = module.id;
        self.dependencies.push(Dependency {
            module,
            started: false,
        });
        id
    }

    /// Desanexa uma dependência.
    pub fn detach(&mut self, id: ModuleId) -> Option<Module> {
        let index = self.dependencies.iter().position(|d| d.module.id == id)?;
        Some(self.dependencies.remove(index).module)
    }

    /// Troca o ciclo de vida.
    pub fn set_lifecycle(&mut self, lifecycle: impl Lifecycle + 'static) {
        self.lifecycle = Some(Box::new(lifecycle));
    }

    /// Se há ciclo de vida próprio.
    pub fn has_lifecycle(&self) -> bool {
        self.lifecycle.is_some()
    }

    /// Nome do ciclo de vida, ou do módulo se não houver.
    fn label(&self) -> String {
        self.lifecycle
            .as_ref()
            .map_or_else(|| "br_commons::module::Module".to_owned(), |l| l.name())
    }
}

impl Lifecycle for Module {
    fn initialize(&mut self) -> Result<(), BusinessError> {
        for dependency in &mut self.dependencies {
            let start = time::millis();
            crate::debug!("Initializing {}", dependency.module.label());
            dependency.started = true;
            dependency.module.initialize()?;
            crate::debug!("Initialized in {} ms", time::millis() - start);
        }

        if let Some(lifecycle) = self.lifecycle.as_mut() {
            lifecycle.initialize()?;
            self.running = true;
        }
        Ok(())
    }

    fn terminate(&mut self) -> Result<(), BusinessError> {
        let mut first = Ok(());
        if self.running {
            self.running = false;
            if let Some(lifecycle) = self.lifecycle.as_mut() {
                first = lifecycle.terminate();
            }
        }

        for dependency in self.dependencies.iter_mut().rev() {
            if !dependency.started {
                continue;
            }
            dependency.started = false;
            let start = time::millis();
            crate::debug!("Terminating {}", dependency.module.label());
            let result = dependency.module.terminate();
            if first.is_ok() {
                first = result;
            }
            crate::debug!("Terminated in {} ms", time::millis() - start);
        }

        first
    }

    fn name(&self) -> String {
        self.label()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex, PoisonError};

    type Events = Arc<Mutex<Vec<String>>>;

    struct Recording {
        name: &'static str,
        initializes: bool,
        terminates: bool,
        events: Events,
    }

    impl Recording {
        fn push(&self, what: &str) {
            self.events
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(format!("{what} {}", self.name));
        }
        fn outcome(&self, ok: bool) -> Result<(), BusinessError> {
            if ok {
                Ok(())
            } else {
                Err(BusinessError::Infrastructure(self.name.to_owned()))
            }
        }
    }

    impl Lifecycle for Recording {
        fn initialize(&mut self) -> Result<(), BusinessError> {
            self.push("init");
            self.outcome(self.initializes)
        }
        fn terminate(&mut self) -> Result<(), BusinessError> {
            self.push("term");
            self.outcome(self.terminates)
        }
    }

    fn module(events: &Events, name: &'static str, init: bool, term: bool) -> Module {
        Module::of(Recording {
            name,
            initializes: init,
            terminates: term,
            events: events.clone(),
        })
    }

    fn log(events: &Events) -> Vec<String> {
        events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    #[test]
    fn dependencies_first_terminate_reversed() {
        let events = Events::default();
        let mut root = module(&events, "root", true, true);
        root.attach(module(&events, "a", true, true));
        root.attach(module(&events, "b", true, true));

        assert!(root.initialize().is_ok());
        assert!(root.terminate().is_ok());
        assert_eq!(
            log(&events),
            [
                "init a",
                "init b",
                "init root",
                "term root",
                "term b",
                "term a"
            ]
        );
    }

    #[test]
    fn failure_in_the_middle_terminates_only_initialized() {
        let events = Events::default();
        let mut root = module(&events, "root", true, true);
        root.attach(module(&events, "a", true, true));
        root.attach(module(&events, "b", false, true));
        root.attach(module(&events, "c", true, true));

        assert!(root.initialize().is_err());
        assert!(root.terminate().is_ok());
        assert_eq!(log(&events), ["init a", "init b", "term a"]);
    }

    #[test]
    fn failure_inside_dependency_terminates_its_initialized_children() {
        let events = Events::default();
        let mut dependency = module(&events, "dependency", false, true);
        dependency.attach(module(&events, "child", true, true));
        let mut root = module(&events, "root", true, true);
        root.attach(dependency);

        assert!(root.initialize().is_err());
        let _ = root.terminate();
        assert_eq!(
            log(&events),
            ["init child", "init dependency", "term child"]
        );
    }

    #[test]
    fn terminate_failure_goes_on_and_returns_first() {
        let events = Events::default();
        let mut root = module(&events, "root", true, false);
        root.attach(module(&events, "a", true, false));
        root.attach(module(&events, "b", true, true));

        assert!(root.initialize().is_ok());
        let result = root.terminate();
        assert_eq!(
            result,
            Err(BusinessError::Infrastructure("root".to_owned()))
        );
        assert_eq!(
            log(&events),
            [
                "init a",
                "init b",
                "init root",
                "term root",
                "term b",
                "term a"
            ]
        );
    }

    #[test]
    fn terminate_twice_terminates_once() {
        let events = Events::default();
        let mut root = module(&events, "root", true, true);
        root.attach(module(&events, "a", true, true));
        let _ = root.initialize();
        let _ = root.terminate();
        let _ = root.terminate();
        assert_eq!(log(&events), ["init a", "init root", "term root", "term a"]);
    }

    #[test]
    fn detach_removes_the_dependency() {
        let events = Events::default();
        let mut root = module(&events, "root", true, true);
        let id = root.attach(module(&events, "a", true, true));
        assert!(root.detach(id).is_some());
        assert!(root.detach(id).is_none());
        let _ = root.initialize();
        assert_eq!(log(&events), ["init root"]);
    }
}
