//! Ciclo lógico local, independente de dispositivos e protocolos.

pub mod scene;

/// Estado de uma instância. Uma instância encerrada não reinicia.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Phase {
    #[default]
    Ready,
    Running,
    Stopped,
}
/// Intenções aceitas pela máquina de estados.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Start,
    Stop,
}
/// Transição incompatível com a fase atual.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidTransition;
/// Estado explícito de uma execução local.
#[derive(Default, Clone, Copy)]
pub struct Lifecycle(Phase);
impl Lifecycle {
    /// Fase observada sem efeitos.
    pub fn phase(&self) -> Phase {
        self.0
    }
    /// Inicia apenas em Ready e encerra apenas em Running. Em erro preserva a fase.
    pub fn transition(&mut self, action: Action) -> Result<Phase, InvalidTransition> {
        self.0 = match (self.0, action) {
            (Phase::Ready, Action::Start) => Phase::Running,
            (Phase::Running, Action::Stop) => Phase::Stopped,
            _ => return Err(InvalidTransition),
        };
        Ok(self.0)
    }
}
