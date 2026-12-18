//! @explain @contract 個体構成要素格納先が拒む要求。同じ個体へ同じ型の2つ目を置く要求だけが選択肢である(契約11)。
//! 2つ以上が要るなら、その複数を持つ1つの型を作る。

use thiserror::Error;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum 個体構成要素の追加Error {
    #[error("個体{個体:?}は既に型{型の名前}を持っている(同じ型の2つ目は置けない)")]
    既に同じ型を持っている {
        個体: ゲーム世界の実行時個体ID,
        型の名前: &'static str,
    },
}
