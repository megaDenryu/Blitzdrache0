//! @explain @see 薄く描く形を描く入力の違いKind: 薄く描く形の描画状態が、前に描いたときの入力と今の入力を比べた違いの区別。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 違いを判定する規則は `薄く描く形を描く入力def.rs` が持ち、違いに従って描き直すか位置だけを書き換えるかを決める流れは `薄く描く形の描画状態def.rs` が持つ。このファイルは2つのあいだで渡す区別だけを持つ。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 薄く描く形を描く入力の違いKind {
    同じ,
    配置だけ違う, // 形の原点から測った頂点は変えない
    姿勢が違う,   // 配置も同時に替わり得る
    それ以外も違う,
}

impl M不変Data for 薄く描く形を描く入力の違いKind {}
impl MValueObject for 薄く描く形を描く入力の違いKind {}
