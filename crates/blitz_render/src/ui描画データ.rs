//! @explain @purpose @see 開発用UI1フレームぶんの描画データ(`_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md` の判断33)。`フレーム描画入力::UI描画`が
//! `None`ならUIパス自体をグラフへ積まない(既定オフ時に既存スモークの厳密判定を無傷に保つ)。
//! メッシュのlistはeguiが描いた順のままであり、使い回すUIメッシュもこの順の中に置く。

use crate::uiメッシュ::UIメッシュ;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UI描画データ {
    pub メッシュ一覧: Vec<UIメッシュ>,
}
