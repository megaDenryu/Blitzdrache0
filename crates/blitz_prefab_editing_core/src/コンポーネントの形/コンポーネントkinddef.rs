//! コンポーネントKind: コンポーネントの種類。1つのゲームオブジェクトは、同じ種類のコンポーネントを2つ以上持たない。

use blitz_design::{MValueObject, M不変Data};

/// コンポーネントKindとは、コンポーネントの種類を数え上げた列挙のことである。外すコマンドは、外すコンポーネントを種類で名指す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum コンポーネントKind {
    /// 形のコンポーネント。
    形,
}

impl M不変Data for コンポーネントKind {}
impl MValueObject for コンポーネントKind {}
