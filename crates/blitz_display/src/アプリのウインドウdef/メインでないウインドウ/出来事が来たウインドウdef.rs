use blitz_design::{MValueObject, M不変Data};

/// 出来事が来たウインドウとは、OS の出来事が、メインのウインドウのものか、メインでないビューポートのウインドウのものか、アプリのウインドウが知らないウインドウのものかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 出来事が来たウインドウ {
    /// メインのウインドウ。
    メイン,
    /// メインでないビューポートの OS のウインドウ。
    メインでない(egui::ViewportId),
    /// アプリのウインドウが開いていないウインドウ(閉じた直後に届いた出来事など)。
    知らない,
}

impl M不変Data for 出来事が来たウインドウ {}
impl MValueObject for 出来事が来たウインドウ {}
