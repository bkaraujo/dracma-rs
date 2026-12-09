//! Barramento de mensagens (`br.commons.message`).
//!
//! Sem reflexão nem anotação `@MessageListener`: o ouvinte é um fecho registrado em [`MessageBus::subscribe`]
//! (por tipo concreto) ou [`MessageBus::subscribe_group`] (por "supertipo": uma trait ou tipo marcador declarado pela
//! mensagem em [`Message::groups`]). A entrega é síncrona em [`MessageBus::submit`]; [`Dispatcher`] a leva para uma
//! thread própria, alimentada por um `mpsc`.
//!
//! - Cada ouvinte roda, sempre: o [`MessageResult`] não interrompe a distribuição.
//! - A ordem é do mais geral (grupos, na ordem em que a mensagem os declara) ao concreto; dentro de um tipo, a
//!   ordem da inscrição.
//! - Um pânico de ouvinte propaga de `submit` (quem publica decide); no [`Dispatcher`] é registrado e a thread segue.
//! - [`MessageBus::subscribe`] devolve uma [`Subscription`]; o "contêiner" do Java é um [`Subscriptions`].

use crate::business::BusinessError;
use std::any::{Any, TypeId};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, PoisonError, RwLock};
use std::thread::{self, JoinHandle};

/// Resultado de um ouvinte; não interrompe a distribuição.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageResult {
    /// Tratada.
    Consumed,
    /// Outros ainda podem tratar (e tratam).
    Available,
}

/// Qualquer coisa publicável no [`MessageBus`]. Use [`message!`](crate::message!) para implementar.
pub trait Message: Any + Send + Sync {
    /// Para o `downcast`.
    fn as_any(&self) -> &dyn Any;

    /// Grupos (`TypeId::of::<dyn Trait>()` ou de um tipo marcador) a que a mensagem pertence, do mais geral ao mais
    /// específico.
    fn groups(&self) -> Vec<TypeId> {
        Vec::new()
    }

    /// Nome do tipo, para o log.
    fn type_name(&self) -> &'static str;
}

/// Implementa [`Message`]: `message!(Tipo)` ou `message!(Tipo: dyn Familia, dyn Outra)`.
#[macro_export]
macro_rules! message {
    ($type:ty $(: $($group:ty),+ )?) => {
        impl $crate::message::Message for $type {
            fn as_any(&self) -> &dyn ::std::any::Any { self }
            fn type_name(&self) -> &'static str { ::std::any::type_name::<$type>() }
            fn groups(&self) -> Vec<::std::any::TypeId> {
                vec![$($(::std::any::TypeId::of::<$group>()),+)?]
            }
        }
    };
}

type Handler = Arc<dyn Fn(&dyn Message) -> MessageResult + Send + Sync>;

struct Entry {
    id: u64,
    topic: TypeId,
    handler: Handler,
}

/// Uma inscrição, para [`MessageBus::unsubscribe`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Subscription(u64);

/// Inscrições de um mesmo "contêiner" (o que o Java chamava de objeto com métodos `@MessageListener`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subscriptions(Vec<Subscription>);

impl Subscriptions {
    /// Vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Acrescenta uma inscrição; devolve `self` para encadear.
    pub fn with(mut self, subscription: Subscription) -> Self {
        self.0.push(subscription);
        self
    }

    /// Quantas inscrições.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Se não há nenhuma.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// O barramento. O registro é um instantâneo imutável trocado de uma vez: `submit` lê uma vez e nunca vê um
/// registro pela metade.
#[derive(Default)]
pub struct MessageBus {
    entries: RwLock<Arc<Vec<Entry>>>,
    next: AtomicU64,
}

impl MessageBus {
    /// Barramento vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ouve mensagens do tipo concreto `M`.
    pub fn subscribe<M: Message>(
        &self,
        listener: impl Fn(&M) -> MessageResult + Send + Sync + 'static,
    ) -> Subscription {
        self.add(
            TypeId::of::<M>(),
            Arc::new(move |message| match message.as_any().downcast_ref::<M>() {
                Some(typed) => listener(typed),
                None => MessageResult::Available,
            }),
        )
    }

    /// Ouve toda mensagem que declara o grupo `G` (`dyn Trait` ou tipo marcador).
    pub fn subscribe_group<G: ?Sized + 'static>(
        &self,
        listener: impl Fn(&dyn Message) -> MessageResult + Send + Sync + 'static,
    ) -> Subscription {
        self.add(TypeId::of::<G>(), Arc::new(listener))
    }

    fn add(&self, topic: TypeId, handler: Handler) -> Subscription {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let mut guard = self.entries.write().unwrap_or_else(PoisonError::into_inner);
        let mut entries: Vec<Entry> = guard.iter().map(clone_entry).collect();
        entries.push(Entry { id, topic, handler });
        *guard = Arc::new(entries);
        Subscription(id)
    }

    /// Cancela uma inscrição; `false` se já não existia.
    pub fn unsubscribe(&self, subscription: Subscription) -> bool {
        self.unsubscribe_all(&Subscriptions::new().with(subscription)) > 0
    }

    /// Cancela todas as inscrições de `subscriptions`; devolve quantas existiam. Um `submit` em curso segue com o
    /// instantâneo com que começou.
    pub fn unsubscribe_all(&self, subscriptions: &Subscriptions) -> usize {
        let mut guard = self.entries.write().unwrap_or_else(PoisonError::into_inner);
        let kept: Vec<Entry> = guard
            .iter()
            .filter(|entry| !subscriptions.0.iter().any(|s| s.0 == entry.id))
            .map(clone_entry)
            .collect();
        let removed = guard.len() - kept.len();
        if removed > 0 {
            *guard = Arc::new(kept);
        }
        removed
    }

    /// Esvazia o barramento.
    pub fn reset(&self) {
        *self.entries.write().unwrap_or_else(PoisonError::into_inner) = Arc::default();
    }

    /// Entrega `message` a todos os ouvintes: grupos, do mais geral ao mais específico, e por fim o tipo concreto.
    /// Pânico de ouvinte propaga.
    pub fn submit(&self, message: &dyn Message) {
        crate::verbose!("Dispatching {}", message.type_name());
        let snapshot = self
            .entries
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut topics = message.groups();
        topics.push(message.as_any().type_id());
        for topic in topics {
            for entry in snapshot.iter().filter(|entry| entry.topic == topic) {
                (entry.handler)(message);
            }
        }
    }
}

fn clone_entry(entry: &Entry) -> Entry {
    Entry {
        id: entry.id,
        topic: entry.topic,
        handler: entry.handler.clone(),
    }
}

/// Entrega assíncrona: uma thread (`message-bus`) lê de um `mpsc` e chama [`MessageBus::submit`].
pub struct Dispatcher {
    sender: Option<Sender<Box<dyn Message>>>,
    thread: Option<JoinHandle<()>>,
}

impl Dispatcher {
    /// Sobe a thread.
    pub fn spawn(bus: Arc<MessageBus>) -> Self {
        let (sender, receiver) = mpsc::channel::<Box<dyn Message>>();
        let thread = thread::Builder::new()
            .name("message-bus".to_owned())
            .spawn(move || {
                for message in receiver {
                    let name = message.type_name();
                    if catch_unwind(AssertUnwindSafe(|| bus.submit(message.as_ref()))).is_err() {
                        crate::error!("Listener failed on {name}");
                    }
                }
            })
            .ok();
        Self {
            sender: Some(sender),
            thread,
        }
    }

    /// Enfileira `message`; falha se o dispatcher já fechou.
    pub fn post(&self, message: impl Message) -> Result<(), BusinessError> {
        let sent = self
            .sender
            .as_ref()
            .is_some_and(|sender| sender.send(Box::new(message)).is_ok());
        if sent {
            Ok(())
        } else {
            Err(BusinessError::Infrastructure(
                "message dispatcher is closed".to_owned(),
            ))
        }
    }

    /// Entrega o que está na fila e encerra a thread.
    pub fn close(&mut self) {
        self.sender = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Dispatcher {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicUsize;

    trait Family {}

    struct OrderPlaced(u32);
    message!(OrderPlaced);

    struct Member;
    impl Family for Member {}
    message!(Member: dyn Family);

    struct Orphan;
    message!(Orphan);

    fn counter() -> (Arc<AtomicUsize>, Arc<AtomicUsize>) {
        let count = Arc::new(AtomicUsize::new(0));
        (count.clone(), count)
    }

    #[test]
    fn submit_reaches_every_listener_whatever_they_return_and_passes_the_message() {
        let bus = MessageBus::new();
        let (count, probe) = counter();
        let seen = Arc::new(AtomicUsize::new(0));
        let seen_in = seen.clone();
        let count_in = count.clone();
        bus.subscribe(move |m: &OrderPlaced| {
            count_in.fetch_add(1, Ordering::SeqCst);
            seen_in.store(m.0 as usize, Ordering::SeqCst);
            MessageResult::Consumed
        });
        bus.subscribe(move |_: &OrderPlaced| {
            count.fetch_add(1, Ordering::SeqCst);
            MessageResult::Available
        });

        bus.submit(&OrderPlaced(42));
        bus.submit(&Orphan); // sem ouvinte: nada acontece
        assert_eq!(probe.load(Ordering::SeqCst), 2);
        assert_eq!(seen.load(Ordering::SeqCst), 42);
    }

    #[test]
    fn groups_run_before_the_concrete_type_and_unsubscribe_stops_only_that_one() {
        let bus = MessageBus::new();
        let order = Arc::new(Mutex::new(String::new()));
        let push = |tag: &'static str| {
            let order = order.clone();
            move || {
                order
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push_str(tag)
            }
        };
        let on_member = push("M");
        let on_family = push("F");
        let concrete = bus.subscribe(move |_: &Member| {
            on_member();
            MessageResult::Consumed
        });
        bus.subscribe_group::<dyn Family>(move |_| {
            on_family();
            MessageResult::Consumed
        });

        bus.submit(&Member);
        assert_eq!(*order.lock().unwrap_or_else(PoisonError::into_inner), "FM");

        assert!(bus.unsubscribe(concrete));
        assert!(!bus.unsubscribe(concrete));
        bus.submit(&Member);
        assert_eq!(*order.lock().unwrap_or_else(PoisonError::into_inner), "FMF");
    }

    #[test]
    fn listener_panic_propagates_to_the_publisher() {
        let bus = MessageBus::new();
        bus.subscribe(|_: &Orphan| -> MessageResult { std::panic::panic_any("boom") });
        let result = catch_unwind(AssertUnwindSafe(|| bus.submit(&Orphan)));
        assert!(result.is_err());
    }

    #[test]
    fn subscribe_concurrent_with_submit_every_late_listener_is_seen() {
        let bus = Arc::new(MessageBus::new());
        let (count, probe) = counter();
        let publisher = {
            let bus = bus.clone();
            thread::spawn(move || {
                for _ in 0..2_000 {
                    bus.submit(&OrderPlaced(1));
                }
            })
        };
        for _ in 0..100 {
            let count = count.clone();
            bus.subscribe(move |_: &OrderPlaced| {
                count.fetch_add(1, Ordering::SeqCst);
                MessageResult::Consumed
            });
        }
        assert!(publisher.join().is_ok());
        probe.store(0, Ordering::SeqCst);
        bus.submit(&OrderPlaced(1));
        assert_eq!(probe.load(Ordering::SeqCst), 100);
    }

    #[test]
    fn dispatcher_delivers_on_its_thread_and_survives_listener_panics() {
        let bus = Arc::new(MessageBus::new());
        let (count, probe) = counter();
        bus.subscribe(move |m: &OrderPlaced| {
            if m.0 == 0 {
                std::panic::panic_any("boom");
            }
            count.fetch_add(1, Ordering::SeqCst);
            MessageResult::Consumed
        });
        let mut dispatcher = Dispatcher::spawn(bus);
        assert!(dispatcher.post(OrderPlaced(0)).is_ok());
        for _ in 0..10 {
            assert!(dispatcher.post(OrderPlaced(1)).is_ok());
        }
        dispatcher.close();
        assert_eq!(probe.load(Ordering::SeqCst), 10);
        assert!(dispatcher.post(OrderPlaced(1)).is_err());
    }
}
