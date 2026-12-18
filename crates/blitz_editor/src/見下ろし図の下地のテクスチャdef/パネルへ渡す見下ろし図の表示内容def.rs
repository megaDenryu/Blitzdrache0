//! @purpose @explain パネルへ渡す見下ろし図の表示内容: 描く前に見下ろし図のパネルへ何を渡すかの区別。
//! 渡さない・表示内容の無いことを渡す・作り直した表示内容を渡すの3つを、入れ子の `Option` でなく選択肢の名前で分ける。外側の無いと内側の無いの意味を、読み手が位置から思い出さずに済むためである。

use std::sync::Arc;

use blitz_chunk_editing_view::チャンク編集のパネルの変更;
use blitz_chunk_editing_view::見下ろし図の編集::{見下ろし図のパネルの変更, 見下ろし図の表示内容};
use blitz_design::{MValueObject, M不変Data};

/// @explain パネルへ渡す見下ろし図の表示内容とは、パネルへ何も渡さないか、表示内容の無いこと(ファイルを開いていないのにパネルが表示内容を持っているとき)を渡すか、作り直した表示内容を渡すかの区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum パネルへ渡す見下ろし図の表示内容 {
    渡さない,
    表示内容の無いことを渡す,
    作り直した表示内容を渡す(Arc<見下ろし図の表示内容>),
}

impl M不変Data for パネルへ渡す見下ろし図の表示内容 {}
impl MValueObject for パネルへ渡す見下ろし図の表示内容 {}

impl パネルへ渡す見下ろし図の表示内容 {
    /// @explain チャンク編集のパネルへ当てる変更。何も渡さないなら無い。
    pub(crate) fn intoパネルの変更(self) -> Option<チャンク編集のパネルの変更> {
        let 表示内容 = match self {
            Self::渡さない => return None,
            Self::表示内容の無いことを渡す => None,
            Self::作り直した表示内容を渡す(表示内容) => Some(表示内容),
        };
        Some(チャンク編集のパネルの変更::見下ろし図(見下ろし図のパネルの変更::表示内容を受けた(表示内容)))
    }
}
